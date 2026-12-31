// SPDX-License-Identifier: GPL-3.0-only
//! Exercise actual GPUI pointer events across an identical-label owner
//! invalidation. The requests are display-only; there is no secure transport.
use super::*;
use crate::model::ChoiceList;
use gpui::{
    Entity, KeyUpEvent, Keystroke, Modifiers, MouseButton, TestAppContext, VisualTestContext,
    point, size,
};
use std::{cell::RefCell, rc::Rc};

fn sample(screen: Screen, picker: Option<Picker>) -> Presentation {
    Presentation {
        mode: Mode::Login,
        screen,
        phase: DisplayPhase::Prompt,
        display_name: "Identical visible name".into(),
        initials: "IV".into(),
        date: "Thursday, 31 December".into(),
        time: "15:56".into(),
        accounts: ChoiceList::new(
            vec![
                "Identical visible name".into(),
                "Identical visible name".into(),
            ],
            Some(0),
        ),
        sessions: ChoiceList::new(vec!["Example Session".into()], Some(0)),
        picker,
        keyboard_label: None,
        keyboard_layouts: ChoiceList::default(),
    }
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, app| window.draw(app).clear(app));
        cx.run_until_parked();
    }
}

fn subscribe(
    view: &Entity<AuthView>,
    cx: &mut VisualTestContext,
) -> (Rc<RefCell<Vec<NavigationRequest>>>, Subscription) {
    let received = Rc::new(RefCell::new(Vec::new()));
    let target = received.clone();
    let sub = cx.update(|_, app| {
        app.subscribe(view, move |_, request, _| {
            target.borrow_mut().push(*request)
        })
    });
    (received, sub)
}

fn invalidate(view: &Entity<AuthView>, cx: &mut VisualTestContext) {
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            let snapshot = view.presentation().clone();
            let previous = view.revision();
            view.invalidate_snapshot(cx);
            assert_eq!(view.presentation(), &snapshot);
            assert_eq!(view.revision(), previous + 1);
        });
    });
    // This deliberately repaints before the release: revision checking old
    // callbacks alone cannot prove that retained pointer state was retired.
    draw(cx);
}

#[gpui::test]
fn owner_invalidation_retires_pending_ambient_press(cx: &mut TestAppContext) {
    cx.update(|cx| lawn_toolkit::ui::init(cx));
    let (view, cx) = cx.add_window_view(|w, cx| {
        AuthView::new(sample(Screen::Clock, None), w, cx).with_navigation(w, cx)
    });
    cx.simulate_resize(size(px(880.), px(620.)));
    draw(cx);
    let (received, _sub) = subscribe(&view, cx);
    let center = point(px(440.), px(310.));
    cx.simulate_click(center, Modifiers::none());
    assert_eq!(
        std::mem::take(&mut *received.borrow_mut()),
        [NavigationRequest {
            action: Navigation::Reveal,
            revision: 0
        }],
        "control: fresh click emits exactly one request"
    );
    cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::none());
    assert!(received.borrow().is_empty());
    invalidate(&view, cx);
    cx.simulate_mouse_up(center, MouseButton::Left, Modifiers::none());
    assert!(
        received.borrow().is_empty(),
        "release from retired owner emitted {:?}",
        received.borrow()
    );
    cx.simulate_click(center, Modifiers::none());
    assert_eq!(
        received.borrow().as_slice(),
        [NavigationRequest {
            action: Navigation::Reveal,
            revision: 1
        }],
        "new complete gesture uses the new revision"
    );
}

#[gpui::test]
fn owner_invalidation_retires_pending_picker_press(cx: &mut TestAppContext) {
    cx.update(|cx| lawn_toolkit::ui::init(cx));
    let (view, cx) = cx.add_window_view(|w, cx| {
        AuthView::new(
            sample(Screen::Authentication, Some(Picker::Accounts)),
            w,
            cx,
        )
        .with_navigation(w, cx)
    });
    cx.simulate_resize(size(px(880.), px(620.)));
    draw(cx);
    let (received, _sub) = subscribe(&view, cx);
    let row_center = |cx: &mut VisualTestContext| {
        cx.update(|_, app| {
            view.read(app)
                .picker_focus
                .row(1)
                .unwrap()
                .fixture_bounds()
                .unwrap()
                .center()
        })
    };
    let center = row_center(cx);
    cx.simulate_click(center, Modifiers::none());
    let action = Navigation::Choose {
        picker: Picker::Accounts,
        index: 1,
    };
    assert_eq!(
        std::mem::take(&mut *received.borrow_mut()),
        [NavigationRequest {
            action,
            revision: 0
        }],
        "control: hit the second visually duplicate row"
    );
    cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::none());
    assert!(received.borrow().is_empty());
    invalidate(&view, cx);
    let current_center = row_center(cx);
    assert_eq!(
        current_center, center,
        "same labels and same hit geometry across new owner"
    );
    cx.simulate_mouse_up(current_center, MouseButton::Left, Modifiers::none());
    assert!(
        received.borrow().is_empty(),
        "retired row press was relabeled as the new owner: {:?}",
        received.borrow()
    );
    cx.simulate_click(current_center, Modifiers::none());
    assert_eq!(
        received.borrow().as_slice(),
        [NavigationRequest {
            action,
            revision: 1
        }]
    );
}

