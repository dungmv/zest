mod javascript;
mod json;
mod xml;

use crate::editor_scheme::editor_scheme;
use gpui_kit::component::input::{Editor, EditorState};
use gpui_kit::{Entity, Styled};

pub(crate) use javascript::JavaScriptHighlighter;
pub(crate) use json::JsonHighlighter;
pub(crate) use xml::{format_xml, XmlHighlighter};

pub(crate) fn composer_code_editor(state: &Entity<EditorState>) -> Editor {
    Editor::new(state)
        .text_color(editor_scheme().foreground)
        .appearance(false)
        .bordered(false)
        .h(gpui_kit::relative(1.))
}

fn clamp_char_boundary_left(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn clamp_char_boundary_right(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx < s.len() && !s.is_char_boundary(idx) {
        idx += 1;
    }
    idx
}

#[cfg(test)]
mod tests;
