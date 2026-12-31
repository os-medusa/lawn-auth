// SPDX-License-Identifier: GPL-3.0-only
//! Focus navigation for bounded groups of Toolkit buttons. No selected
//! account state or authentication capability is held here.
use gpui::{App, Bounds, FocusHandle, Pixels, Window, canvas, prelude::*};
use lawn_toolkit::ui::{geometry::RectF, scroll_view::ScrollView};
use std::{cell::Cell, rc::Rc};

#[derive(Clone)]
pub(crate) struct RowFocus {
    pub index: usize,
    pub handle: FocusHandle,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl RowFocus {
    fn new(index: usize, cx: &mut App) -> Self {
        Self {
            index,
            handle: cx.focus_handle().tab_stop(true),
            bounds: Rc::new(Cell::new(None)),
        }
    }

    #[cfg(all(test, feature = "visual-capture"))]
    pub(crate) fn fixture_bounds(&self) -> Option<Bounds<Pixels>> {
        self.bounds.get()
    }

    pub fn observe_geometry(&self) -> impl IntoElement {
        let bounds = self.bounds.clone();
        // Layout observation only: this canvas draws nothing and installs
        // no input handlers. Read actual bounds, not estimated row heights.
        canvas(move |rect, _, _| bounds.set(Some(rect)), |_, _, _, _| {})
            .absolute()
            .inset_0()
    }
}

#[derive(Default)]
pub(crate) struct PickerFocus {
    rows: Vec<RowFocus>,
    back: Option<RowFocus>,
    scrolling: bool,
}

impl PickerFocus {
    pub fn clear(&mut self) {
        self.rows.clear();
        self.back = None;
        self.scrolling = false;
    }

    pub fn prepare(&mut self, labels: &[String], enabled: bool, cx: &mut App) {
        if !enabled {
            self.clear();
            return;
        }
        let indexes: Vec<_> = labels
            .iter()
            .enumerate()
            .filter_map(|(index, label)| (!label.trim().is_empty()).then_some(index))
            .collect();
        if !self
            .rows
            .iter()
            .map(|r| r.index)
            .eq(indexes.iter().copied())
        {
            // Preserve focus and measured geometry for every surviving
            // display index; only newly visible rows need new handles.
            // A removed focused row is repaired by Auth's scoped focus-loss
            // observer after GPUI has drawn the new tree.
            self.rows = indexes
                .into_iter()
                .map(|index| self.row(index).unwrap_or_else(|| RowFocus::new(index, cx)))
                .collect();
        }
        if self.back.is_none() {
            self.back = Some(RowFocus::new(usize::MAX, cx));
        }
    }

    pub fn back(&self) -> Option<RowFocus> {
        self.back.clone()
    }

    pub fn row(&self, index: usize) -> Option<RowFocus> {
        self.rows.iter().find(|row| row.index == index).cloned()
    }

    pub fn set_scrolling(&mut self, scrolling: bool) {
        self.scrolling = scrolling;
    }

    pub fn move_focus(
        &self,
        key: &str,
        selected: Option<usize>,
        scroll: &ScrollView,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if self.rows.is_empty() || !matches!(key, "up" | "down" | "home" | "end") {
            return false;
        }
        let current = self.rows.iter().position(|r| r.handle.is_focused(window));
        let preferred =
            selected.and_then(|selected| self.rows.iter().position(|r| r.index == selected));
        let end = self.rows.len() - 1;
        let next = match key {
            "home" => 0,
            "end" => end,
            "up" => current
                .map(|i| i.saturating_sub(1))
                .or(preferred)
                .unwrap_or(end),
            "down" => current.map(|i| (i + 1).min(end)).or(preferred).unwrap_or(0),
            _ => return false,
        };
        let row = &self.rows[next];
        row.handle.focus(window, cx);
        self.reveal_current(scroll, window);
        true
    }

    /// The caller also invokes this after Toolkit Root resolves Tab,
    /// without replacing Root's focus traversal or adding a second key binding.
    pub fn reveal_current(&self, scroll: &ScrollView, window: &mut Window) {
        if self.scrolling {
            if let Some(bounds) = self
                .rows
                .iter()
                .chain(self.back.iter())
                .find(|row| row.handle.is_focused(window))
                .and_then(|row| row.bounds.get())
            {
                let viewport = scroll.scroll_handle().bounds();
                let offset = scroll.scroll_position();
                scroll.ensure_visible(RectF {
                    x: f64::from(bounds.origin.x - viewport.origin.x) + offset.x,
                    y: f64::from(bounds.origin.y - viewport.origin.y) + offset.y,
                    width: f64::from(bounds.size.width),
                    height: f64::from(bounds.size.height),
                });
                if scroll.scroll_position() != offset {
                    window.refresh();
                }
            }
        }
    }
}
