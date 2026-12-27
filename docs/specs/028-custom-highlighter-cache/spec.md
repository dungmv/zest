# 028 — Tối ưu bộ nhớ đệm cho highlighter JSON và XML

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md)

**Trạng thái** — Đã triển khai và kiểm chứng bằng kiểm thử tự động. Xem giới hạn phép đo trong [kết quả](tasks.md).

## Nhu cầu người dùng

Khi sửa request hoặc mở response có nhiều khối lồng nhau, người dùng cần editor phản hồi nhanh và gập đúng vùng. Giữ nguyên hành vi của [giao diện](../008-ui-ux-enhancements/spec.md) và [biến môi trường](../017-editor-env-variable-decorations-and-lsp/spec.md).

## Mục tiêu và phạm vi

Giảm số lần sao chép toàn văn bản, quét comment JSONC và tính lại vùng gập trong cùng một lần cập nhật. Áp dụng cho custom highlighter JSON và XML dùng chung giữa các editor. Giữ nguyên quy tắc tô màu, cách ghép ngoặc và thẻ, thứ tự vùng gập, cách gửi và lưu dữ liệu. Khi người dùng chọn **Format** cho HTTP Body JSON, báo lỗi **Invalid JSON** nếu có dấu phẩy cuối ở bất kỳ cấp lồng nào trước `}` hoặc `]`, kể cả khi có khoảng trắng hoặc comment xen giữa. Không tự sửa khi định dạng, gõ, mở hay lưu request.

Giữ comment trong editor theo quy ước JSONC. Khi không có comment, đầu ra Format phải là JSON hợp lệ. Khi có comment, dữ liệu sau khi loại riêng comment phải là JSON hợp lệ.

Không đổi JavaScript, không thêm Tree-sitter hay masking. Tách riêng các đề xuất xử lý nền, sửa cú pháp lỗi, Fold All và thay đổi ngưỡng hiển thị response lớn.

## Tiêu chí nghiệm thu

| Mã | Điều kiện ban đầu | Thao tác | Kết quả mong đợi |
|---|---|---|---|
| AC-01 | Editor JSON hoặc XML có nội dung | Gọi `update`, lấy styles nhiều vùng, rồi lấy vùng gập trên cùng bản Rope | Highlighter chuyển toàn bộ Rope sang String tối đa một lần trong chu kỳ này. Màu và vùng gập khớp mẫu trước thay đổi. |
| AC-02 | JSONC có comment dòng, khối, ngoặc trong comment và chuỗi chứa URL | Tô màu và gập, sau đó sửa comment | Mỗi lần cập nhật chỉ gọi `comment_ranges` tối đa một lần. Vị trí comment và vùng gập phản ánh văn bản mới. |
| AC-03 | Editor có thể bật hoặc tắt folding | Đo lượt tính vùng gập khi mở, cuộn, gập, sửa và bật lại folding | Không tính trước khi chưa cần. Các lần lấy lặp thực tế cho cùng bản dùng lại kết quả ở GPUI hoặc highlighter. Mỗi highlighter chỉ giữ tối đa một bản hiện hành. |
| AC-04 | Có kết quả cũ hoặc chưa gọi `update` | Truyền Rope khác cùng độ dài, xoá hết, undo, đổi request, Pretty/Raw và theme | Không trả vùng cũ, không panic. Tô màu, biến và văn bản gốc giữ hành vi hiện có. |
| AC-05 | HTTP Body có dấu phẩy cuối như `{"items": [1, 2,],}`, `{"items":[1,2,]}`, `{"items":[1,2],}` hoặc `[1, /* note */]` | Chọn Format | Báo Invalid JSON. Giữ nguyên từng byte, trạng thái đã sửa và lịch sử Undo. |
| AC-06 | Body hợp lệ có comment và chuỗi chứa `,}` hoặc `,]` | Chọn Format hai lần rồi Undo | Giữ nội dung chuỗi và comment. Lần hai không tạo thay đổi. Undo khôi phục bản gốc. |

Các lỗi như `{,}`, `[1,,]` và comment chưa đóng vẫn phải bị từ chối theo AC-05.

## Kiểm chứng

Xem [phương pháp đo](plan.md) và [bảng bằng chứng](tasks.md). Chưa đặt mục tiêu thời gian khi chưa có số đo ban đầu.
