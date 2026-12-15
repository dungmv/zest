use super::*;
use crate::app::DismissModal;
use crate::settings::{set_test_config_path, AppSettings};
use crate::state::WorkspaceEvent;
use gpui_kit::{Context, KeyBinding, Modifiers, Render, TestAppContext};
use zest_core::storage::{FsWorkspaceStore, WorkspaceStore as _};

struct PickerHost {
    workspace: Entity<WorkspaceState>,
    modal: Entity<ModalState>,
}

impl Render for PickerHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let modal = self.modal.clone();
        div()
            .size_full()
            .on_action(move |_: &DismissModal, _, cx| {
                modal.update(cx, |state, cx| state.dismiss_top_modal(cx));
            })
            .when(self.modal.read(cx).active_modal == Some(KIND), |root| {
                root.child(RecentWorkspaces::new(
                    self.workspace.clone(),
                    self.modal.clone(),
                ))
            })
    }
}

#[gpui_kit::test]
fn picker_filters_navigates_and_persists_removal(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let active = temp.path().join("active");
    let other = temp.path().join("other");
    for path in [&active, &other] {
        FsWorkspaceStore::new(path)
            .init_workspace("Workspace")
            .unwrap();
    }
    let active = active.canonicalize().unwrap();
    let other = other.canonicalize().unwrap();
    let removed = temp.path().join("removable");
    let stored_path = |path: &Path| path.to_string_lossy().into_owned();
    let active_path = stored_path(&active);
    let other_path = stored_path(&other);
    let settings = AppSettings {
        recent_workspaces: vec![
            active_path.clone(),
            other_path.clone(),
            stored_path(&removed),
        ],
        current_workspace: Some(active_path.clone()),
        ..AppSettings::default()
    };
    set_test_config_path(Some(temp.path().join("settings.json")));
    settings.save().unwrap();

    cx.update(|cx| {
        gpui_kit::component::init(cx);
        cx.bind_keys([KeyBinding::new("escape", DismissModal, None)]);
    });
    let workspace = cx.new(|cx| WorkspaceState::new(settings, None, cx));
    let modal = cx.new(|cx| {
        let mut state = ModalState::new();
        state.open(KIND, None, cx);
        state
    });
    let (_, cx) = cx.add_window_view(|_, cx| {
        cx.observe(&modal, |_: &mut PickerHost, _, cx| cx.notify())
            .detach();
        cx.observe(&workspace, |_: &mut PickerHost, _, cx| cx.notify())
            .detach();
        cx.subscribe(&workspace, |_, workspace, event, cx| {
            if let WorkspaceEvent::WorkspaceSwitchRequested { path, store, .. } = event {
                // Apply the same activation as the app's workspace event handler.
                workspace.update(cx, |state, cx| {
                    state.activate_workspace(path.clone(), store.clone(), cx)
                });
            }
        })
        .detach();
        PickerHost {
            workspace: workspace.clone(),
            modal: modal.clone(),
        }
    });

    cx.run_until_parked();
    cx.simulate_input("REMOVABLE");
    cx.run_until_parked();
    assert!(cx.debug_bounds("remove-recent-1").is_none());
    let button = cx.debug_bounds("remove-recent-0").unwrap().center();
    cx.simulate_click(button, Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(modal.read(cx).active_modal, Some(KIND));
        assert_eq!(workspace.read(cx).workspace_path, active);
        assert_eq!(
            workspace.read(cx).recent_workspaces,
            [active_path.clone(), other_path.clone()]
        );
    });
    assert!(cx.debug_bounds("remove-recent-0").is_none());

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(modal.read(cx).active_modal, None);
        modal.update(cx, |state, cx| state.open(KIND, None, cx));
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("remove-recent-1").is_some());
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(modal.read(cx).active_modal, None);
        assert_eq!(workspace.read(cx).workspace_path, other);
        assert_eq!(workspace.read(cx).recent_workspaces[0], other_path);
        modal.update(cx, |state, cx| state.open(KIND, None, cx));
    });

    cx.run_until_parked();
    let button = cx.debug_bounds("remove-recent-0").unwrap().center();
    cx.simulate_click(button, Modifiers::none());
    cx.run_until_parked();
    let saved = AppSettings::load();
    assert_eq!(
        saved.current_workspace.as_deref(),
        Some(other_path.as_str())
    );
    assert_eq!(saved.recent_workspaces, std::slice::from_ref(&active_path));
    cx.update(|_, cx| {
        assert_eq!(workspace.read(cx).workspace_path, other);
        let restored = cx.new(|cx| WorkspaceState::new(saved, None, cx));
        assert_eq!(restored.read(cx).workspace_path, other);
        assert_eq!(restored.read(cx).recent_workspaces, [active_path]);
    });
    set_test_config_path(None);
}
