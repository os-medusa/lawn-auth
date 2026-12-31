// SPDX-License-Identifier: GPL-3.0-only
//! Shared Toolkit presentation. The root is transparent: its host owns the
//! background and secure surface. No view can create an authority or send
//! an authentication response. No credential editor is mounted until an
//! approved secure presentation/credential contract is integrated.

use crate::avatars::Avatars;
use crate::clock::{self, ClockLabels, HourCycle};
use crate::localization::tr;
use crate::model::{DisplayPhase, Layout, Mode, Navigation, Picker, Presentation, Screen};
use crate::motion::{MotionPreference, StageMotion};
use crate::picker_focus::PickerFocus;
use gpui::{
    AnyElement, Context, ElementId, EventEmitter, FocusHandle, FontWeight, IntoElement,
    KeyDownEvent, Render, Subscription, Task, WeakFocusHandle, Window, div, prelude::*, px, svg,
};
use lawn_toolkit::base::locale::Locale;
use lawn_toolkit::ui::{
    application_language::ApplicationLanguage,
    avatar::avatar,
    base_theme::tokens,
    controls::{Button, button_with_state},
    header_glyph::embedded_glyph,
    raster_image::RasterImage,
    scroll_view::ScrollView,
};

use std::time::{Duration, Instant, SystemTime};

pub struct AuthView {
    presentation: Presentation,
    scroll: ScrollView,
    navigation_focus: Option<FocusHandle>,
    navigation_observer: Option<Subscription>,
    navigation_focus_repair: Option<Subscription>,
    navigation_focus_candidate: Option<WeakFocusHandle>,
    revision: u64,
    restore_focus: bool,
    picker_focus: PickerFocus,
    avatars: Avatars,
    motion: StageMotion,
    live_clock: Option<LiveClock>,
}

struct LiveClock {
    cycle: HourCycle,
    labels: Option<ClockLabels>,
    timer: Option<Task<()>>,
    language: Option<Subscription>,
    #[cfg(test)]
    test_wall: Option<std::rc::Rc<dyn Fn() -> SystemTime>>,
}

impl LiveClock {
    fn new(cycle: HourCycle) -> Self {
        Self {
            cycle,
            labels: None,
            timer: None,
            language: None,
            #[cfg(test)]
            test_wall: None,
        }
    }

    fn read(&mut self) -> (Duration, bool) {
        #[cfg(test)]
        let now = self
            .test_wall
            .as_ref()
            .map_or_else(SystemTime::now, |wall| wall());
        #[cfg(not(test))]
        let now = SystemTime::now();
        let reading = clock::read_at(now, self.cycle, &Locale::system());
        let changed = self.labels != reading.labels;
        self.labels = reading.labels;
        (reading.next, changed)
    }

    fn stop(&mut self) {
        self.timer = None;
        self.language = None;
        self.labels = None;
    }
}

/// App-local event from the visible snapshot, not an external wire protocol.
/// The host decides whether to update presentation; no auth action exists.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NavigationRequest {
    pub action: Navigation,
    pub revision: u64,
}
impl EventEmitter<NavigationRequest> for AuthView {}

impl AuthView {
    pub fn new(presentation: Presentation, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self::from_presentation(presentation)
    }

    fn from_presentation(presentation: Presentation) -> Self {
        Self {
            presentation: presentation.bounded(),
            scroll: ScrollView::new(),
            navigation_focus: None,
            navigation_observer: None,
            navigation_focus_repair: None,
            navigation_focus_candidate: None,
            revision: 0,
            restore_focus: false,
            picker_focus: PickerFocus::default(),
            avatars: Avatars::default(),
            motion: StageMotion::default(),
            live_clock: None,
        }
    }

    /// Opt into an app-local, minute-resolution system clock. The default
    /// view still renders the host-provided date/time labels verbatim. This
    /// only changes rendered labels; the host's presentation, revision, and
    /// navigation/authority remain untouched.
    pub fn with_live_clock(mut self, cycle: HourCycle, cx: &mut Context<Self>) -> Self {
        self.live_clock = Some(LiveClock::new(cycle));
        self.sync_live_clock(cx);
        self
    }

