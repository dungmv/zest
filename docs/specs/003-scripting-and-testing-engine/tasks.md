# Kiểm tra — Scripting và kiểm thử

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Các mục này dùng để đối chiếu khi thay đổi tính năng. Ô trống không phản ánh trạng thái triển khai.

- [ ] T001 Đặt biến trong script rồi kiểm tra giá trị ở request tiếp theo.
- [ ] T002 Chạy assertion thất bại và kiểm tra kết quả trong inspector.

---

<a id="zest-cli"></a>

## Zest CLI — Kiểm thử tự động và AI agent (dự thảo)

[Đặc tả](spec.md#zest-cli) · [Kế hoạch](plan.md#zest-cli) · [Công việc](tasks.md#zest-cli)

Chưa triển khai CLI. Đường dẫn tính từ `crates/`. Mỗi mục gồm triển khai và kiểm tra theo kịch bản tương ứng.

### Triển khai

- [ ] T003 [AC-10] Tách pipeline dùng chung khỏi adapter GPUI trong `runner/src/lib.rs`.
- [ ] T004 [AC-06] Tách lập kế hoạch tĩnh khỏi thực thi trong `runner/src/planner.rs` (sau T003).
- [ ] T005 [AC-02] Kiểm tra số assertion và phạm vi rỗng trong `runner/src/checks.rs` (sau T004).
- [ ] T006 [AC-03] Validate dữ liệu trước khi chạy trong `runner/src/dataset.rs` (sau T005).
- [ ] T007 [AC-01] Cô lập iteration và giữ thứ tự kết quả trong `runner/src/scheduler.rs` (sau T006).
- [ ] T008 [AC-04] Xử lý lỗi và hủy worker trong `runner/src/scheduler.rs` (sau T007).
- [ ] T009 [AC-05] Lọc dữ liệu trước khi xuất báo cáo trong `cli/src/reporters/mod.rs` (sau T008).
- [ ] T010 [AC-11] Triển khai schema và patch có điều kiện trong `cli/src/test_apply.rs` (sau T009).
- [ ] T011 [AC-07] Kiểm tra đường dẫn và revision dưới khóa trong `cli/src/test_apply.rs` (sau T010).
- [ ] T012 [AC-12] Cung cấp skill và giao thức JSON cho agent trong `cli/src/agent.rs` (sau T011).
- [ ] T013 [AC-08] Tính dependency và fallback Git trong `runner/src/selection.rs` (sau T012).
- [ ] T014 [AC-09] Thêm snapshot và contract cục bộ trong `runner/src/checks.rs` (sau T013).

### Kiểm chứng

- [ ] T015 Chạy `cargo fmt --check`, `cargo test` và `cargo clippy --all-targets -- -D warnings` sau khi triển khai T003–T014.

| Tiêu chí | Kịch bản | Kết quả thực tế | Phần còn thiếu |
|---|---|---|---|
| AC-01 | Checkout mẫu, hai hàng, hai worker. Chạy hai worker. | Chưa chạy | Cần triển khai và xác nhận AC-01. |
| AC-02 | Script không đăng ký test hoặc tag không khớp. Chạy không có --allow-empty. | Chưa chạy | Cần triển khai và xác nhận AC-02. |
| AC-03 | Hàng sau sai schema. Chạy suite. | Chưa chạy | Cần triển khai và xác nhận AC-03. |
| AC-04 | Hỏng setup, fail-fast, Ctrl+C. Dừng sau lỗi rồi thử hủy ở lần chạy tiếp. | Chưa chạy | Cần triển khai và xác nhận AC-04. |
| AC-05 | Console, JSON, JUnit, HTML. Xuất bốn định dạng với secret giả. | Chưa chạy | Cần triển khai và xác nhận AC-05. |
| AC-06 | Preview và run. Đếm lượt gọi mạng và so hash trước và sau run. | Chưa chạy | Cần triển khai và xác nhận AC-06. |
| AC-07 | Patch sai ở op cuối, revision cũ, symlink ra ngoài. Áp dụng từng patch. | Chưa chạy | Cần triển khai và xác nhận AC-07. |
| AC-08 | Git thiếu base, thay folder auth, đổi dataset. Xem kế hoạch Git cho từng trường hợp. | Chưa chạy | Cần triển khai và xác nhận AC-08. |
| AC-09 | Snapshot thay field, contract thiếu required. Chạy suite hồi quy. | Chưa chạy | Cần triển khai và xác nhận AC-09. |
| AC-10 | Desktop và CLI cùng fixture. Đối chiếu fixture loopback. | Chưa chạy | Cần triển khai và xác nhận AC-10. |
| AC-11 | Agent có revision đúng. Preview rồi áp dụng add_check qua stdin. | Chưa chạy | Cần triển khai và xác nhận AC-11. |
| AC-12 | Checkout mới có một hàng trượt. Đọc schema, cài skill và chạy lại hàng lỗi với --json. | Chưa chạy | Cần triển khai và xác nhận AC-12. |
