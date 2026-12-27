# Công việc — 028 Tối ưu bộ nhớ đệm cho highlighter JSON và XML

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md)

Đường dẫn module tính từ [editor](../../../crates/app/src/components/common/editor/).

## Triển khai

- [x] T001 [AC-01, AC-02, AC-03, AC-04] Trong test của `json.rs` và `xml.rs`, chốt mẫu styles và vùng gập, thêm bộ đếm, ghi số đo ban đầu theo plan. Đối chiếu GPUI với gọi trực tiếp.
- [x] T002 [AC-01, AC-04] Tách hàm nhận chuỗi mượn trong hai module. Kiểm tra bản Rope, xử lý rỗng và đối số khác. Xác nhận chỉ tạo tối đa một String toàn văn bản cho bản hiện hành (sau T001).
- [x] T003 [AC-02] Cho hàm gập trong `json.rs` dùng lại comment ranges. Test quét một lần, sửa comment và kiểm tra offset UTF-8 (sau T002).
- [x] T004 [AC-03, AC-04] Đo lại hai module. Ghi quyết định dùng DisplayMap hoặc thử cache cục bộ theo plan. Kiểm tra xoá cache, kết quả rỗng, sửa cùng độ dài và bật/tắt folding (sau T003).

- [x] T007 [AC-05, AC-06] Trong [jsonc.rs](../../../crates/core/src/jsonc.rs), chuyển mẫu `formats_without_losing_disabled_fields_or_inline_notes` sang JSONC hợp lệ. Thêm test từ chối dấu phẩy cuối riêng ở từng cấp, cả khi có comment xen giữa và khi nhiều cấp cùng lỗi.
- [x] T008 [AC-05, AC-06] Trong `jsonc::format`, chỉ bỏ qua comment hợp lệ khi xác thực. Trả lỗi parse trước khi định dạng. Kiểm tra `to_json` vẫn hoạt động như cũ (sau T007).

## Kiểm chứng

- [x] T009 [AC-05, AC-06] Thử Format trên HTTP Body lỗi và hợp lệ qua `format_jsonc_editor`. Kiểm tra thông báo, nội dung, dirty và Undo theo plan (sau T008).
- [x] T005 [AC-01, AC-02, AC-03, AC-04] Đo release trước/sau, thử Request Composer và Response Viewer theo từng kịch bản. Ghi số liệu và quyết định giữ hoặc bỏ cache bổ sung tại đây (sau T004).
- [x] T006 [AC-01, AC-02, AC-03, AC-04, AC-05, AC-06] Chạy `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`. Điền bằng chứng và cập nhật trạng thái spec (sau T005 và T009).

