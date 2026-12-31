// SPDX-License-Identifier: GPL-3.0-only

//! Presentation metadata only. No credentials, backend verdicts, or unlock
//! capabilities live in this model. Future transport must supply display state
//! from the existing authoritative owner.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Login,
    Lock,
}

impl Mode {
    pub const fn account_choices(self) -> bool {
        matches!(self, Self::Login)
    }

    pub const fn session_choices(self) -> bool {
        matches!(self, Self::Login)
    }
}

/// Host-selected presentation stage. This is independent of authentication
/// progress and confers no permission to authenticate or unlock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Clock,
    Authentication,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayPhase {
    Waiting,
    Prompt,
    Verifying,
    Declined,
    /// The authoritative owner is arranging its own transition; this does not
    /// say the user has been authenticated or that the session has unlocked.
    HandoffPending,
    Disconnected,
}

impl DisplayPhase {
    pub const fn shows_field(self) -> bool {
        matches!(self, Self::Prompt | Self::Declined | Self::Verifying)
    }

    pub const fn busy(self) -> bool {
        matches!(self, Self::Waiting | Self::Verifying | Self::HandoffPending)
    }
}

/// Trusted host-supplied, non-secret display labels. No account resolution,
/// login policy, filesystem paths or greeter authorization here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presentation {
    pub mode: Mode,
    pub screen: Screen,
    pub phase: DisplayPhase,
    pub display_name: String,
    pub initials: String,
    pub date: String,
    pub time: String,
    pub session_label: Option<String>,
    pub keyboard_label: Option<String>,
}

impl Presentation {
    pub fn shows_field(&self) -> bool {
        self.screen == Screen::Authentication && self.phase.shows_field()
    }

    pub fn account_choices(&self) -> bool {
        self.screen == Screen::Authentication && self.mode.account_choices()
    }

    pub fn session_label(&self) -> Option<&str> {
        (self.screen == Screen::Authentication && self.mode.session_choices())
            .then(|| self.session_label.as_deref())
            .flatten()
    }

    /// Normalize only visible labels, never transport identifiers or secrets.
    /// This keeps line breaks and directional overrides out of the presentation.
    pub fn bounded(mut self) -> Self {
        self.display_name = bounded_label(&self.display_name, 96);
        self.initials = bounded_label(&self.initials, 4);
        self.date = bounded_label(&self.date, 96);
        self.time = bounded_label(&self.time, 32);
        self.session_label = self.session_label.map(|s| bounded_label(&s, 48));
        self.keyboard_label = self.keyboard_label.map(|s| bounded_label(&s, 24));
        // The clock stage needs no account or credential metadata.
        if self.screen == Screen::Clock {
            self.display_name.clear();
            self.initials.clear();
            self.session_label = None;
            self.keyboard_label = None;
        }
        self
    }
}

fn bounded_label(value: &str, max: usize) -> String {
    value
        .chars()
        .take(max)
        .map(|c| {
            if c.is_control() || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// Logical surface dimensions supplied by the presentation host. The host
/// chooses the output and scale; the panel never chooses a security domain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub panel_width: f32,
    pub compact: bool,
    pub scroll: bool,
}

impl Layout {
    pub fn for_surface(width: f32, height: f32, font_size: f32) -> Self {
        let finite = |v: f32| if v.is_finite() { v.max(0.) } else { 0. };
        let width = finite(width);
        let height = finite(height);
        let scale = (finite(font_size) / 12.).max(1.);
        let compact = width < 520. || height < 460. * scale;
        let padding = if compact { 12. } else { 24. };
        Self {
            panel_width: (width - 2. * padding).clamp(0., 320. * scale),
            compact,
            scroll: height < 430. * scale,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lock_does_not_offer_user_or_session_selection() {
        assert!(!Mode::Lock.account_choices());
        assert!(!Mode::Lock.session_choices());
        assert!(Mode::Login.account_choices());
        assert!(Mode::Login.session_choices());
    }

    #[test]
    fn blocked_and_transition_phases_do_not_offer_fields() {
        for phase in [
            DisplayPhase::Waiting,
            DisplayPhase::HandoffPending,
            DisplayPhase::Disconnected,
        ] {
            assert!(!phase.shows_field());
        }
        assert!(DisplayPhase::Prompt.shows_field());
        assert!(DisplayPhase::Declined.shows_field());
        assert!(DisplayPhase::Verifying.busy());
    }

    #[test]
    fn surface_layout_never_requests_more_than_logical_width() {
        for width in [0., 16., 256., 480., 640., 1280., 1920., 3840., f32::NAN] {
            let l = Layout::for_surface(width, 620., 12.);
            assert!(l.panel_width.is_finite());
            assert!(l.panel_width >= 0.);
            assert!(l.panel_width <= width.max(0.));
        }
    }

    #[test]
    fn small_height_or_large_text_prioritizes_the_panel_and_scrolls() {
        let short = Layout::for_surface(1366., 320., 12.);
        assert!(short.scroll && short.compact);
        let large = Layout::for_surface(880., 620., 24.);
        assert!(large.scroll);
    }

    #[test]
    fn display_labels_are_bounded_and_cannot_insert_newlines_or_bidi_overrides() {
        assert_eq!(bounded_label("A\nB\u{202e}C", 5), "A B C");
        assert_eq!(bounded_label("Привет", 3), "При");
        assert_eq!(bounded_label("A\u{2028}B\u{2029}C\u{200f}D", 7), "A B C D");
    }

    #[test]
    fn lock_ignores_even_a_supplied_session_label() {
        let p = Presentation {
            mode: Mode::Lock,
            screen: Screen::Authentication,
            phase: DisplayPhase::Prompt,
            display_name: String::new(),
            initials: String::new(),
            date: String::new(),
            time: String::new(),
            session_label: Some("Lawn".into()),
            keyboard_label: None,
        };
        assert_eq!(p.session_label(), None);
    }
    #[test]
    fn clock_stage_discards_account_metadata_and_never_exposes_fields() {
        for mode in [Mode::Login, Mode::Lock] {
            let model = Presentation {
                mode,
                screen: Screen::Clock,
                phase: DisplayPhase::Prompt,
                display_name: "Example".into(),
                initials: "E".into(),
                date: "Thursday".into(),
                time: "15:56".into(),
                session_label: Some("Lawn".into()),
                keyboard_label: Some("US".into()),
            }
            .bounded();
            assert!(!model.shows_field());
            assert!(!model.account_choices());
            assert!(model.session_label().is_none());
            assert!(model.display_name.is_empty() && model.initials.is_empty());
            assert!(model.keyboard_label.is_none());
            assert_eq!(model.time, "15:56");
        }
    }
}
