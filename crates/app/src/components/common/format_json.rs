use crate::state::RequestSessionState;
use gpui_kit::component::input::EditorState as CodeEditorState;
use gpui_kit::{App, Entity, Window};

pub fn format_json_editor(
    editor: &Entity<CodeEditorState>,
    session_state: &Entity<RequestSessionState>,
    window: &mut Window,
    cx: &mut App,
) {
    format_editor(editor, session_state, window, cx, |raw| {
        let value = serde_json::from_str::<serde_json::Value>(raw)?;
        serde_json::to_string_pretty(&value)
    });
}

pub fn format_jsonc_editor(
    editor: &Entity<CodeEditorState>,
    session_state: &Entity<RequestSessionState>,
    window: &mut Window,
    cx: &mut App,
) {
    format_editor(editor, session_state, window, cx, zest_core::jsonc::format);
}

fn format_editor(
    editor: &Entity<CodeEditorState>,
    session_state: &Entity<RequestSessionState>,
    window: &mut Window,
    cx: &mut App,
    format: impl FnOnce(&str) -> serde_json::Result<String>,
) {
    let raw = editor.read(cx).value().to_string();
    match format(&raw) {
        Ok(pretty) if pretty != raw => {
            // replace_all emits Change for persistence and preserves undo history.
            editor.update(cx, |txt, cx| txt.replace_all(pretty, window, cx));
            session_state.update(cx, |ed, cx| ed.mark_dirty(cx));
        }
        Ok(_) => {}
        Err(e) => crate::notify::error_in("Invalid JSON", e.to_string(), window, cx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::SessionEvent;
    use gpui_kit::component::input::{Editor, Undo};
    use gpui_kit::component::{Root, WindowExt};
    use gpui_kit::{AppContext as _, Context, IntoElement, Render, Subscription, TestAppContext};

    struct Host {
        editor: Entity<CodeEditorState>,
        session: Entity<RequestSessionState>,
        changes: usize,
        _subscription: Subscription,
    }

    impl Render for Host {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Editor::new(&self.editor)
        }
    }

    #[gpui_kit::test]
    fn format_preserves_editor_and_undo_on_invalid_json(cx: &mut TestAppContext) {
        cx.update(gpui_kit::component::init);
        let (root, cx) = cx.add_window_view(|window, cx| {
            let view = cx.new(|cx| {
                let editor = cx.new(|cx| CodeEditorState::new(window, cx));
                let session = cx.new(|_| RequestSessionState::new());
                let subscription = cx.subscribe(&session, |this: &mut Host, _, event, _| {
                    if matches!(event, SessionEvent::RequestModified { .. }) {
                        this.changes += 1;
                    }
                });
                Host {
                    editor,
                    session,
                    changes: 0,
                    _subscription: subscription,
                }
            });
            Root::new(view, window, cx)
        });
        let host = root.read_with(cx, |root, _| {
            root.view().clone().downcast::<Host>().expect("test host")
        });
        let (editor, session) = host.read_with(cx, |h, _| (h.editor.clone(), h.session.clone()));
        let invalid = r#"{"items": [1, 2,],}"#;
        let valid = r#"{"items":[1,2] /* note */}"#;
        cx.update(|window, cx| {
            editor.update(cx, |ed, cx| {
                ed.focus(window, cx);
                ed.set_value("{}", window, cx);
                ed.replace_all(invalid, window, cx);
            });
            format_jsonc_editor(&editor, &session, window, cx);
            assert_eq!(editor.read(cx).value(), invalid);
            assert_eq!(window.notifications(cx).len(), 1);
        });
        assert_eq!(host.read_with(cx, |h, _| h.changes), 0);
        cx.dispatch_action(Undo);
        cx.run_until_parked();
        assert_eq!(editor.read_with(cx, |ed, _| ed.value()), "{}");
        cx.update(|window, cx| {
            editor.update(cx, |ed, cx| ed.set_value(valid, window, cx));
            format_jsonc_editor(&editor, &session, window, cx);
            assert_ne!(editor.read(cx).value(), valid);
            format_jsonc_editor(&editor, &session, window, cx);
        });
        assert_eq!(host.read_with(cx, |h, _| h.changes), 1);
        cx.dispatch_action(Undo);
        cx.run_until_parked();
        assert_eq!(editor.read_with(cx, |ed, _| ed.value()), valid);
    }
}
