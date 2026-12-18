# Công việc — Header kế thừa và xác thực

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

### Task 1: Create `crates/app/src/components/common/secret.rs`
- [ ] T001 Implement `pub fn mask_secret(value: &str) -> String`.
  - Preserve `{{...}}` variable syntax verbatim.
  - Return `••••••••` for non-empty secret values.
- [ ] T002 Add unit tests for `mask_secret`.
- [ ] T003 Expose via `crates/app/src/components/common/mod.rs`.

### Task 2: Update `auth_tab.rs` Import
- [ ] T004 In `crates/app/src/components/request_composer/auth_tab.rs`:
  - Change `use crate::components::inherited_headers::mask_secret;` to `use crate::components::common::mask_secret;` (or use via `use crate::components::*;`).

### Task 3: Unify Auth Header Generation in `zest-core`
- [ ] T005 In `crates/core/src/models/request.rs`:
  - Add helper `Auth::header_preview(&self, mask: bool) -> Option<(String, String)>` or a dedicated preview formatter.
  - Cover with unit tests in `crates/core/src/models/tests.rs`.

### Task 4: Integrate Inherited Headers into `headers_tab.rs`
- [ ] T006 In `crates/app/src/components/request_composer/headers_tab.rs`:
  - Add private helper `build_inherited_readonly_rows(ws: &WorkspaceDataState, req: &RequestItem) -> Vec<KvReadonlyRow>`.
  - Call `ws.inherited_headers_for_request(req)`.
  - Use the core `Auth::header_preview` with masking for inherited auth preview.
  - Directly pass these rows to `KvTable::new(...).readonly_rows(...)`.

### Task 5: Clean Up Old Module
- [ ] T007 Remove `pub mod inherited_headers;` and `pub use inherited_headers::*;` from `crates/app/src/components/mod.rs`.
- [ ] T008 Delete `crates/app/src/components/inherited_headers.rs`.
- [ ] T009 Update references in [the UI plan](../008-ui-ux-enhancements/plan.md) and [the inheritance plan](../005-advanced-auth-and-inheritance/plan.md) to point to `headers_tab.rs`.

### Task 6: Verification & Quality Assurance
- [ ] T010 Run `cargo fmt --check`.
- [ ] T011 Run `cargo test` (both core and app crates).
- [ ] T012 Run `cargo clippy --all-targets -- -D warnings` (ensure 0 warnings).

---

## Đối chiếu tiêu chí

- [ ] T013 AC-01 — Tab Headers hiển thị các header kế thừa cùng header của request.
- [ ] T014 AC-02 — Xem trước xác thực dùng cùng quy tắc với khi gửi và che thông tin bí mật.
