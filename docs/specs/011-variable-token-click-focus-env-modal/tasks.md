# Công việc — Mở biến từ ô nhập

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 **Task 1: Cập nhật `EnvironmentState`** (`crates/app/src/state/environment_state.rs`):
   - Thêm `resolve_variable_env_id`, `has_variable`, `add_variable_with_key`.
- [ ] T002 **Task 2: Cập nhật `ModalState`** (`crates/app/src/state/modal_state.rs`):
   - Thêm field `target_variable: Option<String>` vào `EnvModalUi`.
   - Thêm `open_env_modal_for_variable(...)` và clear `target_variable` ở `close_env_modal`, `open_env_modal`.
- [ ] T003 **Task 3: Cập nhật `EnvVarTable`** (`crates/app/src/components/env_modal/var_table.rs`):
   - Thêm `scroll_handle` và `target_variable`.
   - Xử lý focus và scroll tới đúng biến trong `focus_target_variable`.
   - Render highlight cho hàng được target và track scroll trên container.
- [ ] T004 **Task 4: Thêm `handle_variable_token_click` và kết nối với UI components**:
   - Viết `handle_variable_token_click` trong `env_autocomplete/mod.rs`.
   - Cập nhật `.on_token_click` trong `crates/app/src/components/env_input.rs`.
   - Cập nhật `.on_token_click` trong `crates/app/src/components/request_bar.rs`.
- [ ] T005 **Task 5: Kiểm thử & Xác minh**:
   - Viết unit test cho `resolve_variable_env_id`, `has_variable`, `add_variable_with_key`, `open_env_modal_for_variable`.
   - Chạy `cargo test`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`.

## Đối chiếu tiêu chí

- [ ] T006 AC-01 — Nhấp vào biến sẽ mở đúng môi trường, cuộn tới hàng tương ứng và chọn giá trị hiện tại.
- [ ] T007 AC-02 — Biến chưa tồn tại được thêm vào môi trường đang dùng hoặc Globals nếu chưa chọn môi trường.
