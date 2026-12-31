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

/// A host-rendered choice panel, not an authentication state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picker {
    Accounts,
    Sessions,
    KeyboardLayouts,
}

/// App-local, non-secret presentation requests. They do not authenticate,
/// launch a session, or identify an OS account; a host can reject every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Navigation {
    Reveal,
    ReturnToClock,
    Open(Picker),
    Choose { picker: Picker, index: usize },
    Back,
}

/// Only bounded, visible choices in the current host snapshot. An index is
/// presentation metadata, never a system account/session identifier or command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChoiceList {
    labels: Vec<String>,
    selected: Option<usize>,
}
impl ChoiceList {
    pub const MAX_ITEMS: usize = 32;

    pub fn new(labels: Vec<String>, selected: Option<usize>) -> Self {
        let labels: Vec<_> = labels
            .into_iter()
            .take(Self::MAX_ITEMS)
            .map(|s| bounded_label(&s, 64))
            .collect();
        let selected = selected.filter(|&i| labels.get(i).is_some_and(|s| !s.trim().is_empty()));
        Self { labels, selected }
    }
    pub fn labels(&self) -> &[String] {
        &self.labels
    }
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }
    pub fn selected_label(&self) -> Option<&str> {
        self.selected
            .and_then(|i| self.labels.get(i))
            .map(String::as_str)
    }
    pub fn is_available(&self) -> bool {
        self.labels.iter().any(|s| !s.trim().is_empty())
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
    pub accounts: ChoiceList,
    pub sessions: ChoiceList,
    pub picker: Option<Picker>,
    /// Optional read-only label from a host that does not offer a list.
    pub keyboard_label: Option<String>,
    /// Owner-supplied display choices, never XKB identifiers or commands.
    pub keyboard_layouts: ChoiceList,
}

impl Presentation {
    pub fn shows_field(&self) -> bool {
        self.screen == Screen::Authentication
            && self.picker().is_none()
            && self.phase.shows_field()
            && (self.mode == Mode::Lock || self.sessions.selected().is_some())
    }

    pub fn account_choices(&self) -> bool {
        self.screen == Screen::Authentication && self.mode.account_choices()
    }

    pub fn session_label(&self) -> Option<&str> {
        (self.screen == Screen::Authentication && self.mode.session_choices())
            .then(|| self.sessions.selected_label())
            .flatten()
    }

    /// Display label for the currently observed layout, if the host supplied
    /// one; do not invent an active layout from the first available choice.
    pub fn keyboard_label(&self) -> Option<&str> {
        if self.screen != Screen::Authentication {
            return None;
        }
        self.keyboard_layouts
            .selected_label()
            .or(self.keyboard_label.as_deref())
    }

    fn available_picker(&self, picker: Picker) -> bool {
        match picker {
            Picker::Accounts => self.mode.account_choices() && self.accounts.is_available(),
            Picker::Sessions => self.mode.session_choices() && self.sessions.is_available(),
            Picker::KeyboardLayouts => self.keyboard_layouts.is_available(),
        }
    }

    pub fn picker(&self) -> Option<Picker> {
        if self.screen != Screen::Authentication
            || !matches!(self.phase, DisplayPhase::Prompt | DisplayPhase::Declined)
        {
            return None;
        }
        self.picker.filter(|&picker| self.available_picker(picker))
    }

    pub fn allows_navigation(&self, action: Navigation) -> bool {
        if self.screen == Screen::Clock {
            return action == Navigation::Reveal;
        }
        if !matches!(self.phase, DisplayPhase::Prompt | DisplayPhase::Declined) {
            return false;
        }
        match action {
            Navigation::Reveal => false,
            Navigation::ReturnToClock => self.picker().is_none(),
            Navigation::Back => self.picker().is_some(),
            Navigation::Open(picker) => self.picker().is_none() && self.available_picker(picker),
            Navigation::Choose { picker, index } => {
                self.picker() == Some(picker)
                    && match picker {
                        Picker::Accounts => self.accounts.labels(),
                        Picker::Sessions => self.sessions.labels(),
                        Picker::KeyboardLayouts => self.keyboard_layouts.labels(),
                    }
                    .get(index)
                    .is_some_and(|label| !label.trim().is_empty())
            }
        }
    }

