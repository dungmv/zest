# Kế hoạch phát triển tính năng (Roadmap to Full Parity — 7 Phases: Phase 0 to Phase 6)

Tài liệu này xác định lộ trình phát triển toàn diện của **Zest** qua 7 giai đoạn (từ Phase 0 đến Phase 6), bắt đầu từ nền tảng gửi/nhận HTTP cốt lõi, tiếp nối bằng Scripting, Đa giao thức, Xác thực, DevTools, Khả năng tương thích Import/Export và Bộ công cụ Kiểm thử & Tự động hóa toàn diện (Testing & Automation Suite).

---

## 🎯 Giai đoạn 0: Nền Tảng Cốt Lõi — Gửi HTTP Request & Xem Phản Hồi (Core HTTP Foundation) — ✅ Đã hoàn thành (100% Implemented & Tested)
*Mục tiêu: Xây dựng nền móng vững chắc cho ứng dụng: bộ soạn thảo request đa định dạng, tầng mạng async decoupled từ luồng UI, đo lường thời gian chính xác, trình xem phản hồi đa năng và hệ thống lưu trữ file phẳng Git-native.*

1. **Bộ Soạn Thảo HTTP Request Đa Dạng (Request Builder) — ✅ Đã hoàn thành:**
   - Hỗ trợ đầy đủ phương thức: `GET`, `POST`, `PUT`, `DELETE`, `PATCH`, `HEAD`, `OPTIONS`.
   - Bảng Query Parameters & Headers động kèm checkbox bật/tắt từng dòng, tự động encode URL.
   - Hỗ trợ các định dạng Request Body: None, JSON (đánh số dòng, format, syntax highlight), Form URL-Encoded, Multipart Form-Data, Raw Text, Binary File.
   - Cấu hình request: Network Timeout, Follow Redirects, Validate TLS Certificates.
2. **Tầng Mạng Tokio Decoupled & Huỷ Yêu Cầu In-Flight — ✅ Đã hoàn thành:**
   - Thực thi request hoàn toàn trên luồng Tokio riêng biệt, không block UI 120 FPS của GPUI.
   - Nút **Cancel** ngắt kết nối socket ngay lập tức khi request đang chạy.
   - Stream thông báo trạng thái kết nối liên tục về giao diện.
3. **Đo Lường Thời Gian Chính Xác Cao (High-Precision Timing Breakdown) — ✅ Đã hoàn thành:**
   - Đo lường chi tiết: DNS Lookup, TCP Connect, TLS Handshake, TTFB (Time to First Byte), Content Download, và Total Duration.
   - Hiển thị thanh đo trực quan dạng popover khi di chuột vào thời gian phản hồi.
4. **Trình Xem Phản Hồi Đa Năng (Response Viewer & Inspector) — ✅ Đã hoàn thành:**
   - Thanh trạng thái trực quan: Status Code phân màu (2xx/3xx/4xx/5xx), Thời gian ms, Dung lượng byte/KB/MB.
   - Các tab kiểm tra: Response Body (`Pretty` / `Raw`), Request Sent (request thực tế gửi qua mạng), Headers, Cookies.
   - Xử lý mượt mà payload lớn (10MB+) bằng cơ chế dòng ảo hóa (virtualized line rendering), không gây đơ lag giao diện.
5. **Hệ Thống Lưu Trữ File Phẳng Git-Native (Storage Foundation) — ✅ Đã hoàn thành:**
   - Lưu trữ collections và requests dưới dạng file YAML phẳng (Git-friendly, không lock-in).
   - Biến môi trường cơ bản với cơ chế thay thế `{{var}}` trong URL, headers, params, auth, body.
   - Lưu response cache vào file `.loc` cạnh file request.
6. **Tự Động Nhận Diện & Parse cURL Khi Dán (cURL Auto-Parse on Paste) — ✅ Đã hoàn thành:**
   - Tự động nhận diện lệnh cURL dán vào ô URL input (`is_curl_command`).
   - Hỗ trợ định dạng cURL đa nền tảng (Bash `\`, Windows CMD `^`, PowerShell ``` ` ```, loại bỏ `$ ` / `> `).
   - Tự động bóc tách: Method, URL, Query params, Headers, Auth (Bearer / Basic base64), Body (JSON, Form-urlencoded, Multipart, Raw text).
   - Tự động kích hoạt tab phù hợp và đồng bộ toàn bộ giao diện kèm Toast thông báo.

