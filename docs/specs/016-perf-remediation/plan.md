# Plan 2026112202 — Hiệu chuẩn hiệu năng (Perf Remediation)

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [001](../001-core-http-foundation/spec.md) · Kế hoạch gốc `2026112202`

> Ngày: 2026-11-22 · Nguồn: audit hiệu năng toàn workspace (clippy/test + 3 luồng audit: render-path, UI-thread blocking, memory growth)
> Trạng thái: ✅ Đã triển khai P0–P2 + P3 (2026-11-23). Commits: `a4c677e` (P0), `a96991e` (P1.1), `0fa77f5` (P1.2), `9a797ee` (P2), P3 kèm debt registry. Nợ defer có chủ đích: TD-301..306 trong `docs/technical-debt.md` §0.2.
> Lệch plan có chủ đích: T13 (memoize inherited rows) và T14 (memoize markdown) chuyển sang defer — chi phí thực tế thấp so với phức tạp cache-key; T9 dùng `BodyView` snapshot app-local thay vì `BodyKind` trong core (cần đúng dữ liệu nhỏ cho form/multipart/binary); T8 dùng `tree_version` làm key invalidation duy nhất thay vì `list_version` riêng (an toàn hơn, tận dụng contract sẵn có của sidebar cache).

## 1. Goal

Khắc phục toàn bộ 14 findings hiệu năng đã xác minh, chia 4 phase theo độ ưu tiên:

- **P0 — Ngăn hang/freeze cảm nhận được** (script treo vĩnh viễn, disk I/O trên UI thread khi nhận response, format body không cap)
- **P1 — Hot path tương tác** (streaming O(n²), command palette O(R×depth×F)/keystroke, startup/rescan trên main thread)
- **P2 — Clone sâu per-frame** (dọn dần, mechanical)
- **P3 — Vệ sinh** (doc drift, ghi nhận debt còn lại)

Nguyên tắc xuyên suốt: không phá các quyết định kiến trúc hiện có (SL-002..006, PERF-006, PersistenceCoordinator, dual-channel events), không restyle UI (tham chiếu [[refactor-must-not-restyle-ui]]).

## 2. Context — findings đã xác minh

| # | Finding | Vị trí | Mức |
|---|---------|--------|-----|
| F1 | Startup/open_workspace: full scan tree + YAML parse + `git ls-files` (timeout 30s) sync trên main thread | `workspace_data_state.rs:65-117`, `:91`, `:159`; `fs_store_ops.rs:92` | HIGH |
| F2 | Watcher `TreeChanged` → `scan_tree()` full lại trên UI thread (kể cả do chính app tạo/rename folder) | `watcher_reconciler.rs:164,215` | HIGH |
| F3 | Mỗi response thành công: JSON serialize (≤512KB) + SHA-256 + 2 disk writes trên UI thread | `runner.rs:274-275` | HIGH |
| F4 | QuickJS không có interrupt handler/memory limit → `while(true){}` treo tokio worker vĩnh viễn; Cancel không dừng được post-script (chạy ngoài `select!`) | `sandbox.rs:116,266`; `http_engine.rs:156-164` | HIGH |
| F5 | `build_cached_format`: parse + pretty-print + line-split toàn body, không size cap, trên UI thread | `response_state.rs:388-426` | HIGH |
| F6 | `with_retry` spin-sleep tới 500ms trên UI thread khi delete/rename (Windows sharing violation) | `serialize.rs:29-43` | MED |
| R1 | Messages tab (WS/gRPC/SSE): clone toàn bộ frames + render không virtualize + `from_utf8_lossy` full payload per card per frame → O(n²) khi streaming | `messages_tab.rs:21,65,173`; `response_state.rs:542-549` | HIGH |
| R2 | Console panel: clone toàn bộ logs/tests, không virtualize, `console_logs` không có cap trong 1 lần chạy script | `console_panel.rs:31-44` | MED |
| P1 | Command palette: O(R×depth×F) folder-walk + `to_lowercase()` mọi path mỗi keystroke + `cx.refresh_windows()` toàn cửa sổ mỗi keystroke | `command_palette.rs:62-70,100-124` | HIGH |
| P3 | `find_request` linear scan 6-10 lần mỗi keystroke | `workspace_data_state.rs:502` | MED |
| R3 | BodyEditor clone toàn bộ body mỗi frame chỉ để đọc variant | `body_editor/mod.rs:103-107` | MED |
| R4 | Titlebar env switcher clone toàn bộ `environments` (kèm variables) mỗi frame | `titlebar/menus.rs:210` | MED |
| R5 | gRPC schema clone per frame | `grpc_message_tab.rs:37-42` | MED |
| R6 | `inherited_readonly_rows` re-walk hierarchy + re-mask secrets per frame | `inherited_headers.rs:22-73` | MED |

Đã sạch, không đụng tới: LRU cache dual-bound, frame log caps (view+engine), sidebar flat-cache versioned + virtualized, `cx.observe` chỉ `cx.notify()`, persistence debounced background, git/HTTP engines off-thread, lock poisoning-safe.

## 3. Architectural Decisions

