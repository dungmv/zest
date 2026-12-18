# Đối chiếu thiết kế — Giao diện và trải nghiệm

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tổng hợp từ đặc tả nền khi chuyển đổi tài liệu.

## GPUI, trạng thái và sự kiện

- [Cargo.toml](../../../crates/app/Cargo.toml) khai báo `gpui-kit` 1.0.0, bật `component`, `assets` và `test-support` khi kiểm thử. Dùng các namespace `gpui_kit`, `gpui_kit::component` và `gpui_kit::assets` để tránh phụ thuộc nhiều phiên bản GPUI.
- [AppState](../../../crates/app/src/state/app_state.rs) khởi tạo các entity. `WorkspaceState` quản lý vòng đời, `CollectionState` sở hữu cây dữ liệu, `RequestSessionState` giữ ID. Khi sửa bảng, dùng `edit_active_request` ở [request_crud.rs](../../../crates/app/src/state/collection/request_crud.rs). Chỉ truyền handle cần thiết hoặc nhóm chúng trong context như `ModalOverlayEntities`.
- Khai báo sự kiện trong [state/events.rs](../../../crates/app/src/state/events.rs). Đồng bộ `ComposerInputs` và `InspectorDisplays` qua [workspace_event_handler.rs](../../../crates/app/src/app/workspace_event_handler.rs). Giữ subscription sống cùng view. Observer chỉ yêu cầu vẽ lại. Tính dữ liệu trình bày khi state đổi để tránh sắp xếp trong mỗi frame.
- [Sidebar](../../../crates/app/src/components/sidebar/flat_tree.rs) dùng `FlatTreeInput` để tạo dãy hàng hiển thị và cache theo trạng thái cây. Chỉ hiện nhóm Pinned khi phân giải được mục ghim. Giữ lựa chọn nhiều request và folder trong sidebar, kéo cùng lúc bằng `DragMultiItem`. Dùng `RenamingState<T>` cho đổi tên.

## Thành phần và giao diện

- Dùng component của kit cho nút, menu, tab, splitter, bảng, thông báo và trạng thái tải. Dùng lại toolbar và định dạng JSON trong `components/common/`. Tách từng tab khỏi hàm render chính. [Headers](../005-advanced-auth-and-inheritance/plan.md) dùng chung phép chiếu kế thừa.
- Bảng key/value và multipart tái sử dụng input theo hàng và revision để giữ focus. Cột cố định dùng `flex_shrink_0()`, phần co giãn dùng `min_w(px(0.))`. Đặt thao tác thêm hàng trên toolbar. Đồng bộ MIME qua `RequestItem::update_content_type_header`.
- Lấy màu từ `AppTheme`, kiểm tra cả hai bảng màu ở [theme_palette.rs](../../../crates/app/src/theme_palette.rs). [sync_component_theme](../../../crates/app/src/theme.rs) đồng bộ biến thể nút, input, menu, popover và bảng với kit. Nút bật/tắt giữ kiểu ghost và đổi sắc icon. Không thêm `.hover()` thứ hai cho Button đã có hover của kit.
- Xem [hộp thoại](../015-modal-package-cleanup/plan.md) và [token trong editor](../017-editor-env-variable-decorations-and-lsp/plan.md).

## Focus và vùng kéo

[AppView](../../../crates/app/src/app/mod.rs) gắn `track_focus` ở root và khôi phục focus qua `on_focus_lost`. Xử lý Ctrl/Cmd+K và Ctrl/Cmd+Enter khi input đang focus, chặn sự kiện đã xử lý. Trên Windows, kiểm tra Ctrl+K vì hệ điều hành có thể chuyển tổ hợp thành ký tự điều khiển.

Trong [titlebar](../../../crates/app/src/components/titlebar/mod.rs), dùng `.occlude()` trên vùng chứa tương tác và chặn mouse-down lan lên vùng kéo. Với dropdown, giữ popup nhận hit test bằng cách chặn ở container bao ngoài.

Tài liệu liên quan — [011](../011-variable-token-click-focus-env-modal/spec.md), [014](../014-modal-registry-and-umbrella/spec.md), [015](../015-modal-package-cleanup/spec.md), [017](../017-editor-env-variable-decorations-and-lsp/spec.md), [018](../018-response-preview-renderer/spec.md), [025](../025-open-recent-workspaces/spec.md), [027](../027-drag-drop-open-workspace/spec.md)

## Kiểm chứng

Chạy `cargo test -p zest`. Khi thay đổi UI, kiểm tra thủ công bộ gõ, Undo, menu và kéo titlebar trên nền tảng liên quan, phím tắt sau khi đóng editor, đổi tab và độ tương phản ở cả hai theme.
