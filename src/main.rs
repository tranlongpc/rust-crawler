#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod configs;
mod modules;
mod templates;
mod xcore;

fn main() {
    xcore::logs::init();
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            configs::init(cx);
            // Mở sớm để chạy migration và báo lỗi DB ngay khi khởi động.
            if let Err(err) = xcore::db::open() {
                tracing::error!("cannot open database: {err}");
            }
            templates::layouts::init(cx);
        });
}
