// SPDX-License-Identifier: GPL-3.0-only
//! Real GPUI entity/task verification; no authenticator or live secure role.
use super::*;
use crate::model::ChoiceList;
use gpui::{AppContext, Entity, TestAppContext};
use std::{cell::Cell, rc::Rc, time::UNIX_EPOCH};

fn snapshot(screen: Screen) -> Presentation {
    Presentation {
        mode: Mode::Lock,
        screen,
        phase: DisplayPhase::Prompt,
        display_name: "Fixture Account".into(),
        initials: "FA".into(),
        date: "Host date".into(),
        time: "Host time".into(),
        accounts: ChoiceList::default(),
        sessions: ChoiceList::default(),
        picker: None,
        keyboard_label: None,
        keyboard_layouts: ChoiceList::default(),
    }
}

fn state(view: &Entity<AuthView>, cx: &TestAppContext) -> (u64, bool, bool, String) {
    cx.read_entity(view, |view, _| {
        let clock = view.live_clock.as_ref().unwrap();
        (
            view.revision(),
            clock.timer.is_some(),
            clock.language.is_some(),
            view.clock_labels().0.into(),
        )
    })
}

#[test]
fn live_clock_has_one_visible_task_and_never_changes_host_revision() {
    let mut cx = TestAppContext::single();
    let wall = Rc::new(Cell::new(UNIX_EPOCH + Duration::from_millis(50_000)));
    let samples = Rc::new(Cell::new(0_u32));
    let sample = {
        let wall = wall.clone();
        let samples = samples.clone();
        Rc::new(move || {
            samples.set(samples.get() + 1);
            wall.get()
        })
    };
    let view = cx.new(|cx| {
        let mut view = AuthView::from_presentation(snapshot(Screen::Authentication))
            .with_live_clock(HourCycle::TwentyFourHour, cx);
        view.live_clock.as_mut().unwrap().test_wall = Some(sample);
        view
    });
    cx.run_until_parked();
    assert_eq!(state(&view, &cx), (0, false, false, "Host time".into()));
    assert_eq!(samples.get(), 0);
    cx.update_entity(&view, |view, cx| {
        assert!(view.update_presentation(snapshot(Screen::Clock), cx))
    });
    cx.run_until_parked();
    let first = state(&view, &cx);
    assert_eq!((first.0, first.1, first.2), (1, true, true));
    assert_ne!(first.3, "Host time");
    assert_eq!(samples.get(), 1);
    let initial_delay =
        clock::read_at(wall.get(), HourCycle::TwentyFourHour, &Locale::system()).next;
    cx.executor()
        .advance_clock(initial_delay - Duration::from_millis(1));
    cx.run_until_parked();
    assert_eq!(samples.get(), 1);
    // A wall clock jump is sampled at the scheduled wake, without
    // incrementing the host revision or deriving the next label from stale data.
    wall.set(UNIX_EPOCH + Duration::from_millis(7_203_250));
    cx.executor().advance_clock(Duration::from_millis(1));
    cx.run_until_parked();
    let corrected = state(&view, &cx);
    assert_eq!((corrected.0, corrected.1, corrected.2), (1, true, true));
    assert_ne!(corrected.3, first.3);
    assert_eq!(samples.get(), 2);
    assert_eq!(
        cx.read_entity(&view, |view, _| view.presentation().time.clone()),
        "Host time"
    );
    let next_delay = clock::read_at(wall.get(), HourCycle::TwentyFourHour, &Locale::system()).next;
    cx.executor()
        .advance_clock(next_delay - Duration::from_millis(1));
    cx.run_until_parked();
    assert_eq!(samples.get(), 2);
    wall.set(UNIX_EPOCH + Duration::from_millis(131_500));
    cx.executor().advance_clock(Duration::from_millis(1));
    cx.run_until_parked();
    assert_eq!(samples.get(), 3);
    assert_eq!(state(&view, &cx).0, 1);
    // Another host update in the same screen does not mount another task.
    let mut updated = snapshot(Screen::Clock);
    updated.phase = DisplayPhase::Waiting;
    cx.update_entity(&view, |view, cx| {
        assert!(view.update_presentation(updated, cx))
    });
    cx.run_until_parked();
    assert_eq!(samples.get(), 3);
    assert_eq!(state(&view, &cx).0, 2);
    // Leaving the Clock drops both task/subscription, even if a pending
    // wake would otherwise fire before the next presentation update.
    cx.update_entity(&view, |view, cx| {
        assert!(view.update_presentation(snapshot(Screen::Authentication), cx))
    });
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(120));
    cx.run_until_parked();
    assert_eq!(samples.get(), 3);
    assert_eq!(state(&view, &cx), (3, false, false, "Host time".into()));
    // Resume/return samples fresh wall time immediately. An unusable local
    // calendar leaves the bounded snapshot label untouched.
    wall.set(UNIX_EPOCH + Duration::from_secs(253_402_300_800));
    cx.update_entity(&view, |view, cx| {
        assert!(view.update_presentation(snapshot(Screen::Clock), cx))
    });
    cx.run_until_parked();
    assert_eq!(state(&view, &cx), (4, true, true, "Host time".into()));
    assert_eq!(samples.get(), 4);
    wall.set(UNIX_EPOCH + Duration::from_secs(5000));
    cx.update_entity(&view, |view, cx| view.refresh_live_clock(cx));
    cx.run_until_parked();
    assert_eq!(samples.get(), 5);
    assert_ne!(state(&view, &cx).3, "Host time");
    assert_eq!(state(&view, &cx).0, 4);
    cx.update_entity(&view, |view, cx| {
        assert!(view.set_live_clock_hour_cycle(HourCycle::TwelveHour, cx))
    });
    cx.run_until_parked();
    assert_eq!(samples.get(), 6);
    cx.update_entity(&view, |view, cx| {
        assert!(view.set_live_clock_hour_cycle(HourCycle::TwelveHour, cx))
    });
    cx.run_until_parked();
    assert_eq!(samples.get(), 6);
    assert_eq!(state(&view, &cx).0, 4);
    drop(view);
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(120));
    cx.run_until_parked();
    assert_eq!(samples.get(), 6, "destroyed view must not retain a timer");
}

