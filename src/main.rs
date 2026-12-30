#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod component;
mod config;
mod ui;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            config::init(cx);
            ui::init(cx);
        });
}
