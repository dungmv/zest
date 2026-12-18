# Công việc — Tổ chức lại module modal

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Ô trống biểu thị chưa có xác nhận riêng cho từng bước trong lần chuyển tài liệu. Đối chiếu kết quả cũ trước khi thực hiện lại.

## Triển khai

- [ ] T001 **P1.2 + P4.10 — Router cleanup**: bỏ `_send_request_cb` khỏi
   `attach_modal_overlays` + call site; bỏ block clone eager 8 entity, clone theo arm.
- [ ] T002 **P1.1 — ESC path**: xóa `close_cb_escape` + `on_key_down` ESC trong `modal.rs`,
   cập nhật doc comment.
- [ ] T003 **P2.3 — `Modal::for_kind`**: thêm constructor; đổi 6 modal registry
   (env/settings/workspace_setting/import/export/about) sang `for_kind`, dọn import
   `ModalKind` thừa.
- [ ] T004 **P2.4 + P4.9 — About dedupe**: gộp `about_app_icon` (1 loader dùng chung), gộp
   `render_meta_row`/`render_spec_row` thành `render_info_row` pub ở `about_modal.rs`;
   xóa bản copy ở `about_tab.rs` (kèm `#[derive(IntoElement)]` sai vị trí trên fn).
- [ ] T005 **P2.5 — `persist_setting`**: helper load/mutate/save dùng chung cho 4 setter.
- [ ] T006 **P4.8 — `UpdateService`**: tạo `services/update_service.rs`, chuyển
   `check_for_updates`; 3 call site trong `render_update_section` gọi service; xóa
   method khỏi `ModalState`.
- [ ] T007 **P3.6 — Split `var_table`**: tạo `var_table/mod.rs` + `var_table/rows.rs`, move
   render body verbatim; tests giữ nguyên ở mod.rs.
- [ ] T008 **P3.7 — Checklist**: doc comment trên `ModalKind` liệt kê 6 touch points khi thêm
   modal mới và đối chiếu [kế hoạch tích hợp](plan.md).
- [ ] T009 Verify + commit theo từng đơn vị logic.

## Đối chiếu tiêu chí

- [ ] T010 AC-01 — Mở và đóng các hộp thoại hiện có không làm thay đổi giao diện hoặc hành vi.
- [ ] T011 AC-02 — Router chỉ lấy dữ liệu cần thiết cho hộp thoại đang hiển thị.
