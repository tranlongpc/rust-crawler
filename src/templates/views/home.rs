use crate::templates::components::page;
use gpui_kit::{Context, Window, component::ActiveTheme, div, prelude::*};

pub struct Home;

impl Render for Home {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page("Trang chủ").child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child("Chưa có nội dung. Sửa trang này trong src/templates/views/home.rs."),
        )
    }
}
