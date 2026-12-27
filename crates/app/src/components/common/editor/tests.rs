use super::*;
use gpui_kit::TestAppContext;
use std::rc::Rc;

#[gpui_kit::test]
fn editor_fold_cycle(cx: &mut TestAppContext) {
    cx.update(gpui_kit::component::init);
    for (lang, body) in [("json", "[\n1,\n2\n]"), ("xml", "<root>\n<a/>\n</root>")] {
        let (editor, cx) = cx.add_window_view(|window, cx| {
            let mut ed = EditorState::new(window, cx);
            ed.set_highlighter_factory(
                Rc::new(move |_| {
                    Some(match lang {
                        "json" => Box::new(JsonHighlighter::new()),
                        _ => Box::new(XmlHighlighter::new()),
                    })
                }),
                cx,
            );
            ed.language(lang).folding(true)
        });
        cx.update(|window, cx| {
            editor.update(cx, |ed, cx| {
                ed.set_value(body, window, cx);
                assert_eq!(ed.fold_candidates().len(), 1);
                ed.scroll_by_y_f64(10., cx);
                ed.fold_all(cx);
                ed.unfold_all(cx);
                assert_eq!(ed.fold_candidates().len(), 1);
                ed.replace_all(format!(" {body}"), window, cx);
                ed.set_folding(false, window, cx);
                ed.set_value(body, window, cx);
                assert!(ed.fold_candidates().is_empty());
                ed.set_folding(true, window, cx);
                ed.set_value(format!(" {body}"), window, cx);
                assert_eq!(ed.fold_candidates().len(), 1);
            })
        });
    }
}
