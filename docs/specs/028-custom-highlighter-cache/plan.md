# Kế hoạch — 028 Tối ưu bộ nhớ đệm cho highlighter JSON và XML

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md)

## Quyết định sau kiểm chứng

Dùng DisplayMap của GPUI làm nơi lưu vùng gập. Hai highlighter giữ bản Rope và chuỗi mới nhất. JSON dùng chung các vùng comment, XML mượn tên thẻ từ chuỗi. Khai báo trực tiếp Ropey đang có trong GPUI để kiểm tra định danh O(1). Khi Format, xác thực riêng trên bản chỉ thay comment đã đóng bằng khoảng trắng. Xem [số đo và kiểm thử](tasks.md).

## Phạm vi và hiện trạng trước thay đổi

Theo [kế hoạch UI](../008-ui-ux-enhancements/plan.md), giữ xử lý trong vòng đời highlighter. Không thêm state toàn cục, công việc trong render, I/O hay thay đổi persistence.

- [json.rs](../../../crates/app/src/components/common/editor/json.rs) và [xml.rs](../../../crates/app/src/components/common/editor/xml.rs) lưu Rope và String trong `update`, sau đó `fold_ranges` lại gọi `text.to_string()`. JSON còn chạy [comment_ranges](../../../crates/core/src/jsonc.rs) lần thứ hai.
- [InspectorDisplays](../../../crates/app/src/app/inspector_displays.rs) thay toàn bộ response. [ComposerInputs](../../../crates/app/src/components/request_composer/composer_inputs.rs) có cả sửa từng phần và đổi trạng thái folding. Cần đo cả hai.
- Trong gpui-base 1.0.0, DisplayMap đã lưu ứng viên gập. Mặc định `fold_ranges_for_edit` gọi lại `fold_ranges`. Chưa có bằng chứng mỗi lần cuộn đều tính lại.

## Trình tự và quyết định

1. **Đo trước khi sửa (AC-01–04).** Chốt kết quả mẫu của styles và cặp dòng bắt đầu/kết thúc. Dùng bộ đếm chỉ trong test cho số lần tạo String toàn văn bản, quét comment, gọi và thực sự chạy thuật toán gập. Phân nhóm theo editor và lần update. Đo riêng lượt gọi trực tiếp trong test và lượt GPUI phát sinh.
2. **Dùng chung văn bản (AC-01, AC-04).** Tách hàm tính vùng gập nhận `&str` trong từng module. Dùng `cached_str` làm nguồn cho styles và folding khi Rope trùng bản đã cập nhật. Chuỗi rỗng là nội dung hợp lệ. Chuyển các test gán tay trường nội bộ sang cùng hàm chuẩn bị dữ liệu với update. Giữ thuật toán quét và sắp xếp hiện tại.
3. **Dùng chung comment (AC-02).** Truyền slice các byte range đã tính trong update vào hàm gập JSON. Duyệt một chiều, đếm LF trong comment nhiều dòng, giữ xử lý escape và chuỗi. Giữ nguyên API quét comment trong core và lớp EnvEditorDecorations. XML giữ quy tắc riêng cho comment, CDATA và thẻ.
4. **Quyết định nơi cache (AC-03).** Nếu GPUI chỉ yêu cầu một lần mỗi bản, dùng cache của DisplayMap và ghi số đo. Nếu có gọi lặp, thử `OnceCell<Vec<FoldRange>>` cục bộ, tính khi được hỏi lần đầu, xoá ngay khi update kể cả lúc folding tắt. Cache được cả kết quả rỗng. Trait trả Vec sở hữu nên vẫn cần clone khi trả kết quả. Chỉ giữ cache bổ sung khi đo được lợi ích sau khi tính cả clone và bộ nhớ giữ lại.
5. **Rà soát tương thích (AC-04).** Khi chưa có snapshot hoặc Rope không trùng, tính trực tiếp trên đối số với comment tương ứng, không ghi đè snapshot đang dùng cho styles. Không cache màu theo theme hay trạng thái đóng/mở khối.

## Báo lỗi dấu phẩy cuối khi Format (AC-05, AC-06)

