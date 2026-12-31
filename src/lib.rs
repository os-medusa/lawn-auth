// SPDX-License-Identifier: GPL-3.0-only
pub mod model;
#[cfg(feature = "ui")]
pub mod view;

#[cfg(all(test, feature = "visual-capture"))]
mod visual;
