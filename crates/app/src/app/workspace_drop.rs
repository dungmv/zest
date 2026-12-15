use crate::state::WorkspaceState;
use crate::theme::theme;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

pub(super) fn attach(root: Div, workspace: Entity<WorkspaceState>) -> Div {
    let t = theme();
    let label = div().child("Drop folder to open workspace");
    #[cfg(test)]
    let label = label.debug_selector(|| "workspace-drop-label".into());
    let overlay = div()
        .absolute()
        .inset_0()
        .invisible()
        .drag_over::<ExternalPaths>(|style, _, _, _| style.visible())
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .bg(t.bg_app.opacity(0.92))
        .border_2()
        .border_color(t.accent_text)
        .text_color(t.text_primary)
        .child(
            Icon::new(IconName::FolderOpen)
                .size(px(40.))
                .text_color(t.accent_text),
        )
        .child(label);

    // Keep the target above occluding controls even before the first drag frame.
    // It must not occlude the sidebar's internal drag targets.
    root.child(
        div()
            .absolute()
            .inset_0()
            .on_drop(move |paths: &ExternalPaths, window, cx| {
                workspace.update(cx, |state, cx| {
                    state.open_dropped_workspace(paths.paths(), window, cx);
                });
            })
            .child(overlay),
    )
}

#[cfg(test)]
mod tests {
    use super::{attach, WorkspaceState};
    use crate::services::workspace_io::{inspect_workspace_drop, WorkspaceDrop};
    use crate::settings::set_test_config_path;
    use crate::state::WorkspaceEvent;
    use gpui_kit::{
        div, point, px, AppContext as _, Context, Entity, ExternalPaths, FileDropEvent,
        IntoElement, Render, Styled, TestAppContext, Window,
    };
    use std::path::Path;
    use std::sync::Arc;
    use zest_core::storage::{FsWorkspaceStore, WorkspaceStore};

