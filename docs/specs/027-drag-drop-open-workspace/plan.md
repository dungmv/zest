# Mở workspace bằng kéo thả thư mục

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026121501`

## Goal
Mở một thư mục từ Finder hoặc File Explorer trong cửa sổ Zest hiện tại.

## Context
Open Workspace tự khởi tạo thư mục chưa có workspace.yaml. Khi kéo thả,
người dùng cần xác nhận trước khi Zest ghi dữ liệu.

## Architectural Decisions
Nhận ExternalPaths ở AppView, dùng drag_over để hiển thị biểu tượng thư mục,
viền accent và “Drop folder to open workspace”. Dùng open_task của WorkspaceState
và WorkspaceSwitchRequested để chờ ghi các thay đổi trước khi chuyển.

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## Risk Mitigation
Không tạo store trước khi xác nhận thư mục mới. Phân biệt thiếu metadata
với lỗi đọc. Hủy tác vụ kiểm tra cũ khi có yêu cầu mở mới.

## Verification Steps
Kiểm thử thư mục, file, nhiều đường dẫn, lỗi metadata, hủy, xác nhận, thao tác
thả và các thay đổi chờ ghi. Kiểm tra sidebar và giao diện sáng/tối trên
Windows, macOS. Chạy cargo fmt --check, cargo test và cargo clippy --all-targets -- -D warnings.
Baseline có ba lỗi kiểm thử git::clone trên Windows.
