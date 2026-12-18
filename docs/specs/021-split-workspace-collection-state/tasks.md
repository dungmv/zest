# Công việc — Tách workspace và collection

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 Create `crates/app/src/services/openapi_export.rs` with stateless OpenAPI export stats & builder functions; wire into `services/mod.rs`.
- [ ] T002 Create `crates/app/src/state/workspace_state.rs` (`WorkspaceState`) and `crates/app/src/state/collection/` (`mod.rs`, `scanner.rs`, `inheritance.rs`, `request_crud.rs`, `folder_crud.rs`).
- [ ] T003 Split `WorkspaceEvent` and `CollectionEvent` in `crates/app/src/state/workspace_events.rs`.
- [ ] T004 Update `AppState`, `PersistenceState`, `watcher_reconciler.rs`, `SidebarState`, `app/subscriptions.rs`, and `app/workspace_event_handler.rs`.
- [ ] T005 Update UI components, modals, `Runner`, and unit tests (`workspace_data_tests.rs`, `workspace_collision_tests.rs`, `workspace_export_tests.rs`, `persistence_tests.rs`) to use `WorkspaceState` or `CollectionState` by least privilege.
- [ ] T006 Remove legacy `workspace_data_state.rs`, `workspace_data_ops.rs`, `workspace_crud.rs`, `workspace_folder_crud.rs` and update `AGENTS.md` / `docs/technical-debt.md` if needed.

## Đối chiếu tiêu chí

- [ ] T007 AC-01 — Trạng thái vòng đời workspace và dữ liệu cây collection do hai entity riêng quản lý.
- [ ] T008 AC-02 — Thao tác sửa request và xuất OpenAPI vẫn đọc đúng collection đang mở.
