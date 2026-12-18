# Plan 2026112001 — OpenAPI 3.0 Collection Export (Phase 5, Item 4 — Reduced Scope)

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [002](../002-import-export-compatibility/spec.md) · Kế hoạch gốc `2026112001`

## Goal

Implement roadmap Phase 5 item 4 ("Export đa định dạng") with a **reduced scope agreed with the user (2026-11-20)**:
export a Zest workspace to **OpenAPI 3.0 (YAML / JSON)** only. Postman v2.1 and Bruno export are removed from
the plan. Entry point: workspace switcher dropdown menu → "Export OpenAPI..." → format-choice modal → save dialog.

## Context (before implementation)

- Phase 5 items 1–3 (cURL paste, Postman import, OpenAPI import) are complete. The only existing exporter is
  `zest_core::curl::request_to_curl` (single request → text). No `exporters` module exists in `zest-core`.
- The user chose the workspace dropdown menu as the entry point and a small format-choice modal (mirroring
  `ImportModal`) instead of extension-based detection.

## Architectural Decisions

1. **New core module `zest_core::exporters`** mirroring the importer architecture (pure functions, DTO reuse):
   - Reuse `importers::models::ImportedRequest` as the neutral export input DTO.
   - `requests_to_openapi(title, description, &[ImportedRequest]) -> OpenApiExport`
     where `OpenApiExport { document: serde_json::Value, warnings: Vec<String> }`.
   - `OpenApiFileFormat { Yaml, Json }` + `serialize_openapi(&OpenApiExport, format) -> Result<String>`
     (serde_yaml 0.9 / serde_json::to_string_pretty). Document built as `serde_json::Value` via `json!` —
     same raw-Value style as the importers, zero new dependencies.
2. [services/openapi_export.rs](../../../crates/app/src/services/openapi_export.rs) dùng `build_openapi_export_for` để chọn request từ `CollectionState` theo workspace hoặc cây thư mục. Chuyển GraphQL bằng `to_graphql_http_item`, gọi `resolve_request_hierarchy` và tính tag tương đối với thư mục gốc đã chọn. Core lọc giao thức bằng `uses_http_transport()`.
3. [Export modal](../../../crates/app/src/modals/export_modal/mod.rs) dùng `openapi_export_stats_for` để tính số lượng trong cùng phạm vi, chọn YAML hoặc JSON, mở hộp thoại lưu và ghi tệp trên luồng nền.

4. Output target: `openapi: 3.0.3`, `info.version: "1.0.0"`.

## OpenAPI Mapping Rules

- [split_request_url](../../../crates/core/src/exporters/openapi/mod.rs) tách scheme, authority, path và query trước khi đổi dấu ngoặc. Tránh dùng `url::Url` cho path vì mã hóa dấu ngoặc sẽ làm mất biến mẫu. Loại fragment, khử trùng server và giữ phần path khi không tách được server như `{{base_url}}/users`.

- Query string in URL merged with `params` (enabled only, dedup by name+value). `{{var}}` → `{var}`; each
  `{var}` emits a required `in: path` parameter.
- Operation: `tags` = folder chain names, `summary` = request name, unique slugified `operationId`,
  lowercase method key.
- Headers (enabled, skip `Content-Type`) → `in: header` parameters; params → `in: query`.
- requestBody: Json → `application/json` + parsed example ({{var}} placeholder substitution fallback);
  FormUrlEncoded → urlencoded object properties; Multipart → `multipart/form-data` (`format: binary` for
  file items); Raw → its `content_type`; Binary → `application/octet-stream`; None → omitted.
- Responses: baseline `"200"` placeholder; `RequestExampleFile` entries → `responses.{status}` with content
  example (mime from content-type header, else mime_guess / JSON sniff).
- Auth (resolved): Bearer → http/bearer scheme; Basic → http/basic; ApiKey → apiKey header/query; deduped
  in `components.securitySchemes`, per-operation `security`.
- GraphQL → POST JSON body `{query, variables, operationName}`; SSE → auto `Accept: text/event-stream`;
  WebSocket/gRPC → skipped with warning.

- `security_for` lấy loại xác thực và vị trí API key. Không chép token, username, password hoặc giá trị khóa từ trường Auth vào schema.
- `push_request` kiểm tra trùng path và method trước khi tạo operation. Giữ thứ tự query từ params rồi đến URL, loại cặp trùng cả tên và giá trị. Sắp xếp mã phản hồi để đầu ra ổn định. Giữ cấu hình mặc định của `serde_json::Map` để tránh thay đổi định dạng JSON toàn ứng dụng.

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## Risk Mitigation

- Invalid JSON bodies containing `{{var}}` tokens: quoted-then-bare token substitution to placeholder
  strings before parse retry; final fallback = raw text example.
- URL parse failures: raw URL as path key keeps data lossless; path params declared for `{var}` tokens.
- Files kept small: body/auth mapping helpers may split into `exporters/openapi/body.rs` if `mod.rs`
  approaches the 650 LOC limit.

## Verification Steps

- `cargo test -p zest-core exporters::` covers `auth_maps_to_security_schemes_without_secrets`, `duplicate_operations_are_warned_and_dropped` and `roundtrip_through_importer`.
- `cargo fmt --check`
- `cargo test` (workspace; new `exporters::` tests incl. roundtrip)
- `cargo clippy --all-targets -- -D warnings` (0 warnings)
- Manual: workspace dropdown → Export OpenAPI → YAML and JSON outputs verified; exported YAML re-imported
  via Import modal (roundtrip sanity); WS/gRPC requests surface as warnings in the toast.
