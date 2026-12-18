# Công việc — GraphQL và SSE

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

### Phase A — Core
- [ ] T001 `models/request.rs`: `Protocol::{GraphQL, Sse}` + `as_str` ("GraphQL"/"SSE"); `GraphQLPayload`; `RequestItem.graphql` + `graphql_mut()` + `to_graphql_http_item() -> Result<RequestItem, String>` (validate variables JSON).
- [ ] T002 `storage/models.rs`: `RequestFile.graphql` + 4 conversion fns.
- [ ] T003 `transport/frame.rs`: `label: Option<String>` (SSE event name).
- [ ] T004 `sse/` mới: `SseEvent`, `SseParser` (data/event/id/retry, comment→Ping, multi-line data, CRLF/BOM) + unit tests.
- [ ] T005 `graphql/` mới: `GraphQLSchemaSummary` + parse introspection; `INTROSPECTION_QUERY`; lexer + context resolver (`completions_at(text, caret) -> Vec<Completion>`); tests.
- [ ] T006 `http/executor.rs`: extract `build_request()`; thêm nhánh SSE stream (event callback) chia sẻ builder.

### Phase B — Engines
- [ ] T007 `http_engine.rs`: nhánh SSE (Frame events + Progress counts + sse frame log Mutex map cap 1000 + snapshot); `fetch_graphql_schema` (tokio task + oneshot, mirror grpc).
- [ ] T008 `runner.rs`: dispatch arm GraphQL (validate trước begin_send → toast lỗi); pump Frame routing SSE (register + push_frame nếu active); `Failed` arm.

### Phase C — UI
- [ ] T009 Tabs: `RequestTabKind::Query` + `tabs_for` (GraphQL → `[Query, Params, Headers, Auth, PreRequestScript, Tests]`; Sse → HTTP list); `ResponseTabKind::tabs_for` (Sse → `[Messages, Response, Headers, Cookies, Console]`); `workspace_crud::protocol_method` (GraphQL→Post, Sse→Get); `theme.rs protocol_color` neutral arms.
- [ ] T010 Composer: `components/request_composer/graphql_query_tab.rs` (dual-pane query/variables, toolbar: operation name input + Fetch Schema); `composer_inputs.rs` `GraphQLComposerFields` + sync; `message_tab.rs` arm; `mod.rs` match arm.
- [ ] T011 `subscriptions.rs`: Change subs query/variables/operation_name (mirror grpc pattern).
- [ ] T012 Completion provider (components/completion/): deep autocomplete dùng `session.graphql_schema`.
- [ ] T013 Inspector: `is_realtime` → WebSocket|Grpc; SSE pill (spinner+progress khi stream, HTTP pills khi xong); messages_tab label event name + SSE empty state.
- [ ] T014 `request_bar.rs`: `is_realtime` thu hẹp; GraphQL render static POST badge.
- [ ] T015 Sidebar (`mod.rs` + `folder_node.rs` đồng bộ): "New GraphQL" (ChartNetwork), "New SSE" (Zap) — không tint.
- [ ] T016 `workspace_event_handler.rs`: SSE snapshot restore arm; `app/mod.rs` wrapper `fetch_graphql_schema`.

### Phase D — Docs & Verification
- [ ] T017 Spec §2/§4 progress + roadmap.md + docs/README.md + docs/specs/README.md.
- [ ] T018 `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`.

## Đối chiếu tiêu chí

- [ ] T019 AC-01 — Gửi truy vấn GraphQL bằng POST JSON và dùng schema để gợi ý trường theo kiểu dữ liệu.
- [ ] T020 AC-02 — Khi nhận luồng SSE, từng sự kiện xuất hiện theo thứ tự trong nhật ký frame.
