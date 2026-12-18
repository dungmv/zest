# Công việc — Nội suy URL khi sử dụng

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 Tách logic URL từ `ResolvedRequest::from_item`, giữ các caller hiện tại đi qua hàm chung. Dùng kết quả từ `VariableInterpolator` để trả lỗi chứa tên các biến chưa resolve cho URL và query params sẽ được gửi. Hạn chế thay đổi hành vi của nội suy headers và body trong đợt này.
- [ ] T002 Trong gRPC Fetch Schema, dispatch theo nguồn schema trước khi chuẩn bị kết nối. Chế độ Reflection nhận request và snapshot môi trường, chạy bước chuẩn bị trước request giống luồng GraphQL Fetch Schema rồi dùng URL đã nội suy để tạo channel. Các thay đổi từ script phục vụ lần fetch đó, theo cách GraphQL Fetch Schema hiện dùng. Chế độ `.proto file` biên dịch file cục bộ và báo thiếu đường dẫn nếu chưa chọn file. gRPC Invoke vẫn cần endpoint khi thực hiện RPC dù schema lấy từ file.
- [ ] T003 Dùng endpoint đã nội suy làm phần định danh nguồn Reflection khi tra cache schema. Định danh nguồn `.proto` dựa trên file. Kiểm tra đổi môi trường trong lúc fetch hoặc trước khi invoke để tránh gắn hay dùng schema của endpoint khác. Dùng cơ chế cập nhật session qua event hiện có nếu cần làm mới picker.
- [ ] T004 Cấp snapshot môi trường cho action Copy as cURL ở sidebar. Cho exporter dùng chung bước URL và mã hóa query, giữ nguyên escaping theo shell và lấy lỗi ở cấp action. Kiểm tra riêng hành vi đối với thông tin xác thực vì exporter hiện cũng dùng interpolator cho headers, auth và body. Giới hạn thay đổi ở URL và query params nếu chưa có quyết định về việc đưa các giá trị đó vào clipboard.

## Đối chiếu tiêu chí

- [ ] T005 AC-01 — Send, Connect, Invoke, Fetch Schema và Copy as cURL dùng URL đã nội suy nhưng giữ nguyên mẫu trong editor và file.
- [ ] T006 AC-02 — Nếu thiếu biến, báo tên biến trước khi kết nối.
