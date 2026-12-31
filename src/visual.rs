// SPDX-License-Identifier: GPL-3.0-only
//! Test-only offscreen fixture. No normal/auth window, no D-Bus, no PAM,
//! no greetd connection and no interactive credentials.

use crate::{
    model::{ChoiceList, DisplayPhase, Mode, Picker, Presentation, Screen},
    view::AuthView,
};
use gpui::{
    AppContext, Context, Entity, HeadlessAppContext, IntoElement, Render, Window, div, prelude::*,
    px, size,
};
use lawn_toolkit::ui::{base_theme::tokens, theme::Theme};
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

struct Fixture {
    view: Entity<AuthView>,
}

impl Render for Fixture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(t.colors.background)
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
            .child(div().flex_1().min_h(px(0.)).child(self.view.clone()))
    }
}

fn sample(mode: Mode, phase: DisplayPhase) -> Presentation {
    Presentation {
        mode,
        screen: Screen::Authentication,
        phase,
        display_name: "Alex Doe".into(),
        initials: "AD".into(),
        date: "Thursday, December 31".into(),
        time: "15:56".into(),
        accounts: ChoiceList::new(
            vec!["Alex Doe".into(), "Sam Rivera".into(), "Taylor Lee".into()],
            Some(0),
        ),
        sessions: ChoiceList::new(
            vec![
                "Lawn (Wayland)".into(),
                "Plasma (Wayland)".into(),
                "GNOME".into(),
                "Sway".into(),
            ],
            Some(0),
        ),
        picker: None,
        keyboard_label: Some("US".into()),
    }
}

