# Xem trước ảnh và HTML

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026112302`

## Mục tiêu ban đầu

Implement the **Preview Renderer** from Phase 4 of `docs/roadmap.md` inside the Response Body tab (`ResponseInspector`), split into **2 independent tasks**:

1. **Task 1 — Image Preview Renderer**: Render PNG, JPEG, SVG, WebP, GIF (plus BMP/ICO/TIFF) responses natively via `gpui_kit::img(...)` and `gpui_kit::Image::from_bytes(...)`, with zoom/fit controls, dimension & size metadata, `.loc` binary-cache handling, and decode-error fallback.
2. **Task 2 — HTML Preview Renderer (Sandboxed)**: Render `text/html` and `application/xhtml+xml` responses natively via `gpui_kit::component::text::{TextView, TextViewState}` (`html5ever`-backed), completely sandboxed (no JS execution, `<script>`/`<style>` stripped, external image URLs blocked).

**Out of scope:** PDF viewer (skipped to reduce complexity) and Hex viewer (deferred).

## Tiêu chí nghiệm thu

- **AC-01** Ảnh có định dạng hỗ trợ hiển thị trong tab xem trước của response.
- **AC-02** Nội dung HTML được cách ly và không thể chạy script của trang trong ứng dụng.