---

## 🎯 Giai đoạn 1: Scripting, Tự động hóa & Request Chaining (Scripting & Automation Engine) — ✅ Đã hoàn thành (Implemented & Tested)
*Mục tiêu: Đạt được tính năng cốt lõi tạo nên sức mạnh của Postman: chạy script tiền xử lý, kiểm thử response và tự động truyền token giữa các request. (Xem chi tiết tại [archive/phase1-implementation-notes.md](./archive/phase1-implementation-notes.md))*

1. **Embedded Scripting Runtime (`rquickjs` QuickJS C bindings):**
   - Tích hợp engine QuickJS siêu nhẹ qua `rquickjs`, khởi tạo context < 0.5ms độc lập cho mỗi request.
   - Hỗ trợ đầy đủ cú pháp ES2023, async-safe, cô lập bộ nhớ, không crash UI.
2. **Pre-request Scripts:**
   - Cho phép viết code JS chạy trước khi gửi request.
   - Cung cấp API `z.environment.set(key, val)`, `z.environment.get/unset`, `z.variables.get/set/has(key)`.
   - Tính toán dynamic signatures (`z.crypto.hmacSha256`, `md5`, `base64Encode`, `base64Decode`, timestamp, nonce).
3. **Test Scripts & Assertions (Request Chaining):**
   - Viết test assertions sau khi nhận response:
     ```javascript
     z.test("Status code is 200", () => {
         z.assert(z.response.status === 200, "Expected status 200");
     });
     // Request Chaining: Trích xuất access token từ response và lưu vào Environment
     const data = z.response.json();
     z.environment.set("access_token", data.token);
     ```
   - Hiển thị tab "Tests & Console" hợp nhất trong Response Inspector với badge kết quả (`Passed 3/3` màu xanh lá hoặc `Failed 1/3` màu đỏ), test execution duration và console logs có cấu trúc.
4. **Dynamic Fake Variables (Faker built-in):**
   - Tích hợp các macro biến ngẫu nhiên trực tiếp trong URL/Headers/Body:
     - `{{$uuid}}` hoặc `{{$guid}}`: Sinh UUID v4
     - `{{$timestamp}}`: Timestamp unix epoch hiện tại
     - `{{$isoTimestamp}}`: ISO 8601 UTC string
     - `{{$randomInt}}`, `{{$randomEmail}}`, `{{$randomName}}`, `{{$randomPhoneNumber}}`.

---

## 🎯 Giai đoạn 2: Mở rộng Đa Giao thức (Protocols: GraphQL, WebSocket, SSE, gRPC)
*Mục tiêu: Đưa Zest trở thành API client toàn diện không chỉ giới hạn ở REST thông thường.*
*Tiến độ: 4/4 — WebSocket ✅, gRPC ✅, GraphQL ✅ (introspection + deep autocomplete), SSE ✅ (streaming frame log).*

1. **GraphQL Client Chuyên Dụng — ✅ Đã hoàn thành:**
   - Editor GraphQL 2 pane: Query (trên) + Variables JSON (dưới), Operation name input, Format JSON.
   - Nút **Fetch Schema**: gửi introspection query chuẩn, parse thành `GraphQLSchemaSummary` (session-only).
   - Deep autocomplete theo type-context lồng nhau (field/argument/enum/input/type/fragment/directive) từ resolver `zest_core::graphql::completions_at`; execution đi qua HTTP POST pipeline (cancel/.loc cache/scripts/tests giữ nguyên).
2. **WebSocket Client — ✅ Đã hoàn thành (ws/wss + frame log; Binary message chưa hỗ trợ):**
   - Khởi tạo kết nối WebSocket trực tiếp (`ws://` và `wss://`).
   - Quản lý trạng thái: Connecting, Connected, Disconnected.
   - Khung gửi tin nhắn: Text, JSON (Binary chưa hỗ trợ).
   - Message Stream Viewer: Lịch sử tin nhắn Real-time (inbound/outbound) kèm timestamp, lọc tin nhắn, clear log; frame log được persist cùng request.
