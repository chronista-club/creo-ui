//! DTCG SSOT (`creo_ui`) → GPUI color / dimension / Global theme & OS a11y bridge.
//!
//! - `creo_ui::tokens::Rgb` (u8 straight alpha) → `gpui::Rgba` / `gpui::Hsla`
//! - `creo_ui::tokens::*` (`f32` logical px) → `gpui::Pixels` (`gpui::px` is also logical px;
//!   GPUI scales by `window.scale_factor()` internally, so no double scaling is needed)
//! - `CreoThemeGlobal`: GPUI `Global` holding the active `CreoTheme` (8 presets, default `mint-dark`)
//! - `system_prefers_reduced_motion`: `#![forbid(unsafe_code)]`-safe macOS (`NSWorkspace`) &
//!   Windows (`UISettings::AnimationsEnabled` / `SPI_GETCLIENTAREAANIMATION`) query synced into
//!   `gpui::App::set_reduce_motion`.

use creo_ui::{CreoTheme, CreoThemeFamily, CreoThemeId, tokens::Rgb};
use gpui::{App, Global, Hsla, Pixels, Rgba, Window, WindowAppearance, px};

use crate::primitives::input::bind_creo_input_keys;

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

/// Pure calculation: resolve explicit app override vs OS reduced-motion preference.
#[inline]
#[must_use]
pub(crate) const fn resolve_reduced_motion(override_pref: Option<bool>, system_pref: bool) -> bool {
    match override_pref {
        Some(explicit) => explicit,
        None => system_pref,
    }
}

/// Query the host OS reduced-motion accessibility setting (`#![forbid(unsafe_code)]`-safe).
///
/// - **macOS**: `NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion`
/// - **Windows**: `!UISettings::new().AnimationsEnabled()` (reflects Win32 `SPI_GETCLIENTAREAANIMATION`)
#[must_use]
pub fn system_prefers_reduced_motion() -> bool {
    #[cfg(target_os = "macos")]
    {
        objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
    }
    #[cfg(target_os = "windows")]
    {
        windows::UI::ViewManagement::UISettings::new()
            .and_then(|settings| settings.AnimationsEnabled())
            .map(|animations_enabled| !animations_enabled)
            .unwrap_or(false)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        false
    }
}

/// Global theme & motion preference state stored in `gpui::App`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreoThemeGlobal {
    pub theme_id: CreoThemeId,
    pub theme: CreoTheme,
    pub reduced_motion_override: Option<bool>,
}

impl Default for CreoThemeGlobal {
    fn default() -> Self {
        Self {
            theme_id: CreoThemeId::MintDark,
            theme: CreoTheme::MINT_DARK,
            reduced_motion_override: None,
        }
    }
}

impl Global for CreoThemeGlobal {}

/// Extension methods on `gpui::App` for initializing Creo UI, switching 8 themes,
/// and syncing OS reduced-motion preferences.
pub trait CreoAppThemeExt {
    /// One-shot startup bootstrap: initializes `CreoThemeGlobal`, syncs OS reduced-motion
    /// into `App::set_reduce_motion`, and registers `CreoInput` keyboard shortcuts.
    fn init_creo_ui(&mut self);
    /// Initialize `CreoThemeGlobal` (`mint-dark`) and sync OS reduced-motion if not yet set.
    fn init_creo_theme(&mut self);
    /// Query the OS reduced-motion preference (respecting any explicit app override) and apply to `App`.
    fn sync_system_reduced_motion(&mut self) -> bool;
    /// Set or clear an explicit app-level reduced-motion override (`None` = follow OS).
    fn set_creo_reduced_motion_override(&mut self, override_pref: Option<bool>) -> bool;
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
    fn init_creo_ui(&mut self) {
        self.init_creo_theme();
        bind_creo_input_keys(self);
    }

    fn init_creo_theme(&mut self) {
        if !self.has_global::<CreoThemeGlobal>() {
            self.set_global(CreoThemeGlobal::default());
        }
        self.sync_system_reduced_motion();
    }

    fn sync_system_reduced_motion(&mut self) -> bool {
        let override_pref = self
            .try_global::<CreoThemeGlobal>()
            .and_then(|g| g.reduced_motion_override);
        let effective = resolve_reduced_motion(override_pref, system_prefers_reduced_motion());
        self.set_reduce_motion(effective);
        effective
    }

