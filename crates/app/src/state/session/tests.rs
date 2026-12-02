use super::*;

#[test]
fn test_editor_state_initial_and_active_request() {
    let mut editor = RequestSessionState::new();
    assert_eq!(editor.active_request_id(), "scratch");

    editor.active_request_id = Some("req_1".to_string());
    assert_eq!(editor.active_request_id(), "req_1");
}

#[gpui_kit::test]
fn recent_requests_follow_open_order_within_the_configured_limit(
    cx: &mut gpui_kit::TestAppContext,
) {
    use gpui_kit::AppContext as _;

    let session = cx.new(|_| RequestSessionState::new());
    session.update(cx, |session, cx| {
        AppPreferences::change(cx, |preferences| preferences.recent_request_limit = 2);
        for id in ["first", "second", "first", "scratch"] {
            session.set_active_request_id(id, cx);
        }
        assert_eq!(
            session.recent_requests().collect::<Vec<_>>(),
            ["first", "second"]
        );

        session.set_active_request_id("third", cx);
        session.remap_request_ids(&[("first".into(), "renamed".into())], cx);
        assert_eq!(
            session.recent_requests().collect::<Vec<_>>(),
            ["third", "renamed"]
        );

        AppPreferences::change(cx, |preferences| preferences.recent_request_limit = 1);
        session.trim_recent_requests(1);
        assert_eq!(session.recent_requests().collect::<Vec<_>>(), ["third"]);

        session.retain_recent_requests(|id| id != "third");
        assert_eq!(session.recent_requests().count(), 0);

        session.set_active_request_id("another", cx);
        session.reset_workspace(cx);
        assert_eq!(session.recent_requests().count(), 0);
    });
}

#[gpui_kit::test]
fn cancel_signals_the_send_without_finishing_it(cx: &mut gpui_kit::TestAppContext) {
    use gpui_kit::AppContext as _;

    let session = cx.new(|_| RequestSessionState::new());
    let (cancel, mut cancellation) = tokio::sync::oneshot::channel();
    session.update(cx, |session, cx| {
        session.start_sending(Some("request-a".into()), cancel, cx);
        assert!(session.is_sending_for(Some("request-a")));
        assert!(!session.is_sending_for(Some("request-b")));

        session.cancel_send();
        assert_eq!(cancellation.try_recv(), Ok(()));
        assert!(session.is_sending());

        session.stop_sending(cx);
        assert!(!session.is_sending());
        assert_eq!(session.send_progress(), None);
    });
}

#[test]
fn formats_byte_sizes_across_units() {
    assert_eq!(format_byte_size(0), "0 B");
    assert_eq!(format_byte_size(512), "512 B");
    assert_eq!(format_byte_size(1536), "1.5 KB");
    assert_eq!(format_byte_size(2 * 1024 * 1024), "2.0 MB");
}
