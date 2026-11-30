# Landing page Zest

Trang tĩnh nằm trong `public/` và không cần bước build.

Tiếng Anh mặc định ở `/` (`public/index.html`), tiếng Việt ở `/vi/` (`public/vi/index.html`). Hai bản dùng chung CSS và hình ảnh. Khi chỉnh nội dung, cập nhật cả hai tệp HTML.

## Xem trên máy

Từ thư mục gốc repo:

```sh
python3 -m http.server 4173 --bind 127.0.0.1 --directory landing/public
```

Mở [http://127.0.0.1:4173](http://127.0.0.1:4173).

## Vercel

Import repo vào Vercel và đặt **Root Directory** là `landing`. Cấu hình `vercel.json` chọn framework **Other** và thư mục đầu ra `public`. Để trống Build Command.

## Cloudflare Workers

Từ thư mục gốc repo, đăng nhập Wrangler rồi deploy bằng cấu hình trong `landing/`:

```sh
cd landing
npx wrangler login
npx wrangler deploy
```

Nếu dùng Workers Builds tích hợp với Git, đặt **Root directory** là `landing`, để trống Build command và dùng `npx wrangler deploy` làm Deploy command. Đổi `name` trong `wrangler.jsonc` nếu Worker của bạn dùng tên khác.

## Cập nhật hình ảnh

`public/assets/zest-app.png` và `public/assets/zest-icon.png` lấy từ ảnh chụp app và icon trong repo. Khi thay ảnh giao diện, cập nhật kích thước khai báo và mô tả ảnh trong cả hai bản ngôn ngữ nếu cần.
