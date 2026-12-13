//! egui interop (`features = ["egui"]`): `Rgb` → [`egui::Color32`] and Creo mint-dark [`egui::Visuals`].
//! Spacing/rounding remain under consumer control to avoid global `egui::Spacing` side effects.

use crate::tokens::{self, Rgb};
use egui::{Color32, Context, Stroke, Visuals};

/// Convert [`Rgb`] (straight alpha) into [`Color32`] (premultiplied; non-`const` in egui).
#[inline]
#[must_use]
pub fn to_color32(rgb: Rgb) -> Color32 {
    Color32::from_rgba_unmultiplied(rgb.r, rgb.g, rgb.b, rgb.a)
}

impl From<Rgb> for Color32 {
    #[inline]
    fn from(rgb: Rgb) -> Self {
        to_color32(rgb)
    }
}

/// Build Creo mint-dark [`Visuals`] (color overrides on [`Visuals::dark`]; geometry defaults preserved).
#[must_use]
pub fn creo_visuals() -> Visuals {
    let mut v = Visuals::dark();

    v.window_fill = to_color32(tokens::COLOR_SURFACE_BG_BASE);
    v.panel_fill = to_color32(tokens::COLOR_SURFACE_BG_BASE);
    v.faint_bg_color = to_color32(tokens::COLOR_SURFACE_BG_SUBTLE);
    v.extreme_bg_color = to_color32(tokens::COLOR_SURFACE_BG_SUBTLE);
    v.code_bg_color = to_color32(tokens::COLOR_SURFACE_BG_EMPHASIS);

    v.window_stroke = Stroke::new(1.0_f32, to_color32(tokens::COLOR_SURFACE_BORDER));

    v.widgets.noninteractive.bg_fill = to_color32(tokens::COLOR_SURFACE_BG_BASE);
    v.widgets.noninteractive.weak_bg_fill = to_color32(tokens::COLOR_SURFACE_BG_SUBTLE);
    v.widgets.noninteractive.bg_stroke =
        Stroke::new(1.0_f32, to_color32(tokens::COLOR_SURFACE_BORDER_SUBTLE));
    v.widgets.noninteractive.fg_stroke =
        Stroke::new(1.0_f32, to_color32(tokens::COLOR_TEXT_PRIMARY));

    v.widgets.inactive.bg_fill = to_color32(tokens::COLOR_SURFACE_BG_SUBTLE);
    v.widgets.inactive.weak_bg_fill = to_color32(tokens::COLOR_SURFACE_BG_SUBTLE);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, to_color32(tokens::COLOR_SURFACE_BORDER));
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, to_color32(tokens::COLOR_TEXT_SECONDARY));

    v.widgets.hovered.bg_fill = to_color32(tokens::COLOR_SURFACE_BG_EMPHASIS);
    v.widgets.hovered.weak_bg_fill = to_color32(tokens::COLOR_SURFACE_BG_EMPHASIS);
    v.widgets.hovered.bg_stroke =
        Stroke::new(1.0_f32, to_color32(tokens::COLOR_BRAND_PRIMARY_HOVER));
    v.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, to_color32(tokens::COLOR_TEXT_PRIMARY));

    v.widgets.active.bg_fill = to_color32(tokens::COLOR_SURFACE_SURFACE);
    v.widgets.active.weak_bg_fill = to_color32(tokens::COLOR_SURFACE_SURFACE);
    v.widgets.active.bg_stroke =
        Stroke::new(1.0_f32, to_color32(tokens::COLOR_BRAND_PRIMARY_ACTIVE));
    v.widgets.active.fg_stroke = Stroke::new(2.0_f32, to_color32(tokens::COLOR_TEXT_PRIMARY));

    v.widgets.open.bg_fill = to_color32(tokens::COLOR_SURFACE_SURFACE);
    v.widgets.open.weak_bg_fill = to_color32(tokens::COLOR_SURFACE_BG_EMPHASIS);
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, to_color32(tokens::COLOR_SURFACE_BORDER));
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, to_color32(tokens::COLOR_TEXT_PRIMARY));

    v.selection.bg_fill = to_color32(tokens::COLOR_BRAND_PRIMARY_SUBTLE);
    v.selection.stroke = Stroke::new(1.0_f32, to_color32(tokens::COLOR_BRAND_PRIMARY));

    v.hyperlink_color = to_color32(tokens::COLOR_SEMANTIC_INFO);

    v.warn_fg_color = to_color32(tokens::COLOR_SEMANTIC_WARNING_TEXT);
    v.error_fg_color = to_color32(tokens::COLOR_SEMANTIC_ERROR_TEXT);

    v
}

/// Apply [`creo_visuals`] to [`Context`].
pub fn apply_creo_theme(ctx: &Context) {
    ctx.set_visuals(creo_visuals());
}

/// Shorthand brand / semantic / surface color helpers matching `ratatui::palette`.
pub mod palette {
    use super::to_color32;
    use crate::tokens;
    use egui::Color32;

    /// `color.brand.primary`
    #[inline]
    #[must_use]
    pub fn brand_primary() -> Color32 {
        to_color32(tokens::COLOR_BRAND_PRIMARY)
    }
    /// `color.brand.secondary`
    #[inline]
    #[must_use]
    pub fn brand_secondary() -> Color32 {
        to_color32(tokens::COLOR_BRAND_SECONDARY)
    }
    /// `color.semantic.success`
    #[inline]
    #[must_use]
    pub fn success() -> Color32 {
        to_color32(tokens::COLOR_SEMANTIC_SUCCESS)
    }
    /// `color.semantic.warning`
    #[inline]
    #[must_use]
    pub fn warning() -> Color32 {
        to_color32(tokens::COLOR_SEMANTIC_WARNING)
    }
    /// `color.semantic.error`
    #[inline]
    #[must_use]
    pub fn error() -> Color32 {
        to_color32(tokens::COLOR_SEMANTIC_ERROR)
    }
    /// `color.semantic.info`
    #[inline]
    #[must_use]
    pub fn info() -> Color32 {
        to_color32(tokens::COLOR_SEMANTIC_INFO)
    }
    /// `color.text.primary`
    #[inline]
    #[must_use]
    pub fn text_primary() -> Color32 {
        to_color32(tokens::COLOR_TEXT_PRIMARY)
    }
    /// `color.text.secondary`
    #[inline]
    #[must_use]
    pub fn text_secondary() -> Color32 {
        to_color32(tokens::COLOR_TEXT_SECONDARY)
    }
    /// `color.surface.bg-base`
    #[inline]
    #[must_use]
    pub fn bg_base() -> Color32 {
        to_color32(tokens::COLOR_SURFACE_BG_BASE)
    }
    /// `color.surface.surface`
    #[inline]
    #[must_use]
    pub fn surface() -> Color32 {
        to_color32(tokens::COLOR_SURFACE_SURFACE)
    }
}
