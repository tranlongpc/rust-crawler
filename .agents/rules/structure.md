# Project structure rules

Cấu trúc hiện tại; lộ trình trong `plans/01-cau-truc-src.md`.

## Layers

```
src/
├── main.rs                 boot only: logs → gpui-kit → configs → db → layouts
├── templates/
│   ├── layouts/            cửa sổ, UserGate (phiên), Shell (điều hướng)
│   ├── views/              từng trang: render và gọi modules
│   └── components/         mảnh UI riêng, không giữ state nghiệp vụ
├── modules/                logic nghiệp vụ từng tính năng (users, crawl...)
├── configs/                UI settings; Config Global chỉ chứa theme/kích thước
└── xcore/
    ├── db.rs, logs.rs      SQLite, tracing
    ├── services/           HTTP, HTML và tích hợp dùng chung
    └── libs/               paths, đọc/ghi JSON nguyên tử dùng chung
```

## Dependency direction

```
templates → modules → xcore::libs
     │
     └──→ configs → xcore::libs
              └── Config Global (chỉ theme/kích thước UI)
```

1. `templates/views` không đọc/ghi credential trực tiếp; gọi `modules::users`. `UserGate` giữ phiên và chọn login/app; `Shell` chỉ giữ điều hướng và phát sự kiện UI.
2. `modules::users::service` sở hữu Account, kiểm tra và lưu credential. `configs::Config` Global chỉ chứa theme/kích thước; hai nơi dùng chung `config.json` qua `xcore::libs::json` và `paths::config_file()`. Không đưa mật khẩu vào Global hoặc `configs`.
3. `modules` và `xcore` không dùng GPUI UI types (`Window`, `Context<V>`, elements). `gpui_kit::App` chỉ dùng trong `configs` để đăng ký Global và áp dụng theme.
4. `templates/components` chỉ nhận dữ liệu/callback, không đọc `modules` hoặc `configs`. Không có vòng phụ thuộc giữa các module ngang hàng.
5. HTTP, SQLite và tác vụ đĩa lớn chạy qua `cx.background_spawn`, không tokio. `config.json` nhỏ hiện đọc/ghi đồng bộ, có khóa file và atomic rename; nếu chuyển sang API thì đưa lời gọi sang background.

## Adding things

| Need | Where |
|------|-------|
| New page | `templates/views/<name>.rs`; nối vào `templates/layouts/shell.rs` hoặc UserGate nếu là auth |
| Feature logic | `modules/<name>/` (chỉ tách file khi có code) |
| Shared external integration | `xcore/services/` |
| UI setting (theme, kích thước) | `configs/` |
| Account / credential | `modules/users/service.rs` |
| Shared config.json JSON locking/atomic write | `xcore/libs/json.rs` |
| SQLite migration/table | `xcore/db.rs` |
| Pure helper | `xcore/libs/` |
| UI piece used by 2+ views | `templates/components/` |

Không tạo file, module, trait rỗng để dành. Mỗi `mod.rs` bắt đầu bằng `//!` mô tả trách nhiệm. Giữ `pub` tối thiểu; file tên `snake_case`.

## Errors, logs, data safety

- Return `io::Result` / `Result<_, E>`; không `unwrap()` ngoài test và chỗ chắc chắn không lỗi.
- Log bằng `tracing`; lỗi hiện cho người dùng bằng `Notification::error` hoặc thông báo có nhãn accessibility.
- Ghi dữ liệu qua file tạm + rename. Khóa cả đọc–sửa–ghi nếu nhiều nơi cập nhật cùng file; file JSON hỏng được sao lưu (xem `xcore/libs/json.rs`).

## Tests

- Unit test cùng file dưới `#[cfg(test)] mod tests`; dùng temp dir hoặc SQLite `:memory:`, không chạm dữ liệu thật.
- UI test dùng `#[gpui_kit::test]`, `TestWindowExt` và `TestQueryExt` (ví dụ `templates/layouts/user_gate.rs`).
