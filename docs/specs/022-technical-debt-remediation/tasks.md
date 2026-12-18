# Công việc — Khắc phục TD-501 đến TD-508

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Kết quả đã ghi trong [bảng TD-501 đến TD-508](plan.md#kết-quả).

## Triển khai

- [x] T001 TD-501 và TD-502. Cách ly executor, cache và phiên realtime, rồi kiểm tra workspace và revision khi áp dụng kết quả scan.
- [x] T002 TD-503. Hoàn tất snapshot đang chờ vào store cũ theo thứ tự revision trước khi chấp nhận chuyển workspace.
- [x] T003 TD-504. Giới hạn body HTTP, event SSE và hàng đợi realtime.
- [x] T004 TD-505 và TD-506. Truyền lỗi CRUD, thống nhất lưu pins và cắt cache theo biên ký tự.
- [x] T005 TD-507. Chuyển I/O watcher, tải environment và import sang background executor.
- [x] T006 TD-508. Tách form auth, bảng màu hoặc test theme, và nhóm các bộ test lớn theo chức năng.

## Đối chiếu tiêu chí

- [ ] T007 AC-01 — Chuyển workspace chờ ghi thay đổi, cách ly kết quả đến muộn và giữ dữ liệu khi ghi lỗi.
- [ ] T008 AC-02 — Giới hạn bộ nhớ áp dụng cho response và frame, cache không cắt giữa ký tự UTF-8.
