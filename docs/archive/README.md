# Lịch sử các vòng triển khai

Các trạng thái và mã đặc tả dưới đây phản ánh thời điểm tổng hợp. Xem [danh mục hiện tại](../specs/README.md) để tra cứu mã mới.

- [Ghi chú triển khai Phase 1](phase1-implementation-notes.md)
- [Thiết kế scripting ban đầu](scripting-design.md)
- [Đặc tả scripting](../specs/003-scripting-and-testing-engine/spec.md)

## 🗂️ Lưu trữ Vòng 1 (Cycle 1 Synthesis)

Toàn bộ 24 bản kế hoạch của **Cycle 1** (gồm phân rã `SL-001`, Typed `EventEmitter`, `PersistenceCoordinator` write-behind, tách `GitService`, đồng bộ `git discard` & external changes, `EnvInput` autocomplete/token highlight, kế thừa Headers/Auth UI, tối ưu `flat_tree` sidebar, và giải quyết 31/31 khoản nợ kỹ thuật) đã hoàn tất 100% và được tổng hợp trực tiếp vào:
- [`AGENTS.md`](../../AGENTS.md)
- Hệ thống skills tại [`.agents/skills/`](../../.agents/skills/)
- [`docs/technical-debt.md`](../technical-debt.md)

---

## 🗂️ Lưu trữ Vòng 2 (Cycle 2 Synthesis — 2026-10-27 → 2026-11-15)

Toàn bộ **28 bản kế hoạch của Cycle 2** đã hoàn tất 100%. Kiến thức bền vững được "squash" vào skills và specs; file plan gốc được dọn khỏi thư mục (khôi phục được qua git history). Bản đồ tổng hợp:

### Nơi lưu kiến thức sau khi chuyển đổi
| Tài liệu | Kiến thức tiếp nhận từ Cycle 2 |
| :--- | :--- |
| [GPUI](../specs/008-ui-ux-enhancements/plan.md) | Migration 24/24 component `gpui-kit` (Button/dropdown, ModalDialog, Tag/Spinner/Skeleton/Progress/Empty/Alert, Button hover panic), theme token centralization + `sync_component_theme` full-sync, FocusHandle + global shortcut dispatch (Ctrl+K `ToUnicode 0x0B`), Windows titlebar drag-region `.occlude()` + Popup caveat, fixed-height modals, toggle icon-tint, sidebar pinned/multi-select/`DragMultiItem`, `RetokenizeGuard` + caret restore + lean scanner token attach, native Tooltip cho token hover, umbrella `completion/` + `request_composer/` + `common/`, sort-at-state-layer, API quirks gpui-kit 0.9.x |
| [HTTP](../specs/001-core-http-foundation/plan.md) | Tokio runtime bridge (`global_tokio_runtime` + oneshot, không reactor trên GPUI executor) |
| [Storage](../specs/001-core-http-foundation/plan.md) | Slug ASCII qua `deunicode`, tên hiển thị giữ nguyên, slug theo segment |
| [Nhập dữ liệu](../specs/002-import-export-compatibility/plan.md) | `split_folder_segments`/`push_folder_chain`, form body import (MIME chuẩn hóa, schema đệ quy, `is_file`, Swagger 2 `formData`), `ApiKeyLocation` mapping, layout `importers/openapi/` |
| `tech-debt-auditor` | Playbook refactor (inherent vs trait impl E0119, `#[path]`, raw-string-aware dedent, move verbatim, umbrella modules), test isolation khỏi user config thật, xem lịch sử TD-201..206 bên dưới |

### Mã đặc tả tại thời điểm tổng hợp
| Spec | Nội dung cập nhật |
| :--- | :--- |
| `01-import-export-compatibility` | Trạng thái form body import, slug ASCII + folder lồng nhau, `ApiKeyLocation`, layout module `openapi/` |
| `03-protocols-graphql-websocket-grpc` | WebSocket ✅ & gRPC ✅ (send pipeline hợp nhất, `TransportFrame`, reflection, validation diagnostics); gap: WS binary, gRPC client-streaming/bidi, SSE |
| `04-advanced-auth-and-inheritance` | `ApiKeyLocation` (YAML `add_to: header\|query`), inheritance ✅ qua `WorkspaceSettingModal` + `transport::hierarchy` |
| `07-ui-ux-enhancements` | §6 tổng hợp 10 nhóm tính năng UI Cycle 2 (sidebar, palette, titlebar, modals, env, inspector, git, body, script editor, about/update) |

### Vệ sinh & Kiến trúc
- **Audit 2026-11-12** đã đóng TD-201..206. TD-201 thu hẹp các ngoại lệ lint. TD-202 đến TD-204 tách phần cài đặt workspace, editor script và inspector. TD-205 chia nhỏ titlebar, import, multipart và Git diff. TD-206 gom đầu vào cây sidebar và tách nhóm trạng thái. Tên module trong bản ghi cũ có thể đã thay đổi.
- **Protocol source cleanup** (2026-11-15): umbrella `zest_core::transport` (ResolvedRequest, hierarchy, `TransportFrame`), MỘT send pipeline (`Runner::send_current_request` + `SendEvent` + `services/pipeline.rs`), gRPC interpolation + frame-log persistence.
- **Watcher typing race** (2026-11-03): `DiskFingerprints` + `AtomicWriter` thay time-based suppression; dirty-aware reload (`reload_tree_preserving`, `apply_disk_changes`, conflict banner).
- Nền tảng mới: `zest_core::updater` (GitHub Releases), `version.rs` + `build.rs` version injection, AppSettings test isolation, about modal/update checker.

---

## 🚧 Vòng 3 (đang triển khai — 2026-11-15 →)

| Plan | Trạng thái |
| :--- | :--- |
| [`2026111501-graphql-sse-protocols.md`](../specs/010-graphql-sse-protocols/plan.md) | ✅ Đã triển khai: GraphQL (POST pipeline + introspection + deep autocomplete) & SSE (streaming frame log). Plan sẽ được squash vào skills + specs khi kết thúc vòng như Cycle 1/2. |
