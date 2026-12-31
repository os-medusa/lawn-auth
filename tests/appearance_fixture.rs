// SPDX-License-Identifier: GPL-3.0-only
//! Synthetic presentation-host fixture for the existing Toolkit Theme.
//! No account service, home-directory lookup, wallpaper decoder, native
//! authentication surface, new Appearance source or transport is involved.
#![cfg(feature = "visual-capture")]

use gpui::{
    AppContext, Context, Entity, HeadlessAppContext, IntoElement, Render, Window, div, prelude::*,
    px, rgb, size,
};
use lawn_auth::{
    localization,
    model::{ChoiceList, DisplayPhase, Mode, Picker, Presentation, Screen},
    view::AuthView,
};
use lawn_toolkit::{
    base::session_language::Environment,
    ui::{
        application_language::ApplicationLanguage,
        theme::{Theme, accent},
    },
};
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

// This fixture-owned backdrop stays constant across all Toolkit theme changes.
// Auth must consume theme tokens only for its own transparent UI.
const BACKDROP: u32 = 0x485064;

struct HostFixture(Entity<AuthView>);
impl Render for HostFixture {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BACKDROP))
            .child(
                div()
                    .w_full()
                    .flex_none()
                    .p(px(8.))
                    .bg(rgb(0x303746))
                    .text_color(rgb(0xffffff))
                    .text_center()
                    .child("ISOLATED APPEARANCE FIXTURE · NO AUTHENTICATION"),
            )
            .child(div().flex_1().min_h(px(0.)).child(self.0.clone()))
    }
}

fn snapshot(mode: Mode) -> Presentation {
    Presentation {
        mode,
        screen: Screen::Authentication,
        phase: DisplayPhase::Prompt,
        display_name: "Fixture account A".into(),
        initials: "FA".into(),
        date: "Thursday, December 31".into(),
        time: "15:56".into(),
        accounts: ChoiceList::new(
            vec!["Fixture account A".into(), "Fixture account B".into()],
            Some(0),
        ),
        sessions: ChoiceList::new(vec!["Fixture session".into()], Some(0)),
        picker: None,
        keyboard_label: Some("US".into()),
        keyboard_layouts: ChoiceList::default(),
    }
}