## Kết quả

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test` đều đạt. Có 193 test app và 270 test core. `cargo tree -i ropey` chỉ có một phiên bản 2.0.0-beta.1.

| Tiêu chí | Bằng chứng | Kết quả |
|---|---|---|
| AC-01 | `test_json_highlighter_styles_coverage`, `test_xml_highlighter_styles`, theo dõi tạm thời trong `editor_fold_cycle` | Đạt. Khi bật folding, số lần chuyển toàn văn bản mỗi lần cập nhật giảm từ hai xuống một cho cả hai ngôn ngữ. |
| AC-02 | `json_snapshot_tracks_comments_and_rejects_stale_folds`, `json_highlighter_ignores_brackets_inside_comments_when_folding` | Đạt. Một lần lấy comment trong prepare, gập dùng lại cùng byte range. Đúng với UTF-8, CRLF, URL, escape và comment chưa đóng. |
| AC-03 | `editor_fold_cycle` và đo trực tiếp bên dưới | Đạt. GPUI gọi gập một lần sau mỗi update khi bật, không gọi thêm khi cuộn và gập/mở. Khi tắt, chỉ chuẩn bị văn bản. Dùng DisplayMap, không thêm cache hoặc clone Vec vùng gập. |
| AC-04 | `xml_snapshot_isolated_from_same_length_queries`, `response_folds_follow_pretty_raw_and_request_changes`, `test_theme_mode_switching`, các test JSON và Undo | Đạt. Truy vấn Rope khác không thay bản hiện hành. Kiểm tra theme riêng, biến nằm trong mẫu JSON và XML. |
| AC-05 | `format_rejects_trailing_commas_at_every_depth`, `format_preserves_editor_and_undo_on_invalid_json` | Đạt. Lỗi có dòng/cột, một thông báo GPUI, nội dung giữ nguyên, không phát RequestModified. Undo quay về trước lần sửa. |
| AC-06 | `format_preserves_comment_text_and_literal_commas`, `formats_without_losing_disabled_fields_or_inline_notes`, test GPUI Format, `jsonc_request_sends_json_and_preserves_the_source` | Đạt. Format lần hai không phát thêm thay đổi. Undo khôi phục bản gốc. Luồng gửi giữ hành vi cũ. |

## Đo hiệu năng

Đo riêng mã chuẩn bị văn bản và gập trước/sau trong chương trình Rust tạm, biên dịch release với Ropey cùng phiên bản. Dùng thân hàm thực tế, thay FoldRange bằng cặp chỉ số dòng và kiểm tra toàn bộ cặp trước/sau bằng nhau. Mẫu gồm các phần tử lồng nhau, mỗi phần tử ba dòng chứa chuỗi 200 chữ x. JSONC có thêm `/* ] */`. Đo 30 lượt sau 5 lượt làm nóng. Sửa một ký tự được mô phỏng bằng cách luân phiên hai Rope đã tạo sẵn. Các cột thời gian là trung vị/p95 tính bằng µs, trước → sau.

| Mẫu (KiB) | Vùng | Bộ đệm (KiB) | Chuẩn bị + gập | Gọi gập lại trực tiếp | Đổi một ký tự + gập | Tắt gập |
|---|---:|---:|---|---|---|---|
| JSON 10 | 49 | 16 | 27/31 → 14/14 | 25/25 → 13/13 | 27/27 → 14/14 | 1/1 → 1/1 |
| JSONC 10 | 47 | 17 | 39/41 → 22/23 | 33/33 → 14/15 | 39/42 → 22/23 | 6/6 → 6/6 |
| XML 10 | 48 | 16 | 17/20 → 16/17 | 17/17 → 16/16 | 17/18 → 17/17 | 1/1 → 1/1 |
| JSON 256 | 1231 | 256 | 837/941 → 362/407 | 684/767 → 308/314 | 731/910 → 370/467 | 73/114 → 22/24 |
| JSONC 256 | 1187 | 288 | 1064/1290 → 587/634 | 903/1002 → 401/415 | 1055/1156 → 560/637 | 148/154 → 137/142 |
| XML 256 | 1209 | 256 | 505/701 → 507/850 | 476/732 → 374/404 | 510/644 → 417/491 | 103/111 → 15/85 |
| JSON 1024 | 4923 | 1024 | 3066/3321 → 1547/1832 | 2731/3136 → 1231/1339 | 2970/3647 → 1602/1728 | 300/444 → 280/343 |
| JSONC 1024 | 4745 | 1152 | 4154/4541 → 2510/2963 | 3445/3963 → 1672/1724 | 4342/4712 → 2540/2798 | 821/890 → 801/822 |
| XML 1024 | 4833 | 1024 | 2024/2328 → 1878/2052 | 1831/1903 → 1633/1687 | 2147/2536 → 1842/1920 | 225/235 → 220/258 |

Bộ đệm tính theo capacity chuỗi và các range comment, chưa tính Rope chia sẻ hoặc DisplayMap. Đường tắt gập dùng cùng mã chuẩn bị ở hai lượt nên chênh lệch cho thấy nhiễu đo. XML 256 KiB có p95 tăng. Không suy ra FPS hay độ trễ toàn ứng dụng từ phép đo này. Các luồng UI được kiểm tra bằng GPUI TestAppContext, chưa thử thủ công trên cửa sổ desktop.
