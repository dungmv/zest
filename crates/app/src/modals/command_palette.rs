use crate::components::status_badge::MethodBadge;
use crate::state::{CollectionState, ModalKind, ModalState, RequestSessionState, SidebarState};
use crate::theme::{theme, LIST_ROW_HEIGHT};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    div, px, App, AppContext as _, Entity, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, StatefulInteractiveElement as _, Styled, Window,
};

#[derive(IntoElement)]
pub struct CommandPalette {
    workspace_state: Entity<CollectionState>,
    modal_state: Entity<ModalState>,
    sidebar_state: Entity<SidebarState>,
    editor_state: Entity<RequestSessionState>,
}

impl CommandPalette {
    pub fn new(
        workspace_state: Entity<CollectionState>,
        modal_state: Entity<ModalState>,
        sidebar_state: Entity<SidebarState>,
        editor_state: Entity<RequestSessionState>,
    ) -> Self {
        Self {
            workspace_state,
            modal_state,
            sidebar_state,
            editor_state,
        }
    }
}

/// One request row: (id, name, full_path, folder_path, method).
type PaletteHit = (
    String,
    String,
    String,
    String,
    zest_core::models::HttpMethod,
);

/// Cached search results, keyed by query and collection revisions.
#[derive(Default)]
struct PaletteCache {
    key: Option<(String, usize, usize)>,
    requests: Vec<PaletteHit>,
}

