# Công việc — Truy vấn JSONPath

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 **Plan artifact** — this file, committed with the implementation.
- [ ] T002 **zest-core evaluator** — `crates/core/src/json_path.rs` + `serde_json_path` dep:
   - `pub struct JsonQueryResult { result_text, lines, match_count }`
   - `pub fn run_json_path(root: &Value, query: &str) -> Result<JsonQueryResult, String>`
   - Unit tests: `$`, `$.data.items[*].id`, `$..id`, `$[?(@.price<10)]`, invalid syntax,
     scalar/array roots.
- [ ] T003 **ResponseState** (`crates/app/src/state/response_state.rs`):
   - `CachedResponseFormat.parsed_json: Option<Arc<serde_json::Value>>` (retain parsed value).
   - Replace dead `search_query`/`is_searching` with `jsonpath_query: String`;
     `FormattedResponseBody` gains `match_count: Option<usize>` + `jsonpath_error: Option<String>`.
   - `refresh_formatted_body()` applies the query when non-empty (result always
     pretty JSON regardless of Pretty/Raw view mode; syntax error keeps base display
     + inline error).
   - `set_jsonpath_query(query, cx)` → refresh → `ResponseEvent::ContentChanged
     { sync_sent_preview: false }` → `cx.notify()` (existing event flow re-syncs the editor).
   - Clear `jsonpath_query` in all response-load paths.
- [ ] T004 **body_tab.rs UI** — `render_body_tab` gains `window: &mut Window`; sidebar-style
   `use_keyed_state` InputState + `InputEvent::Change` subscription + two-way sync
   guard; toolbar row (Pretty/Raw | query input | hint | icon buttons) only rendered
   when the body parsed as JSON.
- [ ] T005 **Cleanup** — dead search fields/setters removed.

## Đối chiếu tiêu chí

- [ ] T006 AC-01 — Nhập biểu thức hợp lệ trong Body để xem các nút khớp và số lượng kết quả.
- [ ] T007 AC-02 — Biểu thức không hợp lệ hiển thị lỗi ngay tại thanh truy vấn.