3. **Server-Sent Events (SSE) & Streaming Responses — ✅ Đã hoàn thành:**
   - Nhận stream HTTP (`text/event-stream`) qua `ReqwestExecutor::send_streaming` + parser `zest_core::sse` (WHATWG-compliant).
   - Hiển thị từng event nhận được theo thời gian thực trong Messages tab (unified frame log, keep-alive comment → Ping), rất quan trọng khi test các LLM API như OpenAI, Anthropic, Gemini; idle timeout = `timeout_ms`.
4. **gRPC Client (Unary & Server Streaming) — ✅ Đã hoàn thành (client-streaming/bidi chưa hỗ trợ):**
   - Hỗ trợ nạp file `.proto` hoặc Server Reflection (schema tự động tải khi gửi, tồn tại song song với editor `{{var}}` interpolation).
   - Chọn Service và RPC Method từ dropdown (Message tab với Body-style toolbar + Format JSON).
   - Sinh payload JSON tương ứng với protobuf message; validation lỗi hiển thị inline diagnostics trên editor.
   - Unified frame log đa giao thức (`zest_core::transport`) dùng chung một send pipeline với HTTP/WebSocket.

---

## 🎯 Giai đoạn 3: Xác thực Nâng cao & Kế thừa Quyền (Auth & Inheritance)
*Mục tiêu: Tối ưu quy trình đăng nhập phức tạp trong doanh nghiệp.*

1. **OAuth 2.0 Hoàn Chỉnh:**
   - Hỗ trợ các Grant Types:
     - Authorization Code (kèm **PKCE** - Proof Key for Code Exchange)
     - Client Credentials
     - Resource Owner Password Credentials
     - Implicit
   - Tự động bắt Authorization Code qua Local HTTP Callback Server (`http://localhost:random_port`).
   - Tự động Refresh Token khi token hết hạn dựa trên expiry header hoặc status code 401.
2. **Kế Thừa Xác Thực & Headers (Auth & Headers Inheritance) — ✅ Đã hoàn thành:**
   - Cấu hình Auth và Headers một lần tại cấp độ **Workspace** hoặc **Folder** (`ScopeSettingsModal`).
   - Mọi request con bên trong tự động kế thừa headers (hiển thị read-only qua `InheritedHeaders`) và dùng `Auth: Inherit from parent` mà không cần cấu hình lại từng request.
3. **Client Certificates & Mutual TLS (mTLS):**
   - Cấu hình file Certificate (`.pem`, `.pfx`, `.crt`) và Private Key (`.key`) tương ứng cho từng Host/Domain.
   - Tùy chọn Custom CA Certificate bundle cho môi trường nội bộ doanh nghiệp có SSL Proxy.
4. **AWS Signature v4:**
   - Nhập Access Key ID, Secret Access Key, AWS Region, Service Name, Session Token.
   - Tự động tính toán Canonical Request và ký header `Authorization: AWS4-HMAC-SHA256...`.

---

## 🎯 Giai đoạn 4: Công cụ Developer & Nâng Cấp Giao Diện (DevTools & UI Polish)
*Mục tiêu: Nâng cao trải nghiệm lập trình viên với các công cụ tiện ích, bộ lọc dữ liệu thông minh và giao diện quản lý Git trực quan.*

1. **Trình Xem & Lọc Phản Hồi Nâng Cao (Advanced Response Previews & Query Bar):**
   - **JSONPath / XPath Query Bar:** Gõ `$.data.items[*].id` để lọc nhanh dữ liệu JSON hiển thị ngay lập tức.
   - **Preview Renderer:**
     - Ảnh (PNG, JPEG, SVG, WebP, GIF).
     - HTML Web Preview (sandboxed).
     - PDF viewer & Hex viewer.
   *(Lưu ý: Không hỗ trợ Code Snippet Generator đa ngôn ngữ và Response Diff để giữ ứng dụng gọn nhẹ, tập trung vào trải nghiệm cốt lõi; người dùng có thể sử dụng "Copy as cURL")*.
