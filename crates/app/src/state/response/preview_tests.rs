use super::*;

#[test]
fn test_image_response_auto_switches_to_preview_and_falls_back_on_json() {
    let mut state = ResponseState::new();
    let mut png = Vec::from(*b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR");
    png.extend_from_slice(&320u32.to_be_bytes());
    png.extend_from_slice(&240u32.to_be_bytes());
    let img_rec = Arc::new(HttpResponseRecord {
        status_code: 200,
        status_text: "OK".to_string(),
        size_bytes: png.len(),
        headers: vec![("content-type".to_string(), "image/png".to_string())],
        body: png,
        ..Default::default()
    });

    state.current_response = Some(img_rec);
    state.view.image_zoom = ImageZoomMode::Scale(200);
    state.refresh_formatted_body();
    state.reconcile_view_mode_for_response();

    assert_eq!(state.view.mode, ResponseViewMode::Preview);
    assert_eq!(state.view.image_zoom, ImageZoomMode::Fit);
    let fmt = state.view.formatted_body.as_ref().unwrap();
    assert_eq!(
        fmt.preview_kind,
        Some(zest_core::models::ResponsePreviewKind::Image(
            zest_core::models::ImagePreviewFormat::Png
        ))
    );
    assert!(fmt.preview_image.is_some());
    assert_eq!(fmt.image_dimensions, Some((320, 240)));
    assert!(fmt.display_text.contains("Binary PNG image"));

    // Switching to a JSON response must return to Pretty mode.
    let json_rec = Arc::new(HttpResponseRecord {
        status_code: 200,
        status_text: "OK".to_string(),
        size_bytes: 7,
        headers: vec![("content-type".to_string(), "application/json".to_string())],
        body: b"{\"a\":1}".to_vec(),
        ..Default::default()
    });
    state.current_response = Some(json_rec);
    state.refresh_formatted_body();
    state.reconcile_view_mode_for_response();
    assert_eq!(state.view.mode, ResponseViewMode::Pretty);
    assert_eq!(
        state.view.formatted_body.as_ref().unwrap().preview_kind,
        None
    );
}

#[gpui_kit::test]
fn html_preview_is_lazy_and_cleared_on_response_change(cx: &mut gpui_kit::TestAppContext) {
    use crate::services::html_preview::HtmlPreviewViewport;
    use gpui_kit::AppContext as _;
    use gpui_kit::{px, size};
    use std::time::Duration;

    let viewport = HtmlPreviewViewport::new(size(px(920.), px(650.)), 1.0).unwrap();
    let resized = HtmlPreviewViewport::new(size(px(1340.), px(770.)), 1.0).unwrap();
    let html = Arc::new(HttpResponseRecord {
        headers: vec![("Content-Type".into(), "Text/HTML; charset=utf-8".into())],
        body: b"<!doctype html><h1>502 Bad Gateway</h1>".to_vec(),
        ..Default::default()
    });
    let state = cx.new(|_| ResponseState::new());
    state.update(cx, |state, cx| {
        state.set_response(Some(html.clone()), cx);
        assert!(state.can_preview_html());
        assert_eq!(state.view.mode, ResponseViewMode::Pretty);
        state.set_html_preview_viewport(viewport, cx);
        assert!(state.html_preview().is_none());
        state.set_view_mode(ResponseViewMode::Preview, cx);
        state.set_html_preview_viewport(viewport, cx);
    });
    cx.run_until_parked();
    state.update(cx, |state, cx| {
        let rendered = state.html_preview().unwrap().as_ref().unwrap();
        assert_eq!((rendered.width, rendered.height), (920, 650));
        state.set_html_preview_viewport(resized, cx);
    });
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(100));
    cx.run_until_parked();
    state.update(cx, |state, cx| {
        let rendered = state.html_preview().unwrap().as_ref().unwrap();
        assert_eq!((rendered.width, rendered.height), (1340, 770));
        state.set_response(Some(html), cx);
        state.set_view_mode(ResponseViewMode::Preview, cx);
        state.set_html_preview_viewport(viewport, cx);
        state.set_response(None, cx);
    });
    cx.run_until_parked();
    state.read_with(cx, |state, _| {
        assert!(!state.can_preview_html());
        assert_eq!(state.view.mode, ResponseViewMode::Pretty);
        assert!(state.html_preview().is_none());
    });
}
