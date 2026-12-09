use crate::services::html_preview::HtmlPreviewViewport;
use crate::{state::ResponseState, theme::theme};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    div, img, px, App, Div, Entity, InteractiveElement as _, ParentElement,
    StatefulInteractiveElement as _, Styled,
};

pub(super) fn render_html_preview(response: &Entity<ResponseState>, cx: &App) -> Div {
    let t = theme();
    let scroll = div()
        .id("html-preview-scroll")
        .w_full()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll();
    let scroll = match response.read(cx).html_preview() {
        Some(Ok(preview)) => scroll
            .child(
                div()
                    .w_full()
                    .aspect_ratio(preview.width as f32 / preview.height as f32)
                    .child(img(preview.image.clone()).size_full()),
            )
            .when(preview.clipped, |scroll| {
                scroll.child(div().px(px(12.)).py(px(6.)).child("Preview clipped"))
            }),
        result => {
            let message = match result {
                Some(Err(error)) => error.clone(),
                _ => "Rendering HTML…".to_owned(),
            };
            scroll.child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(12.))
                    .child(message),
            )
        }
    };

    let response = response.clone();
    div()
        .w_full()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .text_xs()
        .text_color(t.text_secondary)
        .child(scroll)
        .on_children_prepainted(move |children, window, cx| {
            let Some(bounds) = children.first() else {
                return;
            };
            let Some(viewport) = HtmlPreviewViewport::new(bounds.size, window.scale_factor())
            else {
                return;
            };
            if response.read(cx).html_preview_viewport() != Some(viewport) {
                let response = response.clone();
                cx.defer(move |cx| {
                    response.update(cx, |state, cx| {
                        state.set_html_preview_viewport(viewport, cx)
                    });
                });
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ResponseViewMode;
    use gpui_kit::{size, AppContext as _, Context, Render, TestAppContext, Window};
    use std::{sync::Arc, time::Duration};
    use zest_core::models::HttpResponseRecord;

    struct PreviewPanel(Entity<ResponseState>);

    impl Render for PreviewPanel {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl gpui_kit::IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(div().h(px(40.)).flex_none())
                .child(render_html_preview(&self.0, cx))
        }
    }

    #[gpui_kit::test]
    fn preview_uses_the_full_panel_after_resize(cx: &mut TestAppContext) {
        let response = cx.new(|_| ResponseState::new());
        let (_, cx) = cx.add_window_view(|_, cx| {
            cx.observe(&response, |_, _, cx| cx.notify()).detach();
            PreviewPanel(response.clone())
        });
        cx.simulate_scale_factor_change(1.0);
        cx.simulate_resize(size(px(620.), px(520.)));
        response.update(cx, |state, cx| {
            state.set_response(
                Some(Arc::new(HttpResponseRecord {
                    headers: vec![("content-type".into(), "text/html".into())],
                    body: b"<!doctype html><h1>Preview</h1>".to_vec(),
                    ..Default::default()
                })),
                cx,
            );
            state.set_view_mode(ResponseViewMode::Preview, cx);
        });
        cx.run_until_parked();
        let dimensions = |state: &ResponseState, _: &App| {
            let image = state.html_preview().unwrap().as_ref().unwrap();
            (image.width, image.height)
        };
        assert_eq!(response.read_with(cx, dimensions), (620, 480));

        cx.simulate_scale_factor_change(2.0);
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
        assert_eq!(response.read_with(cx, dimensions), (1240, 960));

        cx.simulate_scale_factor_change(1.0);
        cx.simulate_resize(size(px(1240.), px(840.)));
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
        assert_eq!(response.read_with(cx, dimensions), (1240, 800));
    }
}
