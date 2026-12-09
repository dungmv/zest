use crate::modals::Modal;
use crate::state::{ModalKind, ModalState, WorkspaceState};
use crate::theme::theme;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    div, point, px, App, AppContext as _, Entity, InteractiveElement as _, IntoElement,
    ParentElement, RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled,
    Subscription, Window,
};
use std::{
    borrow::Cow,
    path::{Path, PathBuf},
};

const KIND: ModalKind = ModalKind::RecentWorkspaces;

#[derive(IntoElement)]
pub struct RecentWorkspaces {
    workspace: Entity<WorkspaceState>,
    modal: Entity<ModalState>,
}

struct PickerState {
    search: Entity<InputState>,
    selected: usize,
    scroll: ScrollHandle,
    _input_subscription: Subscription,
}

impl RecentWorkspaces {
    pub fn new(workspace: Entity<WorkspaceState>, modal: Entity<ModalState>) -> Self {
        Self { workspace, modal }
    }

    fn open_workspace(&self, path: PathBuf, cx: &mut App) {
        if self.modal.read(cx).active_modal != Some(KIND) {
            return;
        }
        self.modal.update(cx, |state, cx| state.close(KIND, cx));
        self.workspace
            .update(cx, |state, cx| state.open_recent_workspace(path, cx));
    }

    fn render_row(
        &self,
        index: usize,
        path: &str,
        current: bool,
        selected: bool,
        picker: &Entity<PickerState>,
    ) -> impl IntoElement {
        let t = theme();
        let name = folder_name(path).to_owned();
        let location = SharedString::from(display_path(path).into_owned());
        let tooltip_path = location.clone();
        let open = Self::new(self.workspace.clone(), self.modal.clone());
        let open_path = PathBuf::from(path);
        let remove_workspace = self.workspace.clone();
        let remove_path = path.to_owned();
        let picker = picker.clone();

        let remove = Button::new("remove")
            .ghost()
            .compact()
            .icon(IconName::Close)
            .tooltip("Remove from Recents")
            .on_click(move |_, window, cx| {
                remove_workspace.update(cx, |state, cx| {
                    state.remove_recent_workspace(remove_path.clone(), cx);
                });
                let search = picker.update(cx, |state, _| {
                    if index < state.selected {
                        state.selected -= 1;
                    }
                    state.search.clone()
                });
                search.update(cx, |input, cx| input.focus(window, cx));
            });
        #[cfg(all(test, debug_assertions))]
        let remove = remove.debug_selector(move || format!("remove-recent-{index}"));

        div()
            .id(("recent-workspace", index))
            .flex()
            .items_center()
            .flex_shrink_0()
            .h(px(46.))
            .pr(px(6.))
            .rounded(px(4.))
            .when(selected, |row| row.bg(t.bg_hover))
            .hover(|row| row.bg(t.bg_hover))
            .child(
                div()
                    .id("open")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .tooltip(move |window, cx| Tooltip::new(tooltip_path.clone()).build(window, cx))
                    .on_click(move |_, _, cx| open.open_workspace(open_path.clone(), cx))
                    .child(
                        Icon::new(IconName::Folder)
                            .size(px(16.))
                            .text_color(t.icon_muted),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .truncate()
                                    .text_sm()
                                    .text_color(t.text_primary)
                                    .child(name),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .text_color(t.text_muted)
                                    .child(location),
                            ),
                    )
                    .when(current, |row| {
                        row.child(
                            div()
                                .flex_shrink_0()
                                .text_xs()
                                .text_color(t.text_muted)
                                .child("Current"),
                        )
                    }),
            )
            .child(remove)
    }
}