2. **Mô Hình Phiên Làm Việc Single-Active Request, Write-Behind Persistence & History Navigation — ✅ Đã hoàn thành (SL-001):**
   - Áp dụng mô hình gọn nhẹ chuẩn Insomnia/Yaak: `RequestSessionState` chỉ trỏ tới active request, dữ liệu mượn on-demand từ `WorkspaceDataState`.
   - History Navigation: ngăn xếp lịch sử chuyển đổi request với phím tắt `NavigateBack` (`Cmd+[`), `NavigateForward` (`Cmd+]`).
   - Tự động lưu ngầm hợp nhất qua `PersistenceCoordinator` (coalesced write-behind theo `PersistTarget` với quản lý `revision` và `workspace_gen`).
3. **Tích hợp Git Trực Quan trong Ứng dụng — ✅ Đã hoàn thành:**
   - Panel quản lý Git (`GitModal` & `GitService`): Xem danh sách file bị sửa đổi (`git status`), lịch sử commit, quản lý nhánh và remotes.
   - Visual Diff: So sánh trực quan thay đổi của file với commit trước.
   - Nút Commit, Discard Changes, Fetch, Pull, Push trực tiếp không cần mở terminal, tự động đồng bộ với file watcher.

---

## 🎯 Giai đoạn 5: Khả năng Tương Thích & Nhập/Xuất (Import/Export & Migration) — ✅ Đã hoàn thành (Implemented & Tested)
*Mục tiêu: Giúp người dùng chuyển ngay lập tức toàn bộ dữ liệu đang có từ Postman, OpenAPI và cURL sang Zest mà không mất bất kỳ cấu hình nào.*
*Tiến độ: 4/4 — cURL Import ✅, Postman Import ✅, OpenAPI Import ✅, OpenAPI Export ✅ (phạm vi điều chỉnh 2026-11-20: chỉ xuất OpenAPI 3.0, bỏ Postman/Bruno export).*

1. **Import cURL Tự Động Khi Dán Trực Tiếp (Inline cURL Paste) — ✅ Đã hoàn thành (100% Implemented & Tested):**
   - Tự động nhận diện lệnh cURL khi dán vào thanh URL input.
   - Trích xuất toàn bộ Method, URL, Query params, Headers, Auth (Bearer/Basic), Body (JSON/Form/Multipart/Raw).
   - Đồng bộ ngay lập tức toàn bộ giao diện và cập nhật request.
2. **Import Postman Collections & Environments — ✅ Đã hoàn thành:**
   - Hỗ trợ chuẩn Postman Collection v2.0 và v2.1 format (`importers/postman.rs`).
   - Chuyển đổi chính xác: Folders, Requests, URL params, Headers, Body, Auth, Scripts, Environments.
3. **Import OpenAPI / Swagger (v3.0, v3.1) — ✅ Đã hoàn thành:**
   - Đọc OpenAPI specs (YAML/JSON) kèm bộ phân giải `$ref` chống đệ quy vòng lặp (`importers/openapi.rs`).
   - Tự động sinh cây request theo Tag/Path kèm query parameters, headers, auth và sample JSON body từ schema.
4. **Export OpenAPI 3.0 — ✅ Đã hoàn thành (phạm vi điều chỉnh 2026-11-20):**
   - Xuất toàn bộ Workspace sang OpenAPI 3.0 YAML/JSON qua menu workspace → "Export OpenAPI..." (modal chọn định dạng YAML/JSON, save dialog, toast báo cáo cảnh báo).
   - Mapping đầy đủ: path template `{{var}}` → `{var}` kèm khai báo path parameter, query/header parameters, security schemes (Bearer/Basic/API Key — không xuất secret), requestBody (JSON example / form / multipart / raw / binary), saved examples → responses, GraphQL flatten về HTTP POST, SSE auto `Accept: text/event-stream`.
   - WebSocket/gRPC không biểu diễn được trong OpenAPI → tự động bỏ qua và báo cáo trong cảnh báo.
   - Roundtrip đảm bảo: tài liệu xuất ra import ngược lại được bằng Import OpenAPI (test `exporters::openapi::tests::roundtrip_through_importer`).
   - *(Phạm vi điều chỉnh: chỉ xuất OpenAPI 3.0; bỏ xuất Postman v2.1 JSON và Bruno `.bru` để giữ bộ chuyển đổi gọn nhẹ — quyết định của user 2026-11-20. Xuất từng request cURL đã có sẵn qua "Copy as cURL".)*
