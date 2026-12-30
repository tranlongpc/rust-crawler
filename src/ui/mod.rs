//! Cửa sổ và các trang của app.

mod home;
mod settings;
mod shell;

use crate::config::Config;
use gpui_kit::{
    App, Bounds, TitlebarOptions, WindowBounds, WindowOptions, component::TitleBar, prelude::*, px,
    size,
};

const TITLE: &str = "Crawler";

pub fn init(cx: &mut App) {
    let config = Config::get(cx);
    let window_size = size(px(config.window_width), px(config.window_height));
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            window_size,
            cx,
        ))),
        window_min_size: Some(size(px(480.), px(320.))),
        titlebar: Some(TitlebarOptions {
            title: Some(TITLE.into()),
            ..TitleBar::title_bar_options()
        }),
        ..TitleBar::window_options()
    };
    let window = gpui_kit::open_window(options, cx, |_, cx| cx.new(shell::Shell::new));
    cx.spawn(async move |cx| {
        if let Err(err) = window.await {
            eprintln!("cannot open main window: {err:#}");
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
    cx.activate(true);
}
