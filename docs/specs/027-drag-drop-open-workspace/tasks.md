# Công việc — Mở workspace bằng kéo thả

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 Thêm vùng thả toàn cửa sổ, độc lập với kéo thả nội bộ sidebar.
- [ ] T002 Kiểm tra một đường dẫn trên background executor, bỏ qua workspace hiện tại.
- [ ] T003 Mở ngay workspace hợp lệ. Nếu thiếu metadata, hiện đường dẫn và hai nút
   Cancel, Create & Open. Chỉ khởi tạo sau khi xác nhận.
- [ ] T004 Báo lỗi qua toast, giữ nguyên luồng Recents, watcher, Git và session.

## Đối chiếu tiêu chí

- [ ] T005 AC-01 — Thả một thư mục có metadata hợp lệ sẽ mở workspace trong cửa sổ hiện tại sau khi ghi xong thay đổi.
- [ ] T006 AC-02 — Thư mục thiếu metadata chỉ được khởi tạo sau khi chọn Create & Open. Cancel không ghi dữ liệu.
