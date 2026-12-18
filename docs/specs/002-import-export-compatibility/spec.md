# Đặc tả Kỹ thuật: Nhập / Xuất & Tương Thích Hệ Sinh Thái (Import & Export Compatibility)

## 1. Bối cảnh & Mục tiêu
Khi Postman chuyển đổi sang chính sách lưu trữ đám mây bắt buộc (Cloud-only) vào năm 2023 và Insomnia đưa ra yêu cầu đăng nhập tài khoản bắt buộc ở phiên bản 8, hàng triệu kỹ sư trên thế giới đã tìm kiếm giải pháp thay thế mã nguồn mở, lưu trữ cục bộ (Local-first / Git-friendly).

## 2. Phạm vi hỗ trợ

| Định dạng | Nhập | Xuất |
|---|---|---|
| OpenAPI và Swagger | OpenAPI 3.0/3.1 và Swagger 2.0, JSON hoặc YAML | [OpenAPI 3.0.3](../013-openapi3-export/spec.md), JSON hoặc YAML |
| Postman | Collection v2.0/v2.1 từ JSON | Ngoài phạm vi |
| cURL | Dán lệnh Bash, PowerShell hoặc CMD | Sao chép một request dưới dạng lệnh Bash |

HAR và Bruno là đề xuất nhập dữ liệu. Zest chưa hỗ trợ nhập Insomnia. Sinh mã đa ngôn ngữ đã [loại khỏi phạm vi](../007-developer-tools-codegen-diff-docs/spec.md).

### Cấu trúc sau khi nhập

- Tách tên thư mục chứa `/` thành các cấp, giữ nguyên dấu `/` trong tên request. Ví dụ `merchant/Thông quan` có đường dẫn `collections/merchant/thong-quan/_folder.yaml` và tên hiển thị `Thông quan` nếu không tạo thêm thư mục bao ngoài.
- Giữ vị trí API key trong header hoặc query khi chuyển từ Postman hoặc OpenAPI. Xem [quy tắc kế thừa](../005-advanced-auth-and-inheritance/spec.md).
- Tham chiếu OpenAPI bị thiếu hoặc tạo chu trình phải kết thúc trong hữu hạn bước. Xem [giới hạn và cách ghi vào workspace](plan.md).

## 3. Chi tiết chuyển đổi Postman v2.1 (`postman.rs`)

### 3.1 Sơ đồ cấu trúc Postman Schema
Postman v2.1 có cấu trúc lồng nhau dạng đệ quy (`item` có thể là Request hoặc Folder chứa các `item` con):
```json
{
  "info": {
    "name": "My API Collection",
    "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"
  },
  "item": [
    {
      "name": "Auth Folder",
      "item": [
        {
          "name": "Login",
          "request": {
            "method": "POST",
            "header": [{"key": "Content-Type", "value": "application/json"}],
            "url": {
              "raw": "{{base_url}}/api/login",
              "query": [{"key": "redirect", "value": "true", "disabled": false}]
            },
            "body": {
              "mode": "raw",
              "raw": "{\"user\": \"test\"}"
            }
          }
        }
      ]
    }
  ]
}
```

### 3.2 Quy tắc Mapping:
1. **URL & Variables:**
   - Postman sử dụng cú pháp `{{variable_name}}` tương thích 100% với Zest.
   - Trường hợp `url` là String hoặc Object `{ raw: "..." }`, parser tự động chuẩn hóa về String URL và bảng Query KeyValuePair.
2. **Body:**
   - `mode: "raw"` -> `RequestBody::Json` (nếu Header có `application/json`) hoặc `RequestBody::Raw`.
   - `mode: "urlencoded"` -> `RequestBody::FormUrlEncoded`.
   - `mode: "formdata"` -> `RequestBody::Multipart`.
3. **Authentication:**
   - `type: "bearer"` -> `Auth::Bearer { token: ... }`.
   - `type: "basic"` -> `Auth::Basic { username, password }`.
   - `type: "apikey"` -> `Auth::ApiKey { key, value, add_to }`.
