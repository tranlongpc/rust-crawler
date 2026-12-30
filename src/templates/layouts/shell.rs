use super::TITLE;
use crate::templates::{
    components::logo,
    views::{home::Home, settings::Settings},
};
use gpui_kit::{
    AnyView, Context, EventEmitter, FontWeight, Hsla,
    assets::IconName,
    component::{
        Sizable, TitleBar,
        avatar::Avatar,
        button::{Button, ButtonVariants},
        separator::Separator,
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

/// Yêu cầu từ giao diện; nơi chứa Shell quyết định cách xử lý.
pub enum ShellEvent {
    OpenProfile,
    Logout,
}

/// Khung điều hướng: sidebar và trang đang chọn. Không quản lý phiên người dùng.
pub struct Shell {
    username: String,
    pages: Vec<Page>,
    overlay: Option<AnyView>,
    current: usize,
}

impl EventEmitter<ShellEvent> for Shell {}

impl Shell {
    pub fn new(username: String, cx: &mut Context<Self>) -> Self {
        Self {
            username,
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
            overlay: None,
            current: 0,
        }
    }

    /// Hiện trang do bên ngoài cung cấp; chọn sidebar sẽ trở lại trang thường.
    pub fn show(&mut self, view: AnyView, cx: &mut Context<Self>) {
        self.overlay = Some(view);
        cx.notify();
    }

    /// Khung cửa sổ dùng chung cho cả màn hình đăng nhập và app.
    pub fn frame(body: impl IntoElement, background: Hsla, foreground: Hsla) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(background)
            .text_color(foreground)
            .text_sm()
            .child(
                TitleBar::new()
                    .bg(background)
                    .border_color(background)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(logo().size_4().text_color(foreground))
                            .child(TITLE),
                    ),
            )
            .child(div().flex_1().min_h_0().child(body))
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut gpui_kit::Window, cx: &mut Context<Self>) -> impl IntoElement {
        let username = self.username.clone();
        let content = match &self.overlay {
            Some(view) => view.clone().into_any_element(),
            None => self.pages[self.current].view.clone().into_any_element(),
        };
        let nav = self.pages.iter().enumerate().map(|(ix, page)| {
            SidebarMenuItem::new(page.label)
                .icon(page.icon)
                .active(self.overlay.is_none() && ix == self.current)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.current = ix;
                    this.overlay = None;
                    cx.notify();
                }))
        });
        let account = Button::new("sidebar-account")
            .ghost()
            .min_w_0()
            .flex_1()
            .accessibility_label(format!("Tài khoản: {username}"))
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(Avatar::new().name(username.clone()).small())
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(username),
                    ),
            )
            .on_click(cx.listener(|_, _, _, cx| cx.emit(ShellEvent::OpenProfile)));
        let logout = Button::new("logout")
            .ghost()
            .icon(IconName::LogOut)
            .tooltip("Đăng xuất")
            .accessibility_label("Đăng xuất")
            .on_click(cx.listener(|_, _, _, cx| cx.emit(ShellEvent::Logout)));
        let sidebar_width = px(200.);
        let sidebar = Sidebar::new("nav")
            .collapsible(SidebarCollapsible::None)
            .w(sidebar_width)
            .child(SidebarMenu::new().children(nav))
            .footer(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    // Sidebar footer has px_3; extend only the divider to both edges.
                    .child(Separator::horizontal().w(sidebar_width).ml(-px(12.)))
                    .child(
                        div()
                            .w_full()
                            .p_2()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(account)
                            .child(logout),
                    ),
            );

        div().size_full().flex().child(sidebar).child(
            div()
                .id("content")
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_y_scroll()
                .child(content),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Shell;
    use crate::configs::Config;
    use gpui_kit::{
        AppContext, TestAppContext,
        test::{TestQueryExt, TestWindowExt},
    };

    #[gpui_kit::test]
    async fn switch_page(cx: &mut TestAppContext) {
        let open = cx.update(|cx| {
            gpui_kit::init(cx);
            cx.set_global(Config::default());
            gpui_kit::open_window(Default::default(), cx, |_, cx| {
                cx.new(|cx| Shell::new("admin".into(), cx))
            })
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
