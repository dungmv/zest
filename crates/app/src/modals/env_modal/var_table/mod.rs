mod rows;

use crate::state::{EnvironmentEvent, EnvironmentState, ModalEvent, ModalState};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{
    point, px, App, AppContext as _, Context, Entity, Focusable as _, IntoElement, Render,
    ScrollHandle, Subscription, Window,
};
use rows::render_var_table;
use zest_core::models::{Environment, EnvironmentVariable};

struct EnvVarRowInputs {
    key_input: Entity<InputState>,
    init_input: Entity<InputState>,
    curr_input: Entity<InputState>,
    secret: bool,
    _subscriptions: Vec<Subscription>,
}

/// Dedicated GPUI entity managing the `InputState` pool for the Environment
/// Modal's variable table. Synchronizes exclusively through typed events
/// (`ModalEvent`, `EnvironmentEvent`) so `Render::render` remains 100% pure.
pub struct EnvVarTable {
    env_state: Entity<EnvironmentState>,
    modal_state: Entity<ModalState>,
    bound_env_id: String,
    rows: Vec<EnvVarRowInputs>,
    search_input: Entity<InputState>,
    search_query: String,
    scroll_handle: ScrollHandle,
    target_variable: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl EnvVarTable {
    pub fn new(
        window: &mut Window,
        env_state: Entity<EnvironmentState>,
        modal_state: Entity<ModalState>,
        cx: &mut Context<Self>,
    ) -> Self {
        let initial_id = modal_state
            .read(cx)
            .env_modal
            .selected_id
            .clone()
            .unwrap_or_else(|| "globals".to_string());
        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search variables…"));
        let sub_search = cx.subscribe(&search_input, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.search_query = input.read(cx).value().trim().to_lowercase();
                this.scroll_handle.set_offset(point(px(0.), px(0.)));
                cx.notify();
            }
        });

        let mut this = Self {
            env_state: env_state.clone(),
            modal_state: modal_state.clone(),
            bound_env_id: initial_id,
            rows: Vec::new(),
            search_input,
            search_query: String::new(),
            scroll_handle: ScrollHandle::new(),
            target_variable: None,
            _subscriptions: Vec::new(),
        };

        this.reconcile_full(window, cx);

        let sub_modal = cx.subscribe_in(
            &modal_state,
            window,
            |this, _modal, event: &ModalEvent, window, cx| match event {
                ModalEvent::EnvModalSelectionChanged => {
                    this.clear_search(window, cx);
                    let next_id = this.current_selected_env_id(cx);
                    if next_id != this.bound_env_id {
                        this.rebuild_for_env(next_id, window, cx);
                    } else {
                        this.reconcile_full(window, cx);
                    }
                    // Apply the requested focus when navigating to a variable.
                    this.focus_target_variable(window, cx);
                    cx.notify();
                }
                ModalEvent::ThemeChanged => {}
            },
        );

        let sub_env = cx.subscribe_in(
            &env_state,
            window,
            |this, _env, event: &EnvironmentEvent, window, cx| match event {
                EnvironmentEvent::EnvironmentsReloaded => {
                    let next_id = this.current_selected_env_id(cx);
                    if next_id != this.bound_env_id {
                        this.rebuild_for_env(next_id, window, cx);
                    } else {
                        this.reconcile_full(window, cx);
                    }
                    cx.notify();
                }
                EnvironmentEvent::EnvironmentModified(name) => {
                    if this
                        .bound_environment(cx)
                        .is_some_and(|env| env.name == *name)
                    {
                        this.reconcile_structure(window, cx);
                        cx.notify();
                    }
                }
                EnvironmentEvent::GlobalsModified => {
                    if this.bound_env_id == "globals" {
                        this.reconcile_structure(window, cx);
                        cx.notify();
                    }
                }
                EnvironmentEvent::ActiveEnvironmentChanged(_)
                | EnvironmentEvent::RenameRequested { .. }
                | EnvironmentEvent::DeleteRequested(_)
                | EnvironmentEvent::EnvironmentRenamed { .. } => {}
            },
        );