impl RenderOnce for RecentWorkspaces {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = theme();
        let open = Self::new(self.workspace.clone(), self.modal.clone());
        let picker = window.use_keyed_state("recent-workspaces-picker", cx, |window, cx| {
            let search =
                cx.new(|cx| InputState::new(window, cx).placeholder("Search recent workspaces…"));
            let subscription = cx.subscribe_in(
                &search,
                window,
                move |state: &mut PickerState, input, event, _, cx| match event {
                    InputEvent::Change => {
                        state.selected = 0;
                        state.scroll.set_offset(point(px(0.), px(0.)));
                        cx.notify();
                    }
                    InputEvent::PressEnter {
                        secondary: false,
                        shift: false,
                    } => {
                        let paths = &open.workspace.read(cx).recent_workspaces;
                        let query = input.read(cx).value();
                        let results = matching_paths(paths, &query);
                        if let Some(path) =
                            results.get(state.selected.min(results.len().saturating_sub(1)))
                        {
                            open.open_workspace(PathBuf::from(path), cx);
                        }
                    }
                    _ => {}
                },
            );
            let focus_input = search.downgrade();
            window.defer(cx, move |window, cx| {
                let _ = focus_input.update(cx, |input, cx| input.focus(window, cx));
            });
            PickerState {
                search,
                selected: 0,
                scroll: ScrollHandle::new(),
                _input_subscription: subscription,
            }
        });

        let state = picker.read(cx);
        let search = state.search.clone();
        let scroll = state.scroll.clone();
        let workspace = self.workspace.read(cx);
        let results = matching_paths(&workspace.recent_workspaces, &search.read(cx).value());
        let count = results.len();
        let selected = state.selected.min(count.saturating_sub(1));
        let rows = results
            .into_iter()
            .enumerate()
            .map(|(index, path)| {
                self.render_row(
                    index,
                    path,
                    Path::new(path) == workspace.workspace_path,
                    index == selected,
                    &picker,
                )
            })
            .collect::<Vec<_>>();
        let empty_message = if workspace.recent_workspaces.is_empty() {
            "No recent workspaces."
        } else {
            "No matching workspaces."
        };

        Modal::for_kind("recent-workspaces", KIND, &self.modal)
            .title("Open Recent")
            .max_h(px(400.))
            .child(
                div()
                    .id("recent-workspaces-content")
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .capture_key_down(move |event, _, cx| {
                        let key = event.keystroke.key.as_str();
                        if !matches!(key, "up" | "down") || event.keystroke.modifiers.modified() {
                            return;
                        }
                        cx.stop_propagation();
                        if count > 0 {
                            picker.update(cx, |state, cx| {
                                let index = state.selected.min(count - 1);
                                state.selected = if key == "up" {
                                    (index + count - 1) % count
                                } else {
                                    (index + 1) % count
                                };
                                state.scroll.scroll_to_item(state.selected);
                                cx.notify();
                            });
                        }
                    })
                    .child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap(px(8.))
                            .px(px(12.))
                            .py(px(4.))
                            .border_b_1()
                            .border_color(t.border)
                            .child(
                                Icon::new(IconName::Search)
                                    .size(px(14.))
                                    .text_color(t.icon_muted),
                            )
                            .child(
                                div().flex_1().child(
                                    Input::new(&search)
                                        .id("recent-workspaces-search")
                                        .appearance(false)
                                        .bordered(false)
                                        .focus_bordered(false)
                                        .cleanable(true)
                                        .px(px(0.))
                                        .text_sm(),
                                ),
                            ),
                    )
                    .when(count == 0, |content| {
                        content.child(
                            div()
                                .p(px(14.))
                                .text_center()
                                .text_sm()
                                .text_color(t.text_muted)
                                .child(empty_message),
                        )
                    })
                    .when(count > 0, |content| {
                        content.child(
                            div()
                                .relative()
                                .min_h_0()
                                .max_h(px(304.))
                                .child(
                                    div()
                                        .id("recent-workspaces-list")
                                        .overflow_y_scroll()
                                        .track_scroll(&scroll)
                                        .max_h(px(304.))
                                        .p(px(4.))
                                        .children(rows),
                                )
                                .vertical_scrollbar(&scroll),
                        )
                    }),
            )
    }
}

fn folder_name(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
}

fn display_path(path: &str) -> Cow<'_, str> {
    if cfg!(windows) {
        if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{unc}").into();
        }
        if let Some(drive) = path.strip_prefix(r"\\?\") {
            return drive.into();
        }
    }
    path.into()
}

fn matching_paths<'a>(paths: &'a [String], query: &str) -> Vec<&'a str> {
    let query = query.trim().to_lowercase();
    paths
        .iter()
        .map(String::as_str)
        .filter(|path| query.is_empty() || display_path(path).to_lowercase().contains(&query))
        .collect()
}

#[cfg(all(test, debug_assertions))]
mod tests;
