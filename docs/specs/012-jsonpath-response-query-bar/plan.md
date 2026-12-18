# Plan 2026111901 — JSONPath Response Query Bar

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [007](../007-developer-tools-codegen-diff-docs/spec.md) · Kế hoạch gốc `2026111901`

> **Note:** This plan document was committed alongside its implementation per the
> AGENTS.md § 4 plan-storage protocol.

## Goal

Add a **JSONPath query bar** to the response Body tab toolbar: typing
`$.data.items[*].id` filters the JSON response view down to the matched nodes
(Postman-style replace-view UX), with an inline match-count / error hint.

## Context

- The response Body tab (`crates/app/src/components/response_inspector/body_tab.rs`)
  only ever shows the full JSON body — no way to quickly extract data from large
  responses.
- `ResponseState::build_cached_format` already parses the body with
  `serde_json` for pretty-printing, but **discards the parsed `Value`** — the
  query feature retains it so per-keystroke evaluation is cheap.
- Dead pre-existing fields `search_query`/`is_searching` (+ setters) on
  `ResponseState` are replaced by the new query state.

## Architectural Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Query language | JSONPath only (RFC 9535) via `serde_json_path` | User example is JSONPath; XML/XPath deferred. Pure crate, evaluates on `&serde_json::Value`. |
| Result UX | Replace body view with filtered pretty JSON + "N matches" hint | Simple, correct, Postman-parity. In-place highlight would require span tracking serde_json does not keep. |
| Evaluation timing | Live per keystroke, on the cached parsed `Value` | Sidebar search precedent; parse (expensive) is cached, eval is O(tree) ms-level. |
| Result text format | 1 match → pretty node; N>1 → pretty JSON array; 0 → empty | Predictable, copyable. |
| Layering | Evaluator lives in `zest-core` (pure, unit-tested) | Core owns pure domain logic; app only orchestrates (AGENTS.md § 1.1). |
| Theme | Reuse existing tokens (monochrome, no new colors) | Monochrome UI direction; warnings use `t.var_unresolved` like the large-payload banner. |
| Query lifecycle | Cleared on new response load (switch request/example) | Stale queries silently filtering a different response is confusing. |

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## Risk Mitigation

- Per-keystroke eval on very large JSON is O(tree) on the cached `Value`
  (~ms for 10 MB); the expensive parse step is cached per response. Debounce is a
  follow-up if needed.
- `parsed_json` is retained only for the **active** response (`formatted_body`),
  so memory stays bounded.
- Render purity preserved: all mutations happen in input event handlers.

## Verification Steps

1. `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`.
2. Manual: JSON response query filters + match count; invalid query shows inline
   error; clear restores full body; switching requests resets the bar; GraphQL
   responses work; non-JSON hides the bar; copy copies the filtered result;
   save-to-file still writes raw bytes.
