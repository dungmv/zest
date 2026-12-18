# Đối chiếu thiết kế — Git và cộng tác

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tổng hợp từ đặc tả nền khi chuyển đổi tài liệu.

## Tách dữ liệu công khai và riêng tư

[FsWorkspaceStore](../../../crates/core/src/storage/fs_store_ops.rs) loại giá trị của biến `secret: true` khỏi bản công khai, lưu map riêng theo tên môi trường rồi ghi YAML chung. Nếu ghi YAML lỗi, khôi phục bản bí mật trước đó hoặc xóa bản vừa tạo. Khi phát hiện file bí mật hỏng, thử đổi tên sang `<name>.yaml.bak` và trả lỗi. Kiểm tra `.gitignore` loại `.local/` và `*.loc`.

## Git chạy nền

- [GitState](../../../crates/app/src/state/git/) giữ trạng thái repository, nhánh, remote, lịch sử và lựa chọn diff. [GitService](../../../crates/app/src/services/git_service.rs) chuyển lệnh sang background executor qua `run_command` hoặc `run_sync_op` với cờ `loading` và `is_syncing`.
- [run_git_cmd](../../../crates/core/src/git/command.rs) mặc định chờ 30 giây. [Clone](../../../crates/core/src/git/clone/process.rs) có ngưỡng riêng 300 giây và cho phép hủy.
- Sidebar hủy bản ghi chờ trước khi gọi `discard_file` với `delete_untracked = false`. Git Changes truyền `true` khi người dùng chọn discard. Giữ kiểm tra đường dẫn và phân biệt file đã theo dõi, mới stage và chưa theo dõi trong [worktree.rs](../../../crates/core/src/git/worktree.rs).
- Watcher báo `FsEvent::GitChanged` khi metadata như index, HEAD hoặc refs thay đổi. Bỏ qua file lock, objects và logs để hạn chế cập nhật dư thừa.

Tài liệu liên quan — [023](../023-open-workspace-from-git/spec.md)

## Kiểm chứng

Chạy `cargo test -p zest-core git::` và `cargo test -p zest-core storage::`. Dùng repository tạm cho `test_git_operations_lifecycle`. Kiểm tra cả hai giá trị của `delete_untracked` và việc tách biến bí mật khi lưu, đọc lại môi trường.
