# Khắc phục TD-501 đến TD-508

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [001](../001-core-http-foundation/spec.md) · Kế hoạch gốc `2026112702`

## Mục tiêu ban đầu

Cách ly dữ liệu giữa các workspace, bảo toàn chỉnh sửa, giới hạn bộ nhớ khi nhận dữ liệu và giảm I/O trên luồng GPUI. Khắc phục lỗi lưu cache UTF-8 và chia các module lớn theo chức năng.

## Tiêu chí nghiệm thu

- **AC-01** Chuyển workspace chờ ghi thay đổi, cách ly kết quả đến muộn và giữ dữ liệu khi ghi lỗi.
- **AC-02** Giới hạn bộ nhớ áp dụng cho response và frame, cache không cắt giữa ký tự UTF-8.
