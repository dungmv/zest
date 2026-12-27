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

---

<a id="zest-cli"></a>

## Zest CLI — Kiểm thử tự động và AI agent (dự thảo)

[Đặc tả](spec.md#zest-cli) · [Kế hoạch](plan.md#zest-cli) · [Công việc](tasks.md#zest-cli)

### Goal

Cung cấp binary độc lập để CI chạy suite trong Git và agent cập nhật test có kiểm soát. Hợp đồng chi tiết nằm tại [đặc tả CLI](spec.md#zest-cli). Các mốc tương ứng [Phase 6](../../roadmap.md#phase-6).

### Context

Runner hiện hữu ở `crates/app/src/services/runner.rs` phụ thuộc entity GPUI. Core đã có YAML, interpolation, HTTP và QuickJS. CLI cần dùng được trong checkout sạch, không dựa vào state desktop hoặc cung cấp lệnh gửi HTTP tùy ý.

### Architectural Decisions

- Tách thư viện `zest-runner` dùng chung, giữ CLI và GPUI ở hai adapter riêng.
- Lưu suite trong `tests/`, tham chiếu file collection hiện có. Giữ schema YAML nghiêm ngặt.
- Chỉ cho agent sửa suite bằng patch có revision. Mọi lần chạy dùng state tạm thời.
- Định nghĩa JSON và exit code có version trước khi thêm tích hợp CI.

### Step-by-Step Implementation Tasks

1. [ ] Tạo fixture loopback. Tách pipeline dùng chung, thêm các crate và CLI validate, dry-run, run, check và JSON v1.
2. [ ] Thêm dataset, scheduler có giới hạn, lọc tag, secret mapping và reporter. Đối chiếu GUI với CLI.
3. [ ] Xuất schema, triển khai suite list/show, test apply, skill agent và kiểm thử xung đột.
4. [ ] Lập đồ thị dependency Git, fallback toàn phạm vi, snapshot có danh sách field và quy trình review.
5. [ ] Thêm kiểm tra OpenAPI cục bộ và lỗi có JSON Pointer.
6. [ ] Kiểm tra tương thích v1, đóng gói ba nền tảng và công bố ví dụ CI.

### Risk Mitigation

- Triệt tiêu nguy cơ CI xanh giả bằng cách chặn suite rỗng và test thiếu assertion.
- Cô lập state, không ghi lại secrets, lọc mọi artifact, không cấp credential cho PR chưa tin cậy.
- Giữ nguyên input khi preview hoặc patch xung đột. Khi Git không đủ dữ kiện, chạy toàn bộ phạm vi đã chọn.

### Verification Steps

- Chạy ma trận nghiệm thu của Zest CLI, gồm fixture sai expected, hỏng setup, timeout, cancel và patch cạnh tranh.
- Kiểm tra JSON Schema, XML, đầu ra không lộ secret, checksum input trước và sau run.
- Chạy `cargo fmt --check`, `cargo test` và `cargo clippy --all-targets -- -D warnings`. Kiểm tra cây phụ thuộc CLI không có GPUI.

### Phương pháp kiểm chứng

Các đường dẫn dự kiến tính từ `crates/`. Dùng fixture loopback, golden JSON, parser XML và smoke test trên Linux, macOS, Windows.

| Tiêu chí | Module | Kiểm tra | Kỳ vọng |
|---|---|---|---|
| AC-01 | `runner/src/scheduler.rs` | Chạy hai worker | Hai lần login độc lập, 201 và 422 đều pass, thứ tự report ổn định. |
| AC-02 | `runner/src/checks.rs` | Chạy không có --allow-empty | Không trả 0 ngầm. Phân biệt `NO_ASSERTIONS` và `EMPTY_SELECTION`. |
| AC-03 | `runner/src/dataset.rs` | Chạy suite | Không step nào bắt đầu, lỗi trỏ đúng hàng và cột. |
| AC-04 | `runner/src/scheduler.rs` | Dừng sau lỗi rồi thử hủy ở lần chạy tiếp | Có lý do cho mọi step bị bỏ qua, không mất lỗi ban đầu. |
| AC-05 | `cli/src/reporters/mod.rs` | Xuất bốn định dạng với secret giả | Cùng số lượng step và kết quả. Secret giả không xuất hiện trong bất kỳ output nào. |
| AC-06 | `runner/src/planner.rs` | Đếm lượt gọi mạng và so hash trước và sau run | Preview không mở mạng hoặc chạy script. Run chỉ ghi artifact đã yêu cầu, hash input không đổi. |
| AC-07 | `cli/src/test_apply.rs` | Áp dụng từng patch | Không ghi một phần, không mất chỉnh sửa khác, lỗi có mã xác định. |
| AC-08 | `runner/src/selection.rs` | Xem kế hoạch Git cho từng trường hợp | Fallback có giải thích hoặc chọn đủ suite bị ảnh hưởng. |
| AC-09 | `runner/src/checks.rs` | Chạy suite hồi quy | Mã 1, đúng pointer, baseline không đổi. |
| AC-10 | `runner/src/lib.rs` | Đối chiếu fixture loopback | Cùng thứ tự logic, assertion, biến và kết quả sau khi bỏ timing. |
| AC-11 | `cli/src/test_apply.rs` | Preview rồi áp dụng add_check qua stdin | Preview không ghi, apply chỉ đổi một suite và trả revision mới. |
| AC-12 | `cli/src/agent.rs` | Đọc schema, cài skill và chạy lại hàng lỗi với --json | Skill không ghi đè nội dung khác. Stdout là JSON v1 chỉ đúng hàng và check. |
