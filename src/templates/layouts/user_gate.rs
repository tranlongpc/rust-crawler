use super::shell::{Shell, ShellEvent};
use crate::{
    modules::users::{self, Session},
    templates::views::{
        login::{LoggedIn, Login},
        profile::{AccountChanged, Profile},
    },
};
use gpui_kit::{Context, Entity, Window, component::ActiveTheme, div, prelude::*};

enum Auth {
    LoggedOut(Entity<Login>),
    LoggedIn {
        session: Session,
        shell: Entity<Shell>,
    },
}

/// Điều phối phiên và giao diện người dùng; Shell chỉ hiển thị yêu cầu.
pub struct UserGate {
    auth: Auth,
}

impl UserGate {
    pub fn new(session: Option<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let auth = match session {
            Some(session) => Self::app(session, window, cx),
            None => Self::login(window, cx),
        };
        Self { auth }
    }

    fn login(window: &mut Window, cx: &mut Context<Self>) -> Auth {
        let login = cx.new(|cx| Login::new(window, cx));
        cx.subscribe_in(&login, window, |this, _, LoggedIn(session), window, cx| {
            this.auth = Self::app(session.clone(), window, cx);
            cx.notify();
        })
        .detach();
        Auth::LoggedOut(login)
    }

    fn app(session: Session, window: &mut Window, cx: &mut Context<Self>) -> Auth {
        let shell = cx.new(|cx| Shell::new(session.username.clone(), cx));
        cx.subscribe_in(&shell, window, |this, _, event, window, cx| match event {
            ShellEvent::OpenProfile => this.open_profile(window, cx),
            ShellEvent::Logout => this.logout(window, cx),
        })
        .detach();
        Auth::LoggedIn { session, shell }
    }

    fn logout(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        users::logout();
        self.auth = Self::login(window, cx);
        cx.notify();
    }

    fn open_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Auth::LoggedIn { session, shell } = &self.auth else {
            return;
        };
        let username = session.username.clone();
        let shell = shell.clone();
        let profile = cx.new(|cx| Profile::new(username, window, cx));
        cx.subscribe_in(
            &profile,
            window,
            |this, _, _: &AccountChanged, window, cx| {
                this.logout(window, cx);
            },
        )
        .detach();
        shell.update(cx, |shell, cx| shell.show(profile.into(), cx));
    }

    /// Mỗi lần click hay gõ phím: gia hạn phiên, hết hạn thì bắt đăng nhập lại.
    fn activity(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Auth::LoggedIn { session, .. } = &mut self.auth
            && !session.touch()
        {
            cx.stop_propagation();
            self.logout(window, cx);
        }
    }
}

impl Render for UserGate {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.auth {
            Auth::LoggedOut(login) => login.clone().into_any_element(),
            Auth::LoggedIn { shell, .. } => shell.clone().into_any_element(),
        };
        let background = cx.theme().background;
        let foreground = cx.theme().foreground;
        div()
            .size_full()
            .capture_any_mouse_down(cx.listener(|this, _, window, cx| this.activity(window, cx)))
            .capture_key_down(cx.listener(|this, _, window, cx| this.activity(window, cx)))
            .child(Shell::frame(body, background, foreground))
    }
}

#[cfg(test)]
mod tests {
    use super::{Auth, UserGate};
    use crate::{configs::Config, modules::users};
    use gpui_kit::{
        AppContext, TestAppContext,
        test::{TestQueryExt, TestWindowExt},
    };

    #[gpui_kit::test]
    async fn login_gate(cx: &mut TestAppContext) {
        let open = cx.update(|cx| {
            gpui_kit::init(cx);
            cx.set_global(Config::default());
            users::reset_account_for_test().unwrap();
            gpui_kit::open_window(Default::default(), cx, |window, cx| {
                cx.new(|cx| UserGate::new(None, window, cx))
            })
        });
        let (window, gate) = open.await.unwrap();
        let logged_in = |cx: &gpui_kit::App| matches!(gate.read(cx).auth, Auth::LoggedIn { .. });
        // Sự kiện giữa các view chỉ tới sau khi `update` kết thúc.
        let mut step = |f: &dyn Fn(&mut gpui_kit::Window, &mut gpui_kit::App)| {
            window.update(cx, |_, window, cx| f(window, cx)).unwrap();
        };

        step(&|window, cx| {
            window.render_frame(cx);
            window.click("username", cx);
            window.input("admin", cx);
            window.click("password", cx);
            window.input("wrong", cx);
            window.click("login", cx);
            assert!(!logged_in(cx));
            window.find_by_label("Sai tên đăng nhập hoặc mật khẩu");

            window.click("password", cx);
            window.input("admin", cx);
            window.press("enter", cx);
        });
        step(&|window, cx| {
            assert!(logged_in(cx));
            window.render_frame(cx);
            window.find_by_label("Tài khoản: admin");
            window.click("logout", cx);
        });
        step(&|window, cx| {
            assert!(!logged_in(cx));
            window.render_frame(cx);
            assert!(window.try_find_by_label("Tài khoản: admin").is_none());
        });
    }

    #[gpui_kit::test]
    async fn edit_profile_requires_password_then_reauthenticates(cx: &mut TestAppContext) {
        let open = cx.update(|cx| {
            gpui_kit::init(cx);
            cx.set_global(Config::default());
            users::reset_account_for_test().unwrap();
            let session = users::login_current("admin", "admin").unwrap();
            gpui_kit::open_window(Default::default(), cx, |window, cx| {
                cx.new(|cx| UserGate::new(session, window, cx))
            })
        });
        let (window, gate) = open.await.unwrap();
        window
            .update(cx, |_, window, cx| {
                window.render_frame(cx);
                window.click("sidebar-account", cx);
            })
            .unwrap();
        window
            .update(cx, |_, window, cx| {
                window.render_frame(cx);
                assert_eq!(window.find("profile-username").value(), Some("admin"));
                window.click("profile-username", cx);
                window.press("cmd-a", cx);
                window.input("new-admin", cx);
                window.click("profile-current-password", cx);
                window.input("wrong", cx);
                window.click("profile-save", cx);
                window.find_by_label("Mật khẩu hiện tại không đúng");
                assert_eq!(users::account_for_test().unwrap().0, "admin");

                window.click("profile-current-password", cx);
                window.press("cmd-a", cx);
                window.input("admin", cx);
                window.click("profile-new-password", cx);
                window.input("new-secret", cx);
                window.click("profile-confirmation", cx);
                window.input("new-secret", cx);
                window.click("profile-save", cx);
            })
            .unwrap();
        window
            .update(cx, |_, window, cx| {
                assert!(matches!(gate.read(cx).auth, Auth::LoggedOut(_)));
                assert_eq!(users::account_for_test().unwrap().0, "new-admin");
                assert_eq!(users::account_for_test().unwrap().1, "new-secret");
                window.render_frame(cx);
                window.click("username", cx);
                window.input("new-admin", cx);
                window.click("password", cx);
                window.input("new-secret", cx);
                window.click("login", cx);
            })
            .unwrap();
        window
            .update(cx, |_, window, cx| {
                assert!(matches!(gate.read(cx).auth, Auth::LoggedIn { .. }));
                window.render_frame(cx);
                window.find_by_label("Tài khoản: new-admin");
            })
            .unwrap();
    }
}
