# Công việc — Xuất OpenAPI 3.0

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 `crates/core/src/exporters/mod.rs` + `exporters/openapi/mod.rs` + `exporters/openapi/tests.rs`;
   declare `pub mod exporters;` in `crates/core/src/lib.rs`. Keep files < 650 LOC.
- [ ] T002 Core tests: fixtures for path templating, auth schemes, body variants, examples → responses,
   non-HTTP warnings, YAML/JSON serialization; roundtrip export → `importers::parse_openapi`.
- [ ] T003 App — `services/openapi_export.rs` với `build_openapi_export_for` và `openapi_export_stats_for`.
- [ ] T004 UI — `modals/export_modal/mod.rs` hiển thị số lượng, chọn định dạng, chọn file, ghi nền và thông báo kết quả.

- [ ] T005 Menu entry in `titlebar/menus.rs` next to "Import..." (IconName::Upload).
- [ ] T006 Docs: `docs/roadmap.md` item 4 (mark OpenAPI export done, note Postman/Bruno removal, user decision
   2026-11-20); [phạm vi hỗ trợ](../002-import-export-compatibility/spec.md) và [quy tắc xuất](plan.md).

## Đối chiếu tiêu chí

- [ ] T007 AC-01 — Người dùng có thể xuất workspace thành tài liệu OpenAPI 3.0 dạng YAML hoặc JSON.
- [ ] T008 AC-02 — Hộp thoại xuất chỉ cung cấp định dạng thuộc phạm vi OpenAPI đã chọn.