/// Ordinary host updates also advance the revision. Keep keyboard focus on
/// the same visible control, while retiring activation state from the old
/// snapshot. A whole-view keyed reset would unnecessarily lose focus.
#[gpui::test]
fn owner_invalidation_retires_pending_keyboard_on_same_stage_revision(cx: &mut TestAppContext) {
    cx.update(|cx| lawn_toolkit::ui::init(cx));
    let (view, cx) = cx.add_window_view(|w, cx| {
        AuthView::new(sample(Screen::Authentication, None), w, cx).with_navigation(w, cx)
    });
    cx.simulate_resize(size(px(880.), px(620.)));
    draw(cx);
    let (received, _sub) = subscribe(&view, cx);
    cx.update(|window, app| window.focus_next(app));
    draw(cx);
    let previous_focus = cx.update(|window, app| window.focused(app).unwrap());
    let action = Navigation::Open(Picker::Sessions);
    let activate = |cx: &mut VisualTestContext| {
        let keystroke = Keystroke::parse("enter").unwrap();
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(KeyUpEvent { keystroke });
    };
    activate(cx);
    assert_eq!(
        std::mem::take(&mut *received.borrow_mut()),
        [NavigationRequest {
            action,
            revision: 0
        }],
        "control: first conversation navigation button is focused"
    );
    let key = Keystroke::parse("enter").unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: key.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    assert!(received.borrow().is_empty());
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            let mut next = view.presentation().clone();
            next.display_name = "Host updated display label".into();
            assert!(view.update_presentation(next, cx));
            assert_eq!(view.revision(), 1);
        });
    });
    draw(cx);
    assert_eq!(
        cx.update(|window, app| window.focused(app).unwrap()),
        previous_focus,
        "ordinary same-stage updates preserve the focused navigation control"
    );
    cx.simulate_event(KeyUpEvent { keystroke: key });
    assert!(
        received.borrow().is_empty(),
        "retired keyboard press emitted {:?}",
        received.borrow()
    );
    activate(cx);
    assert_eq!(
        received.borrow().as_slice(),
        [NavigationRequest {
            action,
            revision: 1
        }],
        "a fresh key pair must still work on the same focus handle"
    );
}

fn press_key(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
}

fn assert_disappearing_keyboard_choice(cx: &mut TestAppContext, passive_label: Option<String>) {
    cx.update(|cx| lawn_toolkit::ui::init(cx));
    let (view, cx) = cx.add_window_view(|w, cx| {
        let mut state = sample(Screen::Authentication, None);
        state.mode = Mode::Lock;
        state.keyboard_layouts = ChoiceList::new(vec!["English".into(), "Russian".into()], Some(0));
        AuthView::new(state, w, cx).with_navigation(w, cx)
    });
    cx.simulate_resize(size(px(880.), px(620.)));
    // Exercise both inactive logical focus and an activated window. GPUI's
    // on_focus_out only reports active-window transitions; the repair must
    // work at the logical presentation boundary in either case.
    if passive_label.is_some() {
        cx.update(|window, _| window.activate_window());
    }
    draw(cx);
    let (received, _sub) = subscribe(&view, cx);
    // Back and keyboard are the two eligible controls in Lock mode.
    for _ in 0..2 {
        cx.update(|window, app| window.focus_next(app));
        draw(cx);
    }
    let old_focus = cx.update(|window, app| window.focused(app).unwrap().downgrade());
    press_key(cx, "enter");
    assert_eq!(
        std::mem::take(&mut *received.borrow_mut()),
        [NavigationRequest {
            action: Navigation::Open(Picker::KeyboardLayouts),
            revision: 0
        }],
        "control: keyboard choice really was the focused actionable button"
    );
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            let mut next = view.presentation().clone();
            next.keyboard_layouts = ChoiceList::default();
            next.keyboard_label = passive_label;
            assert!(view.update_presentation(next, cx));
            assert_eq!(view.revision(), 1);
        });
    });
    draw(cx);
    let returned_to_root = cx.update(|window, app| {
        assert!(
            old_focus
                .upgrade()
                .is_none_or(|old| !old.is_rendered(window)),
            "retired keyboard button cannot remain a focus target"
        );
        view.read(app)
            .navigation_focus
            .as_ref()
            .unwrap()
            .is_focused(window)
    });
    assert!(
        returned_to_root,
        "removing keyboard activation must restore the surviving navigation root"
    );
    assert!(
        received.borrow().is_empty(),
        "focus restoration is not navigation"
    );
    press_key(cx, "escape");
    assert_eq!(
        received.borrow().as_slice(),
        [NavigationRequest {
            action: Navigation::ReturnToClock,
            revision: 1
        }]
    );
}