        this._subscriptions = vec![sub_modal, sub_env, sub_search];
        this
    }

    pub(super) fn search_input(&self) -> &Entity<InputState> {
        &self.search_input
    }

    fn clear_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.search_input.read(cx).value().is_empty() {
            self.search_input
                .update(cx, |input, cx| input.set_value("", window, cx));
            self.search_query.clear();
            self.scroll_handle.set_offset(point(px(0.), px(0.)));
            cx.notify();
        }
    }

    pub(super) fn add_variable(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.clear_search(window, cx);
        self.env_state
            .update(cx, |env, cx| env.add_variable(&self.bound_env_id, cx));
    }

    fn visible_rows<'a>(
        &'a self,
        window: &'a Window,
        cx: &'a App,
    ) -> impl Iterator<Item = (usize, &'a EnvVarRowInputs)> + 'a {
        self.rows.iter().enumerate().filter(move |(_, row)| {
            if self.search_query.is_empty() {
                return true;
            }
            let key = row.key_input.read(cx);
            key.focus_handle(cx).is_focused(window)
                || key.value().to_lowercase().contains(&self.search_query)
        })
    }

    fn focus_target_variable(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = self.modal_state.read(cx).env_modal.target_variable.clone();
        self.target_variable = target.clone();

        let Some(var_name) = target else {
            return;
        };

        let target_row = self
            .visible_rows(window, cx)
            .enumerate()
            .find(|(_, (_, row))| row.key_input.read(cx).value().as_ref() == var_name)
            .map(|(visible_idx, (_, row))| (visible_idx, row.curr_input.clone()));
        if let Some((visible_idx, input)) = target_row {
            self.scroll_handle.scroll_to_item(visible_idx);
            input.update(cx, |inp, cx| {
                inp.select_all(window, cx);
                inp.focus(window, cx);
            });
        }
    }

    fn current_selected_env_id(&self, cx: &Context<Self>) -> String {
        self.modal_state
            .read(cx)
            .env_modal
            .selected_id
            .clone()
            .unwrap_or_else(|| "globals".to_string())
    }

    fn target_variables(&self, cx: &Context<Self>) -> Vec<EnvironmentVariable> {
        if self.bound_env_id == "globals" {
            self.env_state.read(cx).global_environment.variables.clone()
        } else {
            self.bound_environment(cx)
                .map(|env| env.variables.clone())
                .unwrap_or_default()
        }
    }

    fn bound_environment<'a>(&self, cx: &'a App) -> Option<&'a Environment> {
        self.env_state
            .read(cx)
            .environments
            .iter()
            .find(|e| e.id == self.bound_env_id || e.name == self.bound_env_id)
    }

    fn rebuild_for_env(&mut self, next_id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.bound_env_id = next_id;
        self.rows.clear();
        let vars = self.target_variables(cx);
        for var in &vars {
            let row = self.create_row_inputs(var, window, cx);
            self.rows.push(row);
        }
    }

    /// Full reconciliation: used on environment switch, modal open, or external
    /// disk reload (`EnvironmentsReloaded`). Updates row count, secret flags,
    /// and input values when they differ from `EnvironmentState`.
    pub fn reconcile_full(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let vars = self.target_variables(cx);
        if self.rows.len() > vars.len() {
            self.rows.truncate(vars.len());
        }

        for (idx, var) in vars.iter().enumerate() {
            if idx < self.rows.len() {
                self.rows[idx].secret = var.secret;
                if self.rows[idx].key_input.read(cx).value().as_ref() != var.key {
                    let next_key = var.key.clone();
                    self.rows[idx]
                        .key_input
                        .update(cx, |inp, cx| inp.set_value(next_key, window, cx));
                }
                if self.rows[idx].init_input.read(cx).value().as_ref() != var.initial_value {
                    let next_init = var.initial_value.clone();
                    self.rows[idx]
                        .init_input
                        .update(cx, |inp, cx| inp.set_value(next_init, window, cx));
                }
                if self.rows[idx].curr_input.read(cx).value().as_ref() != var.current_value {
                    let next_curr = var.current_value.clone();
                    self.rows[idx]
                        .curr_input
                        .update(cx, |inp, cx| inp.set_value(next_curr, window, cx));
                }
            } else {
                let row = self.create_row_inputs(var, window, cx);
                self.rows.push(row);
            }
        }
    }

    /// Structural reconciliation: used when a variable is added/removed/toggled
    /// in the currently bound environment without calling `set_value` on
    /// existing inputs (never interferes with active user typing).
    fn reconcile_structure(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let vars = self.target_variables(cx);
        if self.rows.len() > vars.len() {
            self.rows.truncate(vars.len());
        }
        for (idx, var) in vars.iter().enumerate() {
            if idx < self.rows.len() {
                self.rows[idx].secret = var.secret;
            } else {
                let row = self.create_row_inputs(var, window, cx);
                self.rows.push(row);
            }
        }
    }

    fn create_row_inputs(
        &self,
        var: &EnvironmentVariable,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> EnvVarRowInputs {
        let init_k = var.key.clone();
        let init_val_init = var.initial_value.clone();
        let init_val_curr = var.current_value.clone();

        let k_in = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("Variable key...");
            s.set_value(init_k, window, cx);
            s
        });
        let init_in = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("Initial value (git)...");
            s.set_value(init_val_init, window, cx);
            s
        });
        let curr_in = cx.new(|cx| {
            let mut s = InputState::new(window, cx).placeholder("Current value (local)...");
            s.set_value(init_val_curr, window, cx);
            s
        });

        let k_ent = k_in.clone();
        let sub1 = cx.subscribe_in(&k_in, window, move |this, _, ev, _, cx| {
            if let InputEvent::Change = ev {
                let nk = k_ent.read(cx).value().to_string();
                let cid = this.bound_env_id.clone();
                if let Some(idx) = this.rows.iter().position(|r| r.key_input == k_ent) {
                    let env_state = this.env_state.clone();
                    env_state.update(cx, |state, cx| {
                        state.update_variable_key(&cid, idx, nk, cx);
                    });
                }
            }
            if matches!(ev, InputEvent::Change | InputEvent::Blur) && !this.search_query.is_empty()
            {
                cx.notify();
            }
        });

        let init_ent = init_in.clone();
        let sub2 = cx.subscribe_in(&init_in, window, move |this, _, ev, _, cx| {
            if let InputEvent::Change = ev {
                let n_init = init_ent.read(cx).value().to_string();
                let cid = this.bound_env_id.clone();
                if let Some(idx) = this.rows.iter().position(|r| r.init_input == init_ent) {
                    let env_state = this.env_state.clone();
                    env_state.update(cx, |state, cx| {
                        state.update_variable_initial_value(&cid, idx, n_init, cx);
                    });
                }
            }
        });

        let curr_ent = curr_in.clone();
        let sub3 = cx.subscribe_in(&curr_in, window, move |this, _, ev, _, cx| {
            if let InputEvent::Change = ev {
                let n_curr = curr_ent.read(cx).value().to_string();
                let cid = this.bound_env_id.clone();
                if let Some(idx) = this.rows.iter().position(|r| r.curr_input == curr_ent) {
                    let env_state = this.env_state.clone();
                    env_state.update(cx, |state, cx| {
                        state.update_variable_current_value(&cid, idx, n_curr, cx);
                    });
                }
            }
        });

        EnvVarRowInputs {
            key_input: k_in,
            init_input: init_in,
            curr_input: curr_in,
            secret: var.secret,
            _subscriptions: vec![sub1, sub2, sub3],
        }
    }

    fn toggle_row_secret_by_key(&mut self, key_input: &Entity<InputState>, cx: &mut Context<Self>) {
        let Some(pos) = self.rows.iter().position(|r| &r.key_input == key_input) else {
            return;
        };
        self.rows[pos].secret = !self.rows[pos].secret;
        let cid = self.bound_env_id.clone();
        let env_state = self.env_state.clone();
        env_state.update(cx, |state, cx| {
            state.toggle_variable_secret(&cid, pos, cx);
        });
        cx.notify();
    }

    fn delete_row_by_key(&mut self, key_input: &Entity<InputState>, cx: &mut Context<Self>) {
        let Some(pos) = self.rows.iter().position(|r| &r.key_input == key_input) else {
            return;
        };
        self.rows.remove(pos);
        let cid = self.bound_env_id.clone();
        let env_state = self.env_state.clone();
        env_state.update(cx, |state, cx| {
            state.delete_variable(&cid, pos, cx);
        });
        cx.notify();
    }

    #[cfg(test)]
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    #[cfg(test)]
    pub fn row_current_value(&self, idx: usize, cx: &gpui_kit::App) -> Option<String> {
        self.rows
            .get(idx)
            .map(|r| r.curr_input.read(cx).value().to_string())
    }

    #[cfg(test)]
    pub fn target_variable(&self) -> Option<String> {
        self.target_variable.clone()
    }
}

