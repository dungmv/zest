# Đặc tả Kỹ thuật: Bộ Công Cụ Kiểm Thử & Tự Động Hóa Nâng Cao (Testing & Automation Suite Specification)

## 1. Bối cảnh & Giá trị Cốt Lõi
Trong quy trình phát triển phần mềm chuyên nghiệp, việc gửi từng request thủ công chỉ là bước khởi đầu. Giá trị lớn nhất mà các đội ngũ kỹ thuật phụ thuộc vào Postman nằm ở:
1. **Chạy kiểm thử hồi quy (Regression Testing):** Bấm 1 nút chạy toàn bộ 100 requests theo thứ tự logic nghiệp vụ để xác nhận hệ thống không bị lỗi sau khi deploy.
2. **Kiểm thử theo dữ liệu (Data-Driven Testing):** Chạy 1 kịch bản kiểm thử với 50 tài khoản khác nhau trong file CSV để kiểm tra quyền hạn (Role-based access).
3. **Tích hợp CI/CD (Continuous Integration):** Chạy bộ test API tự động mỗi khi có Pull Request được tạo trên GitHub/GitLab (thông qua Zest CLI).
4. **Mock Server:** Giả lập API cho Frontend / Mobile developer khi Backend chưa kịp triển khai.

Tài liệu này đặc tả chi tiết kiến trúc và triển khai cho **Giai đoạn 6 (Phase 6)**.

---

## 2. Kiến trúc dùng chung

- `crates/core` giữ storage, HTTP, interpolation và QuickJS.
- `crates/runner` (đề xuất) cung cấp `zest-runner` cho cả hai giao diện. Runner xây dựng kế hoạch, cô lập state theo iteration và phát sự kiện kết quả. Không phụ thuộc GPUI.
- `crates/app` chuyển cấu hình chạy từ UI thành kế hoạch và hiển thị tiến độ qua typed event.
- `crates/cli` (đề xuất) cung cấp binary `zest-cli` cho CI và AI agent. Các reporter dùng chung kết quả từ runner.
- Mock server và benchmark là hạng mục desktop độc lập.

---

## 3. Collection Runner UI (Trình Chạy Bộ Kiểm Thử Trên Desktop)

### 3.1 Cấu Hình Lần Chạy (Run Configuration)
Người dùng nhấp chuột phải vào một Folder hoặc Collection và chọn **"Run Collection"**:
- **Execution Order:** Danh sách các request sẽ chạy (có thể kéo thả để đổi thứ tự, bật/tắt checkbox để bỏ qua request).
- **Iterations:** Số lần lặp lại kịch bản (mặc định: `1`).
- **Delay:** Thời gian nghỉ giữa các request (mặc định: `0 ms`, tùy chỉnh `100ms - 5000ms` để tránh bị rate limit).
- **Data File:** Chọn file `data.csv` hoặc `data.json`.
- **Stop Run If An Error Occurs:** Tùy chọn dừng chạy ngay khi có test thất bại.
- **Keep Variable State:** Tùy chọn lưu lại các biến môi trường thay đổi sau khi runner kết thúc.

### 3.2 Giao Diện Giám Sát Tiến Độ (Live Progress Monitor)
- **Header:** Hiển thị Progress bar (`Running request 14/50...`), tổng thời gian chạy (`1.8s`), số bài kiểm tra đã đỗ (`38 passed`) / trượt (`1 failed`).
- **Bảng Kết Quả Chi Tiết:**
  - Cột 1: Thứ tự & Trạng thái (`✓ 200 OK` xanh lá hoặc `✗ 500 Internal Error` đỏ).
  - Cột 2: Tên Request (ví dụ: `Auth > POST /login`).
  - Cột 3: Thời gian phản hồi (`42 ms`).
  - Cột 4: Kết quả Tests (`Pass 3/3`, nhấp vào để bung rộng xem chi tiết từng assertion).

---

## 4. Data-Driven Testing (Kiểm Thử Theo Dữ Liệu)

### 4.1 Cấu trúc File Dữ liệu (`users.csv`):
```csv
username,password,expected_role,expected_status
admin@test.com,Secret123!,ADMIN,200
user1@test.com,UserPass123,MEMBER,200
banned@test.com,Pass1234!,BANNED,403
invalid_user,wrong_pass,NONE,401
```

### 4.2 Ánh xạ dữ liệu

Mỗi hàng tạo một iteration độc lập. Template dùng `{{username}}`. Script dùng API chỉ đọc `z.data.get` dự kiến bổ sung ở Phase 6. Trong cùng một iteration, các step chia sẻ cookie và biến do script cập nhật. Giá trị trong CSV là chuỗi.

```javascript
const expectedStatus = Number(z.data.get("expected_status"));
z.test("Expected status", () => {
    z.assert(z.response.status === expectedStatus);
});

if (z.response.status === 200) {
    z.test("Expected role", () => {
        z.assert(z.response.json().user.role === z.data.get("expected_role"));
    });
}
```

---

## 5. Zest CLI cho CI và AI agent

[Spec 003](../003-scripting-and-testing-engine/spec.md#zest-cli) là nguồn chuẩn cho manifest suite, schema JSON, selector, exit code, báo cáo và giao thức cập nhật test. Desktop có thể tạo kế hoạch tạm từ folder. CLI chạy suite đã lưu với các bước setup và kiểm chứng rõ ràng.

```bash
zest-cli validate --suite checkout --env ci
zest-cli run --suite checkout --env ci --reporters console,json,junit
```

---

## 6. Trình Giả Lập API Cục Bộ (Local Mock Server)

### 6.1 Cơ Chế Hoạt Động
- Sử dụng crate **`axum`** nhúng bên trong ứng dụng.
- Lắng nghe tại `http://127.0.0.1:port` (người dùng chọn cổng tùy ý hoặc random port).
- Phân tích cây request trong collection:
  - Nếu request có lưu **Response Examples** (ví dụ: `200 Success`, `400 Bad Request`), Mock Server tự động trả về example tương ứng.
  - Hỗ trợ Mock theo Header (ví dụ: gửi header `X-Mock-Status: 404` sẽ trả về mock response 404).
  - Tự động thêm CORS headers (`Access-Control-Allow-Origin: *`) để ứng dụng React/Vue/Flutter chạy trên trình duyệt gọi trực tiếp không bị chặn.

---

## 7. Stress & Benchmark Testing (Đo Lường Hiệu Năng)

- **Cấu hình Benchmark:**
  - Concurrency: `1..50` luồng gửi đồng thời (Tokio async workers).
  - Duration: `10s..60s` hoặc Total Requests: `100..10,000`.
- **Thống kê phân phối độ trễ (Latency Distribution):**
  - Minimum, Maximum, Average (Mean).
  - Percentiles: `P50` (Median), `P90`, `P95`, `P99`.
  - Thông lượng: Số requests xử lý thành công mỗi giây (Requests/sec - RPS).
  - Tỷ lệ lỗi mạng & HTTP 5xx.

---

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)