    /// Change the presentation-local hour cycle without changing the host
    /// snapshot or installing a new preference owner. Returns false unless
    /// the host previously opted into the live clock.
    pub fn set_live_clock_hour_cycle(&mut self, cycle: HourCycle, cx: &mut Context<Self>) -> bool {
        let Some(clock) = &mut self.live_clock else {
            return false;
        };
        if clock.cycle != cycle {
            clock.cycle = cycle;
            self.refresh_live_clock(cx);
        }
        true
    }

    /// Refresh after an approved local language/hour-cycle, timezone, or
    /// resume notification. No observer/timer runs outside Clock. Without an
    /// explicit notification a wall-time correction is seen at the next
    /// minute wake, at most one scheduled minute later.
    pub fn refresh_live_clock(&mut self, cx: &mut Context<Self>) {
        if let Some(clock) = &mut self.live_clock {
            clock.timer = None;
        }
        self.sync_live_clock(cx);
        if self.presentation.screen == Screen::Clock && self.live_clock.is_some() {
            cx.notify();
        }
    }

    fn sync_live_clock(&mut self, cx: &mut Context<Self>) {
        let Some(clock) = &mut self.live_clock else {
            return;
        };
        if self.presentation.screen != Screen::Clock {
            clock.stop();
            return;
        }
        if clock.language.is_none() {
            // ApplicationLanguage updates the actual Toolkit regional locale
            // and may be installed after this host mounts the view. Observe
            // it without creating a new service or reading locale config.
            clock.language = Some(cx.observe_global::<ApplicationLanguage>(|view, cx| {
                view.refresh_live_clock(cx);
            }));
        }
        if clock.timer.is_some() {
            return;
        }
        let sampled_at = cx.background_executor().now();
        let (delay, _) = clock.read();
        let mut deadline = sampled_at + delay;
        clock.timer = Some(cx.spawn(async move |entity, cx| {
            loop {
                let executor = cx.background_executor();
                executor
                    .timer(deadline.saturating_duration_since(executor.now()))
                    .await;
                let Ok(Some(next)) = entity.update(cx, |view, cx| view.tick_live_clock(cx)) else {
                    break;
                };
                deadline = next;
            }
        }));
    }

    fn tick_live_clock(&mut self, cx: &mut Context<Self>) -> Option<Instant> {
        if self.presentation.screen != Screen::Clock {
            return None;
        }
        let sampled_at = cx.background_executor().now();
        let (next, changed) = self.live_clock.as_mut()?.read();
        if changed {
            cx.notify();
        }
        Some(sampled_at + next)
    }

    fn clock_labels(&self) -> (&str, &str) {
        self.live_clock
            .as_ref()
            .and_then(|clock| clock.labels.as_ref())
            .map_or(
                (
                    self.presentation.time.as_str(),
                    self.presentation.date.as_str(),
                ),
                |labels| (labels.time.as_str(), labels.date.as_str()),
            )
    }

