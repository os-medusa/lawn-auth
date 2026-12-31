// SPDX-License-Identifier: GPL-3.0-only
//! Auth-owned gettext messages using Toolkit's application-language state.
//! Account, session, keyboard and time labels are supplied by the host and
//! are never treated as translation keys.

use gpui::App;
use lawn_toolkit::{base::i18n, ui::application_language::ApplicationLanguage};
use std::path::Path;

pub const DOMAIN: &str = "lawn-auth";

/// Initialize the shared Toolkit and Auth's own catalog before mounting the
/// view. Keep any existing Toolkit application-language state. The host's
/// normal locale environment selects the language; missing catalogs or
/// messages fall back to English source strings. This starts no locale service.
pub fn init(cx: &mut App) {
    lawn_toolkit::ui::init(cx);
    ApplicationLanguage::install(cx);
    i18n::bind_domain(DOMAIN);
}

/// The same initialization with an explicit trusted catalog root, e.g. an
/// isolated fixture or staged installation. The root is not derived from
/// account data. Does not change the default gettext domain.
pub fn init_at(cx: &mut App, catalog_root: &Path) {
    lawn_toolkit::ui::init(cx);
    ApplicationLanguage::install(cx);
    i18n::bind_domain_at(DOMAIN, catalog_root);
}

pub(crate) fn tr(message: &str) -> String {
    i18n::dtr(DOMAIN, message)
}

#[cfg(all(test, feature = "visual-capture"))]
mod tests {
    use super::*;
    use crate::{
        model::{ChoiceList, DisplayPhase, Mode, Picker, Presentation, Screen},
        view::AuthView,
    };
    use gpui::{
        AppContext, Context, Entity, HeadlessAppContext, IntoElement, Render, Window, div,
        prelude::*, px, size,
    };
    use lawn_toolkit::{
        base::session_language::Environment,
        ui::{base_theme::tokens, theme::Theme},
    };
    use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

    const MESSAGES: &[(&str, &str)] = &[
        (
            "Authentication service unavailable",
            "Служба аутентификации недоступна",
        ),
        ("Authentication unavailable", "Аутентификация недоступна"),
        (
            "Authentication was not accepted",
            "Не удалось пройти аутентификацию",
        ),
        ("Back", "Назад"),
        ("Choose a session", "Выберите сеанс"),
        (
            "Choose a session to continue",
            "Выберите сеанс, чтобы продолжить",
        ),
        ("Choose a user", "Выберите пользователя"),
        ("Choose keyboard layout", "Выберите раскладку клавиатуры"),
        ("Enter your password", "Введите пароль"),
        ("Keyboard layout", "Раскладка клавиатуры"),
        ("No sessions available", "Нет доступных сеансов"),
        ("Password", "Пароль"),
        ("Password input unavailable", "Ввод пароля недоступен"),
        ("Please wait", "Подождите"),
        (
            "Press any key or click to continue",
            "Нажмите любую клавишу или щёлкните, чтобы продолжить",
        ),
        ("Selected", "Выбрано"),
        ("Session choice", "Выбор сеанса"),
        ("Sign in", "Войти"),
        ("Switch user", "Сменить пользователя"),
        ("Unlock", "Разблокировать"),
        ("Unlock session", "Разблокировать сеанс"),
        (
            "Waiting for the authentication service",
            "Ожидание службы аутентификации",
        ),
        ("Waiting for the session owner", "Ожидание владельца сеанса"),
        ("Waiting for verification", "Ожидание проверки"),
    ];