*(Lưu ý: Không hỗ trợ import Insomnia để tinh giản bộ chuyển đổi định dạng và giảm thiểu phụ thuộc không cần thiết)*.

---

<a id="phase-6"></a>

## 🎯 Giai đoạn 6 — Kiểm thử tự động và AI agent

**Trạng thái** · Đề xuất. [Spec 003 — Zest CLI](specs/003-scripting-and-testing-engine/spec.md#zest-cli) quy định lệnh, schema, exit code và tiêu chí nghiệm thu. [Spec 009](specs/009-collection-runner-and-testing-suite/spec.md) mô tả trải nghiệm desktop. [Kế hoạch thực thi](specs/003-scripting-and-testing-engine/plan.md#zest-cli) ghi các bước triển khai.

Mục tiêu là dùng cùng bộ test đã lưu trong Git trên desktop, CI và coding agent. CLI tập trung vào suite, assertion và kết quả kiểm thử. Việc soạn request, nhập/xuất cURL và thao tác HTTP trực tiếp nằm ngoài phạm vi CLI.

| Mốc dự kiến | Phạm vi | Điều kiện hoàn thành |
|---|---|---|
| **6.1 · v0.1** | Tách `zest-runner` dùng chung, thêm `zest-cli`, manifest suite, validate, dry-run, setup, `z.test`, check khai báo và JSON v1. | Từ checkout sạch, chạy được suite theo thứ tự trên Linux không cần GPUI. Lỗi assertion và suite rỗng chặn CI. |
| **6.2 · v0.2** | CSV/JSON, `z.data.get`, tags, parallel, fail-fast, secret mapping, console/JSON/JUnit/HTML. | State tách biệt theo iteration, kết quả ổn định giữa các worker, không lộ secret trong artifact. |
| **6.3 · v0.3** | Agent khám phá suite và schema, tạo suite, thêm hoặc sửa check qua stdin, preview diff, kiểm tra revision, cài skill. | Agent tái hiện được một hàng lỗi và đề xuất bản sửa có thể review. Patch cũ không ghi đè file. |
| **6.4 · v0.4** | Chọn suite theo Git, giải thích phạm vi, snapshot JSON theo field đã duyệt. | Thay đổi dependency chung chọn đủ suite. Thiếu thông tin thì chạy toàn phạm vi. CI không tự ghi baseline. |
| **6.5 · v0.5** | Kiểm chứng response theo OpenAPI cục bộ. | Sai status, media type hoặc schema làm suite trượt, chỉ rõ vị trí lỗi. |
| **6.6 · v1.0** | Ổn định CLI và schema v1, phát hành binary Linux, macOS, Windows cùng ví dụ CI. | Kiểm thử tương thích JSON, exit code, bảo mật output và đối chiếu desktop đều đạt. |

### Luồng CI và agent

```bash
zest-cli validate --suite checkout --env ci
zest-cli run --suite checkout --env ci --reporters console,json,junit --output-dir artifacts/zest
zest-cli suite show checkout --json
zest-cli test apply --stdin --dry-run --json < patch.json
zest-cli run --suite checkout --env ci --row 2 --json
```

### Desktop và các hạng mục độc lập

- **Collection Runner UI** dùng cùng runner, cho chọn thứ tự, số lần lặp, độ trễ, dataset và điều kiện dừng. Hiển thị tiến độ và assertion từng step. Chỉ desktop mới có tùy chọn lưu biến sau khi chạy.
- **Local Mock Server** phục vụ frontend từ response example hoặc OpenAPI trên localhost.
- **Benchmark** đo tải nhẹ, phân phối độ trễ P50/P90/P95/P99, throughput và tỷ lệ lỗi.

Mock server và benchmark có lịch triển khai riêng, không chặn phát hành CLI v1.