    /// Explicitly mount non-secret navigation for a presentation host.
    /// The default view remains passive. This does not mount an editor.
    /// Use Toolkit Root (or the future reviewed embedded focus owner)
    /// for normal Tab traversal.
    pub fn with_navigation(mut self, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(false);
        focus.focus(window, cx);
        // GPUI reports logical focus loss even on an inactive window. Restore
        // only a vanished Auth descendant, never a deliberate blur, external
        // focus change, or removal of the whole view. The render entry below
        // remembers the old leaf weakly so we can distinguish these cases.
        self.navigation_focus_repair = Some(cx.on_focus_lost(window, |view, window, cx| {
            let (Some(root), Some(old)) = (
                &view.navigation_focus,
                view.navigation_focus_candidate.take(),
            ) else {
                return;
            };
            let disappeared = old.upgrade().is_none_or(|old| !old.is_rendered(window));
            let replacement = window
                .focused(cx)
                .is_some_and(|current| current.is_rendered(window));
            if disappeared
                && !replacement
                && window.focus_lost_restore_target(cx).as_ref() == Some(root)
            {
                root.focus(window, cx);
            }
        }));
        self.navigation_focus = Some(focus);
        let handle = window.window_handle();
        // Toolkit Root owns Tab/Shift-Tab. Observe the resolved keystroke to
        // reveal its new focus through our existing Toolkit ScrollView.
        self.navigation_observer = Some(cx.observe_keystrokes(move |view, event, window, _| {
            if window.window_handle() == handle
                && view.presentation.picker().is_some()
                && event.keystroke.key == "tab"
                && !event.keystroke.modifiers.control
                && !event.keystroke.modifiers.alt
                && !event.keystroke.modifiers.platform
                && !event.keystroke.modifiers.function
            {
                view.picker_focus.reveal_current(&view.scroll, window);
            }
        }));
        self
    }

    /// Host-owned motion policy; no motion is started by preference changes.
    /// Reduced motion cancels an in-progress animation immediately.
    pub fn set_motion_preference(&mut self, preference: MotionPreference, cx: &mut Context<Self>) {
        if self.motion.preference() != preference {
            self.motion.set_preference(preference);
            cx.notify();
        }
    }

