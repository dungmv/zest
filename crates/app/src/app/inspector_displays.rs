use crate::state::ResponseState;
use gpui_kit::component::input::EditorState as CodeEditorState;
use gpui_kit::{App, AppContext as _, Entity, Window};
use std::rc::Rc;

type HighlighterFactory =
    Rc<dyn Fn(&str) -> Option<Box<dyn gpui_kit::component::input::InputHighlighter>>>;

pub struct InspectorDisplays {
    pub response_editor: Entity<CodeEditorState>,
    pub request_body_editor: Entity<CodeEditorState>,
}

impl InspectorDisplays {
    pub fn new(window: &mut Window, highlighter_factory: HighlighterFactory, cx: &mut App) -> Self {
        let response_editor = cx.new(|cx| {
            let mut state = CodeEditorState::new(window, cx);
            state.set_highlighter_factory(highlighter_factory.clone(), cx);
            state
                .language("json")
                .line_number(true)
                .folding(true)
                .soft_wrap(false)
        });

        let request_body_editor = cx.new(|cx| {
            let mut state = CodeEditorState::new(window, cx);
            state.set_highlighter_factory(highlighter_factory, cx);
            state.language("json").line_number(true).folding(false)
        });

        Self {
            response_editor,
            request_body_editor,
        }
    }

    pub fn sync_response_editor(
        &mut self,
        response_state: &Entity<ResponseState>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (display_text, is_json, is_xml) = {
            let resp_s = response_state.read(cx);
            if let Some(fmt) = &resp_s.view().formatted_body {
                if fmt.is_truncated {
                    // Large/truncated payloads render in the virtualized list
                    // (`body_tab.rs`), never in `CodeEditorState`. Keep the
                    // editor empty so we never index/highlight megabytes on
                    // the UI thread.
                    (String::new(), false, false)
                } else {
                    (fmt.display_text.to_string(), fmt.is_json, fmt.is_xml)
                }
            } else {
                (String::new(), false, false)
            }
        };

        let lang = if is_json {
            "json"
        } else if is_xml {
            "xml"
        } else {
            "plaintext"
        };

        self.response_editor.update(cx, |txt, cx| {
            txt.set_value(display_text, window, cx);
            txt.set_highlighter(lang, cx);
            txt.set_readonly(true, cx);
        });
    }

    pub fn sync_sent_request_preview(
        &mut self,
        response_state: &Entity<ResponseState>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (body_text, lang) = {
            let resp_s = response_state.read(cx);
            if let Some(resp) = &resp_s.current_response {
                if let Some(sent) = &resp.request_sent {
                    let (body_text, lang) = if let Some(preview) = &sent.body_preview {
                        let is_j = preview.trim_start().starts_with('{')
                            || preview.trim_start().starts_with('[');
                        let text = if is_j {
                            serde_json::from_str::<serde_json::Value>(preview)
                                .map(|v| {
                                    serde_json::to_string_pretty(&v).unwrap_or(preview.clone())
                                })
                                .unwrap_or_else(|_| preview.clone())
                        } else {
                            preview.clone()
                        };
                        (text, if is_j { "json" } else { "plaintext" })
                    } else {
                        (String::new(), "plaintext")
                    };
                    (Some(body_text), Some(lang))
                } else {
                    (None, None)
                }
            } else {
                (None, None)
            }
        };

        if let (Some(body_text), Some(lang)) = (body_text, lang) {
            self.request_body_editor.update(cx, |txt, cx| {
                if txt.value() != body_text {
                    txt.set_value(body_text, window, cx);
                    txt.set_highlighter(lang, cx);
                    txt.set_readonly(true, cx);
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::common::editor::JsonHighlighter;
    use crate::state::ResponseViewMode;
    use std::sync::Arc;
    use zest_core::models::HttpResponseRecord;

    #[gpui_kit::test]
    fn response_folds_follow_pretty_raw_and_request_changes(cx: &mut gpui_kit::TestAppContext) {
        cx.update(gpui_kit::component::init);
        let (_, cx) = cx.add_window_view(CodeEditorState::new);
        cx.update(|window, cx| {
            let state = cx.new(|_| ResponseState::new());
            let mut displays = InspectorDisplays::new(
                window,
                Rc::new(|_| Some(Box::new(JsonHighlighter::new()))),
                cx,
            );
            for (id, body, expected) in [("a", r#"{"items":[1,2]}"#, 2), ("b", r#"{"id":1}"#, 1)] {
                state.update(cx, |s, _| {
                    s.current_response = Some(Arc::new(HttpResponseRecord {
                        request_id: id.to_owned(),
                        body: body.as_bytes().to_vec(),
                        headers: vec![("content-type".into(), "application/json".into())],
                        ..Default::default()
                    }));
                    s.refresh_formatted_body();
                });
                for (mode, count) in [
                    (ResponseViewMode::Pretty, expected),
                    (ResponseViewMode::Raw, 0),
                    (ResponseViewMode::Pretty, expected),
                ] {
                    state.update(cx, |s, cx| s.set_view_mode(mode, cx));
                    displays.sync_response_editor(&state, window, cx);
                    assert_eq!(
                        displays.response_editor.read(cx).fold_candidates().len(),
                        count
                    );
                }
            }
        });
    }
}