    #[test]
    fn inspection_is_read_only_and_requires_one_folder() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let file = dir.join("workspace.yaml");
        let current = dir.join("other");
        let inspect = |paths: &[_]| inspect_workspace_drop(paths, &current);
        assert!(inspect(&[]).is_err());
        assert!(inspect(&[dir.clone(), dir.clone()]).is_err());
        assert!(inspect(std::slice::from_ref(&file)).is_err());
        let paths = std::slice::from_ref(&dir);
        assert_eq!(
            inspect_workspace_drop(paths, &dir).unwrap(),
            WorkspaceDrop::Current
        );
        assert_eq!(inspect(paths).unwrap(), WorkspaceDrop::Confirm(dir.clone()));
        assert_eq!(dir.read_dir().unwrap().count(), 0);
        std::fs::create_dir(&file).unwrap();
        assert!(inspect(paths).is_err());
        std::fs::remove_dir(&file).unwrap();
        FsWorkspaceStore::new(&dir)
            .init_workspace("Existing")
            .unwrap();
        assert!(inspect(&[file]).is_err());
        assert_eq!(
            inspect(paths).unwrap(),
            WorkspaceDrop::Existing(dir.clone())
        );
    }

    #[test]
    fn changed_metadata_is_never_reinitialized() {
        use crate::services::workspace_io::{prepare_workspace, WorkspaceOpenMode};
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().canonicalize().unwrap();
        let metadata = dir.join("workspace.yaml");
        assert!(prepare_workspace(dir.clone(), WorkspaceOpenMode::Dropped).is_err());
        assert!(!metadata.exists());
        std::fs::write(&metadata, "invalid: [").unwrap();
        assert!(prepare_workspace(dir.clone(), WorkspaceOpenMode::ConfirmedDrop).is_err());
        assert_eq!(std::fs::read_to_string(&metadata).unwrap(), "invalid: [");
        std::fs::remove_file(&metadata).unwrap();
        std::fs::create_dir(dir.join("environments")).unwrap();
        std::fs::write(dir.join("environments/local.yaml"), "existing").unwrap();
        assert!(prepare_workspace(dir, WorkspaceOpenMode::ConfirmedDrop).is_err());
        assert!(!metadata.exists());
    }

    struct Host {
        workspace: Entity<WorkspaceState>,
        pin_dropped: bool,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            use crate::components::sidebar::drag_drop::DragPinnedItem;
            use gpui_kit::{
                InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _,
            };
            let pin = DragPinnedItem {
                id: "pin".into(),
                index: 0,
            };
            let sidebar = div()
                .id("sidebar")
                .size_full()
                .occlude()
                .on_drag(pin, |item, _, _, cx| cx.new(|_| item.clone()))
                .on_drop(cx.listener(|this, _: &DragPinnedItem, _, _| this.pin_dropped = true));
            attach(div().size_full().child(sidebar), self.workspace.clone())
        }
    }

    #[gpui_kit::test]
    fn sidebar_drag_passes_through_the_workspace_target(cx: &mut TestAppContext) {
        use gpui_kit::{Modifiers, MouseButton};
        let temp = tempfile::tempdir().unwrap();
        let store = Arc::new(FsWorkspaceStore::new(temp.path()));
        let workspace = cx.new(|_| WorkspaceState::new_for_path(temp.path().into(), store));
        let (host, cx) = cx.add_window_view(|_, _| Host {
            workspace,
            pin_dropped: false,
        });
        cx.run_until_parked();
        let start = point(px(20.), px(20.));
        let end = point(px(100.), px(100.));
        cx.simulate_mouse_move(start, None, Modifiers::none());
        cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
        assert!(cx.debug_bounds("workspace-drop-label").is_none());
        cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        cx.update(|_, cx| assert!(host.read(cx).pin_dropped));
    }

    #[gpui_kit::test]
    fn external_drop_prompts_only_for_new_workspaces(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        let active = base.join("active");
        let target = base.join("new folder");
        std::fs::create_dir(&target).unwrap();
        let store = Arc::new(FsWorkspaceStore::new(&active));
        store.init_workspace("Active").unwrap();
        set_test_config_path(Some(base.join("settings.json")));
        cx.update(gpui_kit::component::init);
        let workspace = cx.new(|_| WorkspaceState::new_for_path(active.clone(), store));
        let (_, cx) = cx.add_window_view(|_, cx| {
            cx.subscribe(&workspace, |_: &mut Host, workspace, event, cx| {
                if let WorkspaceEvent::WorkspaceSwitchRequested { path, store, .. } = event {
                    workspace.update(cx, |ws, cx| {
                        ws.activate_workspace(path.clone(), store.clone(), cx)
                    });
                }
            })
            .detach();
            Host {
                workspace: workspace.clone(),
                pin_dropped: false,
            }
        });
        cx.run_until_parked();
        let position = point(px(100.), px(100.));
        let enter = |path: &Path| FileDropEvent::Entered {
            position,
            paths: ExternalPaths([path.to_owned()].into_iter().collect()),
        };
        let submit = || FileDropEvent::Submit { position };
        assert!(cx.debug_bounds("workspace-drop-label").is_none());
        cx.simulate_event(enter(&target));
        assert!(cx.debug_bounds("workspace-drop-label").is_some());
        cx.simulate_event(FileDropEvent::Exited);
        assert!(cx.debug_bounds("workspace-drop-label").is_none());
        cx.simulate_event(enter(&target));
        cx.simulate_event(submit());
        assert!(cx.debug_bounds("workspace-drop-label").is_none());
        assert!(cx.pending_prompt().unwrap().1.contains("new folder"));
        cx.simulate_prompt_answer("Cancel");
        cx.run_until_parked();
        assert_eq!(target.read_dir().unwrap().count(), 0);
        cx.update(|_, cx| assert_eq!(workspace.read(cx).workspace_path, active));

        cx.simulate_event(enter(&target));
        cx.simulate_event(submit());
        cx.simulate_prompt_answer("Create & Open");
        cx.run_until_parked();
        assert!(target.join("workspace.yaml").is_file());
        cx.update(|_, cx| assert_eq!(workspace.read(cx).workspace_path, target));
        cx.simulate_event(enter(&active));
        cx.simulate_event(submit());
        assert!(!cx.has_pending_prompt());
        cx.update(|_, cx| assert_eq!(workspace.read(cx).workspace_path, active));
        set_test_config_path(None);
    }
}
