//! DTCG (`creo_ui`) → GPUI color, dimension, `CreoThemeGlobal`, and OS reduced-motion bridge.
//! `gpui::px` is logical px (GPUI multiplies `window.scale_factor()` internally — do not double-scale).

use std::sync::OnceLock;

use creo_ui::{CreoTheme, CreoThemeFamily, CreoThemeId, tokens::Rgb};
use gpui::{
    App, Font, FontFallbacks, Global, Hsla, Pixels, Rgba, SharedString, Styled, TextStyle, Window,
    WindowAppearance, font, px,
};

use crate::primitives::{
    input::bind_creo_input_keys, selectable_text::bind_creo_selectable_text_keys,
    textarea::bind_creo_textarea_keys,
};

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

#[inline]
#[must_use]
pub(crate) const fn resolve_reduced_motion(override_pref: Option<bool>, system_pref: bool) -> bool {
    match override_pref {
        Some(explicit) => explicit,
        None => system_pref,
    }
}

/// Query host OS reduced-motion setting (`NSWorkspace` on macOS, `!UISettings::AnimationsEnabled` on Windows).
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

/// Default GPUI system UI font family sentinel (`TextStyle::default().font_family`).
pub const GPUI_SYSTEM_UI_FONT_SENTINEL: &str = ".SystemUIFont";

/// Normalize an optional font family name: trims surrounding whitespace and maps empty / whitespace-only strings to `None`.
#[must_use]
pub fn normalize_font_family(family: Option<impl Into<SharedString>>) -> Option<SharedString> {
    let raw: SharedString = family?.into();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else if trimmed.len() == raw.len() {
        Some(raw)
    } else {
        Some(SharedString::from(trimmed.to_owned()))
    }
}

/// Target platform family used to construct deterministic UI & monospace `FontFallbacks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FontPlatform {
    MacOs,
    Windows,
    Other,
}

impl FontPlatform {
    /// Detect the compile-time target OS.
    #[inline]
    #[must_use]
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Other
        }
    }

    /// Platform default primary monospace font family when `mono_font_family` is `None`.
    #[inline]
    #[must_use]
    pub const fn default_mono_family(self) -> &'static str {
        match self {
            Self::MacOs => "Menlo",
            Self::Windows => "Consolas",
            Self::Other => "DejaVu Sans Mono",
        }
    }

    /// Platform monospace fallback chain (OS monospace + CJK + Symbol + Emoji).
    #[inline]
    #[must_use]
    pub const fn mono_fallback_names(self) -> &'static [&'static str] {
        match self {
            Self::MacOs => &[
                "Menlo",
                "SF Mono",
                "Hiragino Sans",
                "Apple Symbols",
                "Apple Color Emoji",
            ],
            Self::Windows => &[
                "Consolas",
                "Cascadia Mono",
                "Yu Gothic UI",
                "Segoe UI Symbol",
                "Segoe UI Emoji",
            ],
            Self::Other => &["DejaVu Sans Mono", "Noto Sans Mono CJK JP", "monospace"],
        }
    }

    /// Platform UI fallback chain (OS UI + CJK + Symbol + Emoji) protecting custom UI fonts from missing glyphs.
    #[inline]
    #[must_use]
    pub const fn ui_fallback_names(self) -> &'static [&'static str] {
        match self {
            Self::MacOs => &[
                ".SystemUIFont",
                "Hiragino Sans",
                "Apple Symbols",
                "Apple Color Emoji",
            ],
            Self::Windows => &[
                "Segoe UI",
                "Yu Gothic UI",
                "Segoe UI Symbol",
                "Segoe UI Emoji",
            ],
            Self::Other => &["Noto Sans CJK JP", "DejaVu Sans", "sans-serif"],
        }
    }

    /// Cached `gpui::FontFallbacks` for monospace text on `self`.
    #[must_use]
    pub fn mono_fallbacks(self) -> FontFallbacks {
        static MAC_MONO: OnceLock<FontFallbacks> = OnceLock::new();
        static WIN_MONO: OnceLock<FontFallbacks> = OnceLock::new();
        static OTHER_MONO: OnceLock<FontFallbacks> = OnceLock::new();

        let slot = match self {
            Self::MacOs => &MAC_MONO,
            Self::Windows => &WIN_MONO,
            Self::Other => &OTHER_MONO,
        };
        slot.get_or_init(|| {
            FontFallbacks::from_fonts(
                self.mono_fallback_names()
                    .iter()
                    .map(|&s| s.to_owned())
                    .collect(),
            )
        })
        .clone()
    }

    /// Cached `gpui::FontFallbacks` for UI text on `self`.
    #[must_use]
    pub fn ui_fallbacks(self) -> FontFallbacks {
        static MAC_UI: OnceLock<FontFallbacks> = OnceLock::new();
        static WIN_UI: OnceLock<FontFallbacks> = OnceLock::new();
        static OTHER_UI: OnceLock<FontFallbacks> = OnceLock::new();

        let slot = match self {
            Self::MacOs => &MAC_UI,
            Self::Windows => &WIN_UI,
            Self::Other => &OTHER_UI,
        };
        slot.get_or_init(|| {
            FontFallbacks::from_fonts(
                self.ui_fallback_names()
                    .iter()
                    .map(|&s| s.to_owned())
                    .collect(),
            )
        })
        .clone()
    }
}

