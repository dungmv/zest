# Đối chiếu thiết kế — Công cụ phát triển

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tổng hợp từ đặc tả nền khi chuyển đổi tài liệu.

## Phạm vi kỹ thuật

Đối chiếu phạm vi biến động, truy vấn JSONPath và tài liệu API. Giữ nguyên các mục đã loại khỏi phạm vi.

Tài liệu liên quan — [012](../012-jsonpath-response-query-bar/spec.md)

## Biến động

Dùng `FAKE_VAR_CATALOG` trong [fake_vars.rs](../../../crates/core/src/scripting/fake_vars.rs) cho gợi ý. Khi bổ sung một tên, cập nhật cả `generate_fake_var_value` và test tương ứng. `resolve_fake_vars_in_request` xử lý URL, params, header, auth và các kiểu body hỗ trợ. Bỏ qua chuỗi không có `{{$` để tránh cấp phát. Kiểm tra bằng `cargo test -p zest-core scripting::fake_vars`.

## Kiểm chứng

Thực hiện [các tình huống kiểm tra](tasks.md) theo phạm vi đã triển khai. Ghi chênh lệch giữa đề xuất và kết quả thực tế trước khi sửa mã.
