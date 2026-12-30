use super::{TITLE, home::Home, settings::Settings};
use gpui_kit::{
    AnyView, Context, Window,
    assets::IconName,
    component::{
        ActiveTheme, TitleBar,
        sidebar::{Sidebar, SidebarCollapsible, SidebarMenu, SidebarMenuItem},
    },
    div,
    prelude::*,
    px,
};

struct Page {
    label: &'static str,
    icon: IconName,
    view: AnyView,
}

/// Khung app: thanh tiêu đề, sidebar bên trái, trang đang chọn bên phải.
pub struct Shell {
    pages: Vec<Page>,
    current: usize,
}

impl Shell {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            // Thêm trang mới: tạo file trong `ui/`, thêm một mục ở đây.
            pages: vec![
                Page {
                    label: "Trang chủ",
                    icon: IconName::House,
                    view: cx.new(|_| Home).into(),
                },
                Page {
                    label: "Cài đặt",
                    icon: IconName::Settings,
                    view: cx.new(|_| Settings).into(),
                },
            ],
            current: 0,
        }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let background = cx.theme().background;
        let nav = self.pages.iter().enumerate().map(|(ix, page)| {
            SidebarMenuItem::new(page.label)
                .icon(page.icon)
                .active(ix == self.current)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.current = ix;
                    cx.notify();
                }))
        });
        let sidebar = Sidebar::new("nav")
            .collapsible(SidebarCollapsible::None)
            .w(px(200.))
            .child(SidebarMenu::new().children(nav));

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(background)
            .text_color(cx.theme().foreground)
            .text_sm()
            // Cùng màu, không viền: header liền với body.
            .child(
                TitleBar::new()
                    .bg(background)
                    .border_color(background)
                    .child(TITLE),
            )
            .child(
                div().flex_1().min_h_0().flex().child(sidebar).child(
                    div()
                        .id("content")
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .overflow_y_scroll()
                        .child(self.pages[self.current].view.clone()),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::Shell;
    use crate::config::Config;
    use gpui_kit::{
        AppContext, TestAppContext,
        test::{TestQueryExt, TestWindowExt},
    };

    #[gpui_kit::test]
    async fn switch_page(cx: &mut TestAppContext) {
        let open = cx.update(|cx| {
            gpui_kit::init(cx);
            cx.set_global(Config::default());
            gpui_kit::open_window(Default::default(), cx, |_, cx| cx.new(Shell::new))
        });
        let (window, shell) = open.await.unwrap();

        window
            .update(cx, |_, window, cx| {
                window.render_frame(cx);
                assert_eq!(shell.read(cx).current, 0);

                window.press("tab", cx);
                window.press("down", cx);
                window.press("enter", cx);
                assert_eq!(shell.read(cx).current, 1);
                window.find_by_label("Sáng");

                window.press("up", cx);
                window.press("enter", cx);
                assert_eq!(shell.read(cx).current, 0);
            })
            .unwrap();
    }
}
