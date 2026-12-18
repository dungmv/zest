# Open Recent cho workspace

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026120901`

## Mục tiêu

Rút gọn menu bánh răng ở title bar và đưa lịch sử workspace vào một bảng tìm kiếm theo phong cách Command Palette. Mỗi workspace có thao tác gỡ khỏi lịch sử riêng.

## Bối cảnh

Menu bánh răng đang hiển thị trực tiếp đường dẫn từng workspace và có mục Clear Recents. `WorkspaceState` giữ tối đa 10 mục mở gần nhất. Cấu hình lưu lịch sử và workspace khôi phục khi khởi động ở hai trường riêng.

## Quyết định kiến trúc

- Đăng ký `ModalKind::RecentWorkspaces` và dùng modal chung. Trạng thái tìm kiếm, hàng đang chọn và vị trí cuộn chỉ tồn tại trong lần mở bảng hiện tại.
- Dùng lịch sử hiện có theo thứ tự được lưu, lọc theo tên thư mục hoặc đường dẫn, và lưu thao tác gỡ bằng hàng đợi ghi settings của ứng dụng.
- Dùng lại luồng chuyển workspace và kiểm tra đường dẫn cũ trên luồng nền. Khôi phục phiên khởi động giữ nguyên lịch sử đã lưu.

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## Giảm thiểu rủi ro

- Tách vùng bấm mở workspace và gỡ lịch sử. Chọn workspace đang dùng chỉ đóng bảng.
- Kiểm tra sự tồn tại của `workspace.yaml` khi mở từ lịch sử để tránh khởi tạo lại workspace đã bị di chuyển hoặc xóa. Hiện lỗi và giữ mục để người dùng tự gỡ.
- Giữ định dạng settings và giới hạn 10 mục.

## Kiểm chứng

- Kiểm tra luồng mở bảng, tiêu điểm, bàn phím, đường dẫn dài, tên trùng, hai trạng thái trống và gỡ mục khi đang lọc.
- Kiểm tra khôi phục phiên sau khi gỡ workspace hiện tại, mở lại chủ động và mở một đường dẫn không còn workspace.
- Chạy `cargo fmt --check`, `cargo test` và `cargo clippy --all-targets -- -D warnings`. Baseline có ba test Git clone thất bại trong `zest-core` trên môi trường hiện tại.
