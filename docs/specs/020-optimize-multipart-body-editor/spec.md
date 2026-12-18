# Trình soạn multipart

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [001](../001-core-http-foundation/spec.md) · Kế hoạch gốc `2026112402`

## Mục tiêu ban đầu

Optimize the multipart form-data body editor component, eliminating responsibility overlap between `state.rs` and `row.rs`, reducing boilerplate, improving modularity, and consolidating state definitions into `mod.rs` (following the cohesive pattern of `kv_table.rs`):
- `mod.rs`: Consolidates `MpTableState`, `MpRowInputs`, `reconcile`, and `render_multipart_editor`.
- `row.rs`: Pure row presentation element dispatching UI actions via `RowHandles::mutate`.
- `file_picker.rs`: Focused native async file dialog widget.
- `state.rs`: Removed by merging into `mod.rs`.

## Tiêu chí nghiệm thu

- **AC-01** Sau khi tách trách nhiệm giữa bảng và hàng, thêm hoặc sửa trường vẫn giữ đúng dữ liệu multipart.
- **AC-02** Trạng thái bảng và dữ liệu từng hàng có một nơi định nghĩa duy nhất.
