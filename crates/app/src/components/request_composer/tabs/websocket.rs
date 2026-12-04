use crate::components::common::editor::composer_code_editor;
use crate::components::message_toolbar;
use crate::state::{CollectionState, RequestSessionState};
use crate::theme::theme;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::EditorState;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::{div, px, App, Entity, IntoElement, ParentElement, Styled};
use std::rc::Rc;
use zest_core::models::WsMessageFormat;

/// View callback routed through `AppView`; send needs `Window` to clear the
/// editor after a successful send.
type SendMessageCallback = Rc<dyn Fn(&mut gpui_kit::Window, &mut App)>;

pub(super) struct WsMessageTabContext<'a> {
    pub workspace_state: &'a Entity<CollectionState>,
    pub editor_state: &'a Entity<RequestSessionState>,
    /// Session-only outgoing message editor (never persisted).
    pub message_editor: &'a Entity<EditorState>,
    pub on_send_message: SendMessageCallback,
    pub on_ping: Rc<dyn Fn(&mut App)>,
}

/// WebSocket Message tab, styled after the HTTP Body tab: a Format
/// (Text/JSON) dropdown on the left and Ping/Send on the right, above the
/// outgoing message editor.
pub(super) fn render_ws_message_tab(
    msg_format: WsMessageFormat,
    ctx: WsMessageTabContext,
    cx: &mut App,
) -> impl IntoElement {
    let t = theme();
    let ws_menu = ctx.workspace_state.clone();
    let ed_menu = ctx.editor_state.clone();
    let req_id_menu = ctx.editor_state.read(cx).active_request_id().to_string();
    let on_ping = ctx.on_ping.clone();
    let on_send = ctx.on_send_message.clone();

    div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        // Toolbar: [Format ▾] .................. [Ping] [Send]
        .child(
            message_toolbar()
                .gap(px(6.))
                .child(
                    div().flex().items_center().flex_1().min_w(px(0.)).child(
                        Button::new("btn-ws-format-dropdown")
                            .secondary()
                            .compact()
                            .px(px(8.))
                            .py(px(2.))
                            .h(px(24.))
                            .rounded(px(4.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                                            .text_color(t.text_primary)
                                            .child(msg_format.as_str()),
                                    )
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .size(px(12.))
                                            .text_color(t.text_muted),
                                    ),
                            )
                            .dropdown_menu(move |menu, _window, _cx| {
                                [WsMessageFormat::Text, WsMessageFormat::Json]
                                    .into_iter()
                                    .fold(menu, |menu, format| {
                                        let collection = ws_menu.clone();
                                        let session = ed_menu.clone();
                                        let request_id = req_id_menu.clone();
                                        menu.item(
                                            PopupMenuItem::new(format.as_str())
                                                .checked(msg_format == format)
                                                .on_click(move |_, _, cx| {
                                                    collection.update(cx, |state, _| {
                                                        state.update_active_request(
                                                            &request_id,
                                                            |req| {
                                                                req.set_ws_message_format(format);
                                                            },
                                                        );
                                                    });
                                                    session.update(cx, |state, cx| {
                                                        state.notify_body_changed(cx);
                                                    });
                                                }),
                                        )
                                    })
                            }),
                    ),
                )
                .child(
                    Button::new("btn-ws-ping")
                        .ghost()
                        .xsmall()
                        .label("Ping")
                        .on_click(move |_, _, cx| {
                            (on_ping)(cx);
                        }),
                )
                .child(
                    Button::new("btn-ws-send")
                        .primary()
                        .xsmall()
                        .label("Send")
                        .on_click(move |_, window, cx| {
                            (on_send)(window, cx);
                        }),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h(px(0.))
                .w_full()
                .overflow_hidden()
                .child(composer_code_editor(ctx.message_editor)),
        )
}
