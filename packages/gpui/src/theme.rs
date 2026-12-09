//! DTCG SSOT (`creo_ui`) → GPUI color / dimension / Global theme bridge.
//!
//! - `creo_ui::tokens::Rgb` (u8 straight alpha) → `gpui::Rgba` / `gpui::Hsla`
//! - `creo_ui::tokens::*` (`f32` logical px) → `gpui::Pixels` (`gpui::px` is also logical px;
//!   GPUI scales by `window.scale_factor()` internally, so no double scaling is needed)
//! - `CreoThemeGlobal`: GPUI `Global` holding the active `CreoTheme` (8 presets, default `mint-dark`)

use creo_ui::{CreoTheme, CreoThemeFamily, CreoThemeId, tokens::Rgb};
use gpui::{App, Global, Hsla, Pixels, Rgba, Window, WindowAppearance, px};

/// Convert Creo DTCG `Rgb` (8-bit straight alpha) into `gpui::Rgba` (0.0..=1.0).
#[inline]
#[must_use]
pub fn to_rgba(rgb: Rgb) -> Rgba {
    Rgba {
        r: f32::from(rgb.r) / 255.0,
        g: f32::from(rgb.g) / 255.0,
        b: f32::from(rgb.b) / 255.0,
        a: f32::from(rgb.a) / 255.0,
    }
}

/// Convert Creo DTCG `Rgb` into `gpui::Hsla`.
#[inline]
#[must_use]
pub fn to_hsla(rgb: Rgb) -> Hsla {
    Hsla::from(to_rgba(rgb))
}

/// Convert Creo DTCG logical pixel token (`f32`) into `gpui::Pixels`.
#[inline]
#[must_use]
pub const fn logical_px(value: f32) -> Pixels {
    px(value)
}

/// Global theme state stored in `gpui::App`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreoThemeGlobal {
    pub theme_id: CreoThemeId,
    pub theme: CreoTheme,
}

impl Default for CreoThemeGlobal {
    fn default() -> Self {
        Self {
            theme_id: CreoThemeId::MintDark,
            theme: CreoTheme::MINT_DARK,
        }
    }
}

impl Global for CreoThemeGlobal {}

/// Extension methods on `gpui::App` for reading and switching Creo's 8 themes.
pub trait CreoAppThemeExt {
    /// Initialize `CreoThemeGlobal` with `mint-dark` if not already set.
    fn init_creo_theme(&mut self);
    /// Return the active `CreoTheme` (defaults to `CreoTheme::MINT_DARK` even if uninitialized).
    fn creo_theme(&self) -> CreoTheme;
    /// Return the active `CreoThemeId`.
    fn creo_theme_id(&self) -> CreoThemeId;
    /// Switch to one of the 8 built-in `CreoThemeId` presets and refresh windows.
    fn set_creo_theme_id(&mut self, id: CreoThemeId);
    /// Cycle to the next preset among the 8 Creo themes.
    fn cycle_creo_theme(&mut self) -> CreoThemeId;
    /// Resolve a `CreoThemeFamily` against the OS `WindowAppearance` (Dark/VibrantDark vs Light).
    fn sync_creo_theme_family(&mut self, family: CreoThemeFamily, window: &Window);
}

impl CreoAppThemeExt for App {
    fn init_creo_theme(&mut self) {
        if !self.has_global::<CreoThemeGlobal>() {
            self.set_global(CreoThemeGlobal::default());
        }
    }

    fn creo_theme(&self) -> CreoTheme {
        self.try_global::<CreoThemeGlobal>()
            .map_or(CreoTheme::MINT_DARK, |g| g.theme)
    }

    fn creo_theme_id(&self) -> CreoThemeId {
        self.try_global::<CreoThemeGlobal>()
            .map_or(CreoThemeId::MintDark, |g| g.theme_id)
    }

    fn set_creo_theme_id(&mut self, id: CreoThemeId) {
        self.set_global(CreoThemeGlobal {
            theme_id: id,
            theme: *id.theme(),
        });
        self.refresh_windows();
    }

    fn cycle_creo_theme(&mut self) -> CreoThemeId {
        let next = self.creo_theme_id().next();
        self.set_creo_theme_id(next);
        next
    }

    fn sync_creo_theme_family(&mut self, family: CreoThemeFamily, window: &Window) {
        let is_dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let resolved = family.resolve(is_dark);
        if let Some(id) = CreoThemeId::from_id(resolved.id) {
            self.set_creo_theme_id(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use creo_ui::tokens;

    #[test]
    fn rgba_conversion_preserves_alpha_and_channels() {
        let scrim = to_rgba(tokens::COLOR_SURFACE_SCRIM);
        assert!((scrim.a - 0.4).abs() < 0.01);
        assert_eq!(scrim.r, 0.0);

        let brand = to_rgba(CreoTheme::OLDSCHOOL_DARK.brand_primary);
        assert_eq!(brand.a, 1.0);
        assert!(brand.g > 0.0);
    }

    #[test]
    fn logical_px_matches_creo_tokens() {
        assert_eq!(logical_px(tokens::SPACING_M), px(18.0));
        assert_eq!(logical_px(tokens::LAYOUT_TARGET_TAP), px(44.0));
    }
}