    pub fn presentation(&self) -> &Presentation {
        &self.presentation
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Retire the current local snapshot revision even when its visible
    /// labels are unchanged (e.g. the owner changed an underlying identity).
    /// This discards local pending navigation, pictures and focus geometry;
    /// the authoritative host still validates every request.
    pub fn invalidate_snapshot(&mut self, cx: &mut Context<Self>) {
        self.revision = self.revision.wrapping_add(1);
        self.avatars = Avatars::default();
        self.picker_focus.clear();
        self.scroll = ScrollView::new();
        self.restore_focus = self.navigation_focus.is_some();
        self.motion.stop();
        cx.notify();
    }

    /// Supply already decoded, bounded Toolkit images for this display
    /// snapshot. Never accept paths or account IDs, or infer them from names.
    /// Stale images are discarded on any host snapshot change. No image is
    /// retained for Clock; Lock accepts only its current account image.
    pub fn set_avatars(
        &mut self,
        revision: u64,
        current: Option<RasterImage>,
        rows: impl IntoIterator<Item = (usize, RasterImage)>,
        cx: &mut Context<Self>,
    ) -> bool {
        if revision != self.revision || self.presentation.screen != Screen::Authentication {
            return false;
        }
        self.avatars = Avatars::for_presentation(&self.presentation, current, rows);
        cx.notify();
        true
    }

    fn can_navigate(&self, action: Navigation) -> bool {
        self.navigation_focus.is_some() && self.presentation.allows_navigation(action)
    }

    pub(crate) fn request_navigation(
        &self,
        action: Navigation,
        revision: u64,
        cx: &mut Context<Self>,
    ) {
        if revision == self.revision && self.can_navigate(action) {
            cx.emit(NavigationRequest { action, revision });
        }
    }

    fn navigation_button(
        &self,
        id: &'static str,
        label: String,
        action: Navigation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Button {
        let revision = self.revision;
        let disabled = !self.can_navigate(action);
        let t = tokens(cx);
        let colors = t.colors;
        let spacing = t.spacing;
        let radius = t.radius;
        let height = t.typography.md.line_height + spacing.sm * 2.;
        // The fixed-width Toolkit button factory can elide even short
        // translated labels at fractional/high DPI. This is a Base Button
        // with the same semantic roles and intrinsic GPUI text layout;
        // constrain width only to the available container.
        // GPUI retains activation state by element ID. Bind each gesture
        // to its painted snapshot, but keep the separate focus handle stable
        // when the host updates labels within the same stage.
        let focus = window
            .use_keyed_state((ElementId::from(id), "navigation-focus"), cx, |_, cx| {
                cx.focus_handle()
            })
            .read(cx)
            .clone();
        Button::new((id, revision))
            .track_focus(&focus)
            .disabled(disabled)
            .accessibility_label(label.clone())
            .max_w_full()
            .min_w_0()
            .min_h(height)
            .px(spacing.md)
            .py(spacing.sm)
            .rounded(radius.md)
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(colors.secondary)
            .text_color(if disabled {
                colors.muted_foreground
            } else {
                colors.secondary_foreground
            })
            .focus_visible(move |el| el.border_color(colors.ring))
            .hover(move |el| el.bg(colors.accent))
            .active(move |el| el.bg(colors.accent))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(label),
            )
            .on_click(
                cx.listener(move |view, _, _, cx| view.request_navigation(action, revision, cx)),
            )
    }

    /// Update display-only state. Mode is selected when the host mounts the
    /// view; a different mode requires a distinct host lifecycle.
    pub fn update_presentation(&mut self, next: Presentation, cx: &mut Context<Self>) -> bool {
        if next.mode != self.presentation.mode {
            return false;
        }
        let next = next.bounded();
        if self.presentation != next {
            let structure_changed = self.presentation.screen != next.screen
                || self.presentation.picker() != next.picker();
            if structure_changed {
                self.scroll = ScrollView::new();
                self.picker_focus.clear();
            }
            if structure_changed || self.presentation.phase != next.phase {
                self.restore_focus = self.navigation_focus.is_some();
            }
            // Animate only the incoming stage; urgent states cancel immediately.
            if !matches!(next.phase, DisplayPhase::Prompt | DisplayPhase::Declined) {
                self.motion.stop();
            } else if structure_changed {
                self.motion.start();
            }
            self.avatars = Avatars::default();
            self.presentation = next;
            self.sync_live_clock(cx);
            self.revision = self.revision.wrapping_add(1);
            cx.notify();
        }
        true
    }

    #[cfg(all(test, feature = "visual-capture"))]
    pub(crate) fn fixture_motion_running(&self) -> bool {
        self.motion.is_running()
    }

    #[cfg(all(test, feature = "visual-capture"))]
    pub(crate) fn fixture_scroll_position(&self) -> f64 {
        self.scroll.scroll_position().y
    }

    #[cfg(all(test, feature = "visual-capture"))]
    pub(crate) fn fixture_scroll_to_end(&self, cx: &mut Context<Self>) -> f64 {
        self.scroll
            .set_scroll_position(lawn_toolkit::ui::geometry::PointF { x: 0., y: f64::MAX });
        cx.notify();
        self.scroll.scroll_position().y
    }

    fn phase_text(phase: DisplayPhase) -> String {
        tr(match phase {
            DisplayPhase::Waiting => "Waiting for the authentication service",
            DisplayPhase::Prompt => "Enter your password",
            DisplayPhase::Verifying => "Waiting for verification",
            DisplayPhase::Declined => "Authentication was not accepted",
            DisplayPhase::HandoffPending => "Waiting for the session owner",
            DisplayPhase::Disconnected => "Authentication service unavailable",
        })
    }
}

impl Render for AuthView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let revision = self.revision;
        let focus = self.navigation_focus.clone();
        if std::mem::take(&mut self.restore_focus) {
            if let Some(focus) = &focus {
                focus.focus(window, cx);
            }
        }
        // Capture focus in the previous rendered Auth subtree before any
        // removed row/control loses its handle during this frame. A host
        // blur or focus move outside Auth leaves no candidate.
        self.navigation_focus_candidate = focus.as_ref().and_then(|root| {
            window
                .focused(cx)
                .filter(|focused| root.contains(focused, window))
                .map(|focused| focused.downgrade())
        });
        let clock = self.presentation.screen == Screen::Clock;
        let clock_description = if clock && focus.is_some() {
            let (time, date) = self.clock_labels();
            format!("{time}; {date}")
        } else {
            String::new()
        };
        let opacity = self.motion.frame(window, cx);
        let content = self.render_content(window, cx);
        // Clock's entire root is one click target. Retire any partial press
        // when its host revision changes; non-clock roots remain stable so
        // the scroll/container state is not reset for display-only updates.
        let navigation_id = if clock {
            ElementId::from(("auth-navigation-root", revision))
        } else {
            ElementId::from("auth-navigation-root")
        };
        div()
            .id(navigation_id)
            .size_full()
            .when_some(focus, |el, focus| {
                el.track_focus(&focus)
                    .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
                        if revision != view.revision {
                            return;
                        }
                        if let Some(picker) = view.presentation.picker() {
                            let selected = match picker {
                                Picker::Accounts => view.presentation.accounts.selected(),
                                Picker::Sessions => view.presentation.sessions.selected(),
                                Picker::KeyboardLayouts => {
                                    view.presentation.keyboard_layouts.selected()
                                }
                            };
                            if !event.keystroke.modifiers.modified()
                                && view.picker_focus.move_focus(
                                    &event.keystroke.key,
                                    selected,
                                    &view.scroll,
                                    window,
                                    cx,
                                )
                            {
                                window.prevent_default();
                                cx.stop_propagation();
                                return;
                            }
                        }
                        if event.is_held {
                            return;
                        }
                        let action = if clock {
                            Some(Navigation::Reveal)
                        } else if event.keystroke.key == "escape" {
                            Some(if view.presentation.picker().is_some() {
                                Navigation::Back
                            } else {
                                Navigation::ReturnToClock
                            })
                        } else {
                            None
                        };
                        if let Some(action) = action {
                            window.prevent_default();
                            cx.stop_propagation();
                            view.request_navigation(action, revision, cx);
                        }
                    }))
                    .when(clock, |el| {
                        el.role(gpui::Role::Button)
                            .aria_label(tr("Press any key or click to continue"))
                            .aria_description(clock_description.clone())
                            .on_click(cx.listener(move |view, event, _, cx| {
                                // Keyboard input is handled on key-down exactly once;
                                // GPUI also synthesizes a click on key release.
                                if !matches!(event, gpui::ClickEvent::Keyboard(_)) {
                                    view.request_navigation(Navigation::Reveal, revision, cx);
                                }
                            }))
                    })
            })
            .child(div().size_full().opacity(opacity).child(content))
    }
}

