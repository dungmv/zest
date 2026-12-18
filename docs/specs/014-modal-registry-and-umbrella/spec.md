# Quản lý modal tập trung

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026112101`

## Mục tiêu ban đầu

Hoàn thiện việc quản lý modal sau refactor `51fa08e` (centralize modal state) bằng 2 bước:

1. **Registry API generic** thay ~25 method `open_x/close_x/toggle_x` copy-paste trong `state/modal_state.rs` (456 LOC → ~300 LOC, 79 call sites đổi tên method).
2. **Umbrella `components/modals/`** gom 8 modal component rải rác vào 1 thư mục (di chuyển verbatim, không restyle).

## Tiêu chí nghiệm thu

- **AC-01** Các phím tắt và menu mở đúng hộp thoại, giữ nguyên giao diện.
- **AC-02** Escape đóng hộp thoại và Ctrl+Enter không gửi request khi hộp thoại đang mở.
