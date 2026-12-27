# Danh mục đặc tả Zest

Mỗi mã mở một bộ tài liệu độc lập. Xem [quy trình Spec Kit](../../AGENTS.md#4-spec-driven-development) và [skill `$sdd`](../../.agents/skills/sdd/SKILL.md).

## Đặc tả nền

Các mục 001–009 giữ nội dung của chín đặc tả cũ. Kế hoạch đối chiếu và checklist được biên soạn khi chuyển đổi. Trạng thái triển khai nằm ở từng mục trong đặc tả.

| Mã | Phạm vi | Thiết kế | Công việc | Nguồn cũ |
|---|---|---|---|---|
| 001 | [HTTP và lưu trữ](001-core-http-foundation/spec.md) | [Plan](001-core-http-foundation/plan.md) | [Tasks](001-core-http-foundation/tasks.md) | Spec 00 |
| 002 | [Nhập và xuất dữ liệu](002-import-export-compatibility/spec.md) | [Plan](002-import-export-compatibility/plan.md) | [Tasks](002-import-export-compatibility/tasks.md) | Spec 01 |
| 003 | [Scripting và kiểm thử](003-scripting-and-testing-engine/spec.md) | [Plan](003-scripting-and-testing-engine/plan.md) | [Tasks](003-scripting-and-testing-engine/tasks.md) | Spec 02 |
| 004 | [Giao thức mạng](004-protocols-graphql-websocket-grpc/spec.md) | [Plan](004-protocols-graphql-websocket-grpc/plan.md) | [Tasks](004-protocols-graphql-websocket-grpc/tasks.md) | Spec 03 |
| 005 | [Xác thực và kế thừa](005-advanced-auth-and-inheritance/spec.md) | [Plan](005-advanced-auth-and-inheritance/plan.md) | [Tasks](005-advanced-auth-and-inheritance/tasks.md) | Spec 04 |
| 006 | [Git và cộng tác](006-git-sync-and-collaboration/spec.md) | [Plan](006-git-sync-and-collaboration/plan.md) | [Tasks](006-git-sync-and-collaboration/tasks.md) | Spec 05 |
| 007 | [Công cụ phát triển](007-developer-tools-codegen-diff-docs/spec.md) | [Plan](007-developer-tools-codegen-diff-docs/plan.md) | [Tasks](007-developer-tools-codegen-diff-docs/tasks.md) | Spec 06 |
| 008 | [Giao diện và trải nghiệm](008-ui-ux-enhancements/spec.md) | [Plan](008-ui-ux-enhancements/plan.md) | [Tasks](008-ui-ux-enhancements/tasks.md) | Spec 07 |
| 009 | [Collection Runner](009-collection-runner-and-testing-suite/spec.md) | [Plan](009-collection-runner-and-testing-suite/plan.md) | [Tasks](009-collection-runner-and-testing-suite/tasks.md) | Spec 08 |

## Thay đổi theo tính năng

Cột “Nguồn cũ” ghi ngày và số thứ tự của kế hoạch ban đầu. Mỗi đặc tả dưới đây được rút ra từ kế hoạch tương ứng. Các ô chưa đánh dấu cần đối chiếu với kết quả đã ghi trước khi tiếp tục công việc.

| Mã | Phạm vi | Thiết kế | Công việc | Nguồn cũ |
|---|---|---|---|---|
| 010 | [GraphQL và SSE](010-graphql-sse-protocols/spec.md) | [Plan](010-graphql-sse-protocols/plan.md) | [Tasks](010-graphql-sse-protocols/tasks.md) | 2026111501 |
| 011 | [Mở biến từ ô nhập](011-variable-token-click-focus-env-modal/spec.md) | [Plan](011-variable-token-click-focus-env-modal/plan.md) | [Tasks](011-variable-token-click-focus-env-modal/tasks.md) | 2026111801 |
| 012 | [Truy vấn JSONPath](012-jsonpath-response-query-bar/spec.md) | [Plan](012-jsonpath-response-query-bar/plan.md) | [Tasks](012-jsonpath-response-query-bar/tasks.md) | 2026111901 |
| 013 | [Xuất OpenAPI 3.0](013-openapi3-export/spec.md) | [Plan](013-openapi3-export/plan.md) | [Tasks](013-openapi3-export/tasks.md) | 2026112001 |
| 014 | [Quản lý modal tập trung](014-modal-registry-and-umbrella/spec.md) | [Plan](014-modal-registry-and-umbrella/plan.md) | [Tasks](014-modal-registry-and-umbrella/tasks.md) | 2026112101 |
| 015 | [Tổ chức lại module modal](015-modal-package-cleanup/spec.md) | [Plan](015-modal-package-cleanup/plan.md) | [Tasks](015-modal-package-cleanup/tasks.md) | 2026112201 |
| 016 | [Hiệu năng và độ phản hồi](016-perf-remediation/spec.md) | [Plan](016-perf-remediation/plan.md) | [Tasks](016-perf-remediation/tasks.md) | 2026112202 |
| 017 | [Biến môi trường trong trình soạn thảo](017-editor-env-variable-decorations-and-lsp/spec.md) | [Plan](017-editor-env-variable-decorations-and-lsp/plan.md) | [Tasks](017-editor-env-variable-decorations-and-lsp/tasks.md) | 2026112301 |
| 018 | [Xem trước ảnh và HTML](018-response-preview-renderer/spec.md) | [Plan](018-response-preview-renderer/plan.md) | [Tasks](018-response-preview-renderer/tasks.md) | 2026112302 |
| 019 | [Header kế thừa và xác thực](019-merge-inherited-headers-into-headers-tab/spec.md) | [Plan](019-merge-inherited-headers-into-headers-tab/plan.md) | [Tasks](019-merge-inherited-headers-into-headers-tab/tasks.md) | 2026112401 |
| 020 | [Trình soạn multipart](020-optimize-multipart-body-editor/spec.md) | [Plan](020-optimize-multipart-body-editor/plan.md) | [Tasks](020-optimize-multipart-body-editor/tasks.md) | 2026112402 |
| 021 | [Tách workspace và collection](021-split-workspace-collection-state/spec.md) | [Plan](021-split-workspace-collection-state/plan.md) | [Tasks](021-split-workspace-collection-state/tasks.md) | 2026112701 |
| 022 | [Khắc phục TD-501 đến TD-508](022-technical-debt-remediation/spec.md) | [Plan](022-technical-debt-remediation/plan.md) | [Tasks](022-technical-debt-remediation/tasks.md) | 2026112702 |
| 023 | [Mở workspace từ Git](023-open-workspace-from-git/spec.md) | [Plan](023-open-workspace-from-git/plan.md) | [Tasks](023-open-workspace-from-git/tasks.md) | 2026112801 |
| 024 | [Thu gọn state ứng dụng](024-thin-app-state/spec.md) | [Plan](024-thin-app-state/plan.md) | [Tasks](024-thin-app-state/tasks.md) | 2026112802 |
| 025 | [Workspace mở gần đây](025-open-recent-workspaces/spec.md) | [Plan](025-open-recent-workspaces/plan.md) | [Tasks](025-open-recent-workspaces/tasks.md) | 2026120901 |
| 026 | [Nội suy URL khi sử dụng](026-resolve-request-urls-at-execution/spec.md) | [Plan](026-resolve-request-urls-at-execution/plan.md) | [Tasks](026-resolve-request-urls-at-execution/tasks.md) | 2026121001 |
| 027 | [Mở workspace bằng kéo thả](027-drag-drop-open-workspace/spec.md) | [Plan](027-drag-drop-open-workspace/plan.md) | [Tasks](027-drag-drop-open-workspace/tasks.md) | 2026121501 |
| 028 | [Tối ưu bộ nhớ đệm cho highlighter JSON và XML](028-custom-highlighter-cache/spec.md) | [Plan](028-custom-highlighter-cache/plan.md) | [Tasks](028-custom-highlighter-cache/tasks.md) | — |
