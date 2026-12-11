//! Pill / Badge primitive matching Web `.creo-badge` & Swift `CreoBadge`.

use creo_ui::tokens;
use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div};

use crate::theme::{CreoAppThemeExt, apply_creo_ui_font, logical_px, readable_brand_text, to_rgba};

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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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
            CreoPillVariant::Neutral => (
                to_rgba(theme.surface_bg_subtle),
                to_rgba(theme.text_secondary),
            ),
            CreoPillVariant::Brand => (
                to_rgba(theme.brand_primary_subtle),
                readable_brand_text(&theme, theme.brand_primary_subtle),
            ),
            CreoPillVariant::Success => (
                to_rgba(theme.semantic_success_subtle),
                to_rgba(theme.semantic_success_text),
            ),
            CreoPillVariant::Warning => (
                to_rgba(theme.semantic_warning_subtle),
                to_rgba(theme.semantic_warning_text),
            ),
            CreoPillVariant::Error => (
                to_rgba(theme.semantic_error_subtle),
                to_rgba(theme.semantic_error_text),
            ),
            CreoPillVariant::Info => (
                to_rgba(theme.semantic_info_subtle),
                to_rgba(theme.semantic_info_text),
            ),
        };

        apply_creo_ui_font(
            div()
                .flex()
                .items_center()
                .px(logical_px(pad_x))
                .py(logical_px(pad_y))
                .rounded(logical_px(radius))
                .bg(bg)
                .text_color(fg)
                .text_size(logical_px(font_px))
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(self.label),
            window,
            cx,
        )
    }
}
