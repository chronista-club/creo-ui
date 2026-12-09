//! Pill / Badge primitive matching Web `.creo-badge` & Swift `CreoBadge`.

use creo_ui::tokens;
use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div};

use crate::theme::{CreoAppThemeExt, logical_px, to_rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoPillVariant {
    #[default]
    Neutral,
    Brand,
    Success,
    Warning,
    Error,
    Info,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoPillSize {
    S,
    #[default]
    M,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoPillShape {
    #[default]
    Pill,
    Square,
}

#[derive(IntoElement)]
pub struct CreoPill {
    label: SharedString,
    variant: CreoPillVariant,
    size: CreoPillSize,
    shape: CreoPillShape,
}

impl CreoPill {
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: CreoPillVariant::Neutral,
            size: CreoPillSize::M,
            shape: CreoPillShape::Pill,
        }
    }

    #[must_use]
    pub fn variant(mut self, variant: CreoPillVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub fn size(mut self, size: CreoPillSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn shape(mut self, shape: CreoPillShape) -> Self {
        self.shape = shape;
        self
    }
}

impl RenderOnce for CreoPill {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme();
        let (font_px, pad_x, pad_y) = match self.size {
            CreoPillSize::S => (tokens::TYPOGRAPHY_SIZE_XS, tokens::SPACING_XS, 2.0),
            CreoPillSize::M => (tokens::TYPOGRAPHY_SIZE_S, tokens::SPACING_S, 4.0),
        };
        let radius = match self.shape {
            CreoPillShape::Pill => tokens::RADIUS_FULL,
            CreoPillShape::Square => tokens::RADIUS_XS,
        };
        let (bg, fg) = match self.variant {
            CreoPillVariant::Neutral => (theme.surface_bg_subtle, theme.text_secondary),
            CreoPillVariant::Brand => (theme.brand_primary_subtle, theme.brand_primary),
            CreoPillVariant::Success => (theme.semantic_success_subtle, theme.semantic_success_text),
            CreoPillVariant::Warning => (theme.semantic_warning_subtle, theme.semantic_warning_text),
            CreoPillVariant::Error => (theme.semantic_error_subtle, theme.semantic_error_text),
            CreoPillVariant::Info => (theme.semantic_info_subtle, theme.semantic_info_text),
        };

        div()
            .flex()
            .items_center()
            .px(logical_px(pad_x))
            .py(logical_px(pad_y))
            .rounded(logical_px(radius))
            .bg(to_rgba(bg))
            .text_color(to_rgba(fg))
            .text_size(logical_px(font_px))
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(self.label)
    }
}