#[gpui::test]
fn disappearing_keyboard_choice_restores_focus_when_omitted(cx: &mut TestAppContext) {
    assert_disappearing_keyboard_choice(cx, None);
}

#[gpui::test]
fn disappearing_keyboard_choice_restores_focus_when_read_only(cx: &mut TestAppContext) {
    assert_disappearing_keyboard_choice(cx, Some("English".into()));
}

fn mount_picker(cx: &mut TestAppContext) -> (Entity<AuthView>, &mut VisualTestContext) {
    cx.update(|cx| lawn_toolkit::ui::init(cx));
    let (view, cx) = cx.add_window_view(|w, cx| {
        let mut state = sample(Screen::Authentication, Some(Picker::Accounts));
        state.accounts = ChoiceList::new(
            vec!["First".into(), "Second".into(), "Third".into()],
            Some(1),
        );
        AuthView::new(state, w, cx).with_navigation(w, cx)
    });
    cx.simulate_resize(size(px(880.), px(620.)));
    draw(cx);
    (view, cx)
}

fn focus_picker_row(
    view: &Entity<AuthView>,
    cx: &mut VisualTestContext,
    index: usize,
) -> FocusHandle {
    let handle = cx.update(|_, app| view.read(app).picker_focus.row(index).unwrap().handle);
    cx.update(|window, app| handle.focus(window, app));
    draw(cx);
    cx.update(|window, _| assert!(handle.is_rendered(window) && handle.is_focused(window)));
    handle
}

fn replace_accounts(
    view: &Entity<AuthView>,
    cx: &mut VisualTestContext,
    labels: &[&str],
    selected: usize,
) {
    cx.update(|_, app| {
        view.update(app, |view, cx| {
            let mut next = view.presentation().clone();
            next.accounts = ChoiceList::new(
                labels.iter().map(|s| (*s).to_owned()).collect(),
                Some(selected),
            );
            assert!(view.update_presentation(next, cx));
            assert_eq!(view.presentation().picker(), Some(Picker::Accounts));
        });
    });
    draw(cx);
}

#[gpui::test]
fn removed_picker_row_restores_navigation_root(cx: &mut TestAppContext) {
    let (view, cx) = mount_picker(cx);
    let (received, _sub) = subscribe(&view, cx);
    let old_focus = focus_picker_row(&view, cx, 1).downgrade();
    press_key(cx, "enter");
    assert_eq!(
        std::mem::take(&mut *received.borrow_mut()),
        [NavigationRequest {
            action: Navigation::Choose {
                picker: Picker::Accounts,
                index: 1
            },
            revision: 0
        }]
    );
    replace_accounts(&view, cx, &["First", "", "Third"], 2);
    cx.update(|window, app| {
        assert!(
            old_focus
                .upgrade()
                .is_none_or(|old| !old.is_rendered(window))
        );
        assert!(
            view.read(app)
                .navigation_focus
                .as_ref()
                .unwrap()
                .is_focused(window),
            "removed row loses focus but picker root must remain navigable"
        );
    });
    assert!(received.borrow().is_empty());
    press_key(cx, "escape");
    assert_eq!(
        received.borrow().as_slice(),
        [NavigationRequest {
            action: Navigation::Back,
            revision: 1
        }]
    );
}