impl AuthView {
    fn render_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let t = tokens(cx);
        let viewport = window.viewport_size();
        let layout = Layout::for_surface(
            f32::from(viewport.width),
            f32::from(viewport.height),
            f32::from(t.typography.md.size),
        );
        let colors = t.colors;
        let spacing = t.spacing;
        let radius = t.radius;
        let typography = t.typography.clone();
        if self.presentation.screen == Screen::Clock {
            // No pod, account metadata, credential editor or choices are mounted
            // on the ambient screen. The host decides when to expose the panel.
            // Foreground contrast against the shared wallpaper needs the future
            // host contract; there is deliberately no backdrop loaded here.
            let (time, date) = self.clock_labels();
            let clock_size = px(Layout::clock_font_size(
                f32::from(viewport.width),
                f32::from(viewport.height),
                f32::from(typography.xl.size * 4.8),
                f32::from(spacing.lg),
                time,
            ));
            return div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .p(spacing.lg)
                .gap(spacing.md)
                .font_family(typography.sans)
                .text_color(colors.foreground)
                .child(
                    div()
                        .flex_1()
                        .min_h(px(0.))
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(spacing.sm)
                        .child(
                            div()
                                .max_w_full()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(clock_size)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(time.to_owned()),
                        )
                        .child(
                            div()
                                .max_w_full()
                                .overflow_hidden()
                                .text_center()
                                .text_size(typography.lg.size * 1.2)
                                .child(date.to_owned()),
                        ),
                )
                .child(
                    div()
                        .max_w_full()
                        .text_center()
                        .text_size(typography.sm.size)
                        .text_color(colors.muted_foreground)
                        .child(tr("Press any key or click to continue")),
                )
                .into_any_element();
        }
        if let Some(picker) = self.presentation.picker() {
            // Host supplies the open picker and the selection snapshot. The
            // list has no authentication callbacks or command/identity strings,
            // and there is no credential placeholder while a picker is open.
            let (title, choices) = match picker {
                Picker::Accounts => (tr("Choose a user"), &self.presentation.accounts),
                Picker::Sessions => (tr("Choose a session"), &self.presentation.sessions),
                Picker::KeyboardLayouts => (
                    tr("Choose keyboard layout"),
                    &self.presentation.keyboard_layouts,
                ),
            };
            // Host-supplied choices, not a group of form controls. Reuse
            // Toolkit Button, Avatar and check glyph. No independent palette
            // or selection state.
            let avatar_size = (typography.md.size * 2.6).max(px(32.));
            let row_height = if picker == Picker::Accounts {
                avatar_size.max(typography.md.line_height)
            } else {
                typography.md.line_height.max(typography.lg.size)
            } + spacing.sm * 2.;
            self.picker_focus
                .prepare(choices.labels(), self.navigation_focus.is_some(), cx);
            let mut list = div()
                .id("auth-picker-list")
                .role(gpui::Role::Group)
                .aria_label(title.clone())
                .aria_disabled(self.navigation_focus.is_none())
                .w_full()
                .flex()
                .flex_col()
                .gap(spacing.xs);
            let mut visible_count: usize = 0;
            for (index, label) in choices.labels().iter().enumerate() {
                if label.trim().is_empty() {
                    continue;
                }
                visible_count += 1;
                let selected = choices.selected() == Some(index);
                let action = Navigation::Choose { picker, index };
                let revision = self.revision;
                let mut row =
                    Button::new(ElementId::NamedInteger(
                        format!("auth-picker-row-{picker:?}-{index}").into(),
                        revision,
                    ))
                    .accessibility_label(label.clone())
                    .when(selected, |el| el.aria_description(tr("Selected")))
                    .disabled(!self.can_navigate(action))
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .focus_visible(move |el| el.border_color(colors.ring))
                    .hover(move |el| el.bg(colors.accent))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.request_navigation(action, revision, cx)
                    }))
                    .w_full()
                    .min_h(row_height)
                    .flex()
                    .items_center()
                    .gap(spacing.md)
                    .p(spacing.sm)
                    .rounded(radius.md)
                    .when(selected, |el| {
                        el.bg(colors.accent).text_color(colors.accent_foreground)
                    });
                if let Some(focus) = self.picker_focus.row(index) {
                    row = row
                        .relative()
                        .track_focus(&focus.handle)
                        .child(focus.observe_geometry());
                }
                if picker == Picker::Accounts {
                    // Initials are a decorative fallback for visible names,
                    // never an account identifier (duplicate names stay distinct).
                    let initials: String = label
                        .split_whitespace()
                        .filter_map(|word| word.chars().next())
                        .take(2)
                        .flat_map(char::to_uppercase)
                        .take(4)
                        .collect();
                    row = row.child(avatar(
                        gpui::SharedString::from(format!("auth-picker-avatar-{index}")),
                        label.clone(),
                        initials,
                        f32::from(avatar_size),
                        self.avatars.row(index),
                        window,
                        cx,
                    ));
                }
                list = list.child(
                    row.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .when(selected, |el| el.font_weight(FontWeight::SEMIBOLD))
                            .child(label.clone()),
                    )
                    .child(
                        div()
                            .size(typography.lg.size)
                            .flex_none()
                            .when(selected, |el| {
                                el.when_some(
                                    embedded_glyph(
                                        "check",
                                        f64::from(f32::from(typography.lg.size)),
                                    ),
                                    |el, glyph| {
                                        el.child(
                                            svg()
                                                .data(glyph)
                                                .size_full()
                                                .text_color(colors.primary),
                                        )
                                    },
                                )
                            }),
                    ),
                );
            }
            let mut back = self
                .navigation_button("auth-picker-back", tr("Back"), Navigation::Back, window, cx)
                .w_full();
            if let Some(focus) = self.picker_focus.back() {
                back = back
                    .relative()
                    .track_focus(&focus.handle)
                    .child(focus.observe_geometry());
            }
            let panel = div()
                .w(px(layout.panel_width))
                .max_w_full()
                .flex()
                .flex_col()
                .gap(spacing.lg)
                .p(spacing.lg)
                .rounded(radius.xl)
                .bg(colors.surface)
                .border_1()
                .border_color(colors.border)
                .text_color(colors.surface_foreground)
                .child(
                    div()
                        .max_w_full()
                        .overflow_hidden()
                        .text_size(typography.xl.size * 1.2)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(list)
                .child(back);
            let body = div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .p(if layout.compact {
                    spacing.sm
                } else {
                    spacing.xxl
                })
                .font_family(typography.sans)
                .text_size(typography.md.size)
                .child(panel);
            // Also account for avatar row height and larger text instead of
            // assuming that six choices always fit on every surface.
            let list_height = row_height * visible_count as f32
                + spacing.xs * visible_count.saturating_sub(1) as f32;
            let chrome_height = typography.xl.line_height * 1.2
                + typography.md.line_height * 2.
                + spacing.lg * 5.
                + spacing.xxl * 2.;
            let scrolling = layout.scroll || list_height + chrome_height > viewport.height;
            self.picker_focus.set_scrolling(scrolling);
            return if scrolling {
                div()
                    .size_full()
                    .child(self.scroll.element("auth-picker-scroll", body))
                    .into_any_element()
            } else {
                body.size_full().justify_center().into_any_element()
            };
        }
        let phase = self.presentation.phase;
        let mode = self.presentation.mode;
        let caption = tr(match mode {
            Mode::Login => "Sign in",
            Mode::Lock => "Unlock session",
        });
        let status = if mode == Mode::Login
            && matches!(phase, DisplayPhase::Prompt | DisplayPhase::Declined)
            && self.presentation.sessions.selected().is_none()
        {
            tr(if self.presentation.sessions.is_available() {
                "Choose a session to continue"
            } else {
                "No sessions available"
            })
        } else {
            Self::phase_text(phase)
        };
        let mut pod = div()
            .w(px(layout.panel_width))
            .max_w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(if !layout.compact {
                spacing.md
            } else {
                spacing.sm
            })
            .p(if !layout.compact {
                spacing.xl
            } else {
                spacing.lg
            })
            .rounded(radius.xl)
            .bg(colors.surface)
            .border_1()
            .border_color(colors.border)
            .text_color(colors.surface_foreground)
            .child(avatar(
                "auth-account-avatar",
                self.presentation.display_name.clone(),
                &self.presentation.initials,
                if layout.scroll {
                    48.
                } else if layout.compact {
                    60.
                } else {
                    84.
                },
                self.avatars.current(),
                window,
                cx,
            ))
            .child(
                div()
                    .w_full()
                    .text_center()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(typography.xl.size * 1.2)
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.presentation.display_name.clone()),
            )
            .child(
                div()
                    .text_size(typography.sm.size)
                    .text_color(colors.muted_foreground)
                    .child(caption),
            )
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_color(if phase == DisplayPhase::Declined {
                        colors.destructive
                    } else {
                        colors.surface_foreground
                    })
                    .child(status),
            );

        if self.presentation.shows_field() {
            // Until a reviewed credential channel exists, show only an
            // explicitly unavailable placeholder. A disabled generic editor
            // still participates in tab/IME handling; do not mount it at all.
            pod = pod.child(
                div()
                    .id("auth-credential-unavailable")
                    .role(gpui::Role::Label)
                    .aria_label(tr("Password input unavailable"))
                    .w_full()
                    .min_h(typography.md.line_height + spacing.sm * 2.)
                    .flex()
                    .items_center()
                    .p(spacing.sm)
                    .rounded(radius.md)
                    .border_1()
                    .border_color(colors.border)
                    .bg(colors.input)
                    .text_color(colors.muted_foreground)
                    .child(tr("Password")),
            );
            pod = pod.child(
                button_with_state(
                    "auth-submit-unavailable",
                    tr(if mode == Mode::Login {
                        "Sign in"
                    } else {
                        "Unlock"
                    }),
                    true,
                    window,
                    cx,
                )
                .w_full()
                .accessibility_label(tr("Authentication unavailable")),
            );
        }
        if phase.busy() {
            // Passive status; no fake success, spinner loop or simulated backend.
            pod = pod.child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing.xs)
                    .child(
                        div()
                            .size(spacing.sm)
                            .rounded(radius.full)
                            .bg(colors.primary),
                    )
                    .child(
                        div()
                            .text_size(typography.sm.size)
                            .text_color(colors.muted_foreground)
                            .child(tr("Please wait")),
                    ),
            );
        }

        let mut choices = div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .justify_center()
            .flex_wrap()
            .gap(spacing.md);
        if mode.session_choices() {
            let session = self
                .presentation
                .session_label()
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    tr(if self.presentation.sessions.is_available() {
                        "Choose a session"
                    } else {
                        "No sessions available"
                    })
                });
            choices = choices.child(
                self.navigation_button(
                    "auth-session-choice",
                    session,
                    Navigation::Open(Picker::Sessions),
                    window,
                    cx,
                )
                .accessibility_label(tr("Session choice")),
            );
        }
        if self.presentation.account_choices() {
            choices = choices.child(
                self.navigation_button(
                    "auth-account-choice",
                    tr("Switch user"),
                    Navigation::Open(Picker::Accounts),
                    window,
                    cx,
                )
                .accessibility_label(tr("Switch user")),
            );
        }
        if self.navigation_focus.is_some() {
            choices = choices.child(self.navigation_button(
                "auth-return-clock",
                tr("Back"),
                Navigation::ReturnToClock,
                window,
                cx,
            ));
        }
        if self.presentation.keyboard_layouts.is_available() {
            let label = self
                .presentation
                .keyboard_label()
                .map(str::to_owned)
                .unwrap_or_else(|| tr("Choose keyboard layout"));
            choices = choices.child(
                self.navigation_button(
                    "auth-keyboard-choice",
                    label.clone(),
                    Navigation::Open(Picker::KeyboardLayouts),
                    window,
                    cx,
                )
                .accessibility_label(tr("Keyboard layout"))
                .aria_description(label),
            );
        } else if let Some(keyboard) = self.presentation.keyboard_label() {
            // A read-only active layout remains visible, never actionable.
            choices = choices.child(
                button_with_state(
                    "auth-keyboard-choice",
                    keyboard.to_owned(),
                    true,
                    window,
                    cx,
                )
                .max_w_full()
                .min_w_0()
                .accessibility_label(tr("Keyboard layout")),
            );
        }

        // Conversation stage has only the account pod and available choices.
        // Short outputs retain scroll access to the bottom controls.
        let padding = if layout.compact {
            spacing.sm
        } else {
            spacing.xxl
        };
        let body = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(if !layout.compact {
                spacing.lg
            } else {
                spacing.sm
            })
            .p(padding)
            .font_family(typography.sans)
            .text_size(typography.md.size)
            .text_color(colors.foreground)
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(!layout.scroll, |el| el.flex_1().min_h(px(0.)))
                    .child(pod),
            )
            .child(choices);
        if layout.scroll {
            div()
                .size_full()
                .child(self.scroll.element("auth-compact-scroll", body))
                .into_any_element()
        } else {
            body.size_full().justify_between().into_any_element()
        }
    }
}

#[cfg(all(test, feature = "visual-capture"))]
#[path = "clock_view_tests.rs"]
mod clock_view_tests;

#[cfg(all(test, feature = "visual-capture"))]
#[path = "lifecycle_view_tests.rs"]
mod lifecycle_view_tests;
