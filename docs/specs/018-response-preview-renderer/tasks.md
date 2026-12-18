# Công việc — Xem trước ảnh và HTML

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

### Task 1 — Image Preview Renderer

- [ ] T001 **`zest-core` preview classifier & dimension prober (`crates/core/src/models/preview.rs`)**:
   - Define `ImagePreviewFormat` (`Png`, `Jpeg`, `Webp`, `Gif`, `Svg`, `Bmp`, `Ico`, `Tiff`) and `ResponsePreviewKind` (`Image(ImagePreviewFormat)`, `Html`).
   - Implement `detect_preview_kind(headers, body)` with Content-Type priority + magic-byte sniffing fallback.
   - Implement bounds-checked `probe_image_dimensions(format, bytes)` for PNG, GIF, JPEG, WebP, BMP.
   - Expose `HttpResponseRecord::preview_kind(&self)` and enhance `suggested_filename()` fallback extension.
- [ ] T002 **`ResponseState` image cache & zoom state (`crates/app/src/state/response_state.rs`)**:
   - Extend `CachedResponseFormat` with `preview_kind`, `preview_image: Option<Arc<gpui_kit::Image>>`, and `image_dimensions: Option<(u32, u32)>`.
   - Skip multi-megabyte `from_utf8_lossy` formatting for binary raster images.
   - Add `ImageZoomMode` (`Fit`, `Scale(u16)`) with zoom methods + `reconcile_view_mode_for_response()`.
- [ ] T003 **Image Preview UI (`crates/app/src/components/response_inspector/preview_image.rs`)**:
   - Render `.loc`-uncached binary state, >25 MB oversized state, or framed `img(Arc<Image>)` with `ObjectFit::Contain` / scaled zoom, decode-error `.with_fallback(...)`, and bottom metadata + zoom toolbar.
- [ ] T004 **Toolbar integration (`crates/app/src/components/response_inspector/body_tab.rs`, `mod.rs`)**:
   - Show `Preview` button alongside `Pretty`/`Raw` when `preview_kind.is_some()`.
   - Hide text-only toolbar buttons (`Toggle line wrap`, `JSONPath`) in `Preview` mode; dispatch Image responses to `preview_image::render_image_preview`.

### Task 2 — HTML Preview Renderer (Sandboxed)

- [ ] T005 **HTML detection in `zest-core` (`crates/core/src/models/preview.rs`)**:
   - Match `text/html`, `application/xhtml+xml`, and `<!doctype html` / `<html` prefix fallback; add `HttpResponseRecord::is_html()`.
- [ ] T006 **Event-driven `TextViewState` sync (`crates/app/src/app/inspector_displays.rs`, `workspace_event_handler.rs`, `app/mod.rs`)**:
   - Add `pub html_preview: Entity<TextViewState>` to `InspectorDisplays` (`.selectable(true).scrollable(true)`).
   - Sync on `ResponseEvent::ContentChanged` via `sync_html_preview` (with pointer guard to avoid re-parsing on `Pretty`↔`Raw` toggles, and clearing to `""` for non-HTML responses).
   - Pass `html_preview` entity handle into `ResponseInspector::new`.
- [ ] T007 **Sandboxed HTML Preview UI (`crates/app/src/components/response_inspector/preview_html.rs`)**:
   - Render subtle sandbox notice bar + >2 MB guard + `TextView::new(&ri.html_preview)` with `.image_source(...)` blocking non-`data:` URIs.
   - Wire `Some(ResponsePreviewKind::Html)` in `body_tab.rs` `Preview` dispatch.
- [ ] T008 **Roadmap update (`docs/roadmap.md`)**:
   - Mark Image Preview and Sandboxed HTML Preview completed and note PDF viewer is skipped.

## Đối chiếu tiêu chí

- [ ] T009 AC-01 — Ảnh có định dạng hỗ trợ hiển thị trong tab xem trước của response.
- [ ] T010 AC-02 — Nội dung HTML được cách ly và không thể chạy script của trang trong ứng dụng.