impl Render for EnvVarTable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_var_table(self, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{ModalKind, ModalPayload};
    use gpui_kit::{div, ParentElement, TestAppContext, VisualTestContext};
    use std::sync::Arc;
    use tempfile::tempdir;
    use zest_core::storage::{FsWorkspaceStore, WorkspaceStore};

    struct HostView {
        table: Entity<EnvVarTable>,
    }

    impl Render for HostView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().child(self.table.clone())
        }
    }

    #[gpui_kit::test]
    fn test_env_var_table_event_driven_sync(cx: &mut TestAppContext) {
        let dir = tempdir().unwrap();
        let store: Arc<dyn WorkspaceStore> = Arc::new(FsWorkspaceStore::new(dir.path()));
        store.init_workspace("VarTableWS").unwrap();

        let env_state =
            cx.new(|_| EnvironmentState::new(store.clone(), "VarTableWS".to_string(), None));
        let modal_state = cx.new(|_| ModalState::default());

        let window = cx.update(|cx| {
            gpui_kit::component::init(cx);
            let env_s = env_state.clone();
            let mod_s = modal_state.clone();
            cx.open_window(Default::default(), move |window, cx| {
                let table = cx.new(|cx| EnvVarTable::new(window, env_s, mod_s, cx));
                cx.new(|_| HostView { table })
            })
            .unwrap()
        });
        let mut vcx = VisualTestContext::from_window(window.into(), cx);
        let table = window
            .read_with(&vcx, |host, _| host.table.clone())
            .unwrap();

        assert_eq!(table.read_with(&vcx, |t, _| t.row_count()), 0);

        // 1. Adding a variable in globals appends a row via GlobalsModified -> reconcile_structure
        env_state.update(&mut vcx, |env, cx| {
            env.add_variable("globals", cx);
            env.update_variable_key("globals", 0, "BASE_URL".to_string(), cx);
            env.update_variable_current_value(
                "globals",
                0,
                "https://v1.example.com".to_string(),
                cx,
            );
        });
        vcx.run_until_parked();
        assert_eq!(table.read_with(&vcx, |t, _| t.row_count()), 1);

        // 2. EnvironmentsReloaded synchronizes input values from EnvironmentState
        env_state.update(&mut vcx, |_, cx| {
            cx.emit(EnvironmentEvent::EnvironmentsReloaded);
        });
        vcx.run_until_parked();
        assert_eq!(
            table.read_with(&vcx, |t, cx| t.row_current_value(0, cx)),
            Some("https://v1.example.com".to_string())
        );

        // 3. Switching modal selection to "local" rebuilds rows for "local" (0 vars initially)
        modal_state.update(&mut vcx, |m, cx| {
            m.select_modal_environment(Some("local".to_string()), cx);
        });
        vcx.run_until_parked();
        assert_eq!(table.read_with(&vcx, |t, _| t.row_count()), 0);

        // 4. Target variable focus sets target_variable and rebuilds for target environment
        modal_state.update(&mut vcx, |m, cx| {
            m.open(
                ModalKind::Environment,
                Some(ModalPayload::Env {
                    env_id: Some("globals".to_string()),
                    target_variable: Some("BASE_URL".to_string()),
                }),
                cx,
            );
        });
        vcx.run_until_parked();
        assert_eq!(table.read_with(&vcx, |t, _| t.row_count()), 1);
        assert_eq!(
            table.read_with(&vcx, |t, _| t.target_variable()),
            Some("BASE_URL".to_string())
        );

        let custom = Environment::new("VarTableWS", "Development");
        let custom_id = custom.id.clone();
        env_state.update(&mut vcx, |env, cx| {
            env.environments.push(custom);
            env.add_variable_with_key(&custom_id, "API_URL".to_string(), cx);
            env.add_variable_with_key(&custom_id, "API_TOKEN".to_string(), cx);
        });
        modal_state.update(&mut vcx, |modal, cx| {
            modal.open(
                ModalKind::Environment,
                Some(ModalPayload::Env {
                    env_id: Some(custom_id),
                    target_variable: Some("API_URL".to_string()),
                }),
                cx,
            );
        });
        vcx.run_until_parked();

        let initial = vcx.update(|window, cx| {
            let rows = &table.read(cx).rows;
            assert!(rows[0]
                .curr_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window));
            let initial = rows[1].init_input.clone();
            initial.update(cx, |input, cx| input.focus(window, cx));
            initial
        });
        vcx.simulate_input("a");
        vcx.simulate_input("b");
        vcx.update(|window, cx| {
            assert!(initial.read(cx).focus_handle(cx).is_focused(window));
            let variables = &table.read(cx).bound_environment(cx).unwrap().variables;
            assert_eq!(variables[1].initial_value, "ab");
            assert!(variables[0].current_value.is_empty());
        });

        vcx.update(|window, cx| {
            let search = table.read(cx).search_input().clone();
            search.update(cx, |input, cx| input.replace_all("  token ", window, cx));
        });
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            let current = {
                let mut visible_rows = table.read(cx).visible_rows(window, cx);
                let (index, row) = visible_rows.next().unwrap();
                assert_eq!(index, 1);
                assert!(visible_rows.next().is_none());
                row.curr_input.clone()
            };
            current.update(cx, |input, cx| input.replace_all("updated", window, cx));
        });
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            let env = table.read(cx).bound_environment(cx).unwrap();
            assert!(env.variables[0].current_value.is_empty());
            assert_eq!(env.variables[1].current_value, "updated");

            let (_, row) = table.read(cx).visible_rows(window, cx).next().unwrap();
            let visible_key = row.key_input.clone();
            table.update(cx, |table, cx| table.delete_row_by_key(&visible_key, cx));
        });
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            assert!(table.read(cx).visible_rows(window, cx).next().is_none());
            let variables = &table.read(cx).bound_environment(cx).unwrap().variables;
            assert_eq!(variables.len(), 1);
            assert_eq!(variables[0].key, "API_URL");

            table.update(cx, |table, cx| table.add_variable(window, cx));
        });
        vcx.run_until_parked();
        vcx.update(|window, cx| {
            let table = table.read(cx);
            assert!(table.search_input().read(cx).value().is_empty());
            assert_eq!(table.visible_rows(window, cx).count(), 2);
        });
    }
}
