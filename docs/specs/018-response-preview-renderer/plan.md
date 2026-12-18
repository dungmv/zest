# Plan 2026112302 — Response Preview Renderer (Image & Sandboxed HTML)

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026112302`

> **Note:** This plan document is tracked in `docs/specs/018-response-preview-renderer/` per AGENTS.md § 4.

## Goal

Implement the **Preview Renderer** from Phase 4 of `docs/roadmap.md` inside the Response Body tab (`ResponseInspector`), split into **2 independent tasks**:

1. **Task 1 — Image Preview Renderer**: Render PNG, JPEG, SVG, WebP, GIF (plus BMP/ICO/TIFF) responses natively via `gpui_kit::img(...)` and `gpui_kit::Image::from_bytes(...)`, with zoom/fit controls, dimension & size metadata, `.loc` binary-cache handling, and decode-error fallback.
2. **Task 2 — HTML Preview Renderer (Sandboxed)**: Render `text/html` and `application/xhtml+xml` responses natively via `gpui_kit::component::text::{TextView, TextViewState}` (`html5ever`-backed), completely sandboxed (no JS execution, `<script>`/`<style>` stripped, external image URLs blocked).

**Out of scope:** PDF viewer (skipped to reduce complexity) and Hex viewer (deferred).

## Context

- `HttpResponseRecord` already stores raw `body: Vec<u8>`, and `ResponseViewMode::Preview` already exists in `crates/app/src/state/response_state.rs`, but is not yet wired in the UI.
- `gpui-kit 0.10.0` already bundles:
  - `gpui_kit::Image` / `ImageFormat` / `img(...)` supporting PNG, JPEG, animated GIF, WebP, SVG (via `resvg`), BMP, ICO, TIFF.
  - `gpui_kit::component::text::{TextView, TextViewState}` supporting `html5ever`-based HTML rendering with `.selectable(true)`, `.scrollable(true)`, and `.image_source(...)`.
- Zero new Cargo dependencies are required for either task.
- `crates/app/src/components/response_inspector/body_tab.rs` is at 601 LOC, so preview UIs must live in dedicated sibling modules (`preview_image.rs`, `preview_html.rs`) to stay under the 650 LOC modularity limit.

## Architectural Decisions

| Decision | Choice | Rationale |
| :--- | :--- | :--- |
| Classification & dimension probing | Pure `crates/core/src/models/preview.rs` in `zest-core` | Core owns pure domain logic; 100% unit-tested without GPUI. |
| Image rendering | `Arc<gpui_kit::Image>` cached in `CachedResponseFormat` + `gpui_kit::img(...)` | Built once per response (`response_ptr`), zero per-frame decoding, zero extra crates. |
| HTML rendering | `InspectorDisplays::html_preview: Entity<TextViewState>` synced on `ResponseEvent::ContentChanged` | Preserves Dual-Channel Event Architecture (`PERF-006`) and pure `render()`. |
| HTML sandboxing | `html5ever` drops `<script>`/`<style>`; `.image_source(...)` blocks non-`data:` URIs | Prevents JS execution, tracking pixels, and local file reads. |
| Auto view-mode switching | Auto-switch to `Preview` on Image responses; fallback to `Pretty` on non-previewable responses; HTML stays `Pretty` with `Preview` 1 click away | Binary images are unreadable in `Pretty`/`Raw`; HTML error pages are often inspected as source first. |
| Size caps | 25 MB for Image preview; 2 MB for HTML preview | Protects UI thread and memory while keeping "Save to File" available. |
| `.loc` binary cache edge case | Detect `body.is_empty() && size_bytes > 0` | `.loc` files omit binary bodies (`storage/models.rs`); show a clear resend prompt. |

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## Risk Mitigation

- Pure `render()`: zero per-frame image decoding or HTML parsing.
- Bounded memory: 25 MB image cap, 2 MB HTML cap, `html_preview` cleared when inactive.
- Sandboxed HTML: zero JS execution, `<script>`/`<style>` stripped, external image URLs blocked.
- Graceful fallbacks: corrupt images caught by `.with_fallback(...)`, `.loc` binary misses handled cleanly.

## Verification Steps

1. `cargo fmt --check`
2. `cargo test` (including unit tests for `preview.rs` and `response_state_tests.rs`)
3. `cargo clippy --all-targets -- -D warnings`
4. Manual checks: PNG/JPEG/WebP/GIF/SVG previews + zoom + dark/light theme + `.loc` reload; HTML preview + script/external-image sandboxing + switching back to JSON.
