# Công việc — Quản lý modal tập trung

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

### Step 1 — Registry API (1 commit)

- [ ] T001 `state/modal_state.rs`: thêm `ModalPayload`, `open/close/toggle` + `reset_transient_ui`/`apply_payload` (kèm comment bảng transient/sticky), viết lại `dismiss_top_modal`; xóa ~25 method per-modal + `filter_query` + `set_env_filter_query`; chuyển `open_browser_url` ra `about_modal.rs`.
- [ ] T002 Migrate call sites (compiler-guided):
   - Toggle: `app/mod.rs:388,491` (CommandPalette), `:404` + `titlebar/mod.rs:268` (Settings), `:417` (About).
   - Open: `platform/menu.rs:45,51` (About, Settings); `titlebar/menus.rs:63,265` (About, Environment-None), `:73` (WorkspaceSetting::Workspace), `:100` (Import payload None), `:109` (Export None); `sidebar/folder_node.rs:404` (WorkspaceSetting::Folder), `:420` (Export folder payload); `env_input.rs:193`, `env_autocomplete/mod.rs:357` (Environment None), `:371` (Environment payload target_variable); `app/mod.rs:428` (Import payload None).
   - Close: `env_modal/mod.rs:81`, `settings_modal/mod.rs:83`, `workspace_setting_modal/mod.rs:183`, `import_modal/mod.rs:136,353,391`, `export_modal/mod.rs:105,283,339`, `about_modal.rs:58,213`, `command_palette.rs` ×7, `settings_modal/about_tab.rs:131-132` (close Settings + open About).
   - Tests: `state/workspace_data_tests.rs`, `env_modal/var_table.rs` tests (:660,667 → payload Env).
- [ ] T003 Gate: `cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings` → commit.

### Step 2 — Umbrella move (1 commit)

- [ ] T004 `git mv` vào `components/modals/`: `env_modal/` (4 file), `settings_modal/` (6), `workspace_setting_modal/` (5), `import_modal/` (2), `export_modal/` (1), `about_modal.rs`, `command_palette.rs`, `modal_dialog.rs`. Nội dung verbatim 100%.
- [ ] T005 Tạo `components/modals/mod.rs` theo style `git/mod.rs` (pub mod + pub use glob từng leaf).
- [ ] T006 `components/mod.rs`: thay 8 cặp dòng modal bằng `pub mod modals;` + `pub use modals::*;`.
- [ ] T007 Sửa path chỉ khi compiler báo (dự kiến ~0 nhờ hai tầng glob).
- [ ] T008 Gate như trên → commit.

## Follow-up (cùng ngày, user request)

Chuyển umbrella từ `components/modals/` lên **`src/modals/`** (đồng cấp với `components/`):

- [ ] T009 `git mv crates/app/src/components/modals crates/app/src/modals` — nội dung verbatim.
- [ ] T010 `main.rs` khai báo `mod modals;` (top-level, style private như các mod khác); `components/mod.rs` bỏ 2 dòng `pub mod modals;` + `pub use modals::*;`.
- [ ] T011 Retarget import của consumer: `app/mod.rs` + `app/modals.rs` thêm `use crate::modals::*;` (bên cạnh glob components cho GitModal); 8 file đổi `crate::components::ModalDialog` → `crate::modals::modal_dialog::ModalDialog` (gồm 4 file git modals); `about_tab.rs` đổi `crate::modals::about_modal::render_update_section`.
- [ ] T012 2 `include_bytes!` lùi lại 1 cấp `../` (path tính từ vị trí file mới).
- [ ] T013 `modals/mod.rs`: bỏ glob `pub use modal_dialog::*;` (dead — mọi consumer dùng full path sau retarget; cùng hiện tượng dead-glob như bước 2).
- [ ] T014 Gate như trên → commit.
- [ ] T015 **Follow-up 2**: đổi `modal_dialog.rs` → `modal.rs`, struct `ModalDialog` → `Dialog` (tên `modals::modal::ModalDialog` lặp 3 lần "modal"); `DialogHeader/DialogTitle/DialogContent/DialogDescription` giữ nguyên (re-export từ `gpui_kit::component::dialog`). Lưu ý: `gpui_component::dialog::Dialog` tồn tại nhưng không file nào import trực tiếp — nếu sau này cần thì alias `as GpuiDialog`.

## Đối chiếu tiêu chí

- [ ] T016 AC-01 — Các phím tắt và menu mở đúng hộp thoại, giữ nguyên giao diện.
- [ ] T017 AC-02 — Escape đóng hộp thoại và Ctrl+Enter không gửi request khi hộp thoại đang mở.
