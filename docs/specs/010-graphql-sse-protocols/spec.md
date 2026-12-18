# GraphQL và SSE

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [004](../004-protocols-graphql-websocket-grpc/spec.md) · Kế hoạch gốc `2026111501`

## Mục tiêu ban đầu

Hoàn tất bộ 4 giao thức của Zest: thêm **GraphQL** (POST JSON + introspection schema + deep autocomplete theo type-context) và **SSE** (Server-Sent Events streaming với frame log hợp nhất), theo đúng kiến trúc send pipeline hợp nhất đã dùng cho WebSocket/gRPC.

## Tiêu chí nghiệm thu

- **AC-01** Gửi truy vấn GraphQL bằng POST JSON và dùng schema để gợi ý trường theo kiểu dữ liệu.
- **AC-02** Khi nhận luồng SSE, từng sự kiện xuất hiện theo thứ tự trong nhật ký frame.