    /// Normalize only visible labels, never transport identifiers or secrets.
    /// This keeps line breaks and directional overrides out of the presentation.
    pub fn bounded(mut self) -> Self {
        self.display_name = bounded_label(&self.display_name, 96);
        self.initials = bounded_label(&self.initials, 4);
        self.date = bounded_label(&self.date, 96);
        self.time = bounded_label(&self.time, 32);
        self.keyboard_label = self
            .keyboard_label
            .map(|s| bounded_label(&s, 24))
            .filter(|s| !s.trim().is_empty());
        // The clock stage needs no account or credential metadata.
        if self.screen == Screen::Clock {
            self.display_name.clear();
            self.initials.clear();
            self.keyboard_label = None;
            self.keyboard_layouts = ChoiceList::default();
        }
        if self.screen == Screen::Clock || self.mode == Mode::Lock {
            self.accounts = ChoiceList::default();
            self.sessions = ChoiceList::default();
        }
        self.picker = self.picker();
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
        let compact = width < 520. * scale || height < 460. * scale;
        let padding = if compact { 12. } else { 24. };
        Self {
            panel_width: (width - 2. * padding).clamp(0., 320. * scale),
            compact,
            scroll: height < 430. * scale || (width < 280. * scale && height < 560. * scale),
        }
    }

