# Nội suy URL tại thời điểm sử dụng

## Mục tiêu

Dùng chung quy tắc nội suy URL cho Send, WebSocket Connect, gRPC Invoke, Fetch Schema và Copy as cURL. Giữ URL dạng `{{variable}}` trong editor và trong request lưu trên đĩa. Báo rõ tên biến còn thiếu trước khi mở kết nối.

## Bối cảnh

- [gRPC Fetch Schema](../../crates/app/src/services/runner_schema.rs#L8) chuyển `req.url` trực tiếp cho engine. Engine tạo channel ngay cả khi schema được lấy từ file `.proto`.
- [HTTP, SSE và GraphQL](../../crates/app/src/services/http_engine.rs#L122), [WebSocket](../../crates/app/src/services/ws_service.rs#L95) và [gRPC Invoke](../../crates/app/src/services/grpc_engine.rs#L154) đã dùng [`ResolvedRequest::from_item`](../../crates/core/src/transport/resolved.rs#L78). GraphQL Fetch Schema cũng dùng đường này.
- [Copy as cURL](../../crates/app/src/components/sidebar/request_node.rs#L299) truyền `None` cho environment. [Exporter](../../crates/core/src/curl/mod.rs#L349) còn mã hóa query params trước khi nội suy, nên placeholder trong params không được nhận diện.

## Quyết định kiến trúc

1. Giữ `ComposerInputs` và `RequestItem` lưu chuỗi người dùng nhập. Component nhập URL có thể gom phần chip, autocomplete, tooltip và preview. Preview lấy môi trường hiện tại để đánh dấu biến thiếu qua cơ chế event đang có. Việc gửi, lấy schema và sao chép dùng trực tiếp request trong collection, kể cả khi request đó không mở trong editor.
2. Tách phần chuẩn bị URL khỏi `ResolvedRequest::from_item` thành một hàm thuần trong `zest_core::transport`. Dùng lại `VariableInterpolator` với một snapshot môi trường cho mỗi thao tác. Request thực thi nhận URL đã chuẩn bị hoặc lỗi có cấu trúc về biến thiếu hay scheme sai. Dùng kiểu endpoint đã chuẩn bị ở ranh giới gọi gRPC reflection để tránh truyền nhầm URL gốc.
3. Nội suy URL gốc và từng tên/giá trị query param riêng. Mã hóa query params sau khi đã có giá trị. Giữ quy tắc hiện tại với params bị tắt, thứ tự, key trùng, query nằm sẵn trong URL và API key đặt trong query. Giữ `ws://`, `wss://`, `grpc://`, `grpcs://` và hành vi mặc định hiện có khi thiếu scheme. Với WebSocket, báo rõ yêu cầu `ws://` hoặc `wss://` trước handshake nếu kết quả không có scheme WebSocket.
4. Đọc `effective_environment()` lúc thao tác bắt đầu, trong đó môi trường đang chọn ưu tiên hơn globals. Với các luồng chạy pre-request script, chuẩn bị URL sau fake variables và sau khi hợp nhất thay đổi môi trường từ script. Với Copy as cURL, nội suy từ snapshot tại lúc copy và giữ thao tác đồng bộ, không chạy script. Bản xem trước dùng kết quả đánh dấu biến, giữ nguyên template và không sinh giá trị ngẫu nhiên trong lúc gõ.

## Các bước triển khai

1. Tách logic URL từ `ResolvedRequest::from_item`, giữ các caller hiện tại đi qua hàm chung. Dùng kết quả từ `VariableInterpolator` để trả lỗi chứa tên các biến chưa resolve cho URL và query params sẽ được gửi. Hạn chế thay đổi hành vi của nội suy headers và body trong đợt này.
2. Trong gRPC Fetch Schema, dispatch theo nguồn schema trước khi chuẩn bị kết nối. Chế độ Reflection nhận request và snapshot môi trường, chạy bước chuẩn bị trước request giống luồng GraphQL Fetch Schema rồi dùng URL đã nội suy để tạo channel. Các thay đổi từ script phục vụ lần fetch đó, theo cách GraphQL Fetch Schema hiện dùng. Chế độ `.proto file` biên dịch file cục bộ và báo thiếu đường dẫn nếu chưa chọn file. gRPC Invoke vẫn cần endpoint khi thực hiện RPC dù schema lấy từ file.
3. Dùng endpoint đã nội suy làm phần định danh nguồn Reflection khi tra cache schema. Định danh nguồn `.proto` dựa trên file. Kiểm tra đổi môi trường trong lúc fetch hoặc trước khi invoke để tránh gắn hay dùng schema của endpoint khác. Dùng cơ chế cập nhật session qua event hiện có nếu cần làm mới picker.
4. Cấp snapshot môi trường cho action Copy as cURL ở sidebar. Cho exporter dùng chung bước URL và mã hóa query, giữ nguyên escaping theo shell và lấy lỗi ở cấp action. Kiểm tra riêng hành vi đối với thông tin xác thực vì exporter hiện cũng dùng interpolator cho headers, auth và body. Giới hạn thay đổi ở URL và query params nếu chưa có quyết định về việc đưa các giá trị đó vào clipboard.

## Giảm rủi ro

- Giữ snapshot request và môi trường theo từng thao tác. Không ghi URL đã nội suy hoặc giá trị tạm từ script vào YAML hay editor. Thông báo lỗi biến thiếu dùng tên biến. Tránh đưa URL đã nội suy vào thông báo lỗi nếu URL có dữ liệu nhạy cảm.
- Giữ mặc định giao thức, semantics query và API hiện tại của các caller ngoài transport. Kiểm thử riêng khi biến đại diện cho toàn bộ URL có query, khi query có `+`, `&`, `%` hoặc khoảng trắng, và khi giá trị env vừa đổi.
- gRPC Reflection sẽ chạy pre-request script như GraphQL Fetch Schema. Kiểm thử rằng chế độ file `.proto` đi trực tiếp vào loader và bỏ qua script cùng chuẩn bị mạng.

## Xác minh

- Dùng regression test cho URL nguyên văn, biến chiếm toàn bộ URL, biến trong host/path/query, fallback globals, môi trường đang chọn ghi đè globals, biến thiếu và scheme không hợp lệ. Kiểm tra query được mã hóa đúng một lần và báo thiếu chỉ với params sẽ gửi.
- Kiểm thử gRPC Fetch Schema bằng hai endpoint giả lập trả hai schema khác nhau. Đổi môi trường mà giữ nguyên template, kiểm tra endpoint và schema tương ứng. Kiểm thử một file `.proto` hợp lệ với URL rỗng hoặc còn biến.
- Kiểm thử Copy as cURL trên request không mở trong editor. Kiểm tra biến trong URL và query cùng được giải quyết từ môi trường đang chọn và nội dung request lưu vẫn chứa template.
- Chạy `cargo fmt --check`, `cargo test` và `cargo clippy --all-targets -- -D warnings` cùng thay đổi triển khai.
