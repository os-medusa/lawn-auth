// SPDX-License-Identifier: GPL-3.0-only
//! Headless display-only layout picker. No XKB/device/config or actual layout
//! change is made. The fixture host can reject or replace local requests.
use crate::{
    model::{ChoiceList, DisplayPhase, Mode, Navigation, Picker, Presentation, Screen},
    view::{AuthView, NavigationRequest},
    visual::Fixture,
};
use gpui::{
    AppContext, Entity, HeadlessAppContext, InputEvent, KeyDownEvent, KeyUpEvent, Keystroke, px,
    size,
};
use lawn_toolkit::ui::theme::Theme;
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

#[test]
#[ignore = "requires native GPUI headless renderer and Vulkan adapter"]
fn keyboard_choice_ui() {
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
        let mut state = Presentation {
            mode,
            screen: Screen::Authentication,
            phase: DisplayPhase::Prompt,
            display_name: "Example User".into(),
            initials: "EU".into(),
            date: "Thursday, December 31".into(),
            time: "15:56".into(),
            // Only keyboard and Back are actionable: no competing account or session choice.
            accounts: ChoiceList::default(),
            sessions: ChoiceList::default(),
            picker: None,
            keyboard_label: None,
            keyboard_layouts: ChoiceList::new(
                vec![
                    "English (US)".into(),
                    "Русская".into(),
                    "English (US)".into(),
                ],
                Some(0),
            ),
        };
        let initial = state.clone();
        let reference = Rc::new(RefCell::new(None::<Entity<AuthView>>));
        let captured = reference.clone();
        let handle = app
            .open_window(size(px(880.), px(620.)), move |w, cx| {
                let view = cx.new(|cx| AuthView::new(initial, w, cx).with_navigation(w, cx));
                captured.replace(Some(view.clone()));
                let fixture = cx.new(|_| Fixture { view });
                cx.new(|cx| lawn_toolkit::components::Root::new(fixture, w, cx))
            })
            .unwrap();
        app.simulate_window_scale_factor_change(handle.into(), 1.);
        let view = reference.borrow().as_ref().unwrap().clone();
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
        let key = |app: &mut HeadlessAppContext, name: &'static str| {
            app.update_window(handle.into(), |_, w, cx| {
                let keystroke = Keystroke::parse(name).unwrap();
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
        let update = |app: &mut HeadlessAppContext, state: &Presentation| {
            app.update(|cx| {
                assert!(view.update(cx, |v, cx| v.update_presentation(state.clone(), cx)))
            });
            draw(app);
        };
        let take = |app: &mut HeadlessAppContext, action, state: &Presentation| {
            let got = std::mem::take(&mut *requests.borrow_mut());
            assert_eq!(
                got.len(),
                1,
                "expected sole display request {action:?}; got {got:?}"
            );
            assert_eq!(got[0].action, action);
            app.update(|cx| {
                assert_eq!(got[0].revision, view.read(cx).revision());
                assert_eq!(
                    view.read(cx).presentation(),
                    &state.clone().bounded(),
                    "UI cannot select by itself"
                );
            });
            got[0]
        };
        draw(&mut app);
        // Back then Layout are the only eligible Toolkit buttons, even on Login.
        key(&mut app, "tab");
        key(&mut app, "tab");
        key(&mut app, "enter");
        let picker = Picker::KeyboardLayouts;
        let open = take(&mut app, Navigation::Open(picker), &state);
        state.picker = Some(picker);
        update(&mut app, &state);
        let before = app.capture_screenshot(handle.into()).unwrap();
        before
            .save(root.join(format!("keyboard-{mode:?}-picker.png")))
            .unwrap();
        // Stale requests are rejected; no change to system or snapshot.
        app.update(|cx| {
            view.update(cx, |v, cx| {
                v.request_navigation(Navigation::Choose { picker, index: 1 }, open.revision, cx)
            })
        });
        assert!(requests.borrow().is_empty());
        // Home then Down moves focus only. Enter emits an indexed intent.
        key(&mut app, "home");
        key(&mut app, "down");
        assert!(requests.borrow().is_empty());
        key(&mut app, "enter");
        take(&mut app, Navigation::Choose { picker, index: 1 }, &state);
        assert_eq!(state.keyboard_label(), Some("English (US)"));
        // Only the synthetic display authority acknowledges the choice.
        state.keyboard_layouts = ChoiceList::new(state.keyboard_layouts.labels().to_vec(), Some(1));
        update(&mut app, &state);
        let after = app.capture_screenshot(handle.into()).unwrap();
        assert!(
            before.as_raw() != after.as_raw(),
            "selected row changes after owner update"
        );
        after
            .save(root.join(format!("keyboard-{mode:?}-selected.png")))
            .unwrap();
        key(&mut app, "escape");
        take(&mut app, Navigation::Back, &state);
        state.picker = None;
        update(&mut app, &state);
        assert_eq!(state.keyboard_label(), Some("Русская"));
        state.screen = Screen::Clock;
        update(&mut app, &state);
        app.update(|cx| {
            assert!(
                view.read(cx)
                    .presentation()
                    .keyboard_layouts
                    .labels()
                    .is_empty()
            );
            assert_eq!(view.read(cx).presentation().keyboard_label(), None);
        });
    }
}
