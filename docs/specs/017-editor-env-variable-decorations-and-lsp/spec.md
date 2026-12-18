# Biến môi trường trong trình soạn thảo

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026112301`

## Mục tiêu ban đầu

1. **Centralize Pure Env Business Logic in `crates/core/src/env/` (`zest_core::env`):**
   - Move variable precedence (`Active Env → Global → Dynamic ($...) → Missing`), first-wins lookup, secret masking (`••••••••`), candidate listing/filtering, and `find_variable_span_at` into `zest-core` so UI, HTTP execution, scripts, and any future CLI/runner share one pure-Rust source of truth.
2. **Centralize GPUI UI Bindings in `crates/app/src/env/` (`crate::env`):**
   - Replace the overgrown 717-LOC `components/completion/env_autocomplete/` with a clean top-level UI binding module `crates/app/src/env/` serving all controls: **Input** (`env_input`, `request_bar`, `kv_table`, `auth_inputs`, `multipart`), **Editor** (JSON, XML, GraphQL, gRPC), and **Script** (`script_editor`).
3. **Code Editor Scope-Aware Pill Decorations (`RangeDecoration` + `TextDecoration`):**
   - Render each `{{variable}}` span in multi-line code editors (`EditorState`) with a tinted pill background (`RangeDecorationStyle::Fill`) and scope-colored semibold text (`TextDecoration`) matching `Active`, `Global`, `Dynamic`, and `Missing`.
   - Keep `{{` and `}}` at full visual weight/color (do **not** dim the braces).
   - Support both quoted (`"{{bookingId}}"`) and unquoted (`{{pageSize}}`) JSON values as well as XML text/attributes.
4. **Code Editor Native LSP Interactions (`HoverProvider` + `DefinitionProvider`):**
   - **Hover:** Hovering any `{{variable}}` opens `gpui-kit`'s built-in `HoverPopover` displaying variable name, scope, and resolved display value (secrets masked as `••••••••`).
   - **Cmd/Ctrl+Click (`GoToDefinition`):** Cmd/Ctrl+hover underlines the variable span; clicking (or invoking `GoToDefinition`) routes via `lsp.show_document` (`zest://env/<var>`) to `open_variable_in_modal`, opening the Environment modal focused on that variable. Dynamic `$...` variables do not trigger Go to Definition.

## Tiêu chí nghiệm thu

- **AC-01** Toàn bộ token biến trong editor dùng cùng kiểu hiển thị, kể cả dấu ngoặc.
- **AC-02** Thông tin khi rê chuột tuân theo thứ tự ưu tiên biến và che giá trị bí mật.
