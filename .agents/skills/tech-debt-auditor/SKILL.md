---
name: tech-debt-auditor
description: >-
  Use this skill to audit, diagnose, track, and resolve technical debt, anti-patterns,
  performance bottlenecks, and memory leaks across zest-core and zest.
metadata:
  internal: "true"
---

# Zest technical debt audit

Read the [workspace standards](../../../AGENTS.md) and [debt registry](../../../docs/technical-debt.md). Use the [feature index](../../../docs/specs/README.md) to find the relevant design and tests. For an audit request, report findings without changing behavior. Apply fixes only within the requested scope.

## Trace and verify

1. Establish the review scope and baseline. Inspect the diff, relevant callers and existing tests. Distinguish regressions from known deferred work.
2. Use the following probes to locate risks. Confirm the execution path, ownership and failure condition before reporting an issue.

| Risk | What to trace |
|---|---|
| Oversized modules or state | Inspect files over roughly 650 lines and structs over 15 fields for independent responsibilities. |
| Impure rendering | Follow render helpers into synchronization, disk access and entity mutations. |
| Observer side effects | Trace state changes to typed subscriptions. Inspect observers for diffing, writes and feedback loops. |
| Lost edits | Follow an edit through queued revisions, watcher reconciliation and workspace changes. Check failure and retry behavior. |
| Memory growth | Check both byte and item bounds, including streaming queues and response copies. |
| UI stalls | Locate the executor used for filesystem operations, subprocesses, network calls and scripts. |
| Schema and lock failures | Check unknown YAML keys, catch-all fields and poisoned lock handling. |

```sh
find crates -type f -name '*.rs' -exec wc -l {} + | awk '$1 > 650 && $2 != "total"' | sort -rn
```

3. Rank confirmed issues by impact. Include the file and line, triggering conditions, user-visible consequence, evidence and a focused fix. Identify uncertain findings and gaps in coverage.
4. When tracking debt, use the existing registry for open and intentionally deferred items. Preserve existing IDs. Record resolved work in the relevant feature documents and remove closed entries from the active list. Use [`$sdd`](../sdd/SKILL.md) for implementation plans.
5. For fixes, capture a failing case and add regression coverage. Run the [workspace checks](../../../AGENTS.md#6-verification-checklist) and report what remains unverified.

## Refactoring checks

- Split inherent methods across modules as needed. Keep a single implementation of each trait for a given type. Follow Rust module paths, using `#[path]` only for nonstandard locations. Check re-exports and imports used by `super::*`.
- Keep structural changes separate from restyling. Compare rendering calls and behavior before and after extraction. Group related fields and keep render helpers focused on one tab or section.
- When moving tests, preserve whitespace in raw strings, YAML fixtures and diff literals. Use temporary workspaces. Verify `AppSettings::config_file_path()` points to an isolated directory before writing settings. An explicit `ZEST_CONFIG_DIR` takes precedence over the test default.
