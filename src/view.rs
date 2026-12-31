// SPDX-License-Identifier: GPL-3.0-only
//! Shared Toolkit presentation. The root is transparent: its host owns the
//! background and secure surface. No view can create an authority or send
//! an authentication response. An editor remains disabled until an approved
//! secure presentation/credential contract is integrated.

use crate::model::{DisplayPhase, Layout, Mode, Presentation};
use gpui::{
    AppContext, Context, Entity, FontWeight, IntoElement, Render, Window, div, prelude::*, px,
};
use lawn_toolkit::{
    base::i18n::tr,
    ui::{
        avatar::avatar,
        base_theme::tokens,
        controls::button_with_state,
        input::{FieldFrame, InputMode, InputState},
        scroll_view::ScrollView,
    },
};

pub struct AuthView {
    presentation: Presentation,
    field: Entity<FieldFrame<InputMode>>,
    scroll: ScrollView,
}

impl AuthView {
    pub fn new(presentation: Presentation, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // An empty, permanently disabled Toolkit editor is paint-only here.
        // A production secure editor must be separately reviewed; the view
        // never reads its contents or subscribes to changes.
        let editor = cx.new(|cx| {
            let mut input = InputState::new(window, cx)
                .placeholder(tr("Password"))
                .masked(true);
            input.set_disabled(true, cx);
            input
        });
        let field = cx.new(|cx| FieldFrame::input(&editor, tr("Password"), cx));
        Self {
            presentation: presentation.bounded(),
            field,
            scroll: ScrollView::new(),
        }
    }

    /// Update display-only state. Mode is selected when the host mounts the
    /// view; a different mode requires a distinct host lifecycle.
    pub fn update_presentation(&mut self, next: Presentation, cx: &mut Context<Self>) -> bool {
        if next.mode != self.presentation.mode {
            return false;
        }
        let next = next.bounded();
        if self.presentation != next {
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
        let phase = self.presentation.phase;
        let mode = self.presentation.mode;
        let caption = tr(match mode {
            Mode::Login => "Sign in",
            Mode::Lock => "Unlock session",
        });
        let status = Self::phase_text(phase);
        let mut pod = div()
            .w(px(layout.panel_width))
            .max_w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(if layout.show_clock {
                spacing.md
            } else {
                spacing.sm
            })
            .p(if layout.show_clock {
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
                if !layout.show_clock {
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

        if phase.shows_field() {
            pod = pod.child(div().w_full().child(self.field.clone()));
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
        if let Some(session) = self.presentation.session_label() {
            choices = choices.child(
                button_with_state("auth-session-choice", session.to_owned(), true, window, cx)
                    .accessibility_label(tr("Session choice")),
            );
        }
        if mode.account_choices() {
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

        // Clock is separately grouped so it remains legible over a host-owned
        // background. Short outputs prioritize the pod and retain scroll access
        // to choice buttons. No fullscreen wallpaper or background renderer.
        let clock = div()
            .flex_none()
            .flex()
            .flex_col()
            .items_center()
            .max_w_full()
            .rounded(radius.xl)
            .bg(colors.surface)
            .px(spacing.xxl)
            .py(spacing.lg)
            .child(
                div()
                    .max_w_full()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(typography.lg.size)
                    .text_color(colors.muted_foreground)
                    .child(self.presentation.date.clone()),
            )
            .child(
                div()
                    .text_size(typography.xl.size * if layout.compact { 2.5 } else { 3.5 })
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.surface_foreground)
                    .child(self.presentation.time.clone()),
            );
        let padding = if !layout.show_clock {
            spacing.sm
        } else if layout.compact {
            spacing.lg
        } else {
            spacing.xxl
        };
        let body = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(if layout.show_clock {
                spacing.lg
            } else {
                spacing.sm
            })
            .p(padding)
            .font_family(typography.sans)
            .text_size(typography.md.size)
            .text_color(colors.foreground)
            .when(layout.show_clock, |el| el.child(clock))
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
