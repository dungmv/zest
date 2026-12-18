# Tổ chức lại module modal

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026112201`

## Mục tiêu ban đầu

Cải tiến package `crates/app/src/modals/` sau đợt audit 2026-11-22: dọn dead code, giảm
boilerplate lặp, tuân thủ ngưỡng 650 LOC, tách service khỏi state, và chuẩn hóa checklist
khi thêm modal mới. Không thay đổi behavior hay restyle UI.

## Tiêu chí nghiệm thu

- **AC-01** Mở và đóng các hộp thoại hiện có không làm thay đổi giao diện hoặc hành vi.
- **AC-02** Router chỉ lấy dữ liệu cần thiết cho hộp thoại đang hiển thị.
