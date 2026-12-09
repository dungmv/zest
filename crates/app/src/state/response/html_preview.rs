use super::{ResponseState, ResponseViewMode};
use crate::services::html_preview::{render_html_preview, HtmlPreviewImage, HtmlPreviewViewport};
use gpui_kit::{Context, Task};
use std::time::Duration;

#[derive(Default)]
pub(super) struct HtmlPreview {
    viewport: Option<HtmlPreviewViewport>,
    task: Option<Task<()>>,
    result: Option<Result<HtmlPreviewImage, String>>,
}

impl ResponseState {
    pub(crate) fn can_preview_html(&self) -> bool {
        self.current_response.as_ref().is_some_and(|response| {
            response.headers.iter().any(|(name, value)| {
                name.eq_ignore_ascii_case("content-type")
                    && value
                        .split(';')
                        .next()
                        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("text/html"))
            })
        })
    }

    pub(crate) fn html_preview(&self) -> Option<&Result<HtmlPreviewImage, String>> {
        self.html_preview.result.as_ref()
    }

    pub(crate) fn html_preview_viewport(&self) -> Option<HtmlPreviewViewport> {
        self.html_preview.viewport
    }

    pub(crate) fn set_html_preview_viewport(
        &mut self,
        viewport: HtmlPreviewViewport,
        cx: &mut Context<Self>,
    ) {
        if self.html_preview.viewport == Some(viewport)
            || self.view.mode != ResponseViewMode::Preview
            || !self.can_preview_html()
        {
            return;
        }
        let resizing = self.html_preview.viewport.replace(viewport).is_some();
        if self.html_preview.task.is_none() {
            self.start_html_preview(resizing, cx);
        }
    }

    fn start_html_preview(&mut self, resizing: bool, cx: &mut Context<Self>) {
        let Some(response) = self.current_response.clone() else {
            return;
        };
        self.html_preview.task = Some(cx.spawn(async move |this, cx| {
            if resizing {
                // Keep a single render in flight and let nearby resize events
                // settle before reading the most recent viewport.
                cx.background_executor()
                    .timer(Duration::from_millis(75))
                    .await;
            }
            let Ok(Some(viewport)) = this.read_with(cx, |state, _| state.html_preview.viewport)
            else {
                return;
            };
            let result = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(|| render_html_preview(&response.body, viewport))
                        .map_err(|_| "The HTML renderer failed.".to_owned())
                        .and_then(|preview| preview.map_err(|error| error.to_string()))
                })
                .await;
            let _ = this.update(cx, |state, cx| {
                state.html_preview.task = None;
                if state.html_preview.viewport == Some(viewport) {
                    state.html_preview.result = Some(result);
                    cx.notify();
                } else {
                    state.start_html_preview(true, cx);
                }
            });
        }));
    }
}