#[test]
#[ignore = "requires GPUI headless rendering and Vulkan adapter"]
fn live_toolkit_theme_on_same_auth_view() {
    let root = PathBuf::from(std::env::var_os("LAWN_AUTH_CAPTURE_DIR").expect("capture directory"));
    std::fs::create_dir_all(&root).unwrap();

    let mut light = Theme::light();
    light.font_family = "Noto Sans".into();
    light.highlight = accent::PURPLE;
    let mut dark = Theme::dark();
    dark.font_family = light.font_family.clone();
    dark.highlight = accent::GREEN;

    for mode in [Mode::Login, Mode::Lock] {
        let mut app = HeadlessAppContext::with_platform(
            gpui_platform::current_text_system(),
            Arc::new(()),
            gpui_platform::current_headless_renderer,
        );
        app.update(|cx| {
            // Explicit fixture state: don't read a real user's regional file.
            let environment: Environment = [("LANG".into(), "C".into())].into_iter().collect();
            cx.set_global(ApplicationLanguage::new(
                &root.join("absent-fixture-region.conf"),
                environment,
            ));
            localization::init(cx);
            Theme::set_current(light.clone(), cx);
        });
        let mut state = snapshot(mode);
        let initial = state.clone();
        let reference = Rc::new(RefCell::new(None::<Entity<AuthView>>));
        let captured = reference.clone();
        let window = app
            .open_window(size(px(880.), px(620.)), move |w, cx| {
                let view = cx.new(|cx| AuthView::new(initial, w, cx));
                captured.replace(Some(view.clone()));
                cx.new(|_| HostFixture(view))
            })
            .unwrap();
        app.simulate_window_scale_factor_change(window.into(), 1.);
        let view = reference.borrow().as_ref().unwrap().clone();
        let draw = |app: &mut HeadlessAppContext| {
            app.run_until_parked();
            for _ in 0..3 {
                app.update_window(window.into(), |_, w, cx| w.draw(cx).clear(cx))
                    .unwrap();
                app.run_until_parked();
            }
        };
        let revision = app.update(|cx| view.read(cx).revision());
        draw(&mut app);
        let original = app.capture_screenshot(window.into()).unwrap();
        assert_eq!(original.dimensions(), (880, 620));
        assert_eq!(original.get_pixel(4, 616).0, [0x48, 0x50, 0x64, 0xff]);
        original
            .save(root.join(format!("appearance-{mode:?}-light.png")))
            .unwrap();

        // Host updates the existing application Theme; the Auth model itself
        // must not be modified, re-created, or assert a new auth state.
        app.update(|cx| {
            Theme::set_current(dark.clone(), cx);
            assert_eq!(Theme::current(cx), &dark);
            assert_eq!(view.read(cx).revision(), revision);
            assert_eq!(view.read(cx).presentation(), &state.clone().bounded());
        });
        draw(&mut app);
        let changed = app.capture_screenshot(window.into()).unwrap();
        assert_eq!(changed.get_pixel(4, 616), original.get_pixel(4, 616));
        assert!(
            original
                .pixels()
                .zip(changed.pixels())
                .filter(|(a, b)| a != b)
                .count()
                > 10_000,
            "the existing view must actually repaint with shared Theme tokens"
        );
        changed
            .save(root.join(format!("appearance-{mode:?}-dark.png")))
            .unwrap();

        // Simulate the host choosing its known fallback after the Appearance
        // source is unavailable. No independent fallback policy lives in Auth.
        app.update(|cx| Theme::set_current(light.clone(), cx));
        draw(&mut app);
        let fallback = app.capture_screenshot(window.into()).unwrap();
        assert_eq!(fallback.as_raw(), original.as_raw());
        app.update(|cx| {
            assert_eq!(view.read(cx).revision(), revision);
            assert_eq!(view.read(cx).presentation(), &state.clone().bounded());
        });
        fallback
            .save(root.join(format!("appearance-{mode:?}-host-fallback.png")))
            .unwrap();

        if mode == Mode::Login {
            // The host can expose an account picker. Its check glyph uses the
            // Toolkit accent; replacing only the shared accent repaints it
            // without changing the active/selected account snapshot.
            state.picker = Some(Picker::Accounts);
            app.update(|cx| {
                assert!(view.update(cx, |v, cx| v.update_presentation(state.clone(), cx)));
            });
            draw(&mut app);
            let picker_revision = app.update(|cx| view.read(cx).revision());
            let purple = app.capture_screenshot(window.into()).unwrap();
            let purple_token = app.update(|cx| {
                assert_eq!(Theme::current(cx).highlight, accent::PURPLE);
                gpui::Rgba::from(lawn_toolkit::ui::base_theme::tokens(cx).colors.primary)
            });
            assert!(purple_token.b > purple_token.g && purple_token.r > purple_token.g);
            purple
                .save(root.join("appearance-picker-purple.png"))
                .unwrap();

            let mut green = light.clone();
            green.highlight = accent::GREEN;
            app.update(|cx| Theme::set_current(green, cx));
            draw(&mut app);
            let highlighted = app.capture_screenshot(window.into()).unwrap();
            let green_token = app.update(|cx| {
                assert_eq!(Theme::current(cx).highlight, accent::GREEN);
                gpui::Rgba::from(lawn_toolkit::ui::base_theme::tokens(cx).colors.primary)
            });
            assert!(green_token.g > green_token.r && green_token.g > green_token.b);
            // The small check glyph is antialiased at scale 1, so require a
            // matching purple-to-green change at an actual painted pixel,
            // not an exact unblended accent byte in the screenshot.
            assert!(purple.pixels().zip(highlighted.pixels()).any(|(a, b)| {
                a[2].saturating_sub(a[1]) > 30
                    && a[0].saturating_sub(a[1]) > 8
                    && b[1].saturating_sub(b[0].max(b[2])) > 40
                    && a[3] == 0xff
                    && b[3] == 0xff
            }));
            assert_eq!(highlighted.get_pixel(4, 616), original.get_pixel(4, 616));
            app.update(|cx| {
                assert_eq!(view.read(cx).revision(), picker_revision);
                assert_eq!(view.read(cx).presentation(), &state.clone().bounded());
            });
            highlighted
                .save(root.join("appearance-picker-green.png"))
                .unwrap();

            // Account selection is a separate authoritative host update.
            // This is synthetic presentation metadata, not a real UID/session.
            state.picker = None;
            state.display_name = "Fixture account B".into();
            state.initials = "FB".into();
            state.accounts = ChoiceList::new(state.accounts.labels().to_vec(), Some(1));
            app.update(|cx| {
                Theme::set_current(dark.clone(), cx);
                assert!(view.update(cx, |v, cx| v.update_presentation(state.clone(), cx)));
                assert_eq!(view.read(cx).presentation(), &state.clone().bounded());
                assert_ne!(view.read(cx).revision(), picker_revision);
            });
            draw(&mut app);
            let second = app.capture_screenshot(window.into()).unwrap();
            assert_ne!(second.as_raw(), changed.as_raw());
            assert_eq!(second.get_pixel(4, 616), original.get_pixel(4, 616));
            second.save(root.join("appearance-account-b.png")).unwrap();
        }
    }
}
