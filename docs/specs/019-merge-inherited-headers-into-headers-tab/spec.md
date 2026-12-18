# Header kế thừa và xác thực

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [005](../005-advanced-auth-and-inheritance/spec.md) · Kế hoạch gốc `2026112401`

## Mục tiêu ban đầu

Consolidate the orphaned `crates/app/src/components/inherited_headers.rs` into the request composer's `headers_tab.rs` component, unify the secret masking utility, and eliminate logic duplication between UI Auth header preview and runtime transport execution.

## Tiêu chí nghiệm thu

- **AC-01** Tab Headers hiển thị các header kế thừa cùng header của request.
- **AC-02** Xem trước xác thực dùng cùng quy tắc với khi gửi và che thông tin bí mật.