    /// Bound the clock display for both narrow portrait and short landscape
    /// surfaces. In particular a localized 12-hour clock is wider than HH:MM.
    /// The normal text layout still provides final clipping protection.
    pub fn clock_font_size(
        width: f32,
        height: f32,
        preferred: f32,
        padding: f32,
        time: &str,
    ) -> f32 {
        let count = time.chars().count().max(1) as f32;
        let available = (width - padding * 2.).max(0.);
        preferred
            .min(width * 0.20)
            .min(height * 0.23)
            .min(available / (count * 0.70))
            .max(1.)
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
            accounts: ChoiceList::new(vec!["Alex".into(), "Sam".into()], Some(0)),
            sessions: ChoiceList::new(vec!["Lawn".into(), "Plasma".into()], Some(0)),
            picker: Some(Picker::Sessions),
            keyboard_label: None,
            keyboard_layouts: ChoiceList::default(),
        };
        let p = p.bounded();
        assert_eq!(p.session_label(), None);
        assert!(
            p.picker().is_none()
                && p.accounts.labels().is_empty()
                && p.sessions.labels().is_empty()
        );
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
                accounts: ChoiceList::new(vec!["Alex".into(), "Sam".into()], Some(0)),
                sessions: ChoiceList::new(vec!["Lawn".into(), "Plasma".into()], Some(0)),
                picker: Some(Picker::Sessions),
                keyboard_label: Some("US".into()),
                keyboard_layouts: ChoiceList::default(),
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
    #[test]
    fn choices_are_bounded_and_do_not_invent_selected_session() {
        let empty = ChoiceList::new(vec![], Some(0));
        assert!(!empty.is_available());
        assert_eq!(empty.selected(), None);
        let labels = vec![
            "Lawn".into(),
            "Plasma".into(),
            "GNOME".into(),
            "Plasma".into(),
        ];
        let list = ChoiceList::new(labels.clone(), Some(3));
        assert_eq!(list.selected(), Some(3));
        assert_eq!(list.selected_label(), Some("Plasma"));
        assert_eq!(ChoiceList::new(labels, Some(11)).selected_label(), None);
        assert_eq!(ChoiceList::new(vec![" ".into()], Some(0)).selected(), None);
        let long = ChoiceList::new(vec!["x".repeat(1000); 100], Some(90));
        assert_eq!(long.labels().len(), ChoiceList::MAX_ITEMS);
        assert_eq!(long.labels()[0].chars().count(), 64);
        assert_eq!(long.selected(), None);
    }
    #[test]
    fn account_and_session_pickers_are_login_only_and_never_show_password_fields() {
        let mut p = Presentation {
            mode: Mode::Login,
            screen: Screen::Authentication,
            phase: DisplayPhase::Prompt,
            display_name: "Alex".into(),
            initials: "AD".into(),
            date: String::new(),
            time: String::new(),
            accounts: ChoiceList::new(vec!["Alex".into(), "Sam".into()], Some(0)),
            sessions: ChoiceList::new(vec!["Lawn".into(), "Plasma".into()], Some(1)),
            picker: Some(Picker::Sessions),
            keyboard_label: None,
            keyboard_layouts: ChoiceList::default(),
        };
        assert_eq!(p.picker(), Some(Picker::Sessions));
        assert_eq!(p.session_label(), Some("Plasma"));
        assert!(!p.shows_field());
        p.picker = Some(Picker::Accounts);
        assert_eq!(p.picker(), Some(Picker::Accounts));
        assert!(!p.shows_field());
        p.phase = DisplayPhase::Verifying;
        assert_eq!(p.picker(), None);
        p.phase = DisplayPhase::Prompt;
        p.picker = None;
        p.sessions = ChoiceList::default();
        assert!(!p.shows_field());
        p.sessions = ChoiceList::new(vec!["Lawn".into()], None);
        assert!(!p.shows_field());
        p.sessions = ChoiceList::new(vec!["Lawn".into()], Some(0));
        assert!(p.shows_field());
        p.mode = Mode::Lock;
        assert_eq!(p.bounded().picker(), None);
    }
    #[test]
    fn navigation_rejects_inapplicable_and_invalid_requests() {
        let mut p = Presentation {
            mode: Mode::Login,
            screen: Screen::Authentication,
            phase: DisplayPhase::Prompt,
            display_name: "Test User".into(),
            initials: "TU".into(),
            date: "".into(),
            time: "".into(),
            accounts: ChoiceList::new(vec!["Test User".into(), "".into()], Some(0)),
            sessions: ChoiceList::new(vec!["Lawn".into(), "Plasma".into()], Some(0)),
            picker: None,
            keyboard_label: None,
            keyboard_layouts: ChoiceList::default(),
        };
        assert!(p.allows_navigation(Navigation::Open(Picker::Accounts)));
        assert!(p.allows_navigation(Navigation::Open(Picker::Sessions)));
        assert!(!p.allows_navigation(Navigation::Back));
        assert!(!p.allows_navigation(Navigation::Choose {
            picker: Picker::Sessions,
            index: 1
        }));
        p.picker = Some(Picker::Accounts);
        assert!(p.allows_navigation(Navigation::Back));
        assert!(!p.allows_navigation(Navigation::ReturnToClock));
        assert!(!p.allows_navigation(Navigation::Choose {
            picker: Picker::Accounts,
            index: 1
        }));
        assert!(!p.allows_navigation(Navigation::Choose {
            picker: Picker::Accounts,
            index: usize::MAX
        }));
        assert!(!p.allows_navigation(Navigation::Choose {
            picker: Picker::Sessions,
            index: 0
        }));
        assert!(p.allows_navigation(Navigation::Choose {
            picker: Picker::Accounts,
            index: 0
        }));
        for phase in [
            DisplayPhase::Waiting,
            DisplayPhase::Verifying,
            DisplayPhase::HandoffPending,
            DisplayPhase::Disconnected,
        ] {
            p.phase = phase;
            assert!(!p.allows_navigation(Navigation::Back));
            assert!(!p.allows_navigation(Navigation::Choose {
                picker: Picker::Accounts,
                index: 0
            }));
        }
        p.phase = DisplayPhase::Prompt;
        p.mode = Mode::Lock;
        assert!(!p.allows_navigation(Navigation::Open(Picker::Accounts)));
        assert!(!p.allows_navigation(Navigation::Open(Picker::Sessions)));
        assert!(p.allows_navigation(Navigation::ReturnToClock));
        p.screen = Screen::Clock;
        assert!(p.allows_navigation(Navigation::Reveal));
        assert!(!p.allows_navigation(Navigation::Back));
    }
    #[test]
    fn narrow_and_localized_clock_layouts_are_bounded() {
        assert!(Layout::for_surface(180., 470., 12.).scroll);
        assert!(Layout::for_surface(680., 560., 20.).compact);
        let short = Layout::clock_font_size(320., 500., 100., 12., "15:56");
        let long = Layout::clock_font_size(320., 500., 100., 12., "11:56 PM");
        assert!(long < short);
        assert!(long * 8. * 0.70 <= 296.001);
        assert!(Layout::clock_font_size(1280., 200., 100., 12., "15:56") <= 46.);
    }
    #[test]
    fn keyboard_choices_are_host_metadata_for_both_modes_not_clock_or_busy() {
        for mode in [Mode::Login, Mode::Lock] {
            let mut p = Presentation {
                mode,
                screen: Screen::Authentication,
                phase: DisplayPhase::Prompt,
                display_name: "Example User".into(),
                initials: "EU".into(),
                date: String::new(),
                time: String::new(),
                accounts: ChoiceList::new(vec!["Example User".into()], Some(0)),
                sessions: ChoiceList::new(vec!["Lawn".into()], Some(0)),
                picker: None,
                keyboard_label: Some("US".into()),
                keyboard_layouts: ChoiceList::default(),
            }
            .bounded();
            let picker = Picker::KeyboardLayouts;
            assert_eq!(p.keyboard_label(), Some("US"));
            assert!(!p.allows_navigation(Navigation::Open(picker)));
            p.keyboard_label = None;
            p.keyboard_layouts = ChoiceList::new(
                vec![
                    "English (US)".into(),
                    " ".into(),
                    "English (US)".into(),
                    "Русская".into(),
                ],
                Some(99),
            );
            assert_eq!(p.keyboard_label(), None, "no guessed active layout");
            assert!(p.allows_navigation(Navigation::Open(picker)));
            p.picker = Some(picker);
            assert!(!p.shows_field());
            assert_eq!(p.picker(), Some(picker));
            assert!(!p.allows_navigation(Navigation::Choose { picker, index: 1 }));
            assert!(!p.allows_navigation(Navigation::Choose {
                picker,
                index: usize::MAX
            }));
            assert!(p.allows_navigation(Navigation::Choose { picker, index: 2 }));
            p.keyboard_layouts = ChoiceList::new(p.keyboard_layouts.labels().to_vec(), Some(3));
            assert_eq!(p.keyboard_label(), Some("Русская"));
            for phase in [
                DisplayPhase::Waiting,
                DisplayPhase::Verifying,
                DisplayPhase::HandoffPending,
                DisplayPhase::Disconnected,
            ] {
                p.phase = phase;
                assert_eq!(p.picker(), None);
                assert!(!p.allows_navigation(Navigation::Choose { picker, index: 3 }));
                assert!(!p.allows_navigation(Navigation::Open(picker)));
            }
            p.phase = DisplayPhase::Declined;
            assert_eq!(p.picker(), Some(picker));
            p.screen = Screen::Clock;
            let clock = p.bounded();
            assert_eq!(clock.picker(), None);
            assert!(clock.keyboard_layouts.labels().is_empty());
            assert_eq!(clock.keyboard_label(), None);
            assert!(!clock.allows_navigation(Navigation::Open(picker)));
            assert!(clock.allows_navigation(Navigation::Reveal));
        }
    }
}
