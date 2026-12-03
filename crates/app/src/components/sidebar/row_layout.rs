use crate::components::common::inline_rename::{inline_rename_name, inline_rename_row};
use crate::state::SidebarState;
use gpui_kit::component::input::InputState;
use gpui_kit::{Div, ElementId, Entity, FontWeight, Hsla, SharedString, Stateful, Styled};

pub(super) fn row_frame(
    id: impl Into<ElementId>,
    depth: usize,
    right_inset: f32,
    is_selected: bool,
    is_renaming: bool,
) -> Stateful<Div> {
    inline_rename_row(
        id,
        6. + depth as f32 * 14.,
        right_inset,
        is_selected,
        is_renaming,
    )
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

    struct HoverHost;

    impl Render for HoverHost {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui_kit::IntoElement {
            div().pt(px(8.)).child(
                gpui_kit::uniform_list("request-list", 3, |range, _, _| {
                    range
                        .map(|index| {
                            row_frame(("hover-row", index), 1, 6., index == 2, false)
                                .debug_selector(|| format!("hover-row-{index}"))
                        })
                        .collect()
                })
                .w(px(180.))
                .h(px(100.)),
            )
        }
    }

    #[gpui_kit::test]
    fn hover_background_follows_the_pointer_between_virtualized_rows(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| HoverHost);
        cx.run_until_parked();

        let first = cx.debug_bounds("hover-row-0").unwrap();
        let second = cx.debug_bounds("hover-row-1").unwrap();
        let selected = cx.debug_bounds("hover-row-2").unwrap();
        let t = theme();

        for row in [first, second] {
            cx.simulate_mouse_move(
                gpui_kit::point(row.left() + px(2.), row.center().y),
                None,
                gpui_kit::Modifiers::none(),
            );
            cx.update(|window, _| {
                let quads = window.painted_quads();
                let scale = window.scale_factor();
                let hover_bounds: Vec<_> = quads
                    .iter()
                    .filter(|quad| quad.background == t.bg_hover.into())
                    .map(|quad| quad.bounds)
                    .collect();
                assert_eq!(hover_bounds, [row.scale(scale)]);
                assert!(quads.iter().any(|quad| {
                    quad.background == t.bg_selected.into() && quad.bounds == selected.scale(scale)
                }));
            });
        }
    }

    struct RowHost(Entity<SidebarState>);

    impl Render for RowHost {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl gpui_kit::IntoElement {
            let sidebar = self.0.read(cx);
            let input = sidebar
                .rename_folder_input()
                .or_else(|| sidebar.rename_input());
            div().w(px(180.)).child(
                row_frame("test-folder-row", 1, 6., true, input.is_some())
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

    #[gpui_kit::test]
    fn unchanged_request_rename_closes_on_blur_without_modifying_the_request(
        cx: &mut TestAppContext,
    ) {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().to_path_buf();
        let store = Arc::new(FsWorkspaceStore::new(&path));
        let mut state = CollectionState::new_for_path(path, store);
        let request = state.create_request_internal(None, zest_core::models::Protocol::Http);
        let disk_revision = state.disk_revision();
        let collection = cx.new(|_| state);
        let sidebar = cx.new(|_| SidebarState::new());
        cx.update(gpui_kit::component::init);
        let (_, cx) = cx.add_window_view(|_, cx| {
            cx.observe(&sidebar, |_: &mut RowHost, _, cx| cx.notify())
                .detach();
            RowHost(sidebar.clone())
        });

        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        cx.update(|window, cx| {
            sidebar.update(cx, |state, cx| {
                state.start_renaming_request(
                    request.id.clone(),
                    request.name.clone(),
                    collection.clone(),
                    window,
                    cx,
                );
            });
        });
        cx.run_until_parked();
        cx.update(|window, cx| window.blur(cx));
        cx.run_until_parked();

        cx.update(|_, cx| {
            assert!(sidebar.read(cx).rename_input().is_none());
            assert_eq!(collection.read(cx).disk_revision(), disk_revision);
        });
    }
}
