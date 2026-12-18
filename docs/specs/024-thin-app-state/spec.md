# Thu gọn state ứng dụng

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [001](../001-core-http-foundation/spec.md) · Kế hoạch gốc `2026112802`

## Mục tiêu ban đầu

Giữ `crates/app/src/state/` là nơi sở hữu dữ liệu hiện tại của ứng dụng, áp dụng các chuyển đổi trạng thái và phát sự kiện GPUI. Chuyển quy tắc nghiệp vụ dùng chung về `zest-core`, điều phối I/O về `services`, và dữ liệu trình bày cục bộ về component hoặc modal tương ứng.

## Tiêu chí nghiệm thu

- **AC-01** Entity GPUI giữ trạng thái, áp dụng thay đổi và phát sự kiện, còn service điều phối I/O.
- **AC-02** Quy tắc dùng chung chuyển vào core và dữ liệu trình bày chỉ tồn tại trong giao diện liên quan.
