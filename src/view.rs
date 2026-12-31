// SPDX-License-Identifier: GPL-3.0-only
//! Shared Toolkit presentation. The root is transparent: its host owns the
//! background and secure surface. No view can create an authority or send
//! an authentication response. No credential editor is mounted until an
//! approved secure presentation/credential contract is integrated.

use crate::model::{DisplayPhase, Layout, Mode, Navigation, Picker, Presentation, Screen};
use gpui::{
    AnyElement, Context, EventEmitter, FocusHandle, FontWeight, IntoElement, KeyDownEvent, Render,
    Window, div, prelude::*, px, svg,
};
use lawn_toolkit::{
    base::i18n::tr,
    ui::{
        avatar::avatar,
        base_theme::tokens,
        controls::{Button, button_with_state},
        header_glyph::embedded_glyph,
        scroll_view::ScrollView,
    },
};

pub struct AuthView {
    presentation: Presentation,
    scroll: ScrollView,
    navigation_focus: Option<FocusHandle>,
    revision: u64,
    restore_focus: bool,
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
        Self {
            presentation: presentation.bounded(),
            scroll: ScrollView::new(),
            navigation_focus: None,
            revision: 0,
            restore_focus: false,
        }
    }

    /// Explicitly mount non-secret navigation for a presentation host.
    /// The default view remains passive. This does not mount an editor.
    /// Use Toolkit Root (or the future reviewed embedded focus owner)
    /// for normal Tab traversal.
    pub fn with_navigation(mut self, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(false);
        focus.focus(window, cx);
        self.navigation_focus = Some(focus);
        self
    }

    pub fn presentation(&self) -> &Presentation {
        &self.presentation
    }

    pub fn revision(&self) -> u64 {
        self.revision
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
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Button {
        let revision = self.revision;
        button_with_state(id, label, !self.can_navigate(action), window, cx).on_click(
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
            }
            if structure_changed || self.presentation.phase != next.phase {
                self.restore_focus = self.navigation_focus.is_some();
            }
            self.presentation = next;
            self.revision = self.revision.wrapping_add(1);
            cx.notify();
        }
        true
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
        let clock = self.presentation.screen == Screen::Clock;
        let content = self.render_content(window, cx);
        div()
            .id("auth-navigation-root")
            .size_full()
            .when_some(focus, |el, focus| {
                el.track_focus(&focus)
                    .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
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
                        el.on_click(cx.listener(move |view, event, _, cx| {
                            // Keyboard input is handled on key-down exactly once;
                            // GPUI also synthesizes a click on key release.
                            if !matches!(event, gpui::ClickEvent::Keyboard(_)) {
                                view.request_navigation(Navigation::Reveal, revision, cx);
                            }
                        }))
                    })
            })
            .child(content)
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
            let clock_size = (typography.xl.size * 4.8)
                .min(viewport.width * 0.20)
                .min(viewport.height * 0.23)
                .max(px(1.));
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
                                .child(self.presentation.time.clone()),
                        )
                        .child(
                            div()
                                .max_w_full()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_ellipsis()
                                .text_size(typography.lg.size * 1.2)
                                .child(self.presentation.date.clone()),
                        ),
                )
                .child(
                    div()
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
                    Button::new(gpui::SharedString::from(format!(
                        "auth-picker-row-{picker:?}-{index}"
                    )))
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
                        None,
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
                        .text_size(typography.xl.size * 1.2)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(list)
                .child(
                    self.navigation_button(
                        "auth-picker-back",
                        tr("Back"),
                        Navigation::Back,
                        window,
                        cx,
                    )
                    .w_full(),
                );
            let body = div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .p(spacing.xxl)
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
            return if layout.scroll || list_height + chrome_height > viewport.height {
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
                None,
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
        if let Some(keyboard) = &self.presentation.keyboard_label {
            choices = choices.child(
                button_with_state("auth-keyboard-choice", keyboard.clone(), true, window, cx)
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
