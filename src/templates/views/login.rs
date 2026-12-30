use crate::{
    modules::users::{self, Session},
    templates::components::logo,
};
use gpui_kit::{
    Context, Entity, EventEmitter, FontWeight, Role, SharedString, Subscription, Window,
    base::TestSupportExt as _,
    component::{
        ActiveTheme,
        button::{Button, ButtonVariants},
        input::{Input, InputEvent, InputState},
    },
    div,
    prelude::*,
    px,
};

/// Phát ra khi đăng nhập đúng.
pub struct LoggedIn(pub Session);

/// Màn hình đăng nhập, hiện thay cho cả app khi chưa có phiên.
pub struct Login {
    username: Entity<InputState>,
    password: Entity<InputState>,
    error: Option<SharedString>,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<LoggedIn> for Login {}

impl Login {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let username = cx.new(|cx| InputState::new(window, cx).placeholder("Tên đăng nhập"));
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Mật khẩu")
                .masked(true)
        });
        let on_enter = |this: &mut Self,
                        _: &Entity<InputState>,
                        event: &InputEvent,
                        window: &mut Window,
                        cx: &mut Context<Self>| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.submit(window, cx);
            }
        };
        let _subscriptions = [
            cx.subscribe_in(&username, window, on_enter),
            cx.subscribe_in(&password, window, on_enter),
        ];
        username.update(cx, |input, cx| input.focus(window, cx));
        Self {
            username,
            password,
            error: None,
            _subscriptions,
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let username = self.username.read(cx).value();
        let password = self.password.read(cx).value();
        let message = match users::login_current(username.trim(), &password) {
            Ok(Some(session)) => {
                cx.emit(LoggedIn(session));
                return;
            }
            Ok(None) => "Sai tên đăng nhập hoặc mật khẩu".to_owned(),
            Err(err) => format!("Không đọc được tài khoản: {err}"),
        };
        self.error = Some(message.into());
        self.password
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }
}

impl Render for Login {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap_3()
            .child(logo().size_12().text_color(cx.theme().foreground))
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .child("Đăng nhập"),
            )
            .child(
                Input::new(&self.username)
                    .id("username")
                    .aria_label("Tên đăng nhập"),
            )
            .child(
                Input::new(&self.password)
                    .id("password")
                    .aria_label("Mật khẩu")
                    .mask_toggle(),
            )
            .children(self.error.clone().map(|error| {
                div()
                    .id("login-error")
                    .role(Role::Alert)
                    .test_support()
                    .aria_label(error.clone())
                    .text_color(cx.theme().danger)
                    .child(error)
            }))
            .child(
                Button::new("login")
                    .primary()
                    .label("Đăng nhập")
                    .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),
            );

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(form)
    }
}
