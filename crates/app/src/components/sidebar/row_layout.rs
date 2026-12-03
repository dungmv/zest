use crate::components::common::inline_rename::{inline_rename_name, inline_rename_row};
use crate::state::SidebarState;
use gpui_kit::component::input::InputState;
use gpui_kit::{Div, Entity, FontWeight, Hsla, SharedString, Styled};

pub(super) fn row_frame(depth: usize, right_inset: f32, is_renaming: bool) -> Div {
    inline_rename_row(6. + depth as f32 * 14., right_inset, is_renaming)
}

pub(super) fn row_name(
    name: impl Into<SharedString>,
    color: Hsla,
    input: Option<&Entity<InputState>>,
    sidebar: &Entity<SidebarState>,
) -> Div {
    inline_rename_name(name, color, input, sidebar)
        .font_family(".SystemMonoFont")
        .font_weight(FontWeight::NORMAL)
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::app::actions::DismissModal;
    use crate::state::CollectionState;
    use crate::theme::theme;
    use gpui_kit::{
        div, px, AppContext as _, Context, Focusable as _, InteractiveElement as _, KeyBinding,
        ParentElement, Render, TestAppContext, Window,
    };
    use std::sync::Arc;
    use zest_core::storage::FsWorkspaceStore;

    const NAME: &str = "Customer API with a name that exceeds the sidebar width";

    struct RowHost(Entity<SidebarState>);

    impl Render for RowHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl gpui_kit::IntoElement {
            let input = self.0.read(cx).rename_folder_input();
            div().w(px(180.)).child(
                row_frame(1, 6., input.is_some())
                    .debug_selector(|| "sidebar-row-frame".into())
                    .child(
                        div()
                            .size_full()
                            .border_1()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .size(px(14.))
                                    .flex_shrink_0()
                                    .debug_selector(|| "sidebar-row-icon".into()),
                            )
                            .child(row_name(NAME, theme().sidebar_foreground, input, &self.0)),
                    ),
            )
        }
    }

    #[gpui_kit::test]
    fn rename_keeps_text_and_icon_in_place_and_escape_discards_the_edit(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().to_path_buf();
        let collection = cx.new(|_| {
            let store = Arc::new(FsWorkspaceStore::new(&path));
            CollectionState::new_for_path(path, store)
        });
        let sidebar = cx.new(|_| SidebarState::new());
        cx.update(|cx| {
            gpui_kit::component::init(cx);
            cx.bind_keys([KeyBinding::new("escape", DismissModal, None)]);
        });
        let (_, cx) = cx.add_window_view(|_, cx| {
            cx.observe(&sidebar, |_: &mut RowHost, _, cx| cx.notify())
                .detach();
            RowHost(sidebar.clone())
        });
        cx.run_until_parked();

        let frame = cx.debug_bounds("sidebar-row-frame").unwrap();
        let icon = cx.debug_bounds("sidebar-row-icon").unwrap();
        let label = cx.debug_bounds("inline-rename-label").unwrap();

        let input = cx.update(|window, cx| {
            sidebar.update(cx, |state, cx| {
                state.start_renaming_folder("customer".into(), NAME.into(), collection, window, cx);
                state.rename_folder_input().unwrap().clone()
            })
        });
        cx.run_until_parked();

        cx.update(|window, cx| {
            let input = input.read(cx);
            assert!(input.focus_handle(cx).is_focused(window));
            assert_eq!(input.selected_range(), 0..NAME.len());
            let text = input.range_to_bounds(&(0..1)).unwrap();
            assert_eq!(text.origin, label.origin);
            assert_eq!(text.size.height, label.size.height);
        });
        assert_eq!(cx.debug_bounds("sidebar-row-frame"), Some(frame));
        assert_eq!(cx.debug_bounds("sidebar-row-icon"), Some(icon));

        cx.simulate_input("Edited name");
        cx.update(|_, cx| assert_eq!(input.read(cx).value().as_str(), "Edited name"));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();

        cx.update(|_, cx| assert!(sidebar.read(cx).rename_folder_input().is_none()));
        assert_eq!(cx.debug_bounds("inline-rename-label"), Some(label));
        assert_eq!(cx.debug_bounds("sidebar-row-icon"), Some(icon));
    }
}