/// Build a monospace `gpui::Font` for `platform`, normalizing `custom_mono` and attaching platform CJK/Symbol/Emoji fallbacks.
#[must_use]
pub fn build_mono_font_for_platform(
    custom_mono: Option<SharedString>,
    platform: FontPlatform,
) -> Font {
    let family = normalize_font_family(custom_mono)
        .unwrap_or_else(|| SharedString::new_static(platform.default_mono_family()));
    let mut resolved = font(family);
    resolved.fallbacks = Some(platform.mono_fallbacks());
    resolved
}

/// Resolve a `gpui::Font` from `style` and `global_ui_family`, preserving any explicit ancestor `.font_family(...)` override.
#[must_use]
pub fn resolve_ui_font_with_style(
    style: &TextStyle,
    global_ui_family: Option<SharedString>,
    platform: FontPlatform,
) -> Font {
    let mut resolved = style.font();
    let normalized_ui = normalize_font_family(global_ui_family);
    if resolved.family.as_ref() == GPUI_SYSTEM_UI_FONT_SENTINEL {
        if let Some(ui_fam) = normalized_ui {
            resolved.family = ui_fam;
            if resolved.fallbacks.is_none() {
                resolved.fallbacks = Some(platform.ui_fallbacks());
            }
        }
    } else if resolved.fallbacks.is_none()
        && let Some(ui_fam) = normalized_ui
        && resolved.family == ui_fam
    {
        resolved.fallbacks = Some(platform.ui_fallbacks());
    }
    resolved
}

/// Cascade `cx.creo_ui_font_family()` (+ OS UI fallbacks) onto `el` when no ancestor or local `font_family` has been set yet.
#[must_use]
pub fn apply_creo_ui_font<E: Styled>(mut el: E, window: &Window, cx: &App) -> E {
    if window.text_style().font_family.as_ref() == GPUI_SYSTEM_UI_FONT_SENTINEL
        && el.text_style().font_family.is_none()
        && let Some(ui_fam) = cx.creo_ui_font_family()
    {
        let ts = el.text_style();
        ts.font_family = Some(ui_fam);
        if ts.font_fallbacks.is_none() {
            ts.font_fallbacks = Some(FontPlatform::current().ui_fallbacks());
        }
    }
    el
}

/// Global theme, motion & font preference state stored in `gpui::App`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreoThemeGlobal {
    pub theme_id: CreoThemeId,
    pub theme: CreoTheme,
    pub reduced_motion_override: Option<bool>,
    /// Application-wide UI font family (`None` = OS system UI font `.SystemUIFont`).
    pub ui_font_family: Option<SharedString>,
    /// Application-wide monospace font family (`None` = OS standard monospace font).
    pub mono_font_family: Option<SharedString>,
}

