# Mở biến từ ô nhập

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026111801`

## Mục tiêu ban đầu

Khi người dùng click vào một variable token (`{{var_name}}`) trong thanh URL (`request_bar.rs`) hoặc trong bất kỳ input hỗ trợ biến môi trường nào (`env_input.rs` - header, params, auth, multipart body...):
1. Tự động xác định môi trường chứa biến đó (ưu tiên Active Environment, rồi đến Globals, rồi đến các Custom Environment khác). Nếu biến chưa tồn tại, tự động thêm biến vào Active Environment (hoặc Globals nếu không có active env).
2. Mở Environment Modal và chọn đúng tab môi trường tương ứng (`selected_id`).
3. Tự động cuộn danh sách (`ScrollHandle::scroll_to_item`) đến hàng chứa variable được click.
4. Chuyển focus / trỏ chuột (`focus(window, cx)`) vào input của variable (ô `CURRENT VALUE`), đồng thời bôi đen toàn bộ giá trị (`select_all`) để người dùng có thể xem hoặc gõ giá trị mới ngay lập tức.
5. Highlight viền hàng của variable được chọn (`target_variable`) bằng màu primary để người dùng nhận diện trực quan ngay lập tức.

## Tiêu chí nghiệm thu

- **AC-01** Nhấp vào biến sẽ mở đúng môi trường, cuộn tới hàng tương ứng và chọn giá trị hiện tại.
- **AC-02** Biến chưa tồn tại được thêm vào môi trường đang dùng hoặc Globals nếu chưa chọn môi trường.
