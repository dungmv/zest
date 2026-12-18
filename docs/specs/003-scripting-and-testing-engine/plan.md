# Đối chiếu thiết kế — Scripting và kiểm thử

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tổng hợp từ đặc tả nền khi chuyển đổi tài liệu.

## Cô lập QuickJS và trao đổi dữ liệu

- [sandbox.rs](../../../crates/core/src/scripting/sandbox.rs) tạo `Runtime` và `Context` riêng cho mỗi lượt đánh giá bằng `rquickjs`. `configure_runtime` đặt giới hạn 256 MiB, stack 1 MiB và deadline 30 giây. Interrupt handler kiểm tra deadline và cờ `ScriptCancel` nếu caller cung cấp. Không chia sẻ context qua các lần gửi.
- [sandbox_bindings.rs](../../../crates/core/src/scripting/sandbox_bindings.rs) dựng các đối tượng JavaScript. Hai bản đồ environment và variables lấy giá trị đầu tiên khi trùng khóa. Chỉ environment ghi thay đổi vào `env_mutations`, dùng `None` cho thao tác unset. Lỗi script chưa được xử lý được ghi vào Console.
- [api.rs](../../../crates/core/src/scripting/api.rs) định nghĩa context và output. Trên Tokio, `run_pre_request_stage` xử lý biến động rồi chạy script. Hợp nhất thay đổi môi trường trước khi phân giải request. `apply_pre_script_mutations` áp dụng header và body vào bản gửi. Không sửa mẫu lưu trên đĩa.
- Với HTTP, `HttpEngine` chạy script sau phản hồi trên body đã giới hạn. [Runner](../004-protocols-graphql-websocket-grpc/plan.md) nhận thay đổi trước khi gửi qua `SendEvent::Started` và kết quả sau phản hồi qua `HttpSuccess`. Cập nhật UI qua sự kiện GPUI.

Tài liệu liên quan — [Ghi chú Phase 1](../../archive/phase1-implementation-notes.md)

## Kiểm chứng

Chạy `cargo test -p zest-core scripting::`. Đối chiếu `test_pre_request_env_and_headers`, `test_post_response_test_assertions_and_chaining`, `test_post_response_failing_assertion`, `test_console_logging_levels` và `test_crypto_utilities`. Kiểm tra biên sandbox qua `test_cancel_flag_interrupts_script`, `test_eval_timeout_interrupts_infinite_loop` và `test_memory_limit_aborts_allocation_bomb`.
