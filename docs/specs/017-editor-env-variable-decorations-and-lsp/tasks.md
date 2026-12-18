# Công việc — Biến môi trường trong trình soạn thảo

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

### Step 1: Implement `crates/core/src/env/mod.rs` (`zest_core::env`)
- [ ] T001 Export `pub mod env;` in `crates/core/src/lib.rs`.
- [ ] T002 Implement `VariableScope`, `ResolvedVariable`, `VariableCandidate`, `resolve_variable`, `list_candidates`, and `find_variable_span_at`.
- [ ] T003 Add pure Rust unit tests covering:
  - Precedence: Active overrides Global; first-wins on duplicate keys within same environment.
  - Secret masking (`"••••••••"`) in both Active and Global scopes.
  - Dynamic `$...` resolution (`$uuid`, etc.) and unknown `$nonexistent` falling back to `Missing`.
  - Candidate filtering & deduplication (`Active` shadows `Global`, case-insensitive substring match).
  - `find_variable_span_at`: cursor before/inside/at-boundary/outside `{{var}}`, multiple variables on same line, multi-byte UTF-8 prefixes, unclosed `{{var`.

### Step 2: Create `crates/app/src/env/` UI Binding Module & Migrate Callers
- [ ] T004 Register `mod env;` in `crates/app/src/main.rs`.
- [ ] T005 Create `style.rs`, `input_tokens.rs`, `completion.rs`, `popup.rs`, `mod.rs` delegating all resolution and candidate logic to `zest_core::env`.
- [ ] T006 Update the 11 import sites from `crate::components::completion::env_autocomplete` to `crate::env` and delete `crates/app/src/components/completion/env_autocomplete/` (and its export in `components/completion/mod.rs`):
  1. `crates/app/src/app/subscriptions.rs`
  2. `crates/app/src/modals/workspace_setting_modal/auth_inputs.rs`
  3. `crates/app/src/components/env_input.rs`
  4. `crates/app/src/components/request_bar.rs`
  5. `crates/app/src/components/script_editor/completion.rs`
  6. `crates/app/src/components/kv_table.rs`
  7. `crates/app/src/components/completion/proto_json/mod.rs`
  8. `crates/app/src/components/completion/graphql_query.rs`
  9. `crates/app/src/components/completion/mod.rs`
  10. `crates/app/src/components/body_editor/multipart/state.rs`
  11. `crates/app/src/components/request_composer/composer_inputs.rs`

### Step 3: Implement `crates/app/src/env/editor_lsp.rs` (Decorations + Hover + Definition)
- [ ] T007 `EnvEditorDecorations`:
  - `new(state: &mut CodeEditorState, cx: &mut Context<CodeEditorState>) -> Self`
  - `sync(&self, text: &str, env: &EnvironmentState, cx: &mut App)`
  - Fast path: if `!text.contains("{{")`, call `.set(vec![], cx)` on both collections immediately.
  - For each span from `zest_core::interpolation::scan_variable_spans(text)`:
    - Resolve via `crate::env::resolve_in_state(env, &span.name)` → `zest_core::env::resolve_variable`.
    - Map scope via `crate::env::variable_style(&resolved.scope)`.
    - Push `RangeDecoration::new(span.start..span.end).with_style(RangeDecorationStyle::Fill).with_color(style.bg_tint)`.
    - Push `TextDecoration::new(span.start..span.end, HighlightStyle { color: Some(style.text), font_weight: Some(FontWeight::SEMIBOLD), ..Default::default() })` (no brace dimming).
- [ ] T008 `EnvHoverProvider`:
  - Uses `zest_core::env::find_variable_span_at` + `resolve_in_state`.
  - Converts byte span to `lsp_types::Range` via `RopeExt::offset_to_position`.
  - Renders Markdown (`MarkupKind::Markdown`): `**\`{{name}}\`** · _<scope_label>_` + value (or unresolved hint).
