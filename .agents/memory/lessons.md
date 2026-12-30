# Lessons

Format and rules: `memory/README.md`. Newest at the bottom.

### Toolchain must be 1.100.0
- date: 2026-12-30   hits: 1   status: active
- what: `gpui-macros 0.3.0` uses `str::trim_prefix`; stable 1.97.1 fails to build. `rust-toolchain.toml` pins 1.100.0.
- why: build broke on the older stable.
- apply: do not lower the toolchain. Re-check this pin before bumping `gpui-kit`.

### No `tracing_appender::non_blocking`
- date: 2026-12-30   hits: 1   status: active
- what: gpui exits without running drops, so the `non_blocking` guard never flushes and the last log lines are lost. Logs are written synchronously.
- why: missing log lines at shutdown.
- apply: keep the file writer synchronous in `logs/mod.rs`.

### `Config` is the only global `view` may read
- date: 2026-12-30   hits: 1   status: active
- what: `data::Config` is a gpui `Global`, so views call `Config::get` / `Config::update` directly. Everything else in `data` goes through `features`.
- why: exception to the layer rule in `rules/structure.md`.
- apply: do not add more globals to `data` to bypass `features`.

### Only use gpui through `gpui_kit`
- date: 2026-12-30   hits: 1   status: active
- what: import everything from `gpui_kit` (`gpui_kit::*`, `gpui_kit::component`, `gpui_kit::assets`). Use `gpui_kit::actions!` and `#[gpui_kit::test]`.
- why: gpui's own macros spell `gpui::Action`, which does not resolve without a direct `gpui` dep.
- apply: never add `gpui` / `gpui-component` to `Cargo.toml`.

### UI test: focus, event, nhãn
- date: 2026-12-30   hits: 3   status: promoted → rules/components.md
- what: `window.input` gõ vào ô đang focus; `InputState::focus` trong `new` không đủ, phải `window.click("<id>")` trước. Event `cx.emit` sang view khác (vd. `LoggedIn` → `Shell`) chỉ tới khi `window.update` kết thúc, nên tách bước. Text thường không có trong `find_by_label`: thêm `.id(..).role(..).test_support().aria_label(..)` (`gpui_kit::base::TestSupportExt`).
- why: test `login_gate` fail 3 lần vì ba điểm này.
- apply: mọi `#[gpui_kit::test]` có input hoặc event giữa các view.

### `rules/structure.md` lệch code hiện tại
- date: 2026-12-30   hits: 3   status: promoted → rules/structure.md
- what: rule từng mô tả `layout/ view/ features/ data/` không tồn tại; đã sửa về `templates/ modules/ configs/ xcore/`.
- why: rule cũ chỉ sai tầng, khiến view đọc credential trực tiếp từ Global.
- apply: theo quy tắc mới; nếu đổi cây thư mục thì cập nhật rule cùng thay đổi.

### Sidebar account: một hàng không lồng nền hover
- date: 2026-12-30   hits: 2   status: active
- what: người dùng bác cả footer rời rạc lẫn thẻ tài khoản hai lớp hover với nền xám ngoài, trắng trong và dòng phụ "Xem hồ sơ".
- why: `SidebarFooter` tự tô nền khi hover, lồng `Button` ghost tạo hai mảng bo góc chồng nhau; chữ phụ khiến hàng chân trang cồng kềnh.
- apply: dùng một hàng phẳng với Avatar + tên trong nút mở hồ sơ, nút đăng xuất icon riêng có nhãn truy cập; không bọc hai nút trong `SidebarFooter`.

### Ghi config.json song song phải khóa cả vòng đọc–ghi
- date: 2026-12-30   hits: 1   status: active
- what: tách credential khỏi Config Global khiến test UI ghi account cùng lúc; hai lệnh `fs::write(config.json.tmp)` / `rename` tranh chấp và một test lỗi `No such file or directory`.
- why: atomic rename chỉ chống crash, không bảo vệ đọc–sửa–ghi song song; theme và account còn có thể ghi đè nhau.
- apply: cả configs và users service dùng `xcore::libs::json::with_locked` suốt vòng đọc–sửa–ghi; kiểm tra test lặp.
