//! creo-ui Design System tokens for Rust consumers.
//!
//! Dimension tokens (`SPACING_*` / `TYPOGRAPHY_*` / `RADIUS_*`) are **logical px**
//! (matching CSS px and SwiftUI pt). Raw physical-pixel renderers (wgpu / glyphon)
//! must multiply by [`Scale`] derived from the window scale factor.

#![forbid(unsafe_code)]

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[allow(dead_code)]
pub mod tokens {
    include!("generated/tokens.rs");
}

#[allow(dead_code)]
pub mod themes {
    use crate::tokens::Rgb;
    include!("generated/themes.rs");
}

pub mod designer;

pub use themes::{CreoTheme, CreoThemeFamily, CreoThemeId};

/// Display scale factor converting logical-px dimension tokens into physical pixels.
///
/// ```
/// use creo_ui::{tokens, Scale};
///
/// let scale = Scale::new(2.0);
/// let font_px = scale.px(tokens::TYPOGRAPHY_SIZE_M);
/// assert_eq!(font_px, tokens::TYPOGRAPHY_SIZE_M * 2.0);
/// ```
///
/// `Default` is intentionally omitted so HiDPI/Retina callers cannot silently forget scaling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale(pub f32);

impl Scale {
    /// Identity `1.0` scale for non-HiDPI or headless test contexts.
    pub const ONE: Scale = Scale(1.0);

    /// Construct from a window/surface backing scale factor (e.g. `window.scale_factor()`).
    pub fn new(factor: f64) -> Scale {
        Scale(factor as f32)
    }

    /// Convert logical-px dimension token into physical pixels.
    pub fn px(self, logical: f32) -> f32 {
        logical * self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_tracks_cargo_manifest() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn scrim_preserves_alpha() {
        let scrim = tokens::COLOR_SURFACE_SCRIM;
        assert_eq!((scrim.r, scrim.g, scrim.b, scrim.a), (0, 0, 0, 102));
        assert_eq!(tokens::COLOR_SURFACE_SCRIM_MODAL.a, 128);
    }

    #[test]
    fn opaque_colors_have_full_alpha() {
        assert_eq!(tokens::COLOR_BRAND_PRIMARY.a, 255);
        assert_eq!(tokens::COLOR_TEXT_PRIMARY.a, 255);
    }

    #[test]
    fn alpha_f32_converts_to_unit_range() {
        assert_eq!(tokens::COLOR_BRAND_PRIMARY.alpha_f32(), 1.0);
        let a = tokens::COLOR_SURFACE_SCRIM.alpha_f32();
        assert!((a - 0.4).abs() < 0.01, "scrim alpha_f32 = {a} should be ~0.4");
    }

    #[test]
    fn brand_primary_is_mint_green_family() {
        let c = tokens::COLOR_BRAND_PRIMARY;
        assert!(c.g > c.r && c.g > c.b, "brand primary should be green-dominant");
        assert!(c.g > 150, "brand primary green channel should be high for mint");
    }

    #[test]
    fn spacing_md_is_18px() {
        assert_eq!(tokens::SPACING_M, 18.0_f32);
    }

    #[test]
    fn margin_md_matches_spacing_md() {
        assert_eq!(tokens::MARGIN_M, tokens::SPACING_M);
    }

    #[test]
    fn layout_target_tap_is_44pt() {
        assert_eq!(tokens::LAYOUT_TARGET_TAP, 44.0_f32);
    }

    #[test]
    fn radius_full_is_pill() {
        assert_eq!(tokens::RADIUS_FULL, 9999.0_f32);
    }

    #[test]
    fn scale_one_is_identity() {
        assert_eq!(Scale::ONE.px(tokens::TYPOGRAPHY_SIZE_M), tokens::TYPOGRAPHY_SIZE_M);
    }

    #[test]
    fn scale_doubles_on_retina() {
        let retina = Scale::new(2.0);
        assert_eq!(retina.px(10.0), 20.0);
        assert_eq!(retina.px(tokens::TYPOGRAPHY_SIZE_M), tokens::TYPOGRAPHY_SIZE_M * 2.0);
    }

    #[test]
    fn all_themes_are_generated_and_match_mint_dark_baseline() {
        assert_eq!(CreoTheme::ALL.len(), 12);
        assert_eq!(CreoTheme::default(), CreoTheme::MINT_DARK);
        assert_eq!(CreoTheme::MINT_DARK.brand_primary, tokens::COLOR_BRAND_PRIMARY);
        assert_eq!(CreoTheme::MINT_DARK.surface_bg_base, tokens::COLOR_SURFACE_BG_BASE);
        assert_eq!(
            CreoTheme::preset("oldschool-dark").map(|t| t.id),
            Some("oldschool-dark")
        );
        assert_eq!(
            CreoThemeFamily::Oldschool.resolve(true).id,
            "oldschool-dark"
        );
        assert_eq!(
            CreoThemeFamily::Oldschool.resolve(false).id,
            "oldschool-light"
        );
        assert_eq!(CreoThemeFamily::Tale.resolve(true).id, "tale-dark");
        assert_eq!(CreoThemeFamily::Tale.resolve(false).id, "tale-light");
        assert_eq!(CreoThemeFamily::Ichimi.resolve(true).id, "ichimi-dark");
        assert_eq!(CreoThemeFamily::Ichimi.resolve(false).id, "ichimi-light");
    }
}
