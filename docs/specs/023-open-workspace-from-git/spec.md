# Mở workspace từ Git

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [006](../006-git-sync-and-collaboration/spec.md) · Kế hoạch gốc `2026112801`

## Mục tiêu ban đầu

Cho phép clone workspace Zest từ URL Git qua HTTPS hoặc SSH, kiểm tra metadata rồi mở bản clone cục bộ trong app.

## Tiêu chí nghiệm thu

- **AC-01** Clone qua HTTPS hoặc SSH và mở bản cục bộ khi metadata ở thư mục gốc hợp lệ.
- **AC-02** Nếu metadata lỗi, không chuyển workspace và cho phép người dùng thử lại.