4. **Pre-request & Tests Script:**
   - Postman lưu trong mảng `event`:
     - `listen: "prerequest"` -> map sang `ScriptConfig.pre_request`.
     - `listen: "test"` -> map sang `ScriptConfig.post_response`.

---

## 4. Chi tiết chuyển đổi OpenAPI 3.0 / 3.1 & Swagger 2.0 (`openapi/`)

### 4.0 Dữ liệu biểu mẫu

Hỗ trợ multipart, form URL-encoded và Swagger 2.0 `in: formData`. Trường `type: file` hoặc `format: binary`/`byte` trong multipart được đánh dấu là tệp. Giữ các trường khai báo trong schema và dùng ví dụ khi schema không cung cấp trường.

### 4.1 Quy tắc sinh cây Request:
1. **Phân nhóm theo Tags:**
   - Dùng tag đầu tiên của operation làm đường dẫn thư mục. Nếu không có tag, giữ request ở gốc phạm vi nhập.

2. **Method & URL Path:**
   - Lấy URL từ `servers[0].url` (chuyển thành biến môi trường `{{base_url}}`).
   - Đường dẫn `{user_id}` tự động chuyển đổi thành cú pháp biến `{{user_id}}` hoặc path parameter trong bảng Params.
3. **Mẫu JSON Body tự động (Mock Example Generator):**
   - Đọc `requestBody.content["application/json"].schema`.
   - Nếu có `example` thì lấy trực tiếp.
   - Nếu không có, duyệt đệ quy `properties` để sinh JSON khung mẫu (ví dụ: `string` -> `"string"`, `integer` -> `0`, `boolean` -> `true`).
4. **Query & Header Parameters:**
   - Duyệt `parameters` với `in: "query"` và `in: "header"`.
   - Tự động điền giá trị `required`, `example` hoặc `default`.

---

## 5. Trải nghiệm người dùng trên UI (UI UX Flow)

1. **Dán cURL Trực Tiếp Vào Thanh URL (Inline cURL Paste & Auto-Import) — ✅ Đã Triển Khai:**
   - Người dùng chỉ cần sao chép câu lệnh cURL từ bất kỳ đâu (Chrome DevTools, Postman, Terminal, Docs) và nhấn `Ctrl + V` vào ô nhập URL.
   - Áp dụng [quy tắc nhận diện và ánh xạ cURL](../001-core-http-foundation/spec.md) khi dán vào thanh URL. Bộ phân tích từ chối `curl.exe`.
   - Toàn bộ method, url, query parameters, headers, auth và body được trích xuất ngay lập tức, thanh URL hiển thị URL sạch, các tab được cập nhật đồng bộ và Toast thông báo hiển thị kết quả.

### Đề xuất giao diện ngoài phạm vi đã xác nhận

1. **Kéo-Thả (Drag & Drop):** Người dùng có thể kéo trực tiếp file `.json` (Postman/OpenAPI) hoặc `.yaml` vào cửa sổ Zest để hiển thị dialog preview import.
2. **Import Modal (`Ctrl + I` hoặc Menu `⋮` -> Import):**
   - Hỗ trợ 3 tab:
     - **File:** Chọn file từ ổ đĩa.
     - **Raw Text / Clipboard:** Dán JSON/YAML hoặc lệnh cURL.
     - **URL:** Tải từ link công khai (ví dụ: `https://api.example.com/swagger/v1/swagger.json`).
3. **Conflict Resolution:** Khi import phát hiện trùng tên Workspace hoặc Request, cung cấp tùy chọn:
   - Ghi đè (Overwrite).
   - Đổi tên (Keep both, append `_copy`).
   - Bỏ qua (Skip).

---

[Đặc tả](spec.md) · [Kế hoạch](plan.md) · [Công việc](tasks.md) · [Danh mục](../README.md)

Tài liệu liên quan — [013](../013-openapi3-export/spec.md)
