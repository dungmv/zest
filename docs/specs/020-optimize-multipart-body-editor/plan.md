# Plan: Optimize Multipart Body Editor Component

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [001](../001-core-http-foundation/spec.md) · Kế hoạch gốc `2026112402`

- **Date**: 2026-11-24
- **Sequence**: 02
- **Artifact**: `docs/specs/020-optimize-multipart-body-editor/plan.md`
- **Scope**: `crates/app/src/components/body_editor/multipart/`

---

## 1. Goal
Optimize the multipart form-data body editor component, eliminating responsibility overlap between `state.rs` and `row.rs`, reducing boilerplate, improving modularity, and consolidating state definitions into `mod.rs` (following the cohesive pattern of `kv_table.rs`):
- `mod.rs`: Consolidates `MpTableState`, `MpRowInputs`, `reconcile`, and `render_multipart_editor`.
- `row.rs`: Pure row presentation element dispatching UI actions via `RowHandles::mutate`.
- `file_picker.rs`: Focused native async file dialog widget.
- `state.rs`: Removed by merging into `mod.rs`.

---

## 2. Context & Root Cause Analysis
Previously:
- `row.rs` and `state.rs` both held handles to `WorkspaceDataState` and `RequestSessionState`.
- `state.rs` was a standalone file replicating the `KvTableState` state management pattern.
- Consolidating `state.rs` into `mod.rs` matches the pattern used by `kv_table.rs`, keeping the state model directly adjacent to the editor entrypoint while maintaining row presentation modularity.

---

## 3. Architectural Decisions
1. **Merge `state.rs` into `mod.rs`**:
   - `mod.rs` now contains `MpRowSnapshot`, `RowMeta`, `MpRowInputs`, and `MpTableState` alongside `render_multipart_editor`.
   - `row.rs` and `file_picker.rs` remain modular child submodules (`super::MpTableState`, `super::MpRowSnapshot`).
   - Remove `crates/app/src/components/body_editor/multipart/state.rs`.

2. **Clean Modularity & LOC Balance**:
   - `mod.rs`: ~370 LOC (well below the ~650 LOC ceiling in AGENTS.md).
   - `row.rs`: ~208 LOC.
   - `file_picker.rs`: ~95 LOC.

---

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).
