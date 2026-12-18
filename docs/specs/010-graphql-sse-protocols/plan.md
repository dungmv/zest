# Plan 2026111501 — GraphQL & SSE Protocols

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [004](../004-protocols-graphql-websocket-grpc/spec.md) · Kế hoạch gốc `2026111501`

## Goal

Hoàn tất bộ 4 giao thức của Zest: thêm **GraphQL** (POST JSON + introspection schema + deep autocomplete theo type-context) và **SSE** (Server-Sent Events streaming với frame log hợp nhất), theo đúng kiến trúc send pipeline hợp nhất đã dùng cho WebSocket/gRPC.

## Context

- WS + gRPC đã ship (plan Cycle 2, spec `docs/specs/004-protocols-graphql-websocket-grpc/spec.md` §3, §5). Còn thiếu: GraphQL (§2), SSE (§4).
- Máy móc trung lập giao thức sẵn có: `zest_core::transport` (TransportFrame, ResolvedRequest, hierarchy), `SendEvent` hợp nhất, dispatch tại `Runner::send_current_request` (runner.rs:93).
- User chọn **Full deep autocomplete** cho GraphQL: introspection + gợi ý field lồng nhau theo context (cần mini-parser tracking current type).
- Monochrome theme: KHÔNG tint icon mới bằng protocol_color; phân biệt bằng icon shape (`ChartNetwork` cho GraphQL, `Zap` cho SSE).

## Architectural Decisions

1. **GraphQL = HTTP POST dưới nền**: `Protocol::GraphQL` dispatch qua `HttpEngine` với một item HTTP tổng hợp (`to_graphql_http_item`: method=Post, body=Json `{query, variables?, operationName?}`) → tái dùng toàn bộ cancel/progress/HttpSuccess/.loc cache/scripts/tests.
2. **`GraphQLPayload { query, variables, operation_name }`** trên `RequestItem.graphql: Option<...>` + `RequestFile.graphql` (deny_unknown_fields) — mirror `GrpcPayload`.
3. **SSE = nhánh streaming trong HttpEngine**: `ReqwestExecutor` tách `build_request()` riêng; nhánh SSE parse `bytes_stream()` bằng `SseParser` (core, W3C spec, hand-rolled — không thêm crate), mỗi event bắn `SendEvent::Frame` (TransportFrame Text/Inbound, `label` = event name), kết thúc/cancel → HttpSuccess/Cancelled. Content-type không phải `text/event-stream` → fallback HTTP thường.
4. **SSE timeout**: `timeout_ms` là **idle timeout** giữa các chunk (tokio::time::timeout per chunk), không phải tổng request — stream dài không bị giết ở 30s. Body tích lũy cap 2 MB; frame log cap 1000.
5. **Deep autocomplete**: core module `crates/core/src/graphql/` gồm lexer (strings/comments/block-strings safe, char-boundary) + context resolver (stack type-context qua selection sets, args, input objects, fragments) trả về suggestions từ `GraphQLSchemaSummary` (parse introspection payload). Provider gắn vào query editor qua `lsp_mut().completion_provider` (pattern gRPC).
6. **Không thêm SendEvent variant mới**: SSE dùng Frame + Progress + HttpSuccess; GraphQL dùng HttpSuccess.
7. UI tabs: `RequestTabKind::Query` (dual-pane Query+Variables), GraphQL response = HTTP tabs; SSE composer = HTTP tabs, response = `[Messages, Response, Headers, Cookies, Console]`. `is_realtime` (request_bar + inspector) thu hẹp thành `matches!(WebSocket|Grpc)`.
8. `protocol_color(GraphQL|Sse)` → token neutral (không tạo màu mới — monochrome).

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## Risk Mitigation

- **deny_unknown_fields**: `RequestFile` phải thêm `graphql` key; YAML cũ không có key → default None.
- **Infinite streams**: không cache .loc khi cancel; cap body 2 MB / frames 1000.
- **Parser edge cases**: block strings `"""`, comments `#`, char-boundary (không byte-slice user text — TD Windows FFI).
- **Không block UI thread**: mọi parse/decode chạy trên tokio runtime.
- **650 LOC/module**: graphql/ tách lexer | schema | complete; complete.rs có thể tách context.rs.
- Import Postman graphql mode: out of scope (defer).

## Verification Steps

- Unit tests: SSE parser (CRLF/BOM/multi-line/named events/retry), graphql context resolver (root/nested/args/input-object/fragments), introspection parse, YAML roundtrip payload, to_http_item validation.
- E2E manual: GraphQL qua `https://countries.trevorblades.com/graphql` (introspection + query + variables); SSE qua `https://sse.dev/test` (event stream live, cancel giữa stream).
- Pipeline: `cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings`.
