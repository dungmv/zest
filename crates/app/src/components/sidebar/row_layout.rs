use crate::app::actions::DismissModal;
use crate::state::SidebarState;
use crate::theme::{theme, LIST_ROW_HEIGHT};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::Sizable as _;
use gpui_kit::{
    div, px, rems, Div, Entity, FontWeight, Hsla, InteractiveElement as _, MouseButton,
    ParentElement, SharedString, Styled,
};

pub(super) fn row_frame(depth: usize, right_inset: f32, is_renaming: bool) -> Div {
    let t = theme();
    div()
        .w_full()
        .h(px(LIST_ROW_HEIGHT))
        // Reserve the border in both modes so changing its color cannot move the row contents.
        .border_1()
        .border_color(if is_renaming {
            t.border_focus
        } else {
            t.transparent
        })
        .pl(px(5. + depth as f32 * 14.))
        .pr(px(right_inset - 1.))
        .flex()
        .items_center()
}

pub(super) fn row_name(
    name: impl Into<SharedString>,
    color: Hsla,
    input: Option<&Entity<InputState>>,
    sidebar: &Entity<SidebarState>,
) -> Div {
    let line_height = rems(1.25);
    let slot = div()
        .flex_1()
        .min_w(px(0.))
        .h_full()
        .flex()
        .items_center()
        .text_xs()
        .font_family(".SystemMonoFont")
        .font_weight(FontWeight::NORMAL)
        .text_color(color)
        .line_height(line_height);

    if let Some(input) = input {
        let sidebar = sidebar.clone();
        slot.child(
            div()
                .id("rename-name")
                .size_full()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_action(move |_: &DismissModal, _, cx| {
                    sidebar.update(cx, |state, cx| state.cancel_any_renaming(cx));
                    cx.stop_propagation();
                })
                .child(
                    Input::new(input)
                        .appearance(false)
                        .xsmall()
                        .size_full()
                        .px(px(0.))
                        .line_height(line_height),
                ),
        )
    } else {
        let label = div().w_full().truncate().child(name.into());
        #[cfg(test)]
        let label = label.debug_selector(|| "sidebar-row-name-label".into());
        slot.child(label)
    }
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::state::CollectionState;
    use gpui_kit::{
        AppContext as _, Context, Focusable as _, KeyBinding, Render, TestAppContext, Window,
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
        let label = cx.debug_bounds("sidebar-row-name-label").unwrap();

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
        assert_eq!(cx.debug_bounds("sidebar-row-name-label"), Some(label));
        assert_eq!(cx.debug_bounds("sidebar-row-icon"), Some(icon));
    }
}