impl Default for CreoThemeGlobal {
    fn default() -> Self {
        Self {
            theme_id: CreoThemeId::MintDark,
            theme: CreoTheme::MINT_DARK,
            reduced_motion_override: None,
            ui_font_family: None,
            mono_font_family: None,
        }
    }
}

/// Normalize `(ui_font, mono_font)` and mutate `global` only when either family actually changed.
///
/// Returns `true` when `global` changed (so callers should refresh windows), or `false` on idempotent no-op.
pub fn apply_font_families_to_global(
    global: &mut CreoThemeGlobal,
    ui_font: Option<SharedString>,
    mono_font: Option<SharedString>,
) -> bool {
    let next_ui = normalize_font_family(ui_font);
    let next_mono = normalize_font_family(mono_font);
    if global.ui_font_family == next_ui && global.mono_font_family == next_mono {
        return false;
    }
    global.ui_font_family = next_ui;
    global.mono_font_family = next_mono;
    true
}

impl Global for CreoThemeGlobal {}

/// Extension methods on `gpui::App` for Creo theme switching, global fonts, and OS reduced-motion sync.
pub trait CreoAppThemeExt {
    /// Bootstrap `CreoThemeGlobal`, sync OS reduced-motion, and bind `CreoInput` / `CreoSelectableText` / `CreoTextarea` keys.
    fn init_creo_ui(&mut self);
    /// Initialize `CreoThemeGlobal` (`mint-dark`) and sync OS reduced-motion if not yet set.
    fn init_creo_theme(&mut self);
    /// Query the OS reduced-motion preference (respecting any explicit app override) and apply to `App`.
    fn sync_system_reduced_motion(&mut self) -> bool;
    /// Return the effective reduced-motion preference (`reduced_motion_override` if set, otherwise `App::reduce_motion`).
    fn creo_reduced_motion(&self) -> bool;
    /// Set or clear an explicit app-level reduced-motion override (`None` = follow OS).
    fn set_creo_reduced_motion_override(&mut self, override_pref: Option<bool>) -> bool;
    /// Return the active `CreoTheme` (defaults to `CreoTheme::MINT_DARK` even if uninitialized).
    fn creo_theme(&self) -> CreoTheme;
    /// Return the active `CreoThemeId`.
    fn creo_theme_id(&self) -> CreoThemeId;
    /// Switch to one of the 8 built-in `CreoThemeId` presets and refresh windows.
    fn set_creo_theme_id(&mut self, id: CreoThemeId);
    /// Apply a runtime-derived custom `CreoTheme` (e.g. from ThemeDesigner) and refresh windows.
    fn set_creo_custom_theme(&mut self, theme: CreoTheme);
    /// Cycle to the next preset among the 8 Creo themes.
    fn cycle_creo_theme(&mut self) -> CreoThemeId;
    /// Resolve a `CreoThemeFamily` against the OS `WindowAppearance` (Dark/VibrantDark vs Light).
    fn sync_creo_theme_family(&mut self, family: CreoThemeFamily, window: &Window);
    /// Return the configured global UI font family (`None` = OS standard UI font).
    fn creo_ui_font_family(&self) -> Option<SharedString>;
    /// Return the configured global monospace font family (`None` = OS standard monospace font).
    fn creo_mono_font_family(&self) -> Option<SharedString>;
    /// Update global UI and monospace font families (normalizing blank strings to `None`), refreshing windows only when changed.
    fn set_creo_font_families(
        &mut self,
        ui_font: Option<SharedString>,
        mono_font: Option<SharedString>,
    );
    /// Resolve the active monospace `gpui::Font` with platform-standard monospace + CJK/Symbol/Emoji fallbacks.
    fn resolve_creo_mono_font(&self) -> Font;
    /// Resolve a UI `gpui::Font` from `style`, applying `creo_ui_font_family()` when `style` uses the default `.SystemUIFont`.
    fn resolve_creo_text_style_font(&self, style: &TextStyle) -> Font;
}

