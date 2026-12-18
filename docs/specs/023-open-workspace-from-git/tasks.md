# Công việc — Mở workspace từ Git

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 Thêm lệnh clone có thể hủy, kiểm tra URL, metadata và thư mục đích.
- [ ] T002 Thêm hộp thoại, bộ chọn thư mục, trạng thái tiến trình và lỗi có thể thử lại.
- [ ] T003 Kết nối kết quả clone với luồng chuyển workspace và cập nhật trạng thái trong đặc tả.
- [ ] T004 Kiểm tra các trường hợp bản clone hợp lệ, metadata lỗi, đích có dữ liệu và hủy.

## Đối chiếu tiêu chí

- [ ] T005 AC-01 — Clone qua HTTPS hoặc SSH và mở bản cục bộ khi metadata ở thư mục gốc hợp lệ.
- [ ] T006 AC-02 — Nếu metadata lỗi, không chuyển workspace và cho phép người dùng thử lại.
