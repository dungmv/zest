# Công việc — Hiệu năng và độ phản hồi

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

### Phase P0 — Ngăn hang/freeze

**T1. QuickJS sandbox guard** *(S — core)*
- [ ] T001 `crates/core/src/scripting/sandbox.rs`: tại nơi tạo `Runtime` — `set_memory_limit(256MB)`, `set_max_stack_size(1MB)`, `set_interrupt_handler` với `Arc<AtomicBool>` cancel flag + `Instant` deadline (`SCRIPT_TIMEOUT: Duration = 30s`, doc comment giải thích).
- [ ] T002 Thêm `ScriptSandbox::cancel_flag()` trả clone `Arc<AtomicBool>`; pre/post script eval nhận flag.
- [ ] T003 `crates/app/src/services/http_engine.rs`: đưa post-script vào phạm vi cancel — giữ flag, bật khi nhánh Cancel của `select!` thắng; post-script eval trả error "Script cancelled" thay vì treo. Áp dụng tương tự cho `pipeline.rs` stages nếu pre-script cũng nằm ngoài `select!`.
- [ ] T004 Error type: eval bị interrupt → `RequestError`/script error có message rõ ràng ("script timed out after 30s" / "script cancelled").
- [ ] T005 Tests (core): script `while(true){}` → error timeout; script cấp phát loop → error memory limit; script cancel flag → error cancelled. (Chạy trong `#[test]` với timeout ngắn — injectable deadline.)

**T2. Chuyển disk write response/cookies xuống background** *(S — app)*
- [ ] T006 `runner.rs:269-277`: giữ `last_status_code` + `bump_tree_version` + `sync_cookies_in_memory()` trên UI thread; clone `Arc<dyn WorkspaceStore>`, `LocFile`, cookies → một task `cx.background_executor().spawn` làm lần lượt `save_response_cache` + `save_cookies`. Log/toast lỗi write (không panic).
- [ ] T007 `workspace_crud.rs:354-359`: tách `sync_cookies_from_executor` thành `sync_cookies_in_memory` (UI) + background `save_cookies`; gọi lại tại `remove_cookie_internal` etc.
- [ ] T008 Verify: đặt breakpoint/log — không còn `fs::write` trong path UI khi response về; test hiện có `runner` vẫn pass.

**T3. Cap format body** *(S — app)*
- [ ] T009 `response_state.rs`: const `MAX_FORMAT_BODY_BYTES = 2MB`, `MAX_FORMAT_LINES = 2000`. `build_cached_format`: body > cap → skip `from_str`/`to_string_pretty`/XML format; line-split giới hạn 2000 dòng, append dòng marker "(truncated, N lines total)".
- [ ] T010 Đảm bảo body_tab render raw oversized body vẫn hoạt động qua virtualized list (không rơi vào nhánh re-parse per frame — `body_tab.rs:174-199`).
- [ ] T011 Test: body 3MB → `parsed_json` None, lines ≤ 2001, không panic; body nhỏ → hành vi giữ nguyên.

**T4. Giảm retry-sleep trên UI thread** *(S — core)*
- [ ] T012 `serialize.rs with_retry`: giảm budget (vd 4 attempts × 10/20/40ms ≈ 70ms tối đa) + doc comment ghi rõ helper có thể chạy trên UI thread. (Chuyển toàn bộ folder/file mutation sang async = debt follow-up, xem §6.)

### Phase P1 — Hot path tương tác

**T5. Messages tab: virtualize + bỏ clone/lossy per frame** *(M — app)*
- [ ] T013 `transport/frame.rs`: thêm `#[serde(skip)] pub preview: Option<String>` — engines/pump set preview (≤400 chars) khi build frame; `text_preview()` giữ cho nơi khác.
- [ ] T014 `response_state.rs push_frame`: KHÔNG reset `scroll_handle` mỗi frame (chỉ tạo mới khi `frames` rỗng hoặc `restore_realtime_session`); giữ cap drain 1000.
- [ ] T015 `messages_tab.rs`: thay `.children(messages.into_iter().map(...))` bằng `uniform_list` (pattern `body_tab.rs:542`) — item closure theo index đọc `resp_state.read(cx).frames[idx]`, render card từ `preview` (bỏ `String::from_utf8_lossy` full payload tại `:173`).
- [ ] T016 Bỏ `frames.clone()` tại `:21` — borrow trong render qua các item closure.
- [ ] T017 Verify thủ công: WS echo server stream 1000 frames — CPU không tăng dần (không còn O(n²)), scroll mượt, follow-latest vẫn hoạt động.
- [ ] T018 Áp [[gpui-scrollable-noop-pitfall]]: nếu cần `scroll_to_item` phải track đúng div, scrollbar trên parent untracked.

**T6. Command palette: cache + notify có chủ đích** *(M — app)*
- [ ] T019 `command_palette.rs`: thêm `RefCell<PaletteCache { key: Option<(String /*query_lower*/, u64 /*tree_version*/)>, folder_paths: HashMap<String,String>, results: Vec<...> }>` — build folder-path map 1 lần/cache key (O(F) với parent-map memo thay vì while-loop find mỗi request); filter tái dùng results khi key unchanged.
- [ ] T020 Env list: clone `Vec<(String /*id*/, String /*name*/)>` 1 lần per open thay vì `environments.clone()` mỗi keystroke (`:145`).
- [ ] T021 Thay `cx.refresh_windows()` (`:63-67`) bằng `self.modal_state.update(cx, |_, cx| cx.notify())`.
- [ ] T022 Verify thủ công: workspace ≥300 requests + 50 folders — gõ từng ký tự, không thấy lag; kết quả đúng theo folder path.

