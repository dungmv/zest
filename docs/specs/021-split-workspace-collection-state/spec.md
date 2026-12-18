# Tách workspace và collection

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [001](../001-core-http-foundation/spec.md) · Kế hoạch gốc `2026112701`

## Mục tiêu ban đầu

Eliminate the `WorkspaceDataState` logical God Object (~1,793 LOC across 4 files, 7 mixed responsibilities) by renaming and splitting it into two decoupled GPUI entities (`WorkspaceState` and `CollectionState`) plus a stateless OpenAPI export helper in `services/`.

## Tiêu chí nghiệm thu

- **AC-01** Trạng thái vòng đời workspace và dữ liệu cây collection do hai entity riêng quản lý.
- **AC-02** Thao tác sửa request và xuất OpenAPI vẫn đọc đúng collection đang mở.
