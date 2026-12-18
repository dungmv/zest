# Truy vấn JSONPath

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [007](../007-developer-tools-codegen-diff-docs/spec.md) · Kế hoạch gốc `2026111901`

## Mục tiêu ban đầu

Add a **JSONPath query bar** to the response Body tab toolbar: typing
`$.data.items[*].id` filters the JSON response view down to the matched nodes
(Postman-style replace-view UX), with an inline match-count / error hint.

## Tiêu chí nghiệm thu

- **AC-01** Nhập biểu thức hợp lệ trong Body để xem các nút khớp và số lượng kết quả.
- **AC-02** Biểu thức không hợp lệ hiển thị lỗi ngay tại thanh truy vấn.
