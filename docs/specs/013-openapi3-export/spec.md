# Xuất OpenAPI 3.0

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [002](../002-import-export-compatibility/spec.md) · Kế hoạch gốc `2026112001`

## Mục tiêu ban đầu

Implement roadmap Phase 5 item 4 ("Export đa định dạng") with a **reduced scope agreed with the user (2026-11-20)**:
export a Zest workspace to **OpenAPI 3.0 (YAML / JSON)** only. Postman v2.1 and Bruno export are removed from
the plan. Entry point: workspace switcher dropdown menu → "Export OpenAPI..." → format-choice modal → save dialog.

## Phạm vi và cảnh báo

- Xuất toàn workspace hoặc cây thư mục đã chọn. Áp dụng header và xác thực kế thừa. Với cấu hình Auth, chỉ xuất mô tả cơ chế Bearer, Basic và API key, bỏ giá trị thông tin đăng nhập. Quy tắc này không bảo đảm lọc dữ liệu nhạy cảm nhập trực tiếp trong header, URL hoặc ví dụ.
- GraphQL hợp lệ trở thành POST JSON. SSE có `Accept: text/event-stream`. Bỏ qua WebSocket và gRPC kèm cảnh báo.
- Với hai operation cùng đường dẫn và phương thức, giữ định nghĩa đầu và cảnh báo về bản bị bỏ qua.

## Tiêu chí nghiệm thu

- **AC-01** Người dùng có thể xuất workspace thành tài liệu OpenAPI 3.0 dạng YAML hoặc JSON.
- **AC-02** Hộp thoại xuất chỉ cung cấp định dạng thuộc phạm vi OpenAPI đã chọn.
