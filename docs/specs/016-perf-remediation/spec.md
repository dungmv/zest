# Hiệu năng và độ phản hồi

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [001](../001-core-http-foundation/spec.md) · Kế hoạch gốc `2026112202`

## Mục tiêu ban đầu

Khắc phục toàn bộ 14 findings hiệu năng đã xác minh, chia 4 phase theo độ ưu tiên:

- **P0 — Ngăn hang/freeze cảm nhận được** (script treo vĩnh viễn, disk I/O trên UI thread khi nhận response, format body không cap)
- **P1 — Hot path tương tác** (streaming O(n²), command palette O(R×depth×F)/keystroke, startup/rescan trên main thread)
- **P2 — Clone sâu per-frame** (dọn dần, mechanical)
- **P3 — Vệ sinh** (doc drift, ghi nhận debt còn lại)

Nguyên tắc xuyên suốt: không phá các quyết định kiến trúc hiện có (SL-002..006, PERF-006, PersistenceCoordinator, dual-channel events), không restyle UI (tham chiếu [[refactor-must-not-restyle-ui]]).

## Tiêu chí nghiệm thu

- **AC-01** Script chạy vô hạn bị ngắt và xử lý response lớn không chặn luồng giao diện.
- **AC-02** Chi phí cập nhật nhật ký streaming không tăng theo bình phương số frame.
