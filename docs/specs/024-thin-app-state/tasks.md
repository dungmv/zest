# Công việc — Thu gọn state ứng dụng

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 **Tách quy tắc persistence và environment.** Chuyển `PersistenceCoordinator`, `PersistTarget` và logic áp dụng payload qua `WorkspaceStore` vào `core::storage`. Giữ thời gian debounce, vòng đời `Task` và tín hiệu flush ở app. Chuyển quy tắc gộp biến vào `core::env`, dùng chung thứ tự ưu tiên và first-wins với resolver hiện có. Cung cấp một đường đọc environment trong `core::storage` trả dữ liệu và cảnh báo secrets cùng nhau.
- [ ] T002 **Bảo vệ dữ liệu khi tác vụ hoàn thành.** Xử lý xóa ngoài app như conflict khi bản trong bộ nhớ đang dirty, trước khi watcher được tách khỏi state. Định danh từng lượt gửi để session chỉ áp dụng progress và kết quả khớp lượt hiện tại. Ghi response theo request ID vào cache và chỉ áp dụng lên inspector khi lựa chọn khớp. Dùng lại kiểm tra workspace generation, revision và lựa chọn hiện có ở persistence và Git.
- [ ] T003 **Đưa I/O workspace và collection qua service.** Dùng lại `WorkspaceStore` cho thao tác đĩa, chuyển phần duyệt cây, ánh xạ ID và tìm scope vào API thuần có thể kiểm thử trong core. Đưa mở/scan workspace, CRUD đĩa và đọc dữ liệu watcher vào service. Trả về kết quả có kiểu để entity áp dụng qua API của chính nó. Hợp nhất workspace metadata quanh `WorkspaceMeta` và một đường lưu, với tên thư mục làm giá trị dự phòng khi metadata chưa có tên.
- [ ] T004 **Chuyển phần trình bày về UI.** Đưa nhãn request về helper dùng chung của UI, tab theo protocol về composer/inspector, và ảnh GPUI, zoom, placeholder cùng projection định dạng về response inspector. Đặt projection và cache cây sidebar cùng component sidebar, cập nhật theo thay đổi dữ liệu hoặc bộ lọc. Đưa theme, network preferences, layout và trạng thái kiểm tra cập nhật về lớp settings hoặc service tương ứng. Các component tiếp tục dùng trạng thái chung khi cần đồng bộ giữa nhiều view.
- [ ] T005 **Thu hẹp API của state sau khi di chuyển.** Tìm các caller còn sửa trực tiếp `requests`, `pins`, lỗi parse, collapsed folders và metadata. Thay bằng API theo ý định như áp dụng thay đổi từ watcher, đổi thứ tự pins hoặc mở rộng folder. Các phép cập nhật phải tự duy trì dữ liệu, cache và revision liên quan. Đặt test cạnh module sở hữu hành vi.

## Đối chiếu tiêu chí

- [ ] T006 AC-01 — Entity GPUI giữ trạng thái, áp dụng thay đổi và phát sự kiện, còn service điều phối I/O.
- [ ] T007 AC-02 — Quy tắc dùng chung chuyển vào core và dữ liệu trình bày chỉ tồn tại trong giao diện liên quan.
