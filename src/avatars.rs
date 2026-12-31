// SPDX-License-Identifier: GPL-3.0-only
//! Retained, already decoded Toolkit images for the current snapshot only.
//! No filesystem access, decoder, account discovery or image cache.
use crate::model::{ChoiceList, Mode, Presentation, Screen};
use lawn_toolkit::ui::raster_image::RasterImage;

#[derive(Default)]
pub(crate) struct Avatars {
    current: Option<RasterImage>,
    rows: Vec<Option<RasterImage>>,
}

impl Avatars {
    pub fn for_presentation(
        presentation: &Presentation,
        current: Option<RasterImage>,
        rows: impl IntoIterator<Item = (usize, RasterImage)>,
    ) -> Self {
        if presentation.screen != Screen::Authentication {
            return Self::default();
        }
        let mut result = Self {
            current: current.filter(|image| valid(image, 256)),
            rows: Vec::new(),
        };
        // Lock never receives images for other account choices. Small picker
        // avatars are capped independently (at most 2 MiB of pixel payload).
        if presentation.mode == Mode::Login {
            let labels = presentation.accounts.labels();
            result.rows.resize_with(labels.len(), || None);
            for (index, image) in rows.into_iter().take(ChoiceList::MAX_ITEMS) {
                if labels
                    .get(index)
                    .is_some_and(|label| !label.trim().is_empty())
                    && valid(&image, 128)
                {
                    result.rows[index] = Some(image);
                }
            }
        }
        result
    }

    pub fn current(&self) -> Option<&RasterImage> {
        self.current.as_ref()
    }

    pub fn row(&self, index: usize) -> Option<&RasterImage> {
        self.rows.get(index).and_then(Option::as_ref)
    }
}

fn valid(image: &RasterImage, limit: u32) -> bool {
    !image.is_null()
        && image.width() <= limit
        && image.height() <= limit
        && image.size_in_bytes() <= limit as usize * limit as usize * 4
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DisplayPhase;

    fn presentation(mode: Mode, screen: Screen) -> Presentation {
        Presentation {
            mode,
            screen,
            phase: DisplayPhase::Prompt,
            display_name: "Fixture".into(),
            initials: "F".into(),
            date: "".into(),
            time: "".into(),
            accounts: ChoiceList::new(vec!["Fixture".into(), "".into()], Some(0)),
            sessions: ChoiceList::default(),
            picker: None,
            keyboard_label: None,
            keyboard_layouts: ChoiceList::default(),
        }
    }

    fn image(side: i32) -> RasterImage {
        RasterImage::new(side, side, vec![0xff365eac; (side * side) as usize], false)
    }

    #[test]
    fn bounds_and_modes() {
        let login = presentation(Mode::Login, Screen::Authentication);
        let images = Avatars::for_presentation(
            &login,
            Some(image(256)),
            [(0, image(128)), (1, image(128)), (2, image(128))],
        );
        assert!(images.current().is_some());
        assert!(images.row(0).is_some());
        assert!(images.row(1).is_none() && images.row(2).is_none());
        let invalid = Avatars::for_presentation(&login, Some(image(257)), [(0, image(129))]);
        assert!(invalid.current().is_none() && invalid.row(0).is_none());
        let lock = Avatars::for_presentation(
            &presentation(Mode::Lock, Screen::Authentication),
            Some(image(128)),
            [(0, image(128))],
        );
        assert!(lock.current().is_some() && lock.row(0).is_none());
        let clock = Avatars::for_presentation(
            &presentation(Mode::Login, Screen::Clock),
            Some(image(128)),
            [(0, image(128))],
        );
        assert!(clock.current().is_none() && clock.row(0).is_none());
    }
}
