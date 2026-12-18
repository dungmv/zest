# Đặc tả Kỹ thuật: Scripting Engine, Kiểm thử & Tự động nối Request (Scripting & Automation Engine)

## 1. Tầm quan trọng của Scripting
Trong kiểm thử API thực tế, các requests hiếm khi đứng độc lập. Một quy trình phổ biến luôn bao gồm:
1. Gửi request `POST /auth/login` với username/password.
2. Server phản hồi chứa JSON `{ "token": "ey..." }`.
3. Script tự động đọc `token`, lưu vào biến môi trường `{{access_token}}`.
4. Các request tiếp theo (ví dụ: `GET /users/me`) sử dụng `Authorization: Bearer {{access_token}}` mà không cần người dùng copy-paste thủ công bằng tay.

Tương tự, với Pre-request scripts:
- Tự động sinh `X-Timestamp` (thời gian hiện tại).
- Tự động tính chữ ký mật mã `HMAC-SHA256(secret, timestamp + body)` trước khi gửi lên API thanh toán/ngân hàng.

---

## 2. API JavaScript hiện có

Zest cung cấp `z` và `console` trong từng lần chạy. Các tên `client.*` và `pm.*` trong [thiết kế ban đầu](../../archive/scripting-design.md) không được đăng ký làm bí danh. Khi nhập script Postman, đối chiếu các lời gọi trước khi chạy.

| Phạm vi | API | Hành vi |
|---|---|---|
| Cả hai giai đoạn | `z.environment.get(key)`, `set(key, value)`, `unset(key)` | Đọc, ghi và xóa biến. Giá trị mới có hiệu lực trong script và thay đổi được trả về cho ứng dụng. `z.global` và `z.globals` cùng trỏ tới đối tượng này. |
| Cả hai | `z.variables.get(key)`, `set(key, value)`, `has(key)` | Khởi tạo từ môi trường hiệu lực. Thay đổi chỉ tồn tại trong bản đồ riêng của lần chạy. |
| Trước khi gửi | `z.request.headers.add(name, value)`, `z.request.body.json()`, `z.request.body.setJson(obj)` | Thêm header, đọc hoặc thay JSON cho lượt gửi. Đọc trả `null` nếu thiếu JSON hợp lệ. |
| Sau phản hồi | `z.response.status`, `time`, `headers`, `text()`, `json()` | Mã HTTP, thời gian tính bằng ms và header với tên viết thường. `json()` dùng JSON.parse nên có thể ném lỗi nếu nội dung bị cắt hoặc sai định dạng. |
| Sau phản hồi | `z.test(name, callback)`, `z.assert(condition, message)` | Ghi kết quả từng test. Assertion sai làm test thất bại. Trước khi gửi, `z.test` không chạy callback. |
| Cả hai | `z.crypto.hmacSha256(secret, data)`, `md5(data)`, `base64Encode(text)`, `base64Decode(text)` | Hai hàm băm trả chuỗi hex. |
| Cả hai | `console.log/info/debug/warn/error` | Ghi nguồn, thời điểm, mức và nội dung vào Console. Debug dùng cùng mức với Log. |

## 3. Ví dụ nối request

Trong tab Tests của request đăng nhập, kiểm tra phản hồi rồi lưu token. Request kế tiếp dùng `Bearer {{access_token}}`.

```javascript
z.test("Login returns a token", () => {
    z.assert(z.response.status === 200, "Expected HTTP 200")
    const body = z.response.json()
    z.assert(Boolean(body && body.token), "Missing token")
    z.environment.set("access_token", body.token)
})
```

## 4. Giới hạn và kiểm chứng

- Mỗi lần chạy có ngữ cảnh riêng. Không cấp quyền truy cập hệ thống tệp, tiến trình hoặc socket trực tiếp. Script bị giới hạn thời gian và bộ nhớ theo [thiết kế sandbox](plan.md).
- Phần body mà script đọc tối đa 10 MiB. Đoạn cuối thiếu byte do cắt UTF-8 được bỏ đi. Dữ liệu không phải UTF-8 hợp lệ cho kết quả chuỗi rỗng.
- Khi test thất bại, kiểm tra tên test và lỗi trong inspector. Khi nối request, kiểm tra giá trị được dùng ở lượt sau mà không ghi token vào log.
- Xem [danh sách biến động](../007-developer-tools-codegen-diff-docs/spec.md) và [thứ tự nội suy](../026-resolve-request-urls-at-execution/plan.md).

---

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tài liệu liên quan — [Ghi chú Phase 1](../../archive/phase1-implementation-notes.md)