#[test]
#[ignore = "requires native GPUI headless renderer and Vulkan adapter"]
fn capture_ui() {
    let root = PathBuf::from(std::env::var_os("LAWN_AUTH_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&root).unwrap();
    let cases = [
        (
            "login-session-picker",
            Mode::Login,
            DisplayPhase::Prompt,
            true,
            880.,
            620.,
            1.,
        ),
        (
            "login-account-picker",
            Mode::Login,
            DisplayPhase::Prompt,
            false,
            880.,
            620.,
            1.,
        ),
        (
            "login-account-picker-tiny",
            Mode::Login,
            DisplayPhase::Prompt,
            true,
            320.,
            270.,
            1.,
        ),
        (
            "login-empty-sessions",
            Mode::Login,
            DisplayPhase::Prompt,
            false,
            640.,
            500.,
            1.,
        ),
        (
            "lock-tiny",
            Mode::Lock,
            DisplayPhase::Prompt,
            true,
            320.,
            220.,
            1.,
        ),
        (
            "lock-short",
            Mode::Lock,
            DisplayPhase::Prompt,
            true,
            640.,
            320.,
            1.,
        ),
        (
            "login-large-text",
            Mode::Login,
            DisplayPhase::Prompt,
            false,
            880.,
            620.,
            1.,
        ),
        (
            "login-light",
            Mode::Login,
            DisplayPhase::Prompt,
            false,
            880.,
            620.,
            1.,
        ),
        (
            "lock-dark",
            Mode::Lock,
            DisplayPhase::Prompt,
            true,
            880.,
            620.,
            1.,
        ),
        (
            "login-compact",
            Mode::Login,
            DisplayPhase::Declined,
            false,
            420.,
            540.,
            1.,
        ),
        (
            "lock-verifying",
            Mode::Lock,
            DisplayPhase::Verifying,
            true,
            880.,
            620.,
            1.5,
        ),
        (
            "login-waiting",
            Mode::Login,
            DisplayPhase::Waiting,
            false,
            880.,
            620.,
            1.,
        ),
        (
            "lock-disconnected",
            Mode::Lock,
            DisplayPhase::Disconnected,
            true,
            880.,
            620.,
            1.,
        ),
        (
            "login-handoff-pending",
            Mode::Login,
            DisplayPhase::HandoffPending,
            true,
            1280.,
            720.,
            1.,
        ),
    ];
    for (name, mode, phase, dark, width, height, scale) in cases {
        let mut theme = if dark { Theme::dark() } else { Theme::light() };
        theme.font_family = "Noto Sans".into();
        if name == "login-large-text" {
            theme.font_point_size = 15.;
        }
        let mut app = HeadlessAppContext::with_platform(
            gpui_platform::current_text_system(),
            Arc::new(()),
            gpui_platform::current_headless_renderer,
        );
        app.update(|cx| {
            lawn_toolkit::ui::init(cx);
            Theme::set_current(theme.clone(), cx);
        });
        let fixture_view = Rc::new(RefCell::new(None::<Entity<AuthView>>));
        let captured_view = fixture_view.clone();
        let handle = app
            .open_window(size(px(width), px(height)), move |w, cx| {
                let mut initial = sample(mode, DisplayPhase::Waiting);
                if matches!(name, "login-light" | "lock-dark") {
                    initial.screen = Screen::Clock;
                }
                let view = cx.new(|cx| AuthView::new(initial, w, cx));
                view.update(cx, |view, cx| {
                    let other = if mode == Mode::Login {
                        Mode::Lock
                    } else {
                        Mode::Login
                    };
                    assert!(!view.update_presentation(sample(other, phase), cx));
                    if !matches!(name, "login-light" | "lock-dark") {
                        let mut state = sample(mode, phase);
                        match name {
                            "login-session-picker" => state.picker = Some(Picker::Sessions),
                            "login-account-picker" => state.picker = Some(Picker::Accounts),
                            "login-account-picker-tiny" => {
                                state.picker = Some(Picker::Accounts);
                                state.accounts = ChoiceList::new(
                                    (0..12)
                                        .map(|i| {
                                            format!("Example Account {i} with a long display name")
                                        })
                                        .collect(),
                                    Some(11),
                                );
                            }
                            "login-empty-sessions" => state.sessions = ChoiceList::default(),
                            _ => {}
                        }
                        assert!(view.update_presentation(state, cx));
                    }
                });
                captured_view.replace(Some(view.clone()));
                cx.new(|_| Fixture { view })
            })
            .unwrap();
        app.simulate_window_scale_factor_change(handle.into(), scale);
        app.run_until_parked();
        app.update(|cx| Theme::set_current(theme, cx));
        for _ in 0..3 {
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
        }
        let mut initial_clock = None;
        if matches!(name, "login-light" | "lock-dark") {
            let clock = app.capture_screenshot(handle.into()).unwrap();
            assert_eq!(
                clock.dimensions(),
                ((width * scale) as u32, (height * scale) as u32)
            );
            let clock_name = if mode == Mode::Login {
                "login-clock"
            } else {
                "lock-clock"
            };
            clock.save(root.join(format!("{clock_name}.png"))).unwrap();
            // Model a host presentation update only. No keyboard event,
            // credential response, or auth transition is sent to any service.
            let view = fixture_view.borrow().as_ref().unwrap().clone();
            app.update(|cx| {
                assert!(view.update(cx, |view, cx| {
                    view.update_presentation(sample(mode, phase), cx)
                }))
            });
            app.run_until_parked();
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
            let revealed = app.capture_screenshot(handle.into()).unwrap();
            assert_ne!(clock.as_raw(), revealed.as_raw());
            initial_clock = Some(clock);
        }
        let rgba = app.capture_screenshot(handle.into()).unwrap();
        assert_eq!(
            rgba.dimensions(),
            ((width * scale) as u32, (height * scale) as u32)
        );
        let corner = rgba.get_pixel(rgba.width() - 4, rgba.height() - 4);
        assert_eq!(corner[0] < 100, dark);
        rgba.save(root.join(format!("{name}.png"))).unwrap();
        if matches!(name, "login-session-picker" | "login-account-picker") {
            let view = fixture_view.borrow().as_ref().unwrap().clone();
            let mut selection = sample(mode, phase);
            if name == "login-session-picker" {
                selection.sessions = ChoiceList::new(selection.sessions.labels().to_vec(), Some(1));
            } else {
                selection.accounts = ChoiceList::new(selection.accounts.labels().to_vec(), Some(1));
                selection.display_name = "Sam Rivera".into();
                selection.initials = "SR".into();
            }
            selection.picker = Some(if name == "login-session-picker" {
                Picker::Sessions
            } else {
                Picker::Accounts
            });
            app.update(|cx| {
                assert!(view.update(cx, |view, cx| {
                    view.update_presentation(selection.clone(), cx)
                }))
            });
            app.run_until_parked();
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
            let new_picker = app.capture_screenshot(handle.into()).unwrap();
            assert_ne!(new_picker.as_raw(), rgba.as_raw());
            new_picker
                .save(root.join(format!("{name}-selection-moved.png")))
                .unwrap();
            selection.picker = None;
            // Only a simulated trusted display snapshot; no real selection,
            // shell command, or authentication request is executed.
            app.update(|cx| {
                assert!(view.update(cx, |view, cx| view.update_presentation(selection, cx)))
            });
            app.run_until_parked();
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
            let changed = app.capture_screenshot(handle.into()).unwrap();
            assert_ne!(changed.as_raw(), rgba.as_raw());
            changed
                .save(root.join(format!("{name}-selected.png")))
                .unwrap();
        }
        if name == "lock-dark" {
            let view = fixture_view.borrow().as_ref().unwrap().clone();
            let mut next = sample(mode, DisplayPhase::Prompt);
            next.screen = Screen::Clock;
            app.update(|cx| {
                assert!(view.update(cx, |view, cx| view.update_presentation(next, cx)))
            });
            app.run_until_parked();
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
            let returned = app.capture_screenshot(handle.into()).unwrap();
            assert_ne!(returned.as_raw(), rgba.as_raw());
            assert_eq!(
                returned.as_raw(),
                initial_clock.as_ref().unwrap().as_raw(),
                "returning to clock restores the same clock-only presentation"
            );
            returned.save(root.join("lock-clock-return.png")).unwrap();
        }
        if matches!(name, "lock-tiny" | "login-account-picker-tiny") {
            let view = fixture_view.borrow().as_ref().unwrap().clone();
            let offset =
                app.update(|cx| view.update(cx, |view, cx| view.fixture_scroll_to_end(cx)));
            assert!(
                offset > 0.,
                "tiny surface must scroll to remaining controls"
            );
            app.run_until_parked();
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            let scrolled = app.capture_screenshot(handle.into()).unwrap();
            assert_ne!(
                scrolled.as_raw(),
                rgba.as_raw(),
                "scroll changes visible content"
            );
            scrolled
                .save(root.join(format!("{name}-scrolled.png")))
                .unwrap();
        }
    }
}
