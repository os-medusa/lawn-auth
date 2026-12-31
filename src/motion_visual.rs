// SPDX-License-Identifier: GPL-3.0-only
//! Test-only headless rendering of incoming motion and reduced-motion policy.

use crate::{
    model::{ChoiceList, DisplayPhase, Mode, Presentation, Screen},
    motion::{MotionPreference, STAGE_DURATION},
    view::AuthView,
    visual::Fixture,
};
use gpui::{AppContext, Entity, HeadlessAppContext, px, size};
use lawn_toolkit::ui::theme::Theme;
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

#[test]
#[ignore = "requires native GPUI headless renderer and Vulkan adapter"]
fn incoming_stage_motion() {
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
    let mut snapshot = Presentation {
        mode: Mode::Login,
        screen: Screen::Clock,
        phase: DisplayPhase::Prompt,
        display_name: "Example User".into(),
        initials: "EU".into(),
        date: "Thursday, December 31".into(),
        time: "15:56".into(),
        accounts: ChoiceList::default(),
        sessions: ChoiceList::new(vec!["Lawn (Wayland)".into()], Some(0)),
        picker: None,
        keyboard_label: None,
        keyboard_layouts: ChoiceList::default(),
    };
    let initial = snapshot.clone();
    let reference = Rc::new(RefCell::new(None::<Entity<AuthView>>));
    let captured = reference.clone();
    let handle = app
        .open_window(size(px(880.), px(620.)), move |w, cx| {
            let view = cx.new(|cx| AuthView::new(initial, w, cx));
            captured.replace(Some(view.clone()));
            cx.new(|_| Fixture { view })
        })
        .unwrap();
    app.simulate_window_scale_factor_change(handle.into(), 1.);
    let view = reference.borrow().as_ref().unwrap().clone();
    let draw = |app: &mut HeadlessAppContext| {
        app.run_until_parked();
        app.update_window(handle.into(), |_, w, cx| {
            // Headless does not deliver real platform frame callbacks.
            w.simulate_next_frame(cx);
            w.draw(cx).clear(cx)
        })
        .unwrap();
        app.run_until_parked();
    };
    let update = |app: &mut HeadlessAppContext, snapshot: &Presentation| {
        app.update(|cx| {
            assert!(view.update(cx, |v, cx| v.update_presentation(snapshot.clone(), cx)))
        });
        draw(app);
    };
    let running =
        |app: &mut HeadlessAppContext| app.update(|cx| view.read(cx).fixture_motion_running());
    let policy = |app: &mut HeadlessAppContext, pref| {
        app.update(|cx| view.update(cx, |v, cx| v.set_motion_preference(pref, cx)));
        draw(app);
    };
    draw(&mut app);
    let clock = app.capture_screenshot(handle.into()).unwrap();
    assert!(!running(&mut app));
    policy(&mut app, MotionPreference::Full);
    assert!(!running(&mut app));

    snapshot.screen = Screen::Authentication;
    update(&mut app, &snapshot);
    assert!(running(&mut app));
    let first = app.capture_screenshot(handle.into()).unwrap();
    assert!(
        first.as_raw() != clock.as_raw(),
        "incoming stage pixels differ"
    );
    first.save(root.join("motion-incoming-start.png")).unwrap();
    app.advance_clock(STAGE_DURATION / 2);
    draw(&mut app);
    assert!(running(&mut app));
    let middle = app.capture_screenshot(handle.into()).unwrap();
    assert!(first.as_raw() != middle.as_raw(), "animation advances");
    middle
        .save(root.join("motion-incoming-middle.png"))
        .unwrap();
    app.advance_clock(STAGE_DURATION);
    draw(&mut app);
    let end = app.capture_screenshot(handle.into()).unwrap();
    assert!(
        middle.as_raw() != end.as_raw(),
        "animation reaches full opacity"
    );
    assert!(!running(&mut app));
    end.save(root.join("motion-incoming-end.png")).unwrap();
    app.advance_clock(STAGE_DURATION);
    draw(&mut app);
    assert!(app.capture_screenshot(handle.into()).unwrap().as_raw() == end.as_raw());

    let idle_callbacks = app
        .update_window(handle.into(), |_, w, cx| w.simulate_next_frame(cx))
        .unwrap();
    assert_eq!(idle_callbacks, 0, "no animation-driven idle frame demand");

    // Returning to Clock discards account metadata immediately even while
    // incoming-clock motion runs; reduced motion snaps to the exact clock.
    snapshot.screen = Screen::Clock;
    update(&mut app, &snapshot);
    assert!(running(&mut app));
    app.update(|cx| assert!(view.read(cx).presentation().display_name.is_empty()));
    policy(&mut app, MotionPreference::Reduced);
    assert!(!running(&mut app));
    assert!(app.capture_screenshot(handle.into()).unwrap().as_raw() == clock.as_raw());

    snapshot.screen = Screen::Authentication;
    update(&mut app, &snapshot);
    assert!(!running(&mut app));
    assert!(app.capture_screenshot(handle.into()).unwrap().as_raw() == end.as_raw());
    policy(&mut app, MotionPreference::Full);
    snapshot.screen = Screen::Clock;
    update(&mut app, &snapshot);
    assert!(running(&mut app));
    snapshot.phase = DisplayPhase::Disconnected;
    snapshot.screen = Screen::Authentication;
    update(&mut app, &snapshot);
    assert!(!running(&mut app));

    // GPUI's global reduced-motion preference is also authoritative.
    app.update(|cx| cx.set_reduce_motion(true));
    snapshot.phase = DisplayPhase::Prompt;
    snapshot.screen = Screen::Clock;
    update(&mut app, &snapshot);
    assert!(!running(&mut app));
    assert!(app.capture_screenshot(handle.into()).unwrap().as_raw() == clock.as_raw());
}
