# Đối chiếu thiết kế — Nhập và xuất dữ liệu

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tổng hợp từ đặc tả nền khi chuyển đổi tài liệu.

## Chuyển đổi và ghi dữ liệu

1. [importers/mod.rs](../../../crates/core/src/importers/mod.rs) chọn `parse_postman` hoặc `parse_openapi` qua `parse_content`. Cả hai trả `ImportResult` với các thư mục, request và môi trường. Kiểu `ImportedRequest` cũng là đầu vào của [bộ xuất OpenAPI](../013-openapi3-export/plan.md).
2. `split_folder_segments` và `push_folder_chain` tạo từng tiền tố đường dẫn một lần bằng `HashSet<Vec<String>>`. Chỉ gắn mô tả cho nút lá. Để storage tạo slug ASCII theo từng đoạn. `apply_import_to_workspace` có thể tạo thư mục bao ngoài theo `create_enclosing_folder` rồi sắp xếp theo độ sâu để tạo cha trước con.
3. [Import modal](../../../crates/app/src/modals/import_modal/mod.rs) ghi trên worker. Khi hoàn tất, kiểm tra `Arc::ptr_eq` với store hiện tại trước khi gọi `CollectionState::finish_import` để phát `CollectionEvent::ImportApplied`. Kết quả đến muộn không được cập nhật cây của workspace khác.

## Giới hạn khi đọc OpenAPI

- [resolve_ref](../../../crates/core/src/importers/openapi/mod.rs) chỉ theo tham chiếu nội bộ bắt đầu bằng `#`. Dùng JSON Pointer và tập `visited` trong vòng lặp tối đa 32 bước. Trả về nút hiện tại nếu gặp vòng, con trỏ thiếu hoặc tham chiếu ngoài tài liệu.
- [extract_request_body](../../../crates/core/src/importers/openapi/body.rs) bỏ tham số sau `;` và khoảng trắng khi so khớp MIME. Ưu tiên JSON, multipart, form URL-encoded rồi mới lấy media type đầu tiên làm raw. Với Swagger 2.0, xét `formData` ở cả path và operation cùng `consumes` và kiểu trường.
- Khi đọc biểu mẫu, chặn độ sâu lớn hơn 16 và theo dõi tham chiếu đã thăm. Duyệt thuộc tính và các nhánh `allOf`. Nếu chưa có trường, xét biến thể đầu tiên của `oneOf` hoặc `anyOf`. Sau đó thử `example` hoặc `default` của schema, `example` của media rồi phần tử đầu của `examples`. Chấp nhận object hoặc chuỗi cặp khóa và giá trị.

## cURL

[subscriptions.rs](../../../crates/app/src/app/subscriptions.rs) kiểm tra `is_curl_command` khi nội dung thanh URL thay đổi. Đọc tiền tố bằng `str::get` để an toàn với UTF-8. Trong [curl/mod.rs](../../../crates/core/src/curl/mod.rs), chuẩn hóa dấu nhắc và nối dòng theo shell trước khi tách token và ánh xạ thành `RequestItem`. Xem [giới hạn nội suy khi sao chép](../026-resolve-request-urls-at-execution/plan.md).

Tài liệu liên quan — [013](../013-openapi3-export/spec.md)

## Kiểm chứng

- `cargo test -p zest-core importers::` bao gồm `test_openapi_circular_ref_safety`, `test_openapi_3_url_encoded_with_all_of`, `test_swagger_2_form_data_multipart_and_urlencoded` cùng hai test thư mục lồng nhau và slug tiếng Việt.
- `cargo test -p zest-core curl::` kiểm tra Bash, CMD, PowerShell, tiền tố đa byte, từ chối `curl.exe` và xuất multipart.