- [ ] T009 `EnvDefinitionProvider` & `make_env_show_document_handler`:
  - Skips `VariableScope::Dynamic` (returns `Ok(vec![])`).
  - Returns `LocationLink` with `origin_selection_range` = `span` range and `target_uri` = `zest://env/<percent_encoded_name>`.
  - `show_document` matches `zest://env/<name>`, decodes `<name>`, calls `open_variable_in_modal(&env_state, &modal_state, &var_name, cx)`, returns `true`.
- [ ] T010 `attach_env_lsp(state, env_state, modal_state)`.

### Step 4: Wire into `ComposerInputs`
- [ ] T011 **File:** `crates/app/src/components/request_composer/composer_inputs.rs`
- [ ] T012 Pass `modal_state: Entity<ModalState>` into `ComposerInputs::new(...)` (update call site in `crates/app/src/app/mod.rs`).
- [ ] T013 Attach `crate::env::attach_env_lsp(...)` and create `EnvEditorDecorations` for:
  - `json_editor`
  - `xml_editor`
  - `grpc.message_editor`
  - `graphql.query_editor`
  - `graphql.variables_editor`
- [ ] T014 Group decoration handles in `pub env_decorations: EnvEditorDecorationSet`.
- [ ] T015 Add `ComposerInputs::refresh_all_env_decorations(&self, env: &EnvironmentState, cx: &mut App)` and per-editor refresh helpers.
- [ ] T016 Refresh decorations inside `ComposerInputs::sync_from_request` right after `set_value` on each editor (passing `&EnvironmentState`).

### Step 5: Wire Reactive Event Subscriptions
- [ ] T017 **Files:**
  - `crates/app/src/app/subscriptions.rs`
  - `crates/app/src/app/workspace_event_handler.rs`
- [ ] T018 On `InputEvent::Change` for `json_editor`, `xml_editor`, `grpc_message_editor`, `graphql_query_editor`, `graphql_variables_editor`:
  - Sync that editor's `EnvEditorDecorations` with the new text and `env_state.read(cx)`.
- [ ] T019 On `EnvironmentEvent` (`ActiveEnvironmentChanged`, `EnvironmentModified`, `GlobalsModified`, `EnvironmentsReloaded`) in `handle_environment_event`:
  - Call `this.composer_inputs.refresh_all_env_decorations(env_state.read(cx), cx)`.
- [ ] T020 On theme change (where `sync_component_theme` is invoked):
  - Call `this.composer_inputs.refresh_all_env_decorations(env_state.read(cx), cx)`.

### Step 6: Clean Up Redundant Static Highlighting in JSON / XML Highlighters
- [ ] T021 **Files:**
  - `crates/app/src/components/body_editor/json.rs`
  - `crates/app/src/components/body_editor/xml.rs`
- [ ] T022 Verify `TextDecoration` precedence over `InputHighlighter` in `gpui-base`.
- [ ] T023 Remove hardcoded `t.var_resolved` branching inside `JsonHighlighter` / `XmlHighlighter` so `EnvEditorDecorations` is the single source of truth for variable colors.

### Step 7: App-Side Unit Tests
- [ ] T024 Keep all migrated `crates/app/src/env/` tests passing.
- [ ] T025 Add unit tests in `crates/app/src/env/editor_lsp.rs`:
  - Hover Markdown formatting for Active, Global, Secret (`••••••••`), Dynamic `$uuid`, and Missing.
  - Virtual URI `zest://env/<name>` encode/decode round-trip (including `-`, `_`, `.`, spaces).
  - Definition provider skips `VariableScope::Dynamic` and emits valid `LocationLink` for Active/Global/Missing variables.

---

## Đối chiếu tiêu chí

- [ ] T026 AC-01 — Toàn bộ token biến trong editor dùng cùng kiểu hiển thị, kể cả dấu ngoặc.
- [ ] T027 AC-02 — Thông tin khi rê chuột tuân theo thứ tự ưu tiên biến và che giá trị bí mật.
