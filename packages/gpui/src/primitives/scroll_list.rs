//! Scrollable list container primitive for Chronista Hub Roster & Room message timelines.

use creo_ui::tokens;
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, div,
};
use smallvec::SmallVec;

use crate::{
    primitives::surface::SurfacePadding,
    theme::{CreoAppThemeExt, apply_creo_ui_font, logical_px, to_rgba},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoListGap {
    None,
    Tight,
    Xs,
    #[default]
    S,
    M,
    L,
}

impl CreoListGap {
    #[must_use]
    pub const fn px_value(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Tight => tokens::LAYOUT_GAP_TIGHT,
            Self::Xs => tokens::SPACING_XS,
            Self::S => tokens::SPACING_S,
            Self::M => tokens::SPACING_M,
            Self::L => tokens::SPACING_L,
        }
    }
}

#[must_use]
pub(crate) const fn should_show_empty_state(
    item_count: usize,
    has_empty_placeholder: bool,
) -> bool {
    item_count == 0 && has_empty_placeholder
}

#[derive(IntoElement)]
pub struct CreoScrollList {
    id: ElementId,
    gap: CreoListGap,
    padding: SurfacePadding,
    aria_label: Option<SharedString>,
    scroll_handle: Option<ScrollHandle>,
    empty_text: Option<SharedString>,
    children: SmallVec<[AnyElement; 4]>,
}

impl CreoScrollList {
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            gap: CreoListGap::S,
            padding: SurfacePadding::None,
            aria_label: None,
            scroll_handle: None,
            empty_text: None,
            children: SmallVec::new(),
        }
    }

    #[must_use]
    pub fn gap(mut self, gap: CreoListGap) -> Self {
        self.gap = gap;
        self
    }

    #[must_use]
    pub fn padding(mut self, padding: SurfacePadding) -> Self {
        self.padding = padding;
        self
    }

    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll_handle = Some(handle.clone());
        self
    }

    #[must_use]
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = Some(text.into());
        self
    }
}

impl ParentElement for CreoScrollList {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CreoScrollList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let show_empty = should_show_empty_state(self.children.len(), self.empty_text.is_some());

        let mut list = apply_creo_ui_font(
            div()
                .id(self.id)
                .role(Role::List)
                .flex_1()
                .w_full()
                .flex()
                .flex_col()
                .gap(logical_px(self.gap.px_value()))
                .p(logical_px(self.padding.px_value()))
                .overflow_y_scroll(),
            window,
            cx,
        );

        if let Some(label) = self.aria_label {
            list = list.aria_label(label);
        }
        if let Some(handle) = self.scroll_handle.as_ref() {
            list = list.track_scroll(handle);
        }

        if show_empty && let Some(empty_text) = self.empty_text {
            list.child(
                div()
                    .w_full()
                    .py(logical_px(tokens::SPACING_L))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(to_rgba(theme.text_tertiary))
                    .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                    .child(empty_text),
            )
        } else {
            list.children(self.children)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use creo_ui::tokens;

    #[test]
    fn list_gap_maps_to_creo_5_tier_and_layout_tokens() {
        assert_eq!(CreoListGap::None.px_value(), 0.0);
        assert_eq!(CreoListGap::Tight.px_value(), tokens::LAYOUT_GAP_TIGHT);
        assert_eq!(CreoListGap::Xs.px_value(), tokens::SPACING_XS);
        assert_eq!(CreoListGap::S.px_value(), tokens::SPACING_S);
        assert_eq!(CreoListGap::M.px_value(), tokens::SPACING_M);
        assert_eq!(CreoListGap::L.px_value(), tokens::SPACING_L);
    }

    #[test]
    fn empty_state_activates_only_when_children_empty_and_placeholder_present() {
        assert!(should_show_empty_state(0, true));
        assert!(!should_show_empty_state(0, false));
        assert!(!should_show_empty_state(3, true));
    }
}
