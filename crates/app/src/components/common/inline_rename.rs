use crate::app::actions::DismissModal;
use crate::state::SidebarState;
use crate::theme::{theme, LIST_ROW_HEIGHT};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::Sizable as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    div, px, rems, Div, ElementId, Entity, Hsla, InteractiveElement as _, MouseButton,
    ParentElement, SharedString, Stateful, Styled,
};

pub(crate) fn inline_rename_row(
    id: impl Into<ElementId>,
    left_inset: f32,
    right_inset: f32,
    is_selected: bool,
    is_renaming: bool,
) -> Stateful<Div> {
    let t = theme();
    // GPUI uses the element ID to track hover changes between frames.
    div()
        .id(id)
        .w_full()
        .h(px(LIST_ROW_HEIGHT))
        // Keep the border width fixed across row states so contents do not shift.
        .border_1()
        .border_color(if is_renaming {
            t.border_focus
        } else if is_selected {
            t.border
        } else {
            t.transparent
        })
        .pl(px(left_inset - 1.))
        .pr(px(right_inset - 1.))
        .flex()
        .items_center()
        .when(is_selected || is_renaming, |row| row.bg(t.bg_selected))
        .when(!is_selected && !is_renaming, |row| {
            row.hover(|style| style.bg(t.bg_hover))
        })
}

pub(crate) fn inline_rename_name(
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
        let label = label.debug_selector(|| "inline-rename-label".into());
        slot.child(label)
    }
}
