use crate::{configs::Config, templates::components::page};
use gpui_kit::{
    Context, Window,
    component::{ThemeMode, WindowExt, notification::Notification, radio::RadioGroup},
    div,
    prelude::*,
};

const THEMES: [(&str, ThemeMode); 2] = [("Tối", ThemeMode::Dark), ("Sáng", ThemeMode::Light)];

pub struct Settings;

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = Config::get(cx).theme;

        page("Cài đặt").child(
            div()
                .flex()
                .items_center()
                .gap_4()
                .child("Giao diện")
                .child(
                    RadioGroup::horizontal("theme")
                        .children(THEMES.map(|(label, _)| label))
                        .selected_index(THEMES.iter().position(|(_, theme)| *theme == current))
                        .on_change(|ix, window, cx| {
                            let theme = THEMES[*ix].1;
                            if let Err(err) = Config::update(cx, |config| config.theme = theme) {
                                let message = format!("Không lưu được cài đặt: {err}");
                                window.push_notification(Notification::error(message), cx);
                            }
                        }),
                ),
        )
    }
}