    struct LocalizedFixture(Entity<AuthView>);
    impl Render for LocalizedFixture {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let t = tokens(cx);
            div()
                .size_full()
                .bg(t.colors.background)
                .flex()
                .flex_col()
                .child(
                    div()
                        .w_full()
                        .flex_none()
                        .p(t.spacing.sm)
                        .text_center()
                        .bg(t.colors.secondary)
                        .text_color(t.colors.secondary_foreground)
                        .text_size(t.typography.sm.size)
                        .child("ISOLATED UI FIXTURE · NO AUTHENTICATION"),
                )
                .child(div().flex_1().min_h(px(0.)).child(self.0.clone()))
        }
    }

    fn env(key: &str, value: &str) -> Environment {
        [(key.to_owned(), value.to_owned())].into_iter().collect()
    }

    /// Real staged GNU .mo through Toolkit's language service adapter and
    /// actual GPUI rendering. Run separately from other application-language
    /// fixtures because the Toolkit's catalog selection is process-global.
    #[test]
    #[ignore = "requires staged gettext catalog and native GPUI headless renderer"]
    fn catalog_and_live_ui() {
        let catalog_root =
            PathBuf::from(std::env::var_os("LAWN_AUTH_LOCALE_ROOT").expect("locale catalog root"));
        let capture_root =
            PathBuf::from(std::env::var_os("LAWN_AUTH_CAPTURE_DIR").expect("capture directory"));
        std::fs::create_dir_all(&capture_root).unwrap();
        assert!(catalog_root.join("ru/LC_MESSAGES/lawn-auth.mo").is_file());

        let mut app = HeadlessAppContext::with_platform(
            gpui_platform::current_text_system(),
            Arc::new(()),
            gpui_platform::current_headless_renderer,
        );
        app.update(|cx| {
            // Only the fixture's explicit locale environment and nonexistent
            // preference path are used. No real session configuration touched.
            let mut environment = env("LANG", "en_US.UTF-8");
            environment.extend(env("LANGUAGE", "en_US"));
            cx.set_global(ApplicationLanguage::new(
                &capture_root.join("missing-fixture-region.conf"),
                environment,
            ));
            init_at(cx, &catalog_root);
            let mut theme = Theme::dark();
            theme.font_family = "Noto Sans".into();
            Theme::set_current(theme, cx);
        });
        for &(source, _) in MESSAGES {
            assert_eq!(tr(source), source);
        }
        let mut state = Presentation {
            mode: Mode::Login,
            screen: Screen::Authentication,
            phase: DisplayPhase::Prompt,
            display_name: "Example User".into(),
            initials: "EU".into(),
            date: "Четверг, 31 декабря".into(),
            time: "15:56".into(),
            accounts: ChoiceList::new(vec!["Example User".into(), "Other User".into()], Some(0)),
            sessions: ChoiceList::new(
                vec!["Lawn (Wayland)".into(), "Other session".into()],
                Some(0),
            ),
            picker: None,
            keyboard_label: Some("US".into()),
            keyboard_layouts: ChoiceList::default(),
        };
        let initial = state.clone();
        let captured_view = Rc::new(RefCell::new(None::<Entity<AuthView>>));
        let saved = captured_view.clone();
        let window = app
            .open_window(size(px(880.), px(620.)), move |w, cx| {
                let view = cx.new(|cx| AuthView::new(initial, w, cx));
                saved.replace(Some(view.clone()));
                cx.new(|_| LocalizedFixture(view))
            })
            .unwrap();
        let view = captured_view.borrow().as_ref().unwrap().clone();
        let draw = |app: &mut HeadlessAppContext| {
            app.run_until_parked();
            for _ in 0..3 {
                app.update_window(window.into(), |_, w, cx| w.draw(cx).clear(cx))
                    .unwrap();
                app.run_until_parked();
            }
        };
        draw(&mut app);
        let english = app.capture_screenshot(window.into()).unwrap();
        english
            .save(capture_root.join("localization-login-en.png"))
            .unwrap();

        app.update(|cx| {
            assert!(ApplicationLanguage::apply_in(
                cx,
                Some(&env("LANGUAGE", "zz_MISSING:ru_RU.UTF-8:en"))
            ));
        });
        for &(source, russian) in MESSAGES {
            assert_eq!(tr(source), russian, "catalog translation for {source}");
        }
        assert_eq!(tr("Missing Auth message"), "Missing Auth message");
        assert_eq!(i18n::dtr("nonexistent-auth-domain", "Sign in"), "Sign in");
        draw(&mut app);
        let russian = app.capture_screenshot(window.into()).unwrap();
        assert_ne!(english.as_raw(), russian.as_raw());
        russian
            .save(capture_root.join("localization-login-ru.png"))
            .unwrap();
        // Host-owned visible labels are unmodified even across a live locale switch.
        app.update(|cx| assert_eq!(view.read(cx).presentation(), &state.clone().bounded()));

        state.picker = Some(Picker::Accounts);
        app.update(|cx| {
            assert!(view.update(cx, |v, cx| v.update_presentation(state.clone(), cx)));
        });
        draw(&mut app);
        app.capture_screenshot(window.into())
            .unwrap()
            .save(capture_root.join("localization-users-ru.png"))
            .unwrap();
        state.picker = Some(Picker::Sessions);
        app.update(|cx| {
            assert!(view.update(cx, |v, cx| v.update_presentation(state.clone(), cx)));
        });
        draw(&mut app);
        app.capture_screenshot(window.into())
            .unwrap()
            .save(capture_root.join("localization-sessions-ru.png"))
            .unwrap();
        state.screen = Screen::Clock;
        state.picker = None;
        app.update(|cx| {
            assert!(view.update(cx, |v, cx| v.update_presentation(state.clone(), cx)));
        });
        draw(&mut app);
        app.capture_screenshot(window.into())
            .unwrap()
            .save(capture_root.join("localization-clock-ru.png"))
            .unwrap();

        // Unsupported language and explicit C locale must fall back to English.
        app.update(|cx| {
            assert!(ApplicationLanguage::apply_in(
                cx,
                Some(&env("LANGUAGE", "zz_MISSING"))
            ));
        });
        for &(source, _) in MESSAGES {
            assert_eq!(tr(source), source);
        }
        app.update(|cx| {
            let mut patch = env("LANGUAGE", "ru");
            patch.extend(env("LC_ALL", "C"));
            assert!(ApplicationLanguage::apply_in(cx, Some(&patch)));
        });
        assert_eq!(tr("Sign in"), "Sign in");

        // Return to precisely the original English panel with the same state.
        state.screen = Screen::Authentication;
        app.update(|cx| {
            let mut patch = env("LANGUAGE", "en");
            patch.extend(env("LC_ALL", ""));
            assert!(ApplicationLanguage::apply_in(cx, Some(&patch)));
            assert!(view.update(cx, |v, cx| v.update_presentation(state.clone(), cx)));
        });
        draw(&mut app);
        let fallback = app.capture_screenshot(window.into()).unwrap();
        assert_eq!(english.as_raw(), fallback.as_raw());
        fallback
            .save(capture_root.join("localization-login-fallback.png"))
            .unwrap();
    }
}
