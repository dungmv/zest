# Đối chiếu thiết kế — Xác thực và kế thừa

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tổng hợp từ đặc tả nền khi chuyển đổi tài liệu.

## Dùng chung quy tắc kế thừa

[transport/hierarchy.rs](../../../crates/core/src/transport/hierarchy.rs) dùng `HeaderMerger` để lưu thứ tự khóa và thay cặp giá trị, nguồn khi gặp khóa trùng. `resolve_hierarchical_headers_and_auth` áp dụng cả request. `resolve_inherited_headers` chỉ chiếu các dòng tổ tiên, gắn `overridden_by_request` cho `components/request_composer/headers_tab.rs`. Giữ logic này ở core để giao diện và lúc gửi cho cùng kết quả.

`resolve_inherited_auth` duyệt ngược chuỗi folder rồi đến workspace. Dùng cùng `ApiKeyLocation` cho OpenAPI, Postman, cURL và transport để giữ đúng vị trí header hoặc query.

Tài liệu liên quan — [019](../019-merge-inherited-headers-into-headers-tab/spec.md)

## Kiểm chứng

Chạy `cargo test -p zest-core transport::hierarchy`. Kiểm tra nguồn và thứ tự bằng `test_inherited_headers_sources_and_override_flag` và trường hợp tắt dòng bằng `test_inherited_headers_disabled_row_still_shadows_ancestor`.