#[test]
fn host_owns_labels_unless_live_clock_is_requested() {
    let mut cx = TestAppContext::single();
    let view = cx.new(|_| AuthView::from_presentation(snapshot(Screen::Clock)));
    cx.executor().advance_clock(Duration::from_secs(120));
    cx.run_until_parked();
    cx.read_entity(&view, |view, _| {
        assert!(view.live_clock.is_none());
        assert_eq!(view.clock_labels(), ("Host time", "Host date"));
        assert_eq!(view.revision(), 0);
    });
}

/// Real offscreen paint of the local clock before and after a minute wake.
/// The host snapshot stays fixed; only time labels can change here.
#[test]
#[ignore = "requires native GPUI headless renderer and Vulkan adapter"]
fn live_clock_capture() {
    use gpui::{HeadlessAppContext, size};
    use lawn_toolkit::ui::theme::Theme;
    use std::{cell::RefCell, path::PathBuf, sync::Arc};

    use crate::visual::Fixture;

    let capture_dir =
        PathBuf::from(std::env::var_os("LAWN_AUTH_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&capture_dir).unwrap();
    for (name, cycle, width, height) in [
        ("live-clock-24h", HourCycle::TwentyFourHour, 880., 620.),
        ("live-clock-12h-tiny", HourCycle::TwelveHour, 320., 220.),
    ] {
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
        let wall = Rc::new(Cell::new(UNIX_EPOCH + Duration::from_secs(1_798_743_780)));
        let mounted = Rc::new(RefCell::new(None::<Entity<AuthView>>));
        let mount = mounted.clone();
        let fixture_wall = wall.clone();
        let handle = app
            .open_window(size(px(width), px(height)), move |_, cx| {
                let view = cx.new(|cx| {
                    let mut view = AuthView::from_presentation(snapshot(Screen::Authentication))
                        .with_live_clock(cycle, cx);
                    view.live_clock.as_mut().unwrap().test_wall =
                        Some(Rc::new(move || fixture_wall.get()));
                    view.update_presentation(snapshot(Screen::Clock), cx);
                    view
                });
                mount.replace(Some(view.clone()));
                cx.new(|_| Fixture { view })
            })
            .unwrap();
        app.simulate_window_scale_factor_change(handle.into(), 1.);
        let view = mounted.borrow().as_ref().unwrap().clone();
        let draw = |app: &mut HeadlessAppContext| {
            app.run_until_parked();
            app.update_window(handle.into(), |_, w, cx| w.draw(cx).clear(cx))
                .unwrap();
            app.run_until_parked();
        };
        draw(&mut app);
        let before = app.capture_screenshot(handle.into()).unwrap();
        assert_eq!(before.dimensions(), (width as u32, height as u32));
        before
            .save(capture_dir.join(format!("{name}.png")))
            .unwrap();
        let (before_label, revision) = app.read_entity(&view, |view, _| {
            (view.clock_labels().0.to_owned(), view.revision())
        });
        assert_ne!(before_label, "Host time");
        let delay = clock::read_at(wall.get(), cycle, &Locale::system()).next;
        wall.set(wall.get() + delay);
        app.advance_clock(delay);
        draw(&mut app);
        let after = app.capture_screenshot(handle.into()).unwrap();
        assert_ne!(after.as_raw(), before.as_raw());
        after
            .save(capture_dir.join(format!("{name}-next-minute.png")))
            .unwrap();
        app.read_entity(&view, |view, _| {
            assert_eq!(view.presentation().time, "Host time");
            assert_eq!(view.revision(), revision);
            assert_ne!(view.clock_labels().0, before_label);
        });
    }
}

#[test]
fn live_clock_observes_toolkit_language_global() {
    // The Toolkit application language has shared process-local categories.
    // Isolate their changes from concurrent localization fixtures.
    const CHILD: &str = "LAWN_AUTH_CLOCK_LANGUAGE_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "view::clock_view_tests::live_clock_observes_toolkit_language_global",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let out = String::from_utf8_lossy(&result.stdout);
        let err = String::from_utf8_lossy(&result.stderr);
        assert!(
            result.status.success() && out.contains("1 passed; 0 failed"),
            "{out}\n{err}"
        );
        return;
    }
    use lawn_toolkit::base::session_language::Environment;
    let language = |id: &str| {
        Environment::from([
            ("LANG".into(), id.into()),
            ("LC_TIME".into(), id.into()),
            ("LC_MESSAGES".into(), id.into()),
            ("LC_NUMERIC".into(), id.into()),
        ])
    };
    let mut cx = TestAppContext::single();
    let fixture_path = std::env::temp_dir().join(format!(
        "lawn-auth-clock-no-settings-{}",
        std::process::id()
    ));
    assert!(!fixture_path.exists());
    cx.update(|cx| {
        cx.set_global(ApplicationLanguage::new(
            &fixture_path,
            language("en_US.UTF-8"),
        ))
    });
    cx.run_until_parked();
    let fixed = UNIX_EPOCH + Duration::from_secs(1_798_743_780);
    let samples = Rc::new(Cell::new(0_u32));
    let count = samples.clone();
    let view = cx.new(|cx| {
        let mut view = AuthView::from_presentation(snapshot(Screen::Authentication))
            .with_live_clock(HourCycle::Locale, cx);
        view.live_clock.as_mut().unwrap().test_wall = Some(Rc::new(move || {
            count.set(count.get() + 1);
            fixed
        }));
        view.update_presentation(snapshot(Screen::Clock), cx);
        view
    });
    cx.run_until_parked();
    assert_eq!(samples.get(), 1);
    cx.update(|cx| {
        assert!(ApplicationLanguage::apply_in(
            cx,
            Some(&language("ru_RU.UTF-8"))
        ))
    });
    cx.run_until_parked();
    assert_eq!(
        samples.get(),
        2,
        "language change must re-sample and re-align immediately"
    );
    let expected = clock::read_at(fixed, HourCycle::Locale, &Locale::system())
        .labels
        .unwrap();
    cx.read_entity(&view, |view, _| {
        assert_eq!(
            view.clock_labels(),
            (expected.time.as_str(), expected.date.as_str())
        );
        assert_eq!(view.revision(), 1);
    });
    // Installations without a generated Russian libc locale legitimately
    // fall back to the system fallback. With it, expect localized date text.
    if Locale::system().language() == "ru" {
        assert!(
            expected
                .date
                .chars()
                .any(|c| ('а'..='я').contains(&c.to_lowercase().next().unwrap()))
        );
    }
    cx.update_entity(&view, |view, cx| {
        assert!(view.update_presentation(snapshot(Screen::Authentication), cx))
    });
    cx.run_until_parked();
    cx.update(|cx| {
        assert!(ApplicationLanguage::apply_in(
            cx,
            Some(&language("en_US.UTF-8"))
        ))
    });
    cx.run_until_parked();
    assert_eq!(
        samples.get(),
        2,
        "hidden Clock must not observe locale changes"
    );
}