#[gpui::test]
fn surviving_picker_row_and_back_keep_focus_after_other_rows_change(cx: &mut TestAppContext) {
    let (view, cx) = mount_picker(cx);
    let (received, _sub) = subscribe(&view, cx);
    let row = focus_picker_row(&view, cx, 1);
    replace_accounts(&view, cx, &["", "Second", "Third"], 1);
    cx.update(|window, app| {
        assert_eq!(
            view.read(app).picker_focus.row(1).unwrap().handle,
            row,
            "preserve focus identity of a surviving row"
        );
        assert!(row.is_rendered(window) && row.is_focused(window));
    });
    press_key(cx, "enter");
    assert_eq!(
        std::mem::take(&mut *received.borrow_mut()),
        [NavigationRequest {
            action: Navigation::Choose {
                picker: Picker::Accounts,
                index: 1
            },
            revision: 1
        }]
    );
    let back = cx.update(|_, app| view.read(app).picker_focus.back().unwrap().handle);
    cx.update(|window, app| back.focus(window, app));
    draw(cx);
    replace_accounts(&view, cx, &["Returned", "Second", "Third"], 1);
    cx.update(|window, app| {
        assert_eq!(view.read(app).picker_focus.back().unwrap().handle, back);
        assert!(back.is_rendered(window) && back.is_focused(window));
    });
    assert!(received.borrow().is_empty());
    press_key(cx, "enter");
    assert_eq!(
        received.borrow().as_slice(),
        [NavigationRequest {
            action: Navigation::Back,
            revision: 2
        }]
    );
}

#[gpui::test]
fn focus_repair_does_not_undo_deliberate_blur(cx: &mut TestAppContext) {
    let (view, cx) = mount_picker(cx);
    let (received, _sub) = subscribe(&view, cx);
    let row = focus_picker_row(&view, cx, 1);
    cx.update(|window, app| window.blur(app));
    draw(cx);
    cx.update(|window, app| {
        assert!(row.is_rendered(window));
        assert!(
            window.focused(app).is_none(),
            "deliberate blur with the control still rendered must be respected"
        );
    });
    assert!(received.borrow().is_empty());
}

#[gpui::test]
fn focus_repair_never_steals_host_sibling_focus_or_refocuses_unmounted_auth(
    cx: &mut TestAppContext,
) {
    struct HostFixture {
        auth: Entity<AuthView>,
        sibling: FocusHandle,
        mounted: bool,
    }
    impl Render for HostFixture {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .when(self.mounted, |el| {
                    el.child(div().flex_1().min_h(px(0.)).child(self.auth.clone()))
                })
                .child(
                    div()
                        .id("fixture-host-sibling")
                        .track_focus(&self.sibling)
                        .h(px(40.))
                        .child("Host sibling"),
                )
        }
    }
    cx.update(|cx| lawn_toolkit::ui::init(cx));
    let (host, cx) = cx.add_window_view(|w, cx| HostFixture {
        auth: cx.new(|cx| {
            AuthView::new(
                sample(Screen::Authentication, Some(Picker::Accounts)),
                w,
                cx,
            )
            .with_navigation(w, cx)
        }),
        sibling: cx.focus_handle().tab_stop(true),
        mounted: true,
    });
    cx.simulate_resize(size(px(880.), px(620.)));
    draw(cx);
    let (view, sibling) = cx.update(|_, app| {
        let host = host.read(app);
        (host.auth.clone(), host.sibling.clone())
    });
    let (received, _sub) = subscribe(&view, cx);
    focus_picker_row(&view, cx, 1);
    cx.update(|window, app| sibling.focus(window, app));
    draw(cx);
    cx.update(|_, app| {
        host.update(app, |host, cx| {
            host.mounted = false;
            cx.notify();
        })
    });
    draw(cx);
    cx.update(|window, _| assert!(sibling.is_rendered(window) && sibling.is_focused(window)));
    // Remount the existing logical view, then remove it while a descendant
    // is focused. The Auth root is no longer a valid fallback, either.
    cx.update(|_, app| {
        host.update(app, |host, cx| {
            host.mounted = true;
            cx.notify();
        })
    });
    draw(cx);
    focus_picker_row(&view, cx, 1);
    let root = cx.update(|_, app| view.read(app).navigation_focus.as_ref().unwrap().clone());
    cx.update(|_, app| {
        host.update(app, |host, cx| {
            host.mounted = false;
            cx.notify();
        })
    });
    draw(cx);
    cx.update(|window, _| {
        assert!(!root.is_rendered(window));
        assert!(
            !root.is_focused(window),
            "removed Auth cannot take focus back"
        );
    });
    cx.update(|window, app| sibling.focus(window, app));
    draw(cx);
    cx.update(|window, _| assert!(sibling.is_focused(window)));
    assert!(received.borrow().is_empty());
}
