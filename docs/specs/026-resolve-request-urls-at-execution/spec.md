# Nội suy URL khi sử dụng

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [001](../001-core-http-foundation/spec.md) · Kế hoạch gốc `2026121001`

## Mục tiêu ban đầu

Dùng chung quy tắc nội suy URL cho Send, WebSocket Connect, gRPC Invoke, Fetch Schema và Copy as cURL. Giữ URL dạng `{{variable}}` trong editor và trong request lưu trên đĩa. Báo rõ tên biến còn thiếu trước khi mở kết nối.

Khi sao chép cURL, biến trong header và body vẫn giữ dạng mẫu. Ví dụ, giá trị `Bearer {{token}}` trong header không được thay bằng token của môi trường.

## Tiêu chí nghiệm thu

- **AC-01** Send, Connect, Invoke, Fetch Schema và Copy as cURL dùng URL đã nội suy nhưng giữ nguyên mẫu trong editor và file.
- **AC-02** Nếu thiếu biến, báo tên biến trước khi kết nối.
