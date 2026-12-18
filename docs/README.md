# Zest — Postman & Insomnia Parity Architecture & Roadmap

> **Sứ mệnh (Mission):** Xây dựng một Desktop REST & API Client nguồn mở thế hệ mới bằng **Rust** và **GPUI** (Zed GUI engine), có hiệu năng siêu tốc (< 50MB RAM, khởi động < 0.2s), trải nghiệm cao cấp tương đương hoặc vượt trội **Postman** và **Insomnia**, nhưng tuân thủ triệt để triết lý:
> - **100% Offline-First / Local-First:** Không ép buộc tạo tài khoản cloud, không thu phí lưu trữ, dữ liệu hoàn toàn nằm trên máy người dùng.
> - **Git-Native Storage:** Collections và Environments được lưu dưới dạng file plain text (JSON/YAML ổn định key), dễ dàng commit, push/pull, review PR và giải quyết conflict trực tiếp qua Git.
> - **High-Performance Native GUI:** Sử dụng GPUI (framework đồ họa GPU-accelerated của Zed) mang lại tốc độ phản hồi 120 FPS, không dùng Electron cồng kềnh ngốn RAM.

---

## 📑 Mục lục tài liệu thiết kế (Documentation Index)

Zest áp dụng **Spec-Driven Development**. Trước khi viết mã, xác định hành vi mong đợi và tiêu chí nghiệm thu trong [đặc tả theo nhóm tính năng](./specs/README.md). Dùng các tiêu chí đó để chia việc và kiểm tra kết quả theo [quy trình trong AGENTS.md](../AGENTS.md#4-spec-driven-development).

| Tài liệu | Khi nào sử dụng |
|---|---|
| [Lộ trình](./roadmap.md) | Xác định thứ tự ưu tiên và giai đoạn phát triển |
| [Danh mục tính năng](./specs/README.md) | Mở `spec.md`, `plan.md` và `tasks.md` trong cùng thư mục `specs/NNN-<feature>/` |
| [Skill `$sdd`](../.agents/skills/sdd/SKILL.md) | Khởi tạo đặc tả, kế hoạch và công việc cho tính năng mới |
| [Lịch sử các vòng triển khai](./archive/README.md) · [Ghi chú Phase 1](./archive/phase1-implementation-notes.md) | Đối chiếu quyết định và kết quả cũ |
| [Nợ kỹ thuật](./technical-debt.md) | Theo dõi vấn đề kỹ thuật và tình trạng xử lý |

---

## 📊 Bảng so sánh tính năng (Feature Parity Matrix)

| Nhóm tính năng | Postman | Insomnia | Zest (Hiện tại) | Zest (Mục tiêu Parity) |
|---|:---:|:---:|:---:|:---:|
| **Nền tảng & RAM** | Electron (~800MB - 1.5GB) | Electron (~600MB - 1.2GB) | **Rust + GPUI (~40MB)** | **Rust + GPUI (~50MB)** |
| **Khởi động** | 3s - 8s | 2s - 5s | **< 0.2s** | **< 0.2s** |
| **Bắt buộc Cloud/Login** | Có (từ 2023) | Có (từ v8) | **Không (100% Offline)** | **Không (100% Offline)** |
| **Lưu trữ Git-friendly** | Kém (Cloud JSON blob) | Kém | **Tuyệt vời (1 file / req)** | **Tuyệt vời (1 file / req)** |
| **HTTP Methods & Headers** | Đầy đủ | Đầy đủ | Đầy đủ | Đầy đủ |
| **Biến môi trường `{{var}}`** | Đầy đủ | Đầy đủ | **Đầy đủ + Dynamic Fake Vars (`{{$uuid}}`, `{{$timestamp}}`,...)** | **Đầy đủ + Dynamic Fake Vars** |
| **Timing Breakdown** | DNS, TLS, TTFB | TTFB, Total | DNS, TCP, TLS, TTFB, Download | DNS, TCP, TLS, TTFB, Download |
| **Response Cache & Examples** | Cloud sync | Local Storage | Local Response Cache (.loc) | Examples & Response Cache |
| **Import Postman / OpenAPI** | N/A | Postman | **Postman v2.0/v2.1 & OpenAPI (Đã hoàn thành)** | **Postman v2.1, OpenAPI 3.0/3.1 (Không hỗ trợ Insomnia)** |
| **Import cURL khi dán (URL bar)** | Có | Có | **Đầy đủ (Auto-detect & parse đa nền tảng)** | **Đầy đủ** |
| **Import OpenAPI 3.0 / 3.1** | Có | Có | **Đầy đủ (JSON/YAML + Cycle-safe `$ref`)** | **Full Spec Tree Generator** |
| **Code Generator / Snippet** | 15+ languages | 12+ languages | Copy as cURL | **Copy as cURL (Không hỗ trợ Code Snippet Generator)** |
| **Pre-request & Test Scripts** | JavaScript sandbox | JavaScript sandbox | **Embedded QuickJS (`rquickjs`) Sandbox** | **Embedded QuickJS (`rquickjs`) Sandbox** |
| **Request Chaining** | `pm.environment.set` | Tag filters | **Tự động qua `z.environment.set`** | **Tự động qua Test Script** |
| **GraphQL Client** | Có (Schema explorer) | Có | **Dual-pane Query/Variables + Introspection + Deep Autocomplete** | **Dedicated GraphQL IDE** |
| **WebSocket / SSE** | Có | Có | **WS + gRPC + SSE với Unified Frame Log** | **Realtime Messages Frame Log** |
| **OAuth 2.0 PKCE / Auto-Refresh** | Có | Có | Bearer / Basic / API Key + Kế thừa Folder/Workspace | **Tự động lấy & refresh token** |
| **Collection Runner (Testing)** | Có | Inso CLI | Chưa có | **UI Runner + Headless CLI** |
| **In-app Git Client** | Fork/PR Cloud | Insomnia Git sync | **Đầy đủ (Branch, Commit, Diff, Push/Pull, Remotes)** | **Branch switch, Diff, Commit** |