fn request_hits<'a>(
    ws: &CollectionState,
    requests: impl Iterator<Item = &'a zest_core::models::RequestItem>,
    query: Option<&str>,
) -> Vec<PaletteHit> {
    let by_id: std::collections::HashMap<&str, &zest_core::models::Folder> =
        ws.folders().iter().map(|f| (f.id.as_str(), f)).collect();

    // Memoized folder-id -> display path; the depth cap also guards against
    // corrupted parent chains forming cycles.
    fn resolve_path(
        fid: &str,
        by_id: &std::collections::HashMap<&str, &zest_core::models::Folder>,
        memo: &mut std::collections::HashMap<String, String>,
        depth: usize,
    ) -> String {
        if depth > 32 {
            return String::new();
        }
        if let Some(path) = memo.get(fid) {
            return path.clone();
        }
        let path = match by_id.get(fid) {
            Some(f) => match &f.parent_id {
                Some(pid) => format!("{} / {}", resolve_path(pid, by_id, memo, depth + 1), f.name),
                None => f.name.clone(),
            },
            None => String::new(),
        };
        memo.insert(fid.to_string(), path.clone());
        path
    }

    let mut folder_paths: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    requests
        .filter_map(|r| {
            let folder_path = r
                .folder_id
                .as_ref()
                .map(|fid| resolve_path(fid, &by_id, &mut folder_paths, 0))
                .unwrap_or_default();
            let req_name = crate::components::common::request_label::effective_request_name(r);
            let full_path = if folder_path.is_empty() {
                req_name.clone()
            } else {
                format!("{} / {}", folder_path, req_name)
            };

            if query.is_some_and(|q| {
                !full_path.to_lowercase().contains(q) && !r.url.to_lowercase().contains(q)
            }) {
                return None;
            }

            Some((r.id.clone(), req_name, full_path, folder_path, r.method))
        })
        .take(if query.is_some() { 50 } else { usize::MAX })
        .collect()
}

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = theme();

        let modal_clone = self.modal_state.clone();
        let sb_clone = self.sidebar_state.clone();
        let ed_clone = self.editor_state.clone();

        let cmd_holder = window.use_keyed_state(
            gpui_kit::SharedString::from("cmd-palette-search-holder"),
            cx,
            |window, cx| {
                let inp =
                    cx.new(|cx| InputState::new(window, cx).placeholder("Search requests..."));
                let sub = cx.subscribe_in(&inp, window, {
                    let modal_s = modal_clone.clone();
                    move |_, _, event, _, cx| {
                        if let InputEvent::Change = event {
                            // Scope the redraw through the modal state
                            // (observed by AppView) instead of refreshing
                            // every window on each keystroke.
                            modal_s.update(cx, |_, cx| cx.notify());
                        }
                    }
                });
                (inp, sub, std::cell::RefCell::new(PaletteCache::default()))
            },
        );

        let search_input = cmd_holder.read(cx).0.clone();
        search_input.update(cx, |s, cx| s.focus(window, cx));
        let q = search_input.read(cx).value().trim().to_lowercase();
        let show_recent = q.is_empty();

        let ws = self.workspace_state.read(cx);
        let matched_requests = if show_recent {
            let requests = self
                .editor_state
                .read(cx)
                .recent_requests()
                .filter_map(|id| ws.find_request(id));
            request_hits(ws, requests, None)
        } else {
            let mut cache = cmd_holder.read(cx).2.borrow_mut();
            let key = (q.clone(), ws.tree_version, ws.url_version);
            if cache.key.as_ref() != Some(&key) {
                cache.requests = request_hits(ws, ws.requests().iter(), Some(&q));
                cache.key = Some(key);
            }
            cache.requests.clone()
        };

        let has_matched_requests = !matched_requests.is_empty();

        div()
            .id("cmd-palette-overlay")
            .absolute()
            .inset_0()
            .bg(gpui_kit::Hsla { a: 0.6, ..t.bg_app })
            .flex()
            .items_start()
            .justify_center()
            .pt(px(100.))
            .on_click({
                let modal_s = modal_clone.clone();
                move |_, _, cx| {
                    modal_s.update(cx, |state, cx| {
                        state.close(ModalKind::CommandPalette, cx);
                    });
                }
            })
            .on_key_down({
                let modal_s = modal_clone.clone();
                move |event, _, cx| {
                    let is_escape = event.keystroke.key.as_str() == "escape";
                    let is_ctrl_or_cmd_k = (event.keystroke.modifiers.control
                        || event.keystroke.modifiers.platform)
                        && event.keystroke.key.eq_ignore_ascii_case("k");
                    if is_escape || is_ctrl_or_cmd_k {
                        modal_s.update(cx, |state, cx| {
                            state.close(ModalKind::CommandPalette, cx);
                        });
                        cx.stop_propagation();
                    }
                }
            })
            .child(
                div()
                    .id("cmd-palette-dialog")
                    .occlude()
                    .w(px(560.))
                    .max_h(px(400.))
                    .rounded(px(8.))
                    .bg(t.bg_card)
                    .border_1()
                    .border_color(t.border)
                    .shadow_2xl()
                    .flex()
                    .flex_col()
                    .on_key_down({
                        let modal_s = modal_clone.clone();
                        move |event, _, cx| {
                            let is_escape = event.keystroke.key.as_str() == "escape";
                            let is_ctrl_or_cmd_k = (event.keystroke.modifiers.control
                                || event.keystroke.modifiers.platform)
                                && event.keystroke.key.eq_ignore_ascii_case("k");
                            if is_escape || is_ctrl_or_cmd_k {
                                modal_s.update(cx, |state, cx| {
                                    state.close(ModalKind::CommandPalette, cx);
                                });
                                cx.stop_propagation();
                            }
                        }
                    })
                    // Search bar
                    .child(
                        div()
                            .px(px(12.))
                            .py(px(4.))
                            .border_b_1()
                            .border_color(t.border)
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(Icon::new(IconName::Search).size(px(14.)))
                            .child(
                                div()
                                    .flex_1()
                                    .on_key_down({
                                        let modal_s = modal_clone.clone();
                                        move |event, _, cx| {
                                            let is_escape = event.keystroke.key.as_str() == "escape";
                                            let is_ctrl_or_cmd_k = (event
                                                .keystroke
                                                .modifiers
                                                .control
                                                || event.keystroke.modifiers.platform)
                                                && event.keystroke.key.eq_ignore_ascii_case("k");
                                            if is_escape || is_ctrl_or_cmd_k {
                                                modal_s.update(cx, |state, cx| {
                                                    state.close(ModalKind::CommandPalette, cx);
                                                });
                                                cx.stop_propagation();
                                            }
                                        }
                                    })
                                    .child(
                                        Input::new(&search_input)
                                            .id("cmd-palette-input")
                                            .appearance(false)
                                            .bordered(false)
                                            .focus_bordered(false)
                                            .cleanable(true)
                                            .px(px(0.))
                                            .text_sm(),
                                    ),
                            )
                            .child({
                                let modal_s = modal_clone.clone();
                                div()
                                    .id("close-cmd-pal")
                                    .cursor_pointer()
                                    .px(px(4.))
                                    .py(px(1.))
                                    .rounded(px(3.))
                                    .bg(t.bg_input)
                                    .border_1()
                                    .border_color(t.border)
                                    .text_color(t.text_muted)
                                    .font_family(".SystemMonoFont")
                                    .text_size(px(10.))
                                    .on_click(move |_, _, cx| {
                                        modal_s.update(cx, |state, cx| {
                                            state.close(ModalKind::CommandPalette, cx);
                                        });
                                    })
                                    .child("Esc")
                            }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_y_scrollbar()
                            .p(px(4.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .when(
                                !has_matched_requests,
                                |this| {
                                    this.child(
                                        div()
                                            .px(px(12.))
                                            .py(px(10.))
                                            .text_center()
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .child(if show_recent {
                                                "No recent requests."
                                            } else {
                                                "No matching requests found."
                                            }),
                                    )
                                },
                            )
                            // List Requests
                            .when(has_matched_requests, |this| {
                                this.when(show_recent, |this| {
                                    this.child(
                                        div()
                                            .px(px(8.))
                                            .py(px(2.))
                                            .text_xs()
                                            .font_weight(gpui_kit::FontWeight::BOLD)
                                            .text_color(t.text_muted)
                                            .child("RECENT REQUESTS"),
                                    )
                                })
                                .children(matched_requests.into_iter().map(
                                    |(req_id, req_name, full_path, folder_path, req_method)| {
                                        let modal_s = modal_clone.clone();
                                        let sb_s = sb_clone.clone();
                                        let ed_s = ed_clone.clone();
                                        let r_id = req_id.clone();

                                        div()
                                            .id(format!("cmd-req-{}", req_id))
                                            .h(px(LIST_ROW_HEIGHT))
                                            .flex_shrink_0()
                                            .px(px(8.))
                                            .rounded(px(4.))
                                            .hover(|s| s.bg(t.bg_hover))
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(8.))
                                            .on_click(move |_, _, cx| {
                                                sb_s.update(cx, |state, _cx| {
                                                    state.record_navigation(&r_id);
                                                });
                                                modal_s.update(cx, |state, cx| {
                                                    state.close(ModalKind::CommandPalette, cx);
                                                });
                                                ed_s.update(cx, |state, cx| {
                                                    state.set_active_request_id(&r_id, cx);
                                                });
                                            })
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(8.))
                                                    .min_w(px(0.))
                                                    .flex_1()
                                                    .overflow_hidden()
                                                    .child(MethodBadge::new(req_method))
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_family(".SystemMonoFont")
                                                            .truncate()
                                                            .child(if folder_path.is_empty() {
                                                                div()
                                                                    .text_color(t.text_primary)
                                                                    .child(full_path)
                                                                    .into_any_element()
                                                            } else {
                                                                div()
                                                                    .flex()
                                                                    .items_center()
                                                                    .gap(px(4.))
                                                                    .child(
                                                                        div()
                                                                            .text_color(
                                                                                t.text_muted,
                                                                            )
                                                                            .child(format!(
                                                                                "{} /",
                                                                                folder_path
                                                                            )),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .text_color(
                                                                                t.text_primary,
                                                                            )
                                                                            .font_weight(
                                                                                gpui_kit::FontWeight::MEDIUM,
                                                                            )
                                                                            .child(req_name),
                                                                    )
                                                                    .into_any_element()
                                                            }),
                                                    ),
                                            )
                                    },
                                ))
                            }),
                    ),
            )
    }
}
