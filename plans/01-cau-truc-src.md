# 01 — Cấu trúc `src` và lộ trình

Ngày: 2026-12-30. Trạng thái: xong bước 0–3. `xcore/services` có `http` và `html`, chưa có logic crawl và UI.

## Cấu trúc

```
rust-crawler/
├── data/                  runtime (gitignore): crawler.db, config.json
├── logs/                  runtime (gitignore): crawler.<ngày>.log
├── plans/                 kế hoạch
└── src/
    ├── main.rs            khởi động: xcore::logs::init → gpui_kit::init → configs::init → xcore::db::open → templates::layouts::init
    ├── xcore/             lõi: không UI, không nghiệp vụ
    │   ├── db.rs          mở SQLite, migration (PRAGMA user_version)
    │   ├── logs.rs        cài đặt tracing, ghi file log
    │   ├── services/      service dùng chung: http (tải trang), html (title, link)
    │   └── libs/          paths + đọc/ghi JSON nguyên tử dùng chung
    ├── configs/           UI settings (GPUI Global) + áp dụng theme; không chứa account
    ├── templates/         giao diện
    │   ├── layouts/       mở cửa sổ, Shell (title bar + sidebar + vùng nội dung)
    │   ├── views/         từng trang (Home, Settings)
    │   └── components/    mảnh UI riêng dùng lại được (page). UI chung lấy từ gpui_kit::component
    └── modules/           mỗi tính năng một thư mục (vd. users/, crawl/), gọi xcore::services
```

`data/` và `logs/` nằm ở gốc project khi chạy bản debug, ở `~/.crawler/` khi chạy bản release (`xcore::libs::paths::root`).

## Quy tắc phụ thuộc

Mỗi lớp chỉ được gọi các lớp nằm bên dưới nó trong sơ đồ:

```
templates → modules → xcore
     ↓
  configs → xcore
```

- `templates/views` không gọi thẳng `xcore::db`, phải đi qua `modules`. Chỉ UI settings dùng trực tiếp `configs::Config` (GPUI Global); credential thuộc `modules::users::service`, không nằm trong Global hoặc configs.
- `modules` và `xcore` không import UI của `gpui_kit`, để test được mà không cần mở cửa sổ.
- Service dùng chung cho nhiều tính năng đặt ở `xcore/services/`. Service chỉ một tính năng dùng thì để trong thư mục của tính năng đó.
- Mỗi tính năng mới gồm: `modules/<tên>/` cho logic, `templates/views/<tên>.rs` cho trang, và một mục `Page` trong `templates/layouts/shell.rs`.

## Lộ trình

### Bước 0 — Toolchain
- [x] Thêm `rust-toolchain.toml` với `channel = "1.100.0"`. `gpui-macros 0.3.0` dùng `str::trim_prefix`, bản stable 1.97.1 hiện có trên máy build không được.

### Bước 1 — logs
- [x] Thêm `tracing`, `tracing-subscriber`, `tracing-appender`: file `logs/crawler.<ngày>.log` xoay vòng theo ngày, giữ 14 file; bản debug in thêm ra stderr; đổi mức log bằng `RUST_LOG`.
- [x] `xcore::logs::init()` gọi đầu tiên trong `main`. Đã thay hết `eprintln!`. Log của gpui (crate `log`) cũng được ghi vào file.
- Ghi đồng bộ, không dùng `non_blocking`, vì gpui thoát app mà không drop guard. Nếu log nhiều làm chậm UI thì chuyển sang `non_blocking`.

### Bước 2 — SQLite
- Chọn **rusqlite** (feature `bundled`): API đồng bộ, không cần tokio. Gpui có executor riêng, chạy truy vấn qua `cx.background_spawn`.
  - Không chọn sqlx vì nó cần tokio runtime, chạy kèm gpui thêm phức tạp.
  - Không chọn redb/sled vì chúng là key-value, không có SQL để lọc và thống kê kết quả crawl.
- [x] `xcore/db.rs`: `open()` mở `data/crawler.db` với WAL, `foreign_keys`, `busy_timeout` 5 giây, rồi migrate theo `PRAGMA user_version`. Nếu DB do bản app mới hơn tạo thì từ chối mở.
- [x] Mỗi tác vụ nền tự gọi `xcore::db::open()`, không giữ connection chung. `main` mở một lần lúc khởi động để chạy migration sớm.
- [x] Migration 1: `jobs(id, url, status, created_at)`, `pages(id, job_id, url, status_code, title, fetched_at)`. Sẽ sửa khi làm crawl; nếu sửa migration 1 thì xóa `data/crawler.db`.
- [x] Test migrate, mở lại, cascade, từ chối DB mới hơn (`xcore::db::tests`).

### Bước 3 — services
- [x] `xcore/services/http.rs`: dùng `ureq` (đồng bộ, không cần tokio). Timeout 30 giây, tự theo redirect, 404/500 trả về như kết quả thường. Chỉ đọc body khi là HTML, tối đa 10 MB. Trả về URL cuối sau redirect.
  - Nếu cần nhiều request song song thì chạy nhiều task nền dùng chung một `Agent`; chỉ chuyển sang reqwest + tokio khi số kết nối lớn.
- [x] `xcore/services/html.rs`: dùng `scraper`. Lấy `<title>` (gộp khoảng trắng) và link `a[href]`: nối theo `<base href>`, chỉ giữ http(s), bỏ `#fragment`, bỏ trùng.
- [x] Test: parse; fetch với server local (200, 404, ảnh, redirect); một test HTTPS thật chạy bằng `cargo test -- --ignored`.
- Chưa làm: `robots.txt`, giới hạn tốc độ theo domain, xử lý charset ngoài UTF-8. Làm ở bước 4 nếu cần.

### Bước 4 — crawl
- [ ] `modules/crawl/mod.rs`: nhận URL, tải trang, lấy link, lưu vào DB, giới hạn độ sâu và số trang. Phạm vi: nhiều domain, nên cần giới hạn tốc độ theo từng domain.
- [ ] `templates/views/crawl.rs`: ô nhập URL, nút chạy, bảng kết quả (`gpui_kit::component` Table). Sau đó bỏ `#![allow(dead_code)]` trong `xcore/services/mod.rs`.

## Cần chốt
- Phạm vi crawl: nhiều domain (đã chốt 2026-12-30).
- Có cần render JS (headless browser) không?
- Có cần xuất kết quả (CSV/JSON) không?
