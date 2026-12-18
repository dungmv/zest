# Mở workspace từ Git repository

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [006](../006-git-sync-and-collaboration/spec.md) · Kế hoạch gốc `2026112801`

## Goal

Cho phép clone workspace Zest từ URL Git qua HTTPS hoặc SSH, kiểm tra metadata rồi mở bản clone cục bộ trong app.

## Context

[Đặc tả Git](../006-git-sync-and-collaboration/spec.md#4-mở-workspace-từ-git-repository) yêu cầu `workspace.yaml` hợp lệ ở gốc repo. Luồng mở thư mục hiện tại có thể khởi tạo metadata khi tệp này vắng mặt. Luồng Git cần kiểm tra trước khi chuyển workspace.

## Architectural Decisions

- Dùng modal trong registry GPUI, đặt lệnh cạnh **Open Workspace…**. Người dùng chọn hoặc nhập đường dẫn đích.
- `GitService` điều phối tác vụ nền. Core chạy Git, theo dõi timeout và yêu cầu hủy, kiểm tra metadata trong thư mục tạm cạnh đích rồi đưa bản clone vào vị trí cuối.
- Phát `WorkspaceSwitchRequested` cho bản clone đã xác thực để dùng chung hàng rào flush của `PersistenceCoordinator`, file watcher, Git state và danh sách workspace gần đây.

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## Risk Mitigation

- Chỉ dọn thư mục tạm của tác vụ. Kiểm tra lại đích trước khi đặt bản clone và chỉ chấp nhận hủy trước khi bắt đầu bước này.
- Dùng đối số Git tách biệt và giới hạn giao thức. Hiển thị lỗi đã phân loại để tránh đưa credential hoặc đầu ra thô của Git vào UI.
- Chỉ chấp nhận metadata là tệp thường. Kiểm tra symlink và dữ liệu `.local/` trong bản checkout trước khi giao cho tầng lưu trữ.

## Verification Steps

- Chạy các test hồi quy của luồng clone qua Git và các test toàn workspace với `cargo test`.
- Chạy `cargo fmt --check` và `cargo clippy --all-targets -- -D warnings`.
- Kiểm tra từ menu workspace đến hộp thoại, hoàn tất clone và mở lại từ danh sách gần đây khi có môi trường kiểm tra UI.