- **AD-1 — Script guard một chỗ**: interrupt handler + memory limit đặt tại nơi tạo QuickJS `Runtime` trong `ScriptSandbox` (phủ cả pre/post script, WS/gRPC/SSE vì mọi đường đi script đều qua sandbox này). Deadline + cancel flag qua `Arc<AtomicBool>`; interrupt handler trả `false` khi (a) cancel flag bật, hoặc (b) quá deadline. Không thêm config UI trong đợt này — hằng số có doc comment.
- **AD-2 — Disk write background, giữ thứ tự**: `save_response_cache` + `save_cookies` chạy trong **một** task `background_executor` duy nhất cho mỗi lần response về (ghi tuần tự trong 1 task ⇒ không race cùng file; guard `Sending` đã chặn double-send cùng request). In-memory state (`last_status_code`, `cookies`) vẫn cập nhật sync trên UI thread.
- **AD-3 — Cap trước, offload sau**: `build_cached_format` cap ở 2MB (`MAX_FORMAT_BODY_BYTES`) — body lớn skip JSON parse/pretty, line-split tối đa 2000 dòng + marker cắt. Không chuyển sang async trong đợt này (đo lại sau khi cap; offload để debt nếu vẫn hitch).
- **AD-4 — Virtualize theo pattern `body_tab.rs`**: dùng `uniform_list` + đọc state trong item closure theo index (không clone vec); áp dụng bài học [[gpui-scrollable-noop-pitfall]] — scroll_to_item trên list div có `.id()`, scrollbar trên parent không track.
- **AD-5 — Palette cache-in-struct, không convert Entity (v1)**: `CommandPalette` giữ struct nhưng cache folder-path map + kết quả filter keyed `(query_lower, tree_version)` trong `RefCell`; thay `cx.refresh_windows()` bằng `modal_state.update(cx, |_, cx| cx.notify())` (`modal_state` đã được observe tại `subscriptions.rs:527`). Convert Entity chỉ làm nếu v1 vẫn lag.
- **AD-6 — Startup chia 2 bước**: bước 1 (nhanh, an toàn) đưa `ensure_gitignore` + `settings.save` xuống background; bước 2 (riêng) offload `reload_all`/`scan_tree` sang background + pump kết quả qua `RequestsReloaded` event, có re-entrancy guard cho rescan. Không lazy-load từng request (giữ hành vi local-first: toàn bộ tree vẫn nạp về bộ nhớ, chỉ chuyển sang thread khác).
- **AD-7 — `list_version` tách khỏi `tree_version`** cho index O(1): chỉ bump khi danh sách requests thêm/bớt/sắp xếp lại, tránh rebuild index mỗi lần bump `tree_version` từ nhánh khác (vd. status update).
- **AD-8 — Không restyle, move verbatim**: các task P2 chỉ thay cách lấy dữ liệu (borrow/discriminant/Arc), diff phải không đổi style call.

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## 5. Risk Mitigation

| Rủi ro | Giảm thiểu |
|---|---|
| T1 interrupt handler làm hỏng script hợp pháp chạy lâu | Deadline 30s generous + injectable cho test; log warning khi interrupt; chỉ áp dụng tại eval boundary |
| T2 write background trễ hơn lần response sau | 1 task tuần tự per response; guard `Sending` chặn double-send; write idempotent snapshot |
| T3 cap làm mất pretty JSON cho body lớn | Raw view vẫn virtualized + marker cắt rõ ràng; đo lại trước khi cân nhắc offload async |
| T7b restore/subscription phụ thuộc thứ tự khởi tạo | Giữ event `RequestsReloaded` làm seam duy nhất; rà [[startup-restore-pre-subscription-events]]; test async load |
| T7c rescan background đua với UI mutation | re-entrancy guard + follow-up scan; fingerprint reconcile đã có sẵn chống self-echo |
| T5 scroll_to_item lệch index sau virtualize | Pattern đã ghi trong [[gpui-scrollable-noop-pitfall]]; test thủ công follow-latest |
| AD-5 notify qua modal_state gây re-render rộng hơn cần | Vẫn rẻ hơn `refresh_windows()`; nếu vẫn lag → convert Entity (follow-up) |
| Restyle vô ý khi sửa render | Mỗi task P2 diff so với `git show <commit>^` cho style calls ([[refactor-must-not-restyle-ui]]) |

## 6. Debt ghi nhận (không làm trong đợt này)

- KvTable borrow-based input (bỏ clone headers/params/gRPC payload per frame)
- Folder/file mutation write hoàn toàn async (F6 tận gốc)
- Keystroke full-value clone trong `subscriptions.rs` (chờ gpui_kit API)
- 7 file production >650 LOC (workspace_data_state 822, models/request 797, theme 730, env_autocomplete 717, environment_state 689, graphql/complete 681, sidebar/mod 654) — tách theo quy trình [[rust-impl-split-rules]] khi chạm tới
- KvTable reconcile-mutation trong render (đã guard, chấp nhận lệch rule nhỏ)

## 7. Verification Steps

Mỗi task: `cargo fmt --check` → `cargo test` → `cargo clippy --workspace --all-targets -- -D warnings` (0 warning).

Kiểm thử thủ công cuối phase:
1. **Streaming**: WS echo server 1000 frames → CPU flat, không hitch khi frame tới (T5)
2. **Body lớn**: response 20MB → nhận + switch tab không hitch >1 frame (T2/T3)
3. **Script treo**: `while(true){}` pre-script → error sau 30s; Cancel dừng post-script ngay (T1)
4. **Palette**: workspace 300+ requests, gõ nhanh không lag (T6)
5. **Folder ops**: create/rename/move/delete folder trong workspace lớn → không hitch dài (T7c, T4)
6. **Startup**: cold start workspace lớn → UI hiện sớm, không freeze >100ms trên main thread (T7a/b)
7. Regression: toàn bộ suite test + smoke các luồng HTTP/WS/gRPC/GraphQL/SSE send.

## 8. Commit Protocol

- Plan này commit cùng batch P0 đầu tiên; mỗi phase một commit (hoặc nhóm task nhỏ cùng chủ đề) với message tiếng Anh, dùng `git commit -F` ([[git-commit-message-backticks]]).
- Sau khi hoàn tất cả P0-P2: cập nhật `docs/technical-debt.md` (T16) và squo plan vào skill/spec theo [[agents-plan-storage-protocol]].