- [jsonc::format](../../../crates/core/src/jsonc.rs) đang xác thực bằng `to_json`, vốn loại cả dấu phẩy cuối nên che mất lỗi. Tách bước xác thực Format khỏi bước chuyển đổi dùng cho gửi HTTP, script và export. Giữ nguyên các luồng đó.
- Dùng tokenizer hiện có để thay riêng comment đã đóng bằng khoảng trắng trên bản dùng để kiểm tra, bảo toàn xuống dòng và vị trí byte. Giữ mọi dấu phẩy, chuỗi và comment chưa đóng để `serde_json::from_str` phát hiện lỗi ở mọi cấp. Tránh dùng `comment_ranges` trực tiếp vì hàm này nhận cả comment chưa đóng.
- Khi parse lỗi, trả lỗi kèm dòng và cột qua [format_jsonc_editor](../../../crates/app/src/components/common/format_json.rs). Dùng nhánh Invalid JSON hiện có. Không gọi `replace_all`, không đánh dấu dirty, không tạo bước Undo hoặc phát sinh ghi dữ liệu từ Format.
- Khi hợp lệ, giữ cách định dạng hiện tại từ nguồn gốc, bao gồm comment và dấu phẩy trong chuỗi. Chỉ cập nhật editor nếu kết quả thay đổi.

## Rủi ro và giới hạn

- Không nhận diện bản bằng độ dài hoặc địa chỉ tham chiếu. Ưu tiên kiểm tra định danh O(1) của Ropey 2.0.0-beta.1 qua `extra::esoterica::ropes_are_instances` nếu dùng được. API này có thể cần khai báo trực tiếp phiên bản Ropey đã có trong đồ thị phụ thuộc. Kiểm tra Cargo tree để tránh hai phiên bản. Nếu dùng so sánh nội dung, đo riêng chi phí O(n) trước khi chọn. Hai Rope độc lập cùng nội dung có thể đi đường dự phòng.
- Không giữ lịch sử snapshot. Đo cả trường hợp chuyển từ tài liệu lớn sang nhỏ. Nếu cache thứ hai làm tăng bộ nhớ mà không giảm thời gian, bỏ riêng bước đó và ghi lý do.
- Đo trên dữ liệu giả lập, không ghi body vào log. Không dùng test thời gian tuyệt đối làm điều kiện CI.

## Phương pháp kiểm chứng

Dùng cùng máy và bản release trước/sau. Tạo JSON, JSONC và XML lồng nhau khoảng 10 KiB, 256 KiB, 1 MiB, dưới 20.000 dòng hiển thị. Kiểm tra editor thực sự được dùng. Chạy nóng 5 lượt, đo 30 lượt mỗi mẫu. Ghi trung vị và p95 cho update đến lần gập đầu, lần lấy lặp và sửa một ký tự. Ghi số vùng gập và dung lượng cache còn giữ. Đối chiếu cùng kịch bản với folding tắt.

| Tiêu chí | Kiểm chứng | Kết quả mong đợi |
|---|---|---|
| AC-01 | Test JSON/XML nhiều lần gọi styles, gồm UTF-8, CRLF và rỗng | Tối đa một lần chuyển toàn văn bản mỗi update, kết quả khớp mẫu |
| AC-02 | Mở rộng `json_highlighter_ignores_brackets_inside_comments_when_folding` với comment chưa đóng, URL và escape | Một lượt scan mỗi bản JSONC và đúng dòng gập |
| AC-03 | Đếm riêng khi mở, cuộn, gập/mở, sửa nhiều vùng và tắt/bật. So sánh với gọi lặp trực tiếp | Có số liệu quyết định nơi cache, không tính thừa khi tắt hoặc dùng lại bản cũ |
| AC-04 | Test Rope lạ trước/sau update, nội dung cùng độ dài khác cấu trúc, XML CDATA. Thử đổi request, theme, Pretty/Raw, undo và biến `{{id}}` | Không lẫn dữ liệu, màu và vùng gập đúng bản hiện hành |
| AC-05 | Thử từng mẫu lỗi trong spec, thêm `[1,]`, `{"a":1,}` và comment dòng sau dấu phẩy | Báo Invalid JSON tại lỗi đầu tiên. Văn bản, dirty và Undo không đổi dù trước đó request đã chỉnh sửa hay chưa |
| AC-06 | Format JSONC hợp lệ có comment dòng/khối, mảng lồng nhau, chuỗi `"a,}"` và `"b,]"`. Lặp Format rồi Undo | Không báo lỗi nhầm. Comment và chuỗi còn nguyên, lần hai không tạo bước Undo |

Ghi kết quả và quyết định cuối cùng vào [công việc](tasks.md).
