---
name: sdd
description: Use when creating, planning, implementing or resuming a Zest feature with Spec Kit (SDD), including requests in Vietnamese such as “tạo tính năng mới”, “viết spec” or “triển khai feature”. Handles feature IDs, colocated spec/plan/tasks, acceptance criteria and verification. Skip routine documentation edits and unrelated questions.
metadata:
  internal: "true"
---

# Zest feature development

Work from the repository root. Start with the [feature index](../../../docs/specs/README.md). Entries 001–009 are domain specs. Entries 010–027 are migrated plans. Keep historical records in the [archive](../../../docs/archive/).

## Select the scope

- Search the index, related domain specs, current implementation and tests by behavior. Reuse the owning directory for an extension or bug. Check historical task evidence before assuming a feature is missing.
- For bugs, document any missing expected behavior and add a regression test for the relevant criterion. For planned refactors, specify invariants and link relevant debt items. Routine documentation and tooling edits can proceed directly.
- For an independent feature or planned refactor, identify the relevant domains. Use a short English kebab-case slug and a descriptive title. Run the helper once, substituting the actual values.

```sh
python3 .agents/skills/sdd/scripts/new_feature.py response-bookmarks "Đánh dấu phản hồi"
```

The helper creates `docs/specs/NNN-<feature>/` using the highest three-digit ID plus one, generates `spec.md`, `plan.md` and `tasks.md` from the [document outlines](#document-outlines), and registers all three links. If the slug exists, inspect that folder before choosing another. If the index and folders disagree, reconcile the affected entry first. Never renumber existing features.

## Work through the requested stage

1. **Specify.** Before changing behavior, replace template prompts in `spec.md` with the user need, scope, exclusions and stable criteria. Link the parent spec. Each criterion needs a precondition, action and observable outcome. Cover failures and preserved data where relevant.
2. **Clarify.** Resolve questions from code and related specs first. Ask only about material choices that remain open. Record decisions and assumptions. Keep unrequested later stages as clearly labeled drafts with links to the spec.
3. **Plan.** Save every implementation plan and revision, including those from chat, planning tools or design proposals, in the feature’s `plan.md`. Map each criterion to the affected modules, design decisions, risks and verification method. Consult the owning domain specs and plans for implementation constraints. Keep optional `research.md`, `data-model.md`, `contracts/` and `quickstart.md` in the same folder.
4. **Tasks.** In `tasks.md`, use stable checkboxes such as `- [ ] T003 [AC-02] ... (sau T002)`. Name files, expected results and dependencies. Check that every criterion has implementation and verification coverage and that referenced IDs exist. Remove unused template examples.
5. **Implement.** For a feature delivery request, continue through code and tests. For a spec or planning request, stop at the requested deliverable. Keep task evidence current. When committing, include affected feature documents with the implementation. Revise requirements before adjusting design or code when scope changes.
6. **Verify.** Run the [workspace checks](../../../AGENTS.md#6-verification-checklist). Check the index and sibling links. Record a named test or reproducible manual scenario and actual outcome per criterion in `tasks.md`. Leave unverified work open. Update the spec status, roadmap and debt registry where applicable.

Return links to the feature files, verification results and any unresolved scope. Keep draft status distinct from shipped behavior.


## Document outlines

The helper reads the three Markdown blocks below. Keep the file headings and code fences intact when editing the content.

### spec.md

```markdown
# <NNN> — <Tên tính năng>

## Nhu cầu người dùng

<Ai cần thực hiện thao tác nào và để đạt mục đích gì?>

**Trạng thái** — Đề xuất / Đang triển khai / Đã kiểm chứng

### Mục tiêu và phạm vi

- Người dùng cần làm gì và trong hoàn cảnh nào?
- Thay đổi này bao gồm và loại trừ những gì?

### Điểm cần làm rõ

<Câu hỏi ảnh hưởng đến hành vi và quyết định đã thống nhất>

### Hành vi mong đợi

Mô tả đầu vào, kết quả quan sát được, cách xử lý lỗi và ảnh hưởng đến dữ liệu hiện có. Nêu ràng buộc về tương thích, hiệu năng hoặc bảo mật nếu có.

### Tiêu chí nghiệm thu

| Mã | Điều kiện ban đầu | Thao tác | Kết quả mong đợi |
|---|---|---|---|
| AC-01 | <Trường hợp hợp lệ> | <Thao tác> | <Kết quả kiểm tra được> |
| AC-02 | <Trường hợp biên hoặc lỗi> | <Thao tác> | <Phản hồi và trạng thái dữ liệu> |

### Kiểm chứng

Liên kết tiêu chí với phương pháp kiểm tra trong `plan.md` và kết quả thực tế trong `tasks.md` cùng thư mục.
```

### plan.md

```markdown
# Kế hoạch — <NNN> <Tên tính năng>

## Phạm vi

<Tham chiếu mục trong spec.md, mã tiêu chí, tài liệu nền và ràng buộc kỹ thuật>

## Quyết định kiến trúc

<Các module bị ảnh hưởng, phương án lựa chọn và lý do. Mô tả luồng sự kiện, xử lý nền và lưu trữ nếu liên quan.>

## Rủi ro và tương thích

<Trường hợp biên, dữ liệu hiện có, cách phòng tránh hoặc khôi phục>

## Phương pháp kiểm chứng

| Tiêu chí | Bài kiểm thử hoặc thao tác | Kết quả mong đợi |
|---|---|---|
| AC-01 | <Điều kiện và cách kiểm tra> | <Kết quả quan sát được> |
| AC-02 | <Tình huống lỗi> | <Trạng thái sau lỗi> |

Ghi thứ tự thực hiện, phụ thuộc và kết quả trong `tasks.md` cùng thư mục.
```

### tasks.md

```markdown
# Công việc — <NNN> <Tên tính năng>

Đối chiếu tiêu chí trong `spec.md` với phương pháp kiểm chứng trong `plan.md`. Giữ nguyên mã khi thêm hoặc sắp xếp lại công việc.

## Triển khai

- [ ] T001 [AC-01] <Viết kiểm thử hành vi chính và chỉ rõ file liên quan>
- [ ] T002 [AC-01] <Triển khai hành vi và chạy kiểm thử> (sau T001)
- [ ] T003 [AC-02] <Xử lý trường hợp lỗi và bổ sung kiểm thử hồi quy> (sau T002)

## Kiểm chứng

- [ ] T004 Chạy `cargo fmt --check`, `cargo test` và `cargo clippy --all-targets -- -D warnings`.
- [ ] T005 Ghi kết quả theo từng tiêu chí và cập nhật trạng thái đặc tả.

| Tiêu chí | Tên test hoặc bước tái hiện | Kết quả thực tế | Phần còn thiếu |
|---|---|---|---|
| AC-01 | <Cách kiểm tra> | Chưa kiểm tra | <Ghi chú> |
| AC-02 | <Cách kiểm tra> | Chưa kiểm tra | <Ghi chú> |
```
