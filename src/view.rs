// SPDX-License-Identifier: GPL-3.0-only
//! Shared Toolkit presentation. The root is transparent: its host owns the
//! background and secure surface. No view can create an authority or send
//! an authentication response. An editor remains disabled until an approved
//! secure presentation/credential contract is integrated.

use crate::model::{DisplayPhase, Layout, Mode, Picker, Presentation, Screen};
use gpui::{
    AppContext, Context, Entity, FontWeight, IntoElement, Render, Window, div, prelude::*, px, svg,
};
use lawn_toolkit::{
    base::i18n::tr,
    ui::{
        avatar::avatar,
        base_theme::tokens,
        controls::button_with_state,
        header_glyph::embedded_glyph,
        input::{FieldFrame, InputMode, InputState},
        scroll_view::ScrollView,
    },
};

pub struct AuthView {
    presentation: Presentation,
    field: Option<Entity<FieldFrame<InputMode>>>,
    scroll: ScrollView,
}

impl AuthView {
    pub fn new(presentation: Presentation, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self {
            presentation: presentation.bounded(),
            field: None,
            scroll: ScrollView::new(),
        }
    }

    fn mount_field(window: &mut Window, cx: &mut Context<Self>) -> Entity<FieldFrame<InputMode>> {
        // An empty, permanently disabled Toolkit editor is paint-only here.
        // A production secure editor must be separately reviewed.
        let editor = cx.new(|cx| {
            let mut input = InputState::new(window, cx)
                .placeholder(tr("Password"))
                .masked(true);
            input.set_disabled(true, cx);
            input
        });
        cx.new(|cx| FieldFrame::input(&editor, tr("Password"), cx))
    }

    /// Update display-only state. Mode is selected when the host mounts the
    /// view; a different mode requires a distinct host lifecycle.
    pub fn update_presentation(&mut self, next: Presentation, cx: &mut Context<Self>) -> bool {
        if next.mode != self.presentation.mode {
            return false;
        }
        let next = next.bounded();
        if self.presentation != next {
            if self.presentation.screen != next.screen
                || self.presentation.picker() != next.picker()
            {
                self.scroll = ScrollView::new();
            }
            if !next.shows_field() {
                self.field = None;
            }
            self.presentation = next;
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
            // list has no callbacks or command/identity strings, and there is
            // no visible credential widget while a picker is open.
            self.field = None;
            let (title, choices) = match picker {
                Picker::Accounts => (tr("Choose a user"), &self.presentation.accounts),
                Picker::Sessions => (tr("Choose a session"), &self.presentation.sessions),
            };
            // The picker is a passive list of host-supplied choices, not a
            // group of form controls. Use Toolkit avatars and its check glyph;
            // no independent palette, icons, event handlers or selection state.
            let avatar_size = (typography.md.size * 2.6).max(px(32.));
            let row_height = if picker == Picker::Accounts {
                avatar_size.max(typography.md.line_height)
            } else {
                typography.md.line_height.max(typography.lg.size)
            } + spacing.sm * 2.;
            let mut list = div()
                .id("auth-picker-list")
                .role(gpui::Role::ListBox)
                .aria_label(title.clone())
                .aria_disabled(true)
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
                let mut row = div()
                    .id(gpui::SharedString::from(format!(
                        "auth-picker-row-{picker:?}-{index}"
                    )))
                    .role(gpui::Role::ListBoxOption)
                    .aria_label(label.clone())
                    .aria_selected(selected)
                    .aria_disabled(true)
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
                    button_with_state("auth-picker-back", tr("Back"), true, window, cx).w_full(),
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
            if self.field.is_none() {
                self.field = Some(Self::mount_field(window, cx));
            }
            pod = pod.child(div().w_full().child(self.field.as_ref().unwrap().clone()));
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
                button_with_state("auth-session-choice", session, true, window, cx)
                    .accessibility_label(tr("Session choice")),
            );
        }
        if self.presentation.account_choices() {
            choices = choices.child(
                button_with_state("auth-account-choice", tr("Switch user"), true, window, cx)
                    .accessibility_label(tr("Switch user")),
            );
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
