// SPDX-License-Identifier: GPL-3.0-only
//! Incoming-stage motion only. Never retains an outgoing presentation, an
//! account snapshot, a credential editor or an authorization decision.

use lawn_toolkit::ui::animation::{Animation, Easing};
use std::time::Duration;

/// A host chooses whether to animate. A new/unconfigured host defaults to
/// reduced motion, and can opt in when the appearance policy is available.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionPreference {
    #[default]
    Reduced,
    Full,
}

pub(crate) const STAGE_DURATION: Duration = Duration::from_millis(180);
const START_OPACITY: f32 = 0.55;

pub(crate) struct StageMotion {
    preference: MotionPreference,
    animation: Animation,
}

impl Default for StageMotion {
    fn default() -> Self {
        let mut animation = Animation::new();
        animation.duration = STAGE_DURATION;
        animation.easing = Easing::OutCubic;
        Self {
            preference: MotionPreference::default(),
            animation,
        }
    }
}

impl StageMotion {
    pub(crate) fn preference(&self) -> MotionPreference {
        self.preference
    }

    pub(crate) fn set_preference(&mut self, preference: MotionPreference) {
        self.preference = preference;
        if preference == MotionPreference::Reduced {
            self.stop();
        }
    }

    pub(crate) fn start(&mut self) {
        if self.preference == MotionPreference::Full {
            self.animation.start();
        }
    }

    pub(crate) fn stop(&mut self) {
        self.animation.stop();
    }

    /// The Toolkit's frame() requests another frame only while the one-shot
    /// animation is running. No idle frame, timer or task belongs to Auth.
    pub(crate) fn frame(&mut self, window: &gpui::Window, cx: &gpui::App) -> f32 {
        if cx.reduce_motion() {
            self.stop();
        }
        if !self.animation.is_running() {
            return 1.;
        }
        Self::opacity(self.animation.frame(window, cx))
    }

    fn opacity(progress: Option<f64>) -> f32 {
        progress.map_or(1., |p| START_OPACITY + (1. - START_OPACITY) * p as f32)
    }

    #[cfg(test)]
    pub(crate) fn is_running(&self) -> bool {
        self.animation.is_running()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_shot_motion_finishes_and_never_hides_new_stage() {
        let mut motion = StageMotion::default();
        motion.start();
        assert!(!motion.is_running());
        motion.set_preference(MotionPreference::Full);
        motion.start();
        assert!(motion.is_running());
        assert_eq!(
            StageMotion::opacity(motion.animation.tick(0)),
            START_OPACITY
        );
        let half_ms = STAGE_DURATION.as_nanos() as u64 / 2;
        let middle = StageMotion::opacity(motion.animation.tick(half_ms));
        assert!(middle > START_OPACITY && middle < 1.);
        assert_eq!(
            StageMotion::opacity(motion.animation.tick(STAGE_DURATION.as_nanos() as u64)),
            1.
        );
        assert!(!motion.is_running());
        assert_eq!(StageMotion::opacity(motion.animation.tick(u64::MAX)), 1.);
    }

    #[test]
    fn reduced_or_urgent_state_cancels_motion() {
        let mut motion = StageMotion::default();
        motion.set_preference(MotionPreference::Full);
        motion.start();
        motion.animation.tick(0);
        motion.set_preference(MotionPreference::Reduced);
        assert!(!motion.is_running());
        motion.set_preference(MotionPreference::Full);
        assert!(!motion.is_running());
        motion.start();
        motion.stop();
        assert!(!motion.is_running());
    }
}