**T7. Startup + rescan off main thread** *(L — app+core)*
- [ ] T023 **Bước 7a**: `workspace_data_state.rs:91` + `:159` — `ensure_gitignore` chạy trong `cx.background_executor().spawn` (self-contained); `settings.add_recent_workspace` + save cũng spawn background (kết quả chỉ phục vụ recents UI).
- [ ] T024 **Bước 7b**: tách load nặng — `WorkspaceDataState::new()` chỉ dựng store/scratch/metadata rỗng; thêm `load_workspace_async(store, path)` chạy `reload_all` + `reload_tree` trên background executor, pump kết quả (folders/requests/parse_errors/pins/meta) vào entity rồi emit `WorkspaceEvent::RequestsReloaded`; `AppView::new` spawn nó sau khi dựng entities. UI: sidebar hiển thị trạng thái loading (re-use footer/skeleton hiện có, không restyle).
- [ ] T025 `open_workspace` dùng cùng đường 7b.
- [ ] T026 **Bước 7c**: `watcher_reconciler.rs:164,215` — `reload_tree_preserving` chạy trên background executor với flag `rescan_in_flight` (bỏ qua/đánh dấu rescan-lại nếu có event mới trong lúc đang scan; scan lại sau khi xong); kết quả apply trong 1 update + emit `RequestsReloaded`.
- [ ] T027 Rà soát consumer của `RequestsReloaded` (`workspace_event_handler.rs:100-123` `sync_inputs`) đảm bảo restore active request/env sau load async không phụ thuộc thứ tự khởi tạo đã bỏ (tham chiếu [[startup-restore-pre-subscription-events]]).
- [ ] T028 Tests: giữ `new_for_path` cho unit tests; thêm test async load (tmp workspace, assert emit event + data đầy đủ); test watcher rescan guard (2 events liền nhau → 1 scan + 1 follow-up).

**T8. `find_request` O(1) index** *(M — app)*
- [ ] T029 Audit toàn bộ call site `bump_tree_version` — tách `bump_list_version` chỉ gọi tại add/remove/move/reorder requests (`workspace_crud.rs`, `workspace_folder_crud.rs`, import, watcher apply).
- [ ] T030 `WorkspaceDataState`: thêm `list_version: u64` + `request_index: HashMap<String, usize>` (lazy rebuild khi `list_version` đổi); `find_request`/`find_request_mut` tra index (fall back rebuild).
- [ ] T031 Test: thêm/xoá/move request → index đúng; request không tồn tại → None; index rebuild sau watcher apply.

### Phase P2 — Clone per-frame (mechanical, không restyle)

**T9. BodyEditor đọc variant không clone** *(S)*
- [ ] T032 `models/request.rs`: thêm `RequestBody::kind() -> BodyKind` (Copy enum: None/Json/FormUrlEncoded/Multipart/Raw/Binary/GraphQL...) — nếu cần thêm `content_type` trả `&str`/small clone.
- [ ] T033 `body_editor/mod.rs:103-107`: dùng `kind()` + content_type thay `r.body.clone()`.

**T10. Titlebar env switcher** *(S)*
- [ ] T034 `titlebar/menus.rs:210`: chỉ clone `Vec<(String, String)>` (id, name) + active id.

**T11. Console panel: virtualize + cap** *(M)*
- [ ] T035 `response_state.rs`: cap `console_logs` ở 1000 entry (drain overflow, tương tự `push_frame`) tại nơi nhận logs từ script (`set_test_results`/`set_pre_request_logs`).
- [ ] T036 `console_panel.rs`: bỏ clone toàn bộ (`:31-32`, `:194`) — `uniform_list` per-item read closure; bỏ clone `entry.message`.

**T12. gRPC schema Arc** *(S)*
- [ ] T037 `editor_state`: đổi `grpc_schema: Option<GrpcSchemaSummary>` → `Option<Arc<GrpcSchemaSummary>>`; `grpc_message_tab.rs:37-42` clone Arc thay vì clone pool. Cập nhật producer/consumer (auto-fetch on send, validation).

**T13. Memoize inherited rows** *(S-M)*
- [ ] T038 `inherited_headers.rs`/`headers_tab.rs`: cache `Vec<KvReadonlyRow>` keyed `(tree_version, request_id)` trong component hoặc `WorkspaceDataState` (RefCell cache, invalidate theo version) — re-walk hierarchy chỉ khi version đổi.

**T14. (Tuỳ chọn) request_sent_tab memoize markdown** *(S)*
- [ ] T039 `escape_md` + `TextView::markdown` chuẩn bị 1 lần per response pointer (cache giống `CachedResponseFormat`), không phải per frame.

### Phase P3 — Vệ sinh

- [ ] T040 **T15**: AGENTS.md §2.1 — bỏ `toast: Entity<ToastState>` (không còn tồn tại trong code), đếm lại số entity (8). Ghi chú entity list khớp `app_state.rs`.
- [ ] T041 **T16**: Ghi debt registry `docs/technical-debt.md` các mục chủ động defer: KvTable borrow-based refactor (R6 params/headers clone), keystroke full-value clone (giới hạn API `value()` của gpui_kit), async conversion cho folder/file mutations (F6), startup full offload nếu 7b chưa đạt. Không tạo file secondary.

## Đối chiếu tiêu chí

- [ ] T042 AC-01 — Script chạy vô hạn bị ngắt và xử lý response lớn không chặn luồng giao diện.
- [ ] T043 AC-02 — Chi phí cập nhật nhật ký streaming không tăng theo bình phương số frame.
