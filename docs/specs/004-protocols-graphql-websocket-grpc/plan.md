# Đối chiếu thiết kế — Giao thức mạng

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tổng hợp từ đặc tả nền khi chuyển đổi tài liệu.

## Điều phối chung cho các giao thức

1. [Runner::send_current_request](../../../crates/app/src/services/runner.rs) gọi `gather_send_context` để đọc request, hợp nhất [header và auth](../005-advanced-auth-and-inheritance/plan.md), áp dụng cấu hình mạng và lấy snapshot môi trường. Giữ bước này chỉ đọc.
2. Trước `begin_send`, bỏ qua WebSocket đã kết nối, kiểm tra GraphQL bằng `to_graphql_http_item` và xóa frame cũ khi bắt đầu SSE. GraphQL không hợp lệ không được bật trạng thái gửi.
3. `begin_send` tạo mã lượt gửi và kênh hủy `oneshot`. Runner gọi `HttpEngine::execute` cho HTTP, GraphQL và SSE, `WsService::connect` cho WebSocket hoặc `GrpcEngine::invoke` cho gRPC. Các engine chạy độc lập với UI. Xem [thứ tự chuẩn bị biến](../026-resolve-request-urls-at-execution/plan.md).
4. Mỗi engine trả về kênh Tokio `mpsc` giới hạn bởi `REALTIME_QUEUE_CAPACITY`. Dùng [SendEvent](../../../crates/app/src/services/send_event.rs) chung ở ranh giới với Runner. `Started` mang log và thay đổi môi trường, `Progress` báo tiến độ, `Frame` mang `TransportFrame`. `HttpSuccess` chuyển `Arc<HttpResponseRecord>` và `Box<PostResponseOutput>`. WebSocket báo handshake, gRPC báo kết quả gọi. Giữ kiểu riêng của từng giao thức bên trong transport.
5. `spawn_send_pump` đọc sự kiện trên GPUI. Kiểm tra store gốc và quyền sở hữu lượt gửi hoặc phiên WebSocket trước khi cập nhật session, môi trường và response. Không để sự kiện kết thúc vượt qua frame đang chờ. Đặt logic dùng chung như `ResolvedRequest`, `RequestError` và frame trong `zest_core::transport`.

Tài liệu liên quan — [010](../010-graphql-sse-protocols/spec.md)

## Kiểm chứng

Chạy `cargo test -p zest services::`. Ba trường hợp hồi quy cần giữ là `cancelled_attempt_cannot_finish_a_retry_or_publish_to_another_request`, `late_http_result_cannot_mutate_a_different_workspace` và `sse_delivers_all_frames_and_terminal_event_after_backpressure`.
