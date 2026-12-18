# 2026112201 — Modal Package Cleanup (P1–P4)

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Đặc tả nền [008](../008-ui-ux-enhancements/spec.md) · Kế hoạch gốc `2026112201`

## Goal

Cải tiến package `crates/app/src/modals/` sau đợt audit 2026-11-22: dọn dead code, giảm
boilerplate lặp, tuân thủ ngưỡng 650 LOC, tách service khỏi state, và chuẩn hóa checklist
khi thêm modal mới. Không thay đổi behavior hay restyle UI.

## Context

- Đợt refactor trước (2026112101-modal-registry-and-umbrella) đã đưa registry API
  `ModalState::open/close/toggle(kind, ModalPayload)` vào `state/modal_state.rs`, gom
  components vào `src/modals/` umbrella, và đổi `Dialog` → `Modal` (2026-11-22).
- Audit phát hiện: hai cơ chế ESC song song (raw `on_key_down` trong `Modal` shell +
  global `escape → DismissModal` action); tham số chết `_send_request_cb`; 6 modal lặp
  cùng closure `on_close`; icon loader trùng nhau ở About modal/tab; 4 setter lặp
  `AppSettings::load/mutate/save`; `var_table.rs` 684 LOC vượt ngưỡng; logic updater
  (spawn tokio) nằm trong `ModalState`.

## Architectural Decisions

1. **Một cơ chế ESC duy nhất**: giữ global `DismissModal` action (đã cover GitModal),
   xóa nhánh ESC raw `on_key_down` trong `Modal` shell. Căn cứ: global action ăn ESC
   trước raw key handler (đã verify trong investigation trước, xem memory
   gpui-escape-action-intercept). Cần smoke test thủ công sau khi xóa.
2. **`Modal::for_kind(id, kind, &Entity<ModalState>)`**: builder tiện ích pre-wire
   `on_close` qua registry. Giữ `Modal::new` + `.on_close` cho GitModal (quản lý bởi
   `GitState`, không thuộc registry).
3. **Service tách khỏi state**: `check_for_updates` chuyển sang
   `services/update_service.rs` (Runner-style như `GitService` — struct giữ
   `Entity<ModalState>`, spawn tokio từ `&mut App`). `UpdateStatus` vẫn là state, nằm ở
   `ModalState`.
4. **Dedupe primitives, không gộp layout**: About modal và Settings About tab giữ hai
   layout riêng (modal = hero centered, tab = sections); chỉ share icon loader và row
   helper. Tuân thủ nguyên tắc "refactor không restyle UI".
5. **Split theo umbrella**: `var_table.rs` → `var_table/mod.rs` (entity + sync logic +
   tests) + `var_table/rows.rs` (render element tree, move verbatim). Module con là
   descendant nên truy cập được private fields của struct định nghĩa ở cha.
6. **`ModalState` giữ theme/network prefs** theo đúng định nghĩa AGENTS.md §2.1; chỉ
   thêm helper `persist_setting` để gọn 4 setter.

## Tích hợp hộp thoại với registry hiện tại

1. Trong [state/modal/mod.rs](../../../crates/app/src/state/modal/mod.rs), thêm `ModalKind`, định nghĩa `ModalPayload` nếu cần tham số, kiểm tra `reset_transient_ui` và `apply_payload`.
2. Dùng `open`, `close` và `toggle` của `ModalState`. Đăng ký view trong [attach_modal_overlays](../../../crates/app/src/app/modals.rs). Kiểm tra riêng sự kiện khi mở như thay đổi môi trường đang chọn.
3. Dùng [Modal::for_kind](../../../crates/app/src/modals/modal.rs) để nối thao tác đóng. Overlay có chủ sở hữu riêng như Git dùng `Modal::new` và `on_close`. Xử lý Esc qua `DismissModal`.
4. Giữ chiều cao ổn định khi đổi tab. Cho phần cuộn dùng `flex_1()` và `min_h(px(0.))`. Đặt ID cho vùng cuộn và kiểm tra lại chỉ số hàng khi thêm scrollbar. Thử mở lại sau khi đóng bằng Esc và bằng nền.

## Công việc

Xem [danh sách công việc](tasks.md), gồm các bước triển khai và kiểm tra AC-01, AC-02 của [đặc tả](spec.md).

## Risk Mitigation

- ESC: nếu smoke test phát hiện ESC trong modal không còn hoạt động (global action bị
  input nào nuốt), khôi phục nhánh ESC trong `Modal` shell.
- Split `var_table`: render body move nguyên văn, không đụng logic sync; test
  `test_env_var_table_event_driven_sync` phải vẫn pass.
- UpdateService: giữ nguyên guard `Checking` + oneshot channel; `App::spawn` closure
  single-param (gpui-kit 0.10), entity capture thay cho `this` của `Context::spawn`.
- Không restyle: mọi style call giữ nguyên khi move.

## Verification Steps

```bash
cargo fmt --check
cargo test          # gồm test EnvVarTable hiện hữu
cargo clippy --all-targets -- -D warnings
```

Smoke test thủ công: mở từng modal (env/settings/workspace/import/export/about,
command palette, git modals) → ESC đóng modal; backdrop click + nút X vẫn đóng.
