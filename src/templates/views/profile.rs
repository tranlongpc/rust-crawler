use crate::{modules::users, templates::components::page};
use gpui_kit::{
    Context, Entity, EventEmitter, Role, SharedString, Window,
    base::TestSupportExt as _,
    component::{
        ActiveTheme, WindowExt,
        button::{Button, ButtonVariants},
        group_box::{GroupBox, GroupBoxVariants},
        input::{Input, InputState},
        notification::Notification,
        separator::Separator,
    },
    div,
    prelude::*,
};

/// Báo Shell xóa phiên sau khi thay đổi thông tin đăng nhập.
pub struct AccountChanged;

pub struct Profile {
    username: Entity<InputState>,
    current_password: Entity<InputState>,
    new_password: Entity<InputState>,
    confirmation: Entity<InputState>,
    error: Option<SharedString>,
}

impl EventEmitter<AccountChanged> for Profile {}

impl Profile {
    pub fn new(username: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            username: cx.new(|cx| InputState::new(window, cx).default_value(username)),
            current_password: cx.new(|cx| InputState::new(window, cx).masked(true)),
            new_password: cx.new(|cx| InputState::new(window, cx).masked(true)),
            confirmation: cx.new(|cx| InputState::new(window, cx).masked(true)),
            error: None,
        }
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let username = self.username.read(cx).value();
        let current = self.current_password.read(cx).value();
        let new_password = self.new_password.read(cx).value();
        let confirmation = self.confirmation.read(cx).value();
        match users::change_current_account(&username, &current, &new_password, &confirmation) {
            Ok(Ok(())) => cx.emit(AccountChanged),
            Ok(Err(message)) => {
                self.error = Some(message.into());
                cx.notify();
            }
            Err(err) => window.push_notification(
                Notification::error(format!("Không lưu được tài khoản: {err}")),
                cx,
            ),
        }
    }
}

impl Render for Profile {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page("Hồ sơ tài khoản").child(
            div()
                .w_full()
                .max_w_96()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Đổi tên đăng nhập hoặc mật khẩu của bạn."),
                )
                .child(
                    GroupBox::new()
                        .outline()
                        .title("Thông tin đăng nhập")
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child("Tên đăng nhập")
                                .child(
                                    Input::new(&self.username)
                                        .id("profile-username")
                                        .aria_label("Tên đăng nhập"),
                                ),
                        )
                        .child(Separator::horizontal())
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child("Mật khẩu hiện tại")
                                .child(
                                    Input::new(&self.current_password)
                                        .id("profile-current-password")
                                        .aria_label("Mật khẩu hiện tại"),
                                ),
                        )
                        .child(
                            div().flex().flex_col().gap_2().child("Mật khẩu mới").child(
                                Input::new(&self.new_password)
                                    .id("profile-new-password")
                                    .aria_label("Mật khẩu mới"),
                            ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child("Xác nhận mật khẩu mới")
                                .child(
                                    Input::new(&self.confirmation)
                                        .id("profile-confirmation")
                                        .aria_label("Xác nhận mật khẩu mới"),
                                ),
                        ),
                )
                .children(self.error.clone().map(|message| {
                    div()
                        .id("profile-error")
                        .role(Role::Alert)
                        .test_support()
                        .aria_label(message.clone())
                        .text_color(cx.theme().danger)
                        .child(message)
                }))
                .child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child("Để trống mật khẩu mới nếu không đổi. Lưu xong sẽ đăng nhập lại."),
                )
                .child(
                    Button::new("profile-save")
                        .primary()
                        .label("Lưu thay đổi")
                        .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
                ),
        )
    }
}