impl CreoAppThemeExt for App {
    fn init_creo_ui(&mut self) {
        self.init_creo_theme();
        bind_creo_input_keys(self);
        bind_creo_selectable_text_keys(self);
        bind_creo_textarea_keys(self);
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

    fn creo_reduced_motion(&self) -> bool {
        self.try_global::<CreoThemeGlobal>()
            .and_then(|g| g.reduced_motion_override)
            .unwrap_or_else(|| self.reduce_motion())
    }

    fn set_creo_reduced_motion_override(&mut self, override_pref: Option<bool>) -> bool {
        let mut current = self
            .try_global::<CreoThemeGlobal>()
            .cloned()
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
        let mut current = self
            .try_global::<CreoThemeGlobal>()
            .cloned()
            .unwrap_or_default();
        let preset = *id.theme();
        if current.theme_id == id && current.theme == preset && self.has_global::<CreoThemeGlobal>()
        {
            return;
        }
        current.theme_id = id;
        current.theme = preset;
        self.set_global(current);
        self.refresh_windows();
    }

    fn set_creo_custom_theme(&mut self, theme: CreoTheme) {
        let mut current = self
            .try_global::<CreoThemeGlobal>()
            .cloned()
            .unwrap_or_default();
        if current.theme == theme && self.has_global::<CreoThemeGlobal>() {
            return;
        }
        current.theme = theme;
        self.set_global(current);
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

    fn creo_ui_font_family(&self) -> Option<SharedString> {
        self.try_global::<CreoThemeGlobal>()
            .and_then(|g| g.ui_font_family.clone())
    }

    fn creo_mono_font_family(&self) -> Option<SharedString> {
        self.try_global::<CreoThemeGlobal>()
            .and_then(|g| g.mono_font_family.clone())
    }

    fn set_creo_font_families(
        &mut self,
        ui_font: Option<SharedString>,
        mono_font: Option<SharedString>,
    ) {
        let mut current = self
            .try_global::<CreoThemeGlobal>()
            .cloned()
            .unwrap_or_default();
        if apply_font_families_to_global(&mut current, ui_font, mono_font) {
            self.set_global(current);
            self.refresh_windows();
        }
    }

    fn resolve_creo_mono_font(&self) -> Font {
        build_mono_font_for_platform(self.creo_mono_font_family(), FontPlatform::current())
    }

    fn resolve_creo_text_style_font(&self, style: &TextStyle) -> Font {
        resolve_ui_font_with_style(style, self.creo_ui_font_family(), FontPlatform::current())
    }
}

/// Derive WCAG AA foreground (`>= 4.58:1` across all 8 themes) on a solid semantic/brand `fill`.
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

/// Derive WCAG AA (`>= 4.5:1`) brand-tinted text on `bg` across all 8 light/dark themes.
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
        0.2126 * channel_lum(color.r)
            + 0.7152 * channel_lum(color.g)
            + 0.0722 * channel_lum(color.b)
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

    #[test]
    fn font_family_normalization_and_global_update_guard_prevent_redundant_refreshes() {
        assert_eq!(normalize_font_family(None::<&str>), None);
        assert_eq!(normalize_font_family(Some("")), None);
        assert_eq!(normalize_font_family(Some("   \t\n ")), None);
        assert_eq!(
            normalize_font_family(Some("  UDEV Gothic 35NF  ")).as_deref(),
            Some("UDEV Gothic 35NF")
        );

        let mut global = CreoThemeGlobal::default();
        // Blank strings normalize to None, matching default -> no-op (false).
        assert!(!apply_font_families_to_global(
            &mut global,
            Some(SharedString::from("")),
            Some(SharedString::from("   ")),
        ));

        // Setting actual font names mutates state -> returns true.
        assert!(apply_font_families_to_global(
            &mut global,
            Some(SharedString::from("  Gen Interface JP ")),
            Some(SharedString::from("JetBrains Mono")),
        ));
        assert_eq!(global.ui_font_family.as_deref(), Some("Gen Interface JP"));
        assert_eq!(global.mono_font_family.as_deref(), Some("JetBrains Mono"));

        // Re-applying identical (or whitespace-padded identical) values is an idempotent no-op (false).
        assert!(!apply_font_families_to_global(
            &mut global,
            Some(SharedString::from("Gen Interface JP")),
            Some(SharedString::from("  JetBrains Mono  ")),
        ));

        // Resetting back to OS defaults with empty string / None mutates once -> true, then false.
        assert!(apply_font_families_to_global(
            &mut global,
            Some(SharedString::from("")),
            None,
        ));
        assert_eq!(global.ui_font_family, None);
        assert_eq!(global.mono_font_family, None);
        assert!(!apply_font_families_to_global(&mut global, None, None));
    }

    #[test]
    fn resolve_mono_and_ui_fonts_configure_platform_fallbacks_and_preserve_parent_overrides() {
        // Default monospace (None) across all 3 platforms:
        let mac_default = build_mono_font_for_platform(None, FontPlatform::MacOs);
        assert_eq!(mac_default.family.as_ref(), "Menlo");
        assert_eq!(
            mac_default.fallbacks.as_ref().unwrap().fallback_list(),
            &[
                "Menlo".to_string(),
                "SF Mono".to_string(),
                "Hiragino Sans".to_string(),
                "Apple Symbols".to_string(),
                "Apple Color Emoji".to_string(),
            ]
        );

        let win_default = build_mono_font_for_platform(Some("   ".into()), FontPlatform::Windows);
        assert_eq!(win_default.family.as_ref(), "Consolas");
        assert_eq!(
            win_default.fallbacks.as_ref().unwrap().fallback_list(),
            &[
                "Consolas".to_string(),
                "Cascadia Mono".to_string(),
                "Yu Gothic UI".to_string(),
                "Segoe UI Symbol".to_string(),
                "Segoe UI Emoji".to_string(),
            ]
        );

        let linux_custom = build_mono_font_for_platform(
            Some(SharedString::from("UDEV Gothic 35NF")),
            FontPlatform::Other,
        );
        assert_eq!(linux_custom.family.as_ref(), "UDEV Gothic 35NF");
        assert_eq!(
            linux_custom.fallbacks.as_ref().unwrap().fallback_list(),
            &[
                "DejaVu Sans Mono".to_string(),
                "Noto Sans Mono CJK JP".to_string(),
                "monospace".to_string(),
            ]
        );

        // UI font resolution with TextStyle:
        let default_style = TextStyle::default();
        assert_eq!(
            default_style.font_family.as_ref(),
            GPUI_SYSTEM_UI_FONT_SENTINEL
        );

        // Global UI None -> stays .SystemUIFont
        let os_ui = resolve_ui_font_with_style(&default_style, None, FontPlatform::MacOs);
        assert_eq!(os_ui.family.as_ref(), ".SystemUIFont");

        // Global UI Some -> replaces .SystemUIFont and attaches safe UI fallbacks
        let custom_ui = resolve_ui_font_with_style(
            &default_style,
            Some(SharedString::from("Hiragino Sans")),
            FontPlatform::MacOs,
        );
        assert_eq!(custom_ui.family.as_ref(), "Hiragino Sans");
        assert!(custom_ui.fallbacks.is_some());

        // Parent div().font_family("Georgia") override wins over global UI font!
        let parent_overridden = TextStyle {
            font_family: SharedString::from("Georgia"),
            ..Default::default()
        };
        let inherited = resolve_ui_font_with_style(
            &parent_overridden,
            Some(SharedString::from("Hiragino Sans")),
            FontPlatform::MacOs,
        );
        assert_eq!(inherited.family.as_ref(), "Georgia");
    }
}
