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

pub(crate) struct Fixture {
    pub(crate) view: Entity<AuthView>,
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
        keyboard_layouts: ChoiceList::default(),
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
            crate::localization::init(cx);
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

/// Exercise actual GPUI event dispatch and a synthetic host subscriber;
/// production binaries contain neither this host nor active auth inputs.
#[test]
#[ignore = "requires native GPUI headless renderer and Vulkan adapter"]
fn navigation_ui() {
    use crate::{model::Navigation, view::NavigationRequest};
    use gpui::{
        InputEvent, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent,
        MouseUpEvent, point,
    };

    let root = PathBuf::from(std::env::var_os("LAWN_AUTH_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&root).unwrap();
    for mode in [Mode::Login, Mode::Lock] {
        let mut app = HeadlessAppContext::with_platform(
            gpui_platform::current_text_system(),
            Arc::new(()),
            gpui_platform::current_headless_renderer,
        );
        app.update(|cx| {
            crate::localization::init(cx);
            let mut theme = Theme::dark();
            theme.font_family = "Noto Sans".into();
            Theme::set_current(theme, cx);
        });
        let mut snapshot = sample(mode, DisplayPhase::Prompt);
        snapshot.screen = Screen::Clock;
        let initial = snapshot.clone();
        let fixture_view = Rc::new(RefCell::new(None::<Entity<AuthView>>));
        let captured = fixture_view.clone();
        let handle = app
            .open_window(size(px(880.), px(620.)), move |w, cx| {
                let view = cx.new(|cx| AuthView::new(initial, w, cx).with_navigation(w, cx));
                captured.replace(Some(view.clone()));
                let fixture = cx.new(|_| Fixture { view });
                cx.new(|cx| lawn_toolkit::components::Root::new(fixture, w, cx))
            })
            .unwrap();
        app.simulate_window_scale_factor_change(handle.into(), 1.);
        let view = fixture_view.borrow().as_ref().unwrap().clone();
        let requests = Rc::new(RefCell::new(Vec::<NavigationRequest>::new()));
        let incoming = requests.clone();
        let _sub = app.update(|cx| {
            cx.subscribe(&view, move |_, event, _| incoming.borrow_mut().push(*event))
        });
        let draw = |app: &mut HeadlessAppContext| {
            app.run_until_parked();
            for _ in 0..2 {
                app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                    .unwrap();
                app.run_until_parked();
            }
        };
        let key = |app: &mut HeadlessAppContext, key: &'static str| {
            app.update_window(handle.into(), |_, w, cx| {
                let keystroke = Keystroke::parse(key).unwrap();
                w.dispatch_event(
                    KeyDownEvent {
                        keystroke: keystroke.clone(),
                        is_held: false,
                        prefer_character_input: false,
                    }
                    .to_platform_input(),
                    cx,
                );
                w.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
            })
            .unwrap();
            draw(app);
        };
        let click = |app: &mut HeadlessAppContext, x: f32, y: f32| {
            let p = point(px(x), px(y));
            app.update_window(handle.into(), |_, w, cx| {
                w.dispatch_event(
                    MouseDownEvent {
                        position: p,
                        modifiers: Modifiers::default(),
                        button: MouseButton::Left,
                        click_count: 1,
                        first_mouse: false,
                    }
                    .to_platform_input(),
                    cx,
                );
                w.dispatch_event(
                    MouseUpEvent {
                        position: p,
                        modifiers: Modifiers::default(),
                        button: MouseButton::Left,
                        click_count: 1,
                    }
                    .to_platform_input(),
                    cx,
                );
            })
            .unwrap();
            draw(app);
        };
        let apply = |app: &mut HeadlessAppContext,
                     snapshot: &mut Presentation,
                     expected: Navigation| {
            let got = std::mem::take(&mut *requests.borrow_mut());
            assert_eq!(
                got.len(),
                1,
                "expected exactly one intent {expected:?}; got {got:?}"
            );
            assert_eq!(got[0].action, expected);
            app.update(|cx| {
                assert_eq!(got[0].revision, view.read(cx).revision());
                assert_eq!(
                    view.read(cx).presentation(),
                    &snapshot.clone().bounded(),
                    "UI must not change authoritative snapshot"
                );
            });
            match expected {
                Navigation::Reveal => snapshot.screen = Screen::Authentication,
                Navigation::ReturnToClock => snapshot.screen = Screen::Clock,
                Navigation::Open(picker) => snapshot.picker = Some(picker),
                Navigation::Back => snapshot.picker = None,
                Navigation::Choose { picker, index } => {
                    match picker {
                        Picker::Accounts => {
                            snapshot.accounts =
                                ChoiceList::new(snapshot.accounts.labels().to_vec(), Some(index));
                            snapshot.display_name =
                                snapshot.accounts.selected_label().unwrap().into();
                            snapshot.initials = "SR".into();
                        }
                        Picker::Sessions => {
                            snapshot.sessions =
                                ChoiceList::new(snapshot.sessions.labels().to_vec(), Some(index))
                        }
                        Picker::KeyboardLayouts => {
                            snapshot.keyboard_layouts = ChoiceList::new(
                                snapshot.keyboard_layouts.labels().to_vec(),
                                Some(index),
                            );
                        }
                    }
                    snapshot.picker = None;
                }
            }
            app.update(|cx| {
                assert!(view.update(cx, |view, cx| {
                    view.update_presentation(snapshot.clone(), cx)
                }))
            });
            draw(app);
        };

        draw(&mut app);
        // The held key is ignored. A new reveal is a non-secret request.
        app.update_window(handle.into(), |_, w, cx| {
            w.dispatch_event(
                KeyDownEvent {
                    keystroke: Keystroke::parse("space").unwrap(),
                    is_held: true,
                    prefer_character_input: false,
                }
                .to_platform_input(),
                cx,
            );
        })
        .unwrap();
        draw(&mut app);
        assert!(requests.borrow().is_empty());
        if mode == Mode::Login {
            key(&mut app, "space");
        } else {
            click(&mut app, 440., 310.);
        }
        apply(&mut app, &mut snapshot, Navigation::Reveal);
        // Stale events from an earlier painted snapshot must be ignored.
        app.update(|cx| {
            view.update(cx, |v, cx| {
                let stale = v.revision().wrapping_sub(1);
                v.request_navigation(Navigation::ReturnToClock, stale, cx);
            })
        });
        draw(&mut app);
        assert!(requests.borrow().is_empty());
        app.capture_screenshot(handle.into())
            .unwrap()
            .save(root.join(format!("navigation-{mode:?}-revealed.png")))
            .unwrap();
        if mode == Mode::Login {
            // Traverse the first two Toolkit buttons using real keyboard input.
            key(&mut app, "tab");
            key(&mut app, "enter");
            apply(&mut app, &mut snapshot, Navigation::Open(Picker::Sessions));
            // Session list row 2: pointer activation of the Toolkit button.
            click(&mut app, 440., 306.);
            apply(
                &mut app,
                &mut snapshot,
                Navigation::Choose {
                    picker: Picker::Sessions,
                    index: 1,
                },
            );
            assert_eq!(snapshot.sessions.selected_label(), Some("Plasma (Wayland)"));
            key(&mut app, "tab");
            key(&mut app, "tab");
            key(&mut app, "enter");
            apply(&mut app, &mut snapshot, Navigation::Open(Picker::Accounts));
            app.capture_screenshot(handle.into())
                .unwrap()
                .save(root.join("navigation-login-users.png"))
                .unwrap();
            key(&mut app, "escape");
            apply(&mut app, &mut snapshot, Navigation::Back);

            key(&mut app, "tab");
            key(&mut app, "tab");
            key(&mut app, "enter");
            apply(&mut app, &mut snapshot, Navigation::Open(Picker::Accounts));
            key(&mut app, "home");
            key(&mut app, "down");
            key(&mut app, "enter");
            apply(
                &mut app,
                &mut snapshot,
                Navigation::Choose {
                    picker: Picker::Accounts,
                    index: 1,
                },
            );
            assert_eq!(snapshot.display_name, "Sam Rivera");
            app.capture_screenshot(handle.into())
                .unwrap()
                .save(root.join("navigation-login-selected.png"))
                .unwrap();
        }
        // Host can replace the display with a busy state; navigation is then
        // rejected, without any simulated authentication result.
        snapshot.phase = DisplayPhase::Verifying;
        app.update(|cx| {
            assert!(view.update(cx, |v, cx| v.update_presentation(snapshot.clone(), cx)))
        });
        draw(&mut app);
        key(&mut app, "escape");
        assert!(requests.borrow().is_empty());
        snapshot.phase = DisplayPhase::Prompt;
        app.update(|cx| {
            assert!(view.update(cx, |v, cx| v.update_presentation(snapshot.clone(), cx)))
        });
        draw(&mut app);
        key(&mut app, "escape");
        apply(&mut app, &mut snapshot, Navigation::ReturnToClock);
        assert_eq!(snapshot.screen, Screen::Clock);
        app.capture_screenshot(handle.into())
            .unwrap()
            .save(root.join(format!("navigation-{mode:?}-clock.png")))
            .unwrap();
    }
}

/// Focus reaches offscreen choices through actual Toolkit scroll geometry.
/// No choice is made until the focused button is activated.
#[test]
#[ignore = "requires native GPUI headless renderer and Vulkan adapter"]
fn picker_keyboard_scroll() {
    use crate::{model::Navigation, view::NavigationRequest};
    use gpui::{InputEvent, KeyDownEvent, KeyUpEvent, Keystroke};
    let root = PathBuf::from(std::env::var_os("LAWN_AUTH_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&root).unwrap();
    let mut app = HeadlessAppContext::with_platform(
        gpui_platform::current_text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    app.update(|cx| {
        crate::localization::init(cx);
        let mut theme = Theme::dark();
        theme.font_family = "Noto Sans".into();
        Theme::set_current(theme, cx);
    });
    let mut state = sample(Mode::Login, DisplayPhase::Prompt);
    state.picker = Some(Picker::Accounts);
    state.accounts = ChoiceList::new(
        (0..12)
            .map(|i| {
                if i == 3 {
                    String::new()
                } else {
                    format!("Example Account {i} with a very long display name")
                }
            })
            .collect(),
        Some(0),
    );
    let captured = Rc::new(RefCell::new(None::<Entity<AuthView>>));
    let slot = captured.clone();
    let handle = app
        .open_window(size(px(320.), px(270.)), move |w, cx| {
            let view = cx.new(|cx| AuthView::new(state, w, cx).with_navigation(w, cx));
            slot.replace(Some(view.clone()));
            let fixture = cx.new(|_| Fixture { view });
            cx.new(|cx| lawn_toolkit::components::Root::new(fixture, w, cx))
        })
        .unwrap();
    app.simulate_window_scale_factor_change(handle.into(), 1.);
    let view = captured.borrow().as_ref().unwrap().clone();
    let requests = Rc::new(RefCell::new(Vec::<NavigationRequest>::new()));
    let incoming = requests.clone();
    let _sub = app.update(|cx| cx.subscribe(&view, move |_, e, _| incoming.borrow_mut().push(*e)));
    let draw = |app: &mut HeadlessAppContext| {
        for _ in 0..3 {
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
        }
    };
    let key = |app: &mut HeadlessAppContext, key: &'static str| {
        app.update_window(handle.into(), |_, w, cx| {
            let keystroke = Keystroke::parse(key).unwrap();
            w.dispatch_event(
                KeyDownEvent {
                    keystroke: keystroke.clone(),
                    is_held: false,
                    prefer_character_input: false,
                }
                .to_platform_input(),
                cx,
            );
            w.dispatch_event(KeyUpEvent { keystroke }.to_platform_input(), cx);
        })
        .unwrap();
        draw(app);
    };
    draw(&mut app);
    let top = app.capture_screenshot(handle.into()).unwrap();
    key(&mut app, "end");
    let bottom = app.capture_screenshot(handle.into()).unwrap();
    assert_ne!(top.as_raw(), bottom.as_raw(), "focus reveals bottom row");
    assert!(
        requests.borrow().is_empty(),
        "focus movement isn't selection"
    );
    bottom.save(root.join("picker-keyboard-end.png")).unwrap();
    key(&mut app, "home");
    let returned = app.capture_screenshot(handle.into()).unwrap();
    assert_ne!(
        bottom.as_raw(),
        returned.as_raw(),
        "Home returns to first row"
    );
    assert!(requests.borrow().is_empty());
    key(&mut app, "end");
    let end_offset = app.read_entity(&view, |v, _| v.fixture_scroll_position());
    key(&mut app, "tab");
    let back_offset = app.read_entity(&view, |v, _| v.fixture_scroll_position());
    assert!(
        back_offset > end_offset,
        "Tab must scroll to the Back button, end={end_offset}, back={back_offset}"
    );
    let back = app.capture_screenshot(handle.into()).unwrap();
    assert_ne!(
        bottom.as_raw(),
        back.as_raw(),
        "Tab reveals Back below the final row"
    );
    back.save(root.join("picker-keyboard-back.png")).unwrap();
    key(&mut app, "shift-tab");
    key(&mut app, "enter");
    assert_eq!(
        requests
            .borrow()
            .as_slice()
            .iter()
            .map(|r| r.action)
            .collect::<Vec<_>>(),
        vec![Navigation::Choose {
            picker: Picker::Accounts,
            index: 11
        }]
    );
}

/// Separate UI surfaces share the Toolkit theme but not display state. This
/// is a multi-window fixture, not a physical multi-output compositor test.
#[test]
#[ignore = "requires native GPUI headless renderer and Vulkan adapter"]
fn surface_independence_ui() {
    let root = PathBuf::from(std::env::var_os("LAWN_AUTH_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&root).unwrap();
    let mut app = HeadlessAppContext::with_platform(
        gpui_platform::current_text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    app.update(|cx| {
        crate::localization::init(cx);
        let mut theme = Theme::light();
        theme.font_family = "Noto Sans".into();
        theme.font_point_size = 15.;
        Theme::set_current(theme, cx);
    });
    let mut windows = Vec::new();
    for (name, mode, width, height, scale) in [
        ("portrait", Mode::Login, 240., 560., 1.),
        ("short", Mode::Lock, 1280., 250., 1.),
        ("hidpi", Mode::Lock, 680., 510., 1.5),
    ] {
        let slot = Rc::new(RefCell::new(None::<Entity<AuthView>>));
        let captured = slot.clone();
        let handle = app
            .open_window(size(px(width), px(height)), move |w, cx| {
                let mut state = sample(mode, DisplayPhase::Prompt);
                if mode == Mode::Login {
                    state.display_name =
                        "Alexandria Example with an exceptionally long display name".into();
                    state.sessions = ChoiceList::new(
                        vec![
                            "A very long example desktop session name for the compact display"
                                .into(),
                        ],
                        Some(0),
                    );
                } else {
                    state.screen = Screen::Clock;
                    state.time = "11:56 PM".into();
                    state.date =
                        "Thursday, 31 December 2026 — this date label is deliberately long".into();
                }
                let view = cx.new(|cx| AuthView::new(state, w, cx));
                captured.replace(Some(view.clone()));
                cx.new(|_| Fixture { view })
            })
            .unwrap();
        app.simulate_window_scale_factor_change(handle.into(), scale);
        windows.push((
            name,
            handle,
            slot.borrow().as_ref().unwrap().clone(),
            (width * scale) as u32,
            (height * scale) as u32,
        ));
    }
    for (_, handle, _, _, _) in &windows {
        for _ in 0..3 {
            app.update_window((*handle).into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
        }
    }
    let frames: Vec<_> = windows
        .iter()
        .map(|(name, handle, _, width, height)| {
            let frame = app.capture_screenshot((*handle).into()).unwrap();
            assert_eq!(frame.dimensions(), (*width, *height));
            frame
                .save(root.join(format!("surface-{name}.png")))
                .unwrap();
            frame
        })
        .collect();
    let (_, changed, view, _, _) = &windows[1];
    app.update(|cx| {
        assert!(view.update(cx, |v, cx| {
            v.update_presentation(sample(Mode::Lock, DisplayPhase::Declined), cx)
        }))
    });
    for _ in 0..3 {
        app.update_window((*changed).into(), |_, w, cx| w.draw(cx).clear(cx))
            .unwrap();
        app.run_until_parked();
    }
    for (i, (name, handle, _, _, _)) in windows.iter().enumerate() {
        let frame = app.capture_screenshot((*handle).into()).unwrap();
        if i == 1 {
            assert_ne!(frame.as_raw(), frames[i].as_raw());
            frame
                .save(root.join(format!("surface-{name}-updated.png")))
                .unwrap();
        } else {
            assert_eq!(
                frame.as_raw(),
                frames[i].as_raw(),
                "other surface must remain unchanged"
            );
        }
    }
}

/// Inspect the actual GPUI accessibility tree: passive placeholder does
/// not expose an editor, and the ambient stage does not expose account names.
#[gpui::test]
fn presentation_accessibility_tree(cx: &mut gpui::TestAppContext) {
    cx.update(|cx| crate::localization::init(cx));
    let mut state = sample(Mode::Login, DisplayPhase::Prompt);
    state.screen = Screen::Clock;
    let (view, cx) =
        cx.add_window_view(move |w, cx| AuthView::new(state, w, cx).with_navigation(w, cx));
    cx.simulate_accessibility_activation();
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let tree = cx
        .update(|w, _| w.debug_a11y_tree_json())
        .expect("accessibility connected");
    assert!(tree.contains("Press any key or click to continue"));
    assert!(tree.contains("15:56"));
    assert!(!tree.contains("Alex Doe"));
    assert!(!tree.contains("TextInput"));

    cx.update(|_, cx| {
        assert!(view.update(cx, |v, cx| {
            v.update_presentation(sample(Mode::Login, DisplayPhase::Prompt), cx)
        }))
    });
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let tree = cx.update(|w, _| w.debug_a11y_tree_json()).unwrap();
    assert!(tree.contains("Password input unavailable"));
    assert!(!tree.contains("TextInput"));
    let mut picker = sample(Mode::Login, DisplayPhase::Prompt);
    picker.picker = Some(Picker::Accounts);
    cx.update(|_, cx| assert!(view.update(cx, |v, cx| v.update_presentation(picker, cx))));
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let tree = cx.update(|w, _| w.debug_a11y_tree_json()).unwrap();
    assert!(tree.contains("Choose a user"));
    assert!(tree.contains("Alex Doe"));
    assert!(tree.contains("Sam Rivera"));
    assert!(tree.contains("Selected"));
    assert!(!tree.contains("RadioButton"));
    assert!(!tree.contains("Password input unavailable"));
}

/// Actual Toolkit image paint with bounded, revision-scoped predecoded test
/// images. No files, IDs, image loaders or real account metadata are accessed.
#[test]
#[ignore = "requires native GPUI headless renderer and Vulkan adapter"]
fn avatar_ui() {
    use lawn_toolkit::ui::raster_image::RasterImage;
    let root = PathBuf::from(std::env::var_os("LAWN_AUTH_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&root).unwrap();
    let mut app = HeadlessAppContext::with_platform(
        gpui_platform::current_text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    app.update(|cx| {
        crate::localization::init(cx);
        Theme::set_current(Theme::light(), cx);
    });
    let slot = Rc::new(RefCell::new(None::<Entity<AuthView>>));
    let captured = slot.clone();
    let handle = app
        .open_window(size(px(880.), px(620.)), move |w, cx| {
            let view = cx.new(|cx| AuthView::new(sample(Mode::Login, DisplayPhase::Prompt), w, cx));
            captured.replace(Some(view.clone()));
            cx.new(|_| Fixture { view })
        })
        .unwrap();
    app.simulate_window_scale_factor_change(handle.into(), 1.);
    let view = slot.borrow().as_ref().unwrap().clone();
    let draw = |app: &mut HeadlessAppContext| {
        for _ in 0..3 {
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
        }
    };
    draw(&mut app);
    let fallback = app.capture_screenshot(handle.into()).unwrap();
    let avatar = RasterImage::new(32, 32, vec![0xff365eac; 32 * 32], false);
    let oversized = RasterImage::new(257, 257, vec![0xff496e22; 257 * 257], false);
    app.update(|cx| {
        view.update(cx, |v, cx| {
            let revision = v.revision();
            assert!(!v.set_avatars(revision.wrapping_sub(1), Some(avatar.clone()), [], cx));
            assert!(v.set_avatars(revision, Some(oversized), [], cx));
        })
    });
    draw(&mut app);
    assert_eq!(
        fallback.as_raw(),
        app.capture_screenshot(handle.into()).unwrap().as_raw()
    );
    app.update(|cx| {
        view.update(cx, |v, cx| {
            assert!(v.set_avatars(v.revision(), Some(avatar.clone()), [], cx));
        })
    });
    draw(&mut app);
    let painted = app.capture_screenshot(handle.into()).unwrap();
    assert_ne!(fallback.as_raw(), painted.as_raw());
    painted.save(root.join("avatar-predecoded.png")).unwrap();
    app.update(|cx| {
        view.update(cx, |v, cx| {
            let old = v.revision();
            let snapshot = v.presentation().clone();
            v.invalidate_snapshot(cx);
            assert_eq!(v.presentation(), &snapshot);
            assert!(!v.set_avatars(old, Some(avatar.clone()), [], cx));
        })
    });
    draw(&mut app);
    assert_eq!(
        fallback.as_raw(),
        app.capture_screenshot(handle.into()).unwrap().as_raw()
    );
    let mut picker = sample(Mode::Login, DisplayPhase::Prompt);
    picker.picker = Some(Picker::Accounts);
    app.update(|cx| {
        view.update(cx, |v, cx| {
            let old = v.revision();
            assert!(v.update_presentation(picker, cx));
            assert!(!v.set_avatars(old, Some(avatar.clone()), [(0, avatar.clone())], cx));
            assert!(v.set_avatars(v.revision(), None, [(0, avatar.clone())], cx));
        })
    });
    draw(&mut app);
    app.capture_screenshot(handle.into())
        .unwrap()
        .save(root.join("avatar-picker.png"))
        .unwrap();
    let mut clock = sample(Mode::Login, DisplayPhase::Prompt);
    clock.screen = Screen::Clock;
    app.update(|cx| {
        view.update(cx, |v, cx| {
            assert!(v.update_presentation(clock, cx));
            assert!(!v.set_avatars(
                v.revision(),
                Some(avatar.clone()),
                [(0, avatar.clone())],
                cx
            ));
            assert!(v.update_presentation(sample(Mode::Login, DisplayPhase::Prompt), cx));
        })
    });
    draw(&mut app);
    assert_eq!(
        fallback.as_raw(),
        app.capture_screenshot(handle.into()).unwrap().as_raw(),
        "no old image retained after Clock"
    );
}
