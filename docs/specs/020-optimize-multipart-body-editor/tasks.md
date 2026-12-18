# Công việc — Trình soạn multipart

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 Move `MpRowSnapshot`, `RowMeta`, `MpRowInputs`, and `MpTableState` from `state.rs` into `crates/app/src/components/body_editor/multipart/mod.rs`.
- [ ] T002 Update imports in `row.rs` and `file_picker.rs` to refer to `super::{MpRowSnapshot, MpTableState}` instead of `super::state`.
- [ ] T003 Delete `crates/app/src/components/body_editor/multipart/state.rs`.
- [ ] T004 Verify compilation, clippy (`-D warnings`), formatting, and test suite.

## Đối chiếu tiêu chí

- [ ] T005 AC-01 — Sau khi tách trách nhiệm giữa bảng và hàng, thêm hoặc sửa trường vẫn giữ đúng dữ liệu multipart.
- [ ] T006 AC-02 — Trạng thái bảng và dữ liệu từng hàng có một nơi định nghĩa duy nhất.
