# Zest workspace instructions

## 1. Project overview

Zest is a local-first API client built with Rust and GPUI.

### 1.1 Workspace layout

- `crates/core` owns domain models, storage, networking, scripting and format conversion.
- `crates/app` owns the native UI, state, background services and platform integration.
- [Documentation](docs/README.md) covers features, the roadmap and technical debt.

## 2. Architecture

### 2.1 State ownership

- Keep `AppState` an initialization container for nine entities. Workspace owns lifecycle, HTTP and cookies. Collection owns requests, folders, pins and inheritance. Environment owns variables. Persistence owns writes, watching and conflicts. Sidebar owns navigation. Modal owns dialogs, network settings, theme and layout. Git owns VCS state. Session owns active selection, tabs and send status. Response owns results, logs and caches.
- Avoid monolithic state and views. Pass child views only the entities they use. Never pass `AppState`.
- Store only `active_request_id` for the session's request reference. Borrow requests from `CollectionState`, which also owns `scratch_request`.

### 2.2 Rendering and concurrency

- Keep `AppView::render()` pure for 60/120 FPS. Build elements without synchronization, mutation or I/O.
- Route cross-entity synchronization and input updates through typed events in `workspace_event_handler.rs` using `cx.emit` and `cx.subscribe` or `cx.subscribe_in`. Observers in `subscriptions.rs` may only call `cx.notify()`.
- Keep blocking I/O, directory scans, subprocesses and JavaScript off the UI thread. Run HTTP and QuickJS through `HttpEngine::execute` on Tokio. Run Git via `GitService` on `cx.background_executor()` with `loading` or `is_syncing` guards.

### 2.3 Caching and persistence

- Bound session response caches with `LruMemoryCache` at 100 entries and 50 MB. Share `Arc<HttpResponseRecord>` and cache Pretty/Raw formatting per Arc pointer using `CachedResponseFormat`.
- Require `#[serde(deny_unknown_fields)]` on storage models. Avoid catch-all fields.
- Apply YAML-backed edits in memory immediately. Queue coalesced, revision-ordered snapshots through `PersistenceCoordinator`.
- Write via `AtomicWriter`, staging in `.local/tmp/` and recording SHA-256 `DiskFingerprints` before writes. Ignore matching watcher events and surface conflicts instead of overwriting pending edits.

## 3. Code quality

- Keep source files under roughly 650 lines. Split larger modules by responsibility.
- Fix warnings at the source. Never suppress dead code or Clippy lints across crates or modules. Explain any narrowly scoped exception.
- Never unwrap mutex or RwLock guards. Propagate core errors with `Result` and `?`. Show UI errors through `crate::notify` or error badges.
- Use English for code, comments, error messages and commits. Keep `docs/` Vietnamese or bilingual.

## 4. Spec-Driven Development

Follow [`$sdd`](.agents/skills/sdd/SKILL.md) for feature development and implementation plans.

## 5. Technical references

Use the [feature index](docs/specs/README.md) for domain behavior and architecture. Follow [`$tech-debt-auditor`](.agents/skills/tech-debt-auditor/SKILL.md) for technical debt reviews.

## 6. Verification checklist

Run before finishing each task.

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```
