# Đối chiếu thiết kế — HTTP và lưu trữ

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tổng hợp từ đặc tả nền khi chuyển đổi tài liệu.

## Thực thi HTTP và quản lý kết nối

- `HttpEngine::execute` chạy trên `global_tokio_runtime()` dùng chung. Giữ tác vụ mạng và QuickJS ngoài GPUI. Khi cần một kết quả từ Tokio, dùng `oneshot` rồi cập nhật entity phía GPUI. Không giữ khóa hoặc tham chiếu entity qua ranh giới này, gọi `block_on` trên UI hay giả định `cx.spawn` có Tokio reactor. Luồng gửi nhiều sự kiện dùng [SendEvent](../004-protocols-graphql-websocket-grpc/plan.md).
- [ReqwestExecutor](../../../crates/core/src/http/executor.rs) tạo trước client mặc định `(true, true)` nếu thành công. `get_client` tra cứu theo `(follow_redirects, validate_tls)`, kiểm tra lại sau khi lấy khóa ghi rồi mới tạo client. Clone handle để giữ pool. Cô lập cookie và executor theo workspace. Khôi phục guard bị poison bằng `into_inner()`.
- Không mở kết nối TCP thăm dò. `check_host_reuse` xem host hoạt động trong 60 giây gần nhất và `update_host_activity` loại host khi kết nối đóng. `connection_reused` chỉ là ước lượng. `build_timing` đặt thời gian bắt tay bằng 0 khi suy đoán kết nối đã được dùng lại.
- Dùng chung `Arc<HttpResponseRecord>` giữa engine và UI. `ResponseState` giữ `CachedResponseFormat` của response cho Pretty và Raw để tránh phân tích lại khi đổi chế độ.

Tài liệu liên quan — [016](../016-perf-remediation/spec.md), [020](../020-optimize-multipart-body-editor/spec.md), [021](../021-split-workspace-collection-state/spec.md), [022](../022-technical-debt-remediation/spec.md), [024](../024-thin-app-state/spec.md), [026](../026-resolve-request-urls-at-execution/spec.md)

## Lưu trữ và đối chiếu thay đổi ngoài ứng dụng

1. [slugify](../../../crates/core/src/storage/slug.rs) dùng `deunicode`, chuyển về chữ thường, gom dấu phân cách và dùng `request` nếu rỗng. `unique_slug` kiểm tra va chạm. Không đổi tên file cũ khi đọc. Tách đường dẫn thư mục ở [lớp import](../002-import-export-compatibility/plan.md). Dùng `RequestFile::into_item` và `from_item_owned` khi có quyền sở hữu dữ liệu.
2. Entity cập nhật ngay trong bộ nhớ. [PersistenceState](../../../crates/app/src/state/persistence/mod.rs) chuyển snapshot cho [PersistenceCoordinator](../../../crates/core/src/storage/coordinator.rs) trong core. Gom theo `PersistTarget` gồm request, environment (kể cả globals), metadata workspace hoặc folder, pins và local state. Mỗi đích chỉ có một lượt ghi đang chạy. Kiểm tra revision và `workspace_gen` để kết quả cũ không đánh dấu sạch bản mới. Giữ bản ghi lỗi để thử lại.
3. Khi đổi tên hoặc di chuyển, cập nhật ID chờ qua `remap_request_ids`. Khi hủy thay đổi, loại bản ghi chờ tương ứng. Trước khi chuyển workspace, đợi bản cuối của store cũ theo [TD-503](../022-technical-debt-remediation/plan.md#kết-quả).
4. [AtomicWriter](../../../crates/core/src/storage/serialize.rs) dùng `.local/tmp/` và ghi dấu SHA-256 hoặc `Fingerprint::Absent` trước khi thay đổi tệp. [WorkspaceWatcher](../../../crates/core/src/storage/watcher.rs) bỏ qua tệp tạm, tệp ẩn, cache và những sự kiện có nội dung khớp `DiskFingerprints::matches_disk`. `downgrade_existing_deletions` kiểm tra lại đường dẫn khi editor hoặc Git thay tệp bằng chuỗi xóa rồi tạo.
5. [Worker đọc dữ liệu](../../../crates/app/src/services/workspace_watcher.rs) ngoài luồng UI. [apply_watch_batch](../../../crates/app/src/state/persistence/watcher.rs) đối chiếu với bản đang sửa. Giữ request và môi trường còn dirty, xử lý lựa chọn Reload hoặc Keep trong [conflicts.rs](../../../crates/app/src/state/persistence/conflicts.rs).

Kiểm thử bằng `cargo test -p zest-core storage::` và `cargo test -p zest state::persistence`. Chú ý `test_coordinator_interleaved_write_race`, `test_coordinator_remap_and_cancel` và `test_watcher_env_conflict_and_tree_changed_preserves_dirty`.

## Kiểm chứng

Chạy `cargo test -p zest-core http::`. Kiểm tra khởi tạo pool và tách cấu hình bằng `test_reqwest_executor_client_caching_and_prewarm`, xử lý đóng kết nối bằng `test_reqwest_executor_connection_close_not_reused`.
