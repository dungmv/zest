use super::*;
use crate::app::actions::DismissModal;
use gpui_kit::{
    point, AppContext as _, Bounds, Context, Focusable as _, KeyBinding, Modifiers, Pixels, Render,
    TestAppContext, VisualTestContext,
};
use std::sync::Arc;
use zest_core::models::Environment;
use zest_core::storage::FsWorkspaceStore;

fn assert_hover_clears_on_selected_row(
    cx: &mut VisualTestContext,
    unselected: Bounds<Pixels>,
    selected: Bounds<Pixels>,
) {
    let t = theme();
    for (target, should_hover) in [(unselected, true), (selected, false)] {
        cx.simulate_mouse_move(
            point(target.left() + px(2.), target.center().y),
            None,
            Modifiers::none(),
        );
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            assert_eq!(
                quads.iter().any(|quad| {
                    quad.bounds == unselected.scale(scale) && quad.background == t.bg_hover.into()
                }),
                should_hover,
            );
            assert!(quads.iter().any(|quad| {
                quad.bounds == selected.scale(scale) && quad.background == t.bg_selected.into()
            }));
        });
    }
}

struct EnvModalHost {
    env: Entity<EnvironmentState>,
    persistence: Entity<PersistenceState>,
    modal: Entity<ModalState>,
    sidebar: Entity<SidebarState>,
    table: Entity<EnvVarTable>,
}

impl Render for EnvModalHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use gpui_kit::InteractiveElement as _;

        let modal = self.modal.clone();
        div()
            .size_full()
            .on_action(move |_: &DismissModal, _, cx| {
                modal.update(cx, |state, cx| state.dismiss_top_modal(cx));
            })
            .children(self.modal.read(cx).has_any_modal_open().then(|| {
                EnvironmentModal::new(
                    self.env.clone(),
                    self.persistence.clone(),
                    self.modal.clone(),
                    self.sidebar.clone(),
                    self.table.clone(),
                )
            }))
    }
}

#[gpui_kit::test]
fn environment_rename_keeps_the_row_aligned_and_discards_cancelled_edits(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().to_path_buf();
    let store = Arc::new(FsWorkspaceStore::new(&path));
    let environment = Environment::new("Staging environment with a very long name");
    let env = cx.new(|_| {
        let mut state = EnvironmentState::empty(store.clone());
        state.environments.push(environment.clone());
        state
    });
    let persistence = cx.new(|_| PersistenceState::empty(store, path));
    let sidebar = cx.new(|_| SidebarState::new());
    let modal = cx.new(|cx| {
        let mut state = ModalState::new();
        state.open(ModalKind::Environment, None, cx);
        state.select_modal_environment(Some(environment.id.clone()), cx);
        state
    });
    cx.update(|cx| {
        gpui_kit::component::init(cx);
        cx.bind_keys([KeyBinding::new("escape", DismissModal, None)]);
    });
    let (_, cx) = cx.add_window_view(|window, cx| {
        cx.observe(&sidebar, |_: &mut EnvModalHost, _, cx| cx.notify())
            .detach();
        cx.observe(&modal, |_: &mut EnvModalHost, _, cx| cx.notify())
            .detach();
        EnvModalHost {
            env: env.clone(),
            persistence,
            modal: modal.clone(),
            sidebar: sidebar.clone(),
            table: cx.new(|cx| EnvVarTable::new(window, env.clone(), modal.clone(), cx)),
        }
    });
    cx.run_until_parked();

    let sidebar_bounds = cx.debug_bounds("environment-sidebar").unwrap();
    let globals = cx.debug_bounds("environment-globals-row").unwrap();
    let custom = cx.debug_bounds("environment-custom-row").unwrap();
    for row in [globals, custom] {
        assert_eq!(row.left(), sidebar_bounds.left());
        assert_eq!(row.right(), sidebar_bounds.right() - px(1.));
    }
    assert_hover_clears_on_selected_row(cx, globals, custom);
    let label = cx.debug_bounds("inline-rename-label").unwrap();
    let count = cx.debug_bounds("environment-variable-count").unwrap();

    let begin_rename = |window: &mut Window, cx: &mut App| {
        sidebar.update(cx, |state, cx| {
            state.start_renaming_environment(
                environment.id.clone(),
                environment.name.clone(),
                env.clone(),
                window,
                cx,
            );
            state.rename_env_input().unwrap().clone()
        })
    };
    let input = cx.update(begin_rename);
    cx.run_until_parked();

    cx.update(|window, cx| {
        let input = input.read(cx);
        assert!(input.focus_handle(cx).is_focused(window));
        assert_eq!(input.selected_range(), 0..environment.name.len());
        assert_eq!(input.range_to_bounds(&(0..1)).unwrap().origin, label.origin);
    });
    assert_eq!(cx.debug_bounds("environment-variable-count"), Some(count));

    cx.simulate_input("Renamed");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    cx.update(|_, cx| {
        assert!(sidebar.read(cx).rename_env_input().is_none());
        assert_eq!(modal.read(cx).active_modal, Some(ModalKind::Environment));
        assert_eq!(
            env.read(cx).environment(&environment.id),
            Some(&environment)
        );
    });
    assert_eq!(cx.debug_bounds("inline-rename-label"), Some(label));
    assert_eq!(cx.debug_bounds("environment-variable-count"), Some(count));

    let input = cx.update(begin_rename);
    cx.run_until_parked();
    cx.simulate_click(label.center(), Modifiers::none());
    cx.update(|_, cx| assert_eq!(sidebar.read(cx).rename_env_input(), Some(&input)));
    cx.simulate_input("Another draft");
    cx.update(|_, cx| assert!(input.read(cx).value().contains("Another draft")));

    cx.simulate_click(
        gpui_kit::point(globals.left() + px(2.), globals.center().y),
        Modifiers::none(),
    );
    cx.run_until_parked();

    cx.update(|_, cx| {
        assert!(sidebar.read(cx).rename_env_input().is_none());
        let modal = modal.read(cx);
        assert_eq!(modal.active_modal, Some(ModalKind::Environment));
        assert_eq!(modal.env_modal.selected_id.as_deref(), Some(GLOBALS_ENV_ID));
        assert_eq!(
            env.read(cx).environment(&environment.id),
            Some(&environment)
        );
    });
    assert_eq!(cx.debug_bounds("inline-rename-label"), Some(label));
    assert_eq!(cx.debug_bounds("environment-variable-count"), Some(count));
    assert_hover_clears_on_selected_row(cx, custom, globals);
}
