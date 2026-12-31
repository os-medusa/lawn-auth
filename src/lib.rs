// SPDX-License-Identifier: GPL-3.0-only
#[cfg(feature = "ui")]
mod avatars;
#[cfg(feature = "ui")]
pub mod clock;
#[cfg(feature = "ui")]
pub mod localization;
pub mod model;
#[cfg(feature = "ui")]
pub mod motion;
#[cfg(feature = "ui")]
mod picker_focus;
#[cfg(feature = "ui")]
pub mod view;

#[cfg(all(test, feature = "visual-capture"))]
mod visual;

#[cfg(all(test, feature = "visual-capture"))]
mod motion_visual;

#[cfg(all(test, feature = "visual-capture"))]
mod keyboard_visual;