    fn set_creo_reduced_motion_override(&mut self, override_pref: Option<bool>) -> bool {
        let mut current = self
            .try_global::<CreoThemeGlobal>()
            .copied()
            .unwrap_or_default();
        current.reduced_motion_override = override_pref;
        self.set_global(current);
        let effective = self.sync_system_reduced_motion();
        self.refresh_windows();
        effective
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
        let override_pref = self
            .try_global::<CreoThemeGlobal>()
            .and_then(|g| g.reduced_motion_override);
        self.set_global(CreoThemeGlobal {
            theme_id: id,
            theme: *id.theme(),
            reduced_motion_override: override_pref,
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

/// Derive WCAG AA high-contrast foreground (`Rgba`) on top of a solid semantic/brand fill (`Rgb`).
///
/// Mirrors Web `_elevation.css` `--on-fill-*`: compares WCAG 2.1 contrast ratio against pure dark
/// and pure white ink, mathematically guaranteeing `>= 4.58:1` across all 8 themes (including
/// high-luminance `mint-light` and `sora-light` fills).
#[must_use]
pub fn on_solid_fill(fill: Rgb) -> Rgba {
    let bg = to_rgba(fill);
    let dark_ink = Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let light_ink = Rgba {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    if wcag_contrast_ratio(dark_ink, bg) >= wcag_contrast_ratio(light_ink, bg) {
        dark_ink
    } else {
        light_ink
    }
}

/// Derive WCAG AA readable brand text (`Rgba`) on top of `bg` (`surface_surface` / `brand_primary_subtle`).
///
/// Mirrors Web `_elevation.css` `--text-brand-readable` (50/50 blend of `brand_primary` and
/// `text_primary`), stepping further toward `text_primary` if needed so contrast against `bg`
/// is always `>= 4.5:1` across all 8 light & dark themes.
#[must_use]
pub fn readable_brand_text(theme: &CreoTheme, bg: Rgb) -> Rgba {
    let brand = to_rgba(theme.brand_primary);
    let text = to_rgba(theme.text_primary);
    let bg_rgba = to_rgba(bg);

    for step in [0.50_f32, 0.65, 0.80, 1.0] {
        let candidate = Rgba {
            r: brand.r * (1.0 - step) + text.r * step,
            g: brand.g * (1.0 - step) + text.g * step,
            b: brand.b * (1.0 - step) + text.b * step,
            a: 1.0,
        };
        if wcag_contrast_ratio(candidate, bg_rgba) >= 4.5 {
            return candidate;
        }
    }
    on_solid_fill(bg)
}

/// Compute WCAG 2.1 contrast ratio (`1.0..=21.0`) between two `Rgba` opaque colors.
#[must_use]
pub(crate) fn wcag_contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    fn channel_lum(c: f32) -> f32 {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    let lum = |color: Rgba| {
        0.2126 * channel_lum(color.r) + 0.7152 * channel_lum(color.g) + 0.0722 * channel_lum(color.b)
    };
    let la = lum(a);
    let lb = lum(b);
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use creo_ui::tokens;

    #[test]
    fn all_eight_themes_meet_wcag_aa_contrast_for_controls() {
        for theme in &CreoTheme::ALL {
            let primary_fg = on_solid_fill(theme.brand_primary);
            let primary_ratio = wcag_contrast_ratio(primary_fg, to_rgba(theme.brand_primary));
            assert!(
                primary_ratio >= 4.5,
                "theme {} primary button contrast {:.2} < 4.5",
                theme.id,
                primary_ratio
            );

            let danger_fg = on_solid_fill(theme.semantic_error);
            let danger_ratio = wcag_contrast_ratio(danger_fg, to_rgba(theme.semantic_error));
            assert!(
                danger_ratio >= 4.5,
                "theme {} danger button contrast {:.2} < 4.5",
                theme.id,
                danger_ratio
            );

            let pill_brand_fg = readable_brand_text(theme, theme.brand_primary_subtle);
            let pill_ratio =
                wcag_contrast_ratio(pill_brand_fg, to_rgba(theme.brand_primary_subtle));
            assert!(
                pill_ratio >= 4.5,
                "theme {} brand pill/selected button contrast {:.2} < 4.5",
                theme.id,
                pill_ratio
            );

            let seg_fg = readable_brand_text(theme, theme.surface_surface);
            let seg_ratio = wcag_contrast_ratio(seg_fg, to_rgba(theme.surface_surface));
            assert!(
                seg_ratio >= 4.5,
                "theme {} segmented active text contrast {:.2} < 4.5",
                theme.id,
                seg_ratio
            );
        }
    }

    #[test]
    fn reduced_motion_resolution_respects_override_then_system_setting() {
        assert!(resolve_reduced_motion(None, true));
        assert!(!resolve_reduced_motion(None, false));
        assert!(resolve_reduced_motion(Some(true), false));
        assert!(!resolve_reduced_motion(Some(false), true));
        // Smoke-check OS query does not panic on host platform
        let _ = system_prefers_reduced_motion();
    }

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
