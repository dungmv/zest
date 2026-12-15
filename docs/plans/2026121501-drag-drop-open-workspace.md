# Mở workspace bằng kéo thả thư mục

## Goal
Mở một thư mục từ Finder hoặc File Explorer trong cửa sổ Zest hiện tại.

## Context
Open Workspace tự khởi tạo thư mục chưa có workspace.yaml. Khi kéo thả,
người dùng cần xác nhận trước khi Zest ghi dữ liệu.

## Architectural Decisions
Nhận ExternalPaths ở AppView, dùng drag_over để hiển thị biểu tượng thư mục,
viền accent và “Drop folder to open workspace”. Dùng open_task của WorkspaceState
và WorkspaceSwitchRequested để chờ ghi các thay đổi trước khi chuyển.

## Step-by-Step Implementation Tasks
1. Thêm vùng thả toàn cửa sổ, độc lập với kéo thả nội bộ sidebar.
2. Kiểm tra một đường dẫn trên background executor, bỏ qua workspace hiện tại.
3. Mở ngay workspace hợp lệ. Nếu thiếu metadata, hiện đường dẫn và hai nút
   Cancel, Create & Open. Chỉ khởi tạo sau khi xác nhận.
4. Báo lỗi qua toast, giữ nguyên luồng Recents, watcher, Git và session.

## Risk Mitigation
Không tạo store trước khi xác nhận thư mục mới. Phân biệt thiếu metadata
với lỗi đọc. Hủy tác vụ kiểm tra cũ khi có yêu cầu mở mới.

## Verification Steps
Kiểm thử thư mục, file, nhiều đường dẫn, lỗi metadata, hủy, xác nhận, thao tác
thả và các thay đổi chờ ghi. Kiểm tra sidebar và giao diện sáng/tối trên
Windows, macOS. Chạy cargo fmt --check, cargo test và cargo clippy --all-targets -- -D warnings.
Baseline có ba lỗi kiểm thử git::clone trên Windows.
