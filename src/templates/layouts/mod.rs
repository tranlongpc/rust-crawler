//! Khung app: mở cửa sổ, thanh tiêu đề, sidebar.

mod shell;
mod user_gate;

use self::user_gate::UserGate;
use crate::{configs::Config, modules::users::Session};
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
    let session = Session::restore();
    let window = gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| UserGate::new(session, window, cx))
    });
    cx.spawn(async move |cx| {
        if let Err(err) = window.await {
            tracing::error!("cannot open main window: {err:#}");
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
    cx.activate(true);
}
