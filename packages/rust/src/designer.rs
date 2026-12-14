//! Pure OKLCH ThemeDesigner derivation core (zero external dependencies).
//!
//! Derives all 43 color slots + `gradient.hero` of a `creo-ui` theme from an
//! 8-parameter [`ThemeSeed`] plus optional per-slot [`SlotOverrides`], with
//! WCAG 2.1 contrast auditing, [`CreoTheme`] materialization, CSS variable maps,
//! and W3C DTCG JSON serialization matching `tokens/color/themes/*.json`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::themes::CreoTheme;
use crate::tokens::Rgb;

/// Perceptually uniform OKLCH color with alpha in `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    /// Lightness (`0.0..=1.0`).
    pub l: f64,
    /// Chroma (`>= 0.0`, typically `0.0..=0.35`).
    pub c: f64,
    /// Hue angle in degrees (`0.0..360.0`).
    pub h: f64,
    /// Alpha (`0.0..=1.0`).
    pub a: f64,
}

impl Oklch {
    #[must_use]
    pub fn new(l: f64, c: f64, h: f64) -> Self {
        Self::with_alpha(l, c, h, 1.0)
    }

    #[must_use]
    pub fn with_alpha(l: f64, c: f64, h: f64, a: f64) -> Self {
        Self {
            l: if l.is_finite() { l.clamp(0.0, 1.0) } else { 0.0 },
            c: if c.is_finite() { c.max(0.0) } else { 0.0 },
            h: normalize_hue(h),
            a: if a.is_finite() { a.clamp(0.0, 1.0) } else { 1.0 },
        }
    }

    /// Parse `"oklch(L C H [/ A])"` into [`Oklch`].
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        let trimmed = input.trim();
        let inner = trimmed
            .strip_prefix("oklch(")
            .or_else(|| trimmed.strip_prefix("OKLCH("))?
            .strip_suffix(')')?
            .trim();
        let (lch_part, alpha_part) = match inner.split_once('/') {
            Some((left, right)) => (left.trim(), Some(right.trim())),
            None => (inner, None),
        };
        let mut parts = lch_part.split_whitespace();
        let l: f64 = parts.next()?.parse().ok()?;
        let c: f64 = parts.next()?.parse().ok()?;
        let h: f64 = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        let a = match alpha_part {
            Some(s) => s.parse::<f64>().ok()?,
            None => 1.0,
        };
        if !l.is_finite() || !c.is_finite() || !h.is_finite() || !a.is_finite() {
            return None;
        }
        Some(Self::with_alpha(l, c, h, a))
    }

    /// Format as CSS / DTCG `"oklch(L C H)"` or `"oklch(L C H / A)"`.
    #[must_use]
    pub fn to_css_string(self) -> String {
        let l = fmt_num(self.l, 3);
        let c = fmt_num(self.c, 3);
        let h = fmt_num(normalize_hue(self.h), 1);
        if self.a < 0.9995 {
            let a = fmt_num(self.a, 3);
            format!("oklch({l} {c} {h} / {a})")
        } else {
            format!("oklch({l} {c} {h})")
        }
    }

    /// Convert OKLCH → Oklab → Linear sRGB → gamma-encoded sRGB [`Rgb`].
    ///
    /// Matches `transforms/color-utils.js` (`oklchToOklab` / `oklabToLinearSrgb` / `linearToSrgb`).
    #[must_use]
    pub fn to_rgb(self) -> Rgb {
        let h_rad = self.h.to_radians();
        let a_ = self.c * h_rad.cos();
        let b_ = self.c * h_rad.sin();

        let l_ = self.l + 0.396_337_777_4 * a_ + 0.215_803_757_3 * b_;
        let m_ = self.l - 0.105_561_345_8 * a_ - 0.063_854_172_8 * b_;
        let s_ = self.l - 0.089_484_177_5 * a_ - 1.291_485_548 * b_;

        let l = l_ * l_ * l_;
        let m = m_ * m_ * m_;
        let s = s_ * s_ * s_;

        let lr = 4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s;
        let lg = -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s;
        let lb = -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s;

        let r = to_byte(linear_to_srgb(lr));
        let g = to_byte(linear_to_srgb(lg));
        let b = to_byte(linear_to_srgb(lb));
        let a = to_byte(self.a);

        Rgb::with_alpha(r, g, b, a)
    }

    /// Format as `"#rrggbb"` (or `"#rrggbbaa"` when `a < 1.0`).
    #[must_use]
    pub fn to_hex(self) -> String {
        let rgb = self.to_rgb();
        if rgb.a < 255 {
            format!("#{:02x}{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b, rgb.a)
        } else {
            format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b)
        }
    }

    /// Shortest-path hue interpolation in OKLCH space (`t` clamped to `0.0..=1.0`).
    #[must_use]
    pub fn mix(self, other: Self, t: f64) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mut h1 = normalize_hue(self.h);
        let mut h2 = normalize_hue(other.h);
        let diff = h2 - h1;
        if diff > 180.0 {
            h1 += 360.0;
        } else if diff < -180.0 {
            h2 += 360.0;
        }
        Self::with_alpha(
            self.l + (other.l - self.l) * t,
            self.c + (other.c - self.c) * t,
            h1 + (h2 - h1) * t,
            self.a + (other.a - self.a) * t,
        )
    }
}

#[must_use]
pub fn normalize_hue(h: f64) -> f64 {
    if !h.is_finite() {
        return 0.0;
    }
    let rem = h.rem_euclid(360.0);
    if (rem - 360.0).abs() < 1e-9 || rem.abs() < 1e-9 {
        0.0
    } else {
        rem
    }
}

fn linear_to_srgb(x: f64) -> f64 {
    let clamped = x.clamp(0.0, 1.0);
    if clamped <= 0.003_130_8 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    }
}

fn to_byte(x: f64) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn fmt_num(v: f64, decimals: usize) -> String {
    if !v.is_finite() {
        return "0".to_string();
    }
    let rounded = if v.abs() < 1e-9 { 0.0 } else { v };
    let s = format!("{rounded:.decimals$}");
    if s.contains('.') {
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" || trimmed.is_empty() {
            "0".to_string()
        } else {
            trimmed.to_string()
        }
    } else {
        s
    }
}

/// WCAG 2.1 §1.4.3 relative luminance (`0.0..=1.0`).
#[must_use]
pub fn relative_luminance(rgb: Rgb) -> f64 {
    let lin = |ch: u8| {
        let x = f64::from(ch) / 255.0;
        if x <= 0.039_28 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb.r) + 0.7152 * lin(rgb.g) + 0.0722 * lin(rgb.b)
}

/// WCAG 2.1 contrast ratio (`1.0..=21.0`).
#[must_use]
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let bright = la.max(lb);
    let dark = la.min(lb);
    (bright + 0.05) / (dark + 0.05)
}

/// WCAG 2.1 conformance tier for a contrast ratio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WcagLevel {
    Aaa,
    Aa,
    AaLarge,
    Fail,
}

impl WcagLevel {
    #[must_use]
    pub fn from_ratio(ratio: f64) -> Self {
        if ratio >= 7.0 {
            Self::Aaa
        } else if ratio >= 4.5 {
            Self::Aa
        } else if ratio >= 3.0 {
            Self::AaLarge
        } else {
            Self::Fail
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Aaa => "AAA",
            Self::Aa => "AA",
            Self::AaLarge => "AA-L",
            Self::Fail => "FAIL",
        }
    }
}

/// Light or Dark variant of a theme family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// Category grouping for the 43 OKLCH color slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThemeSlotCategory {
    Brand,
    Semantic,
    Surface,
    Text,
    Shadow,
    FocusRing,
}

impl ThemeSlotCategory {
    pub const ALL: [Self; 6] = [
        Self::Brand,
        Self::Surface,
        Self::Text,
        Self::Semantic,
        Self::FocusRing,
        Self::Shadow,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Brand => "Brand",
            Self::Semantic => "Semantic",
            Self::Surface => "Surface",
            Self::Text => "Text",
            Self::Shadow => "Shadow",
            Self::FocusRing => "Focus Ring",
        }
    }

    #[must_use]
    pub const fn json_group(self) -> &'static str {
        match self {
            Self::Brand => "brand",
            Self::Semantic => "semantic",
            Self::Surface => "surface",
            Self::Text => "text",
            Self::Shadow => "shadow",
            Self::FocusRing => "focus-ring",
        }
    }
}

/// All 43 color slots matching `CreoTheme` and `tokens/color/themes/*.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(usize)]
pub enum ThemeSlot {
    BrandPrimary = 0,
    BrandPrimaryHover = 1,
    BrandPrimaryActive = 2,
    BrandPrimarySubtle = 3,
    BrandSecondary = 4,
    BrandSecondaryHover = 5,
    BrandSecondaryActive = 6,
    BrandSecondarySubtle = 7,
    SemanticSuccess = 8,
    SemanticSuccessHover = 9,
    SemanticSuccessActive = 10,
    SemanticSuccessSubtle = 11,
    SemanticSuccessText = 12,
    SemanticWarning = 13,
    SemanticWarningHover = 14,
    SemanticWarningActive = 15,
    SemanticWarningSubtle = 16,
    SemanticWarningText = 17,
    SemanticError = 18,
    SemanticErrorHover = 19,
    SemanticErrorActive = 20,
    SemanticErrorSubtle = 21,
    SemanticErrorText = 22,
    SemanticInfo = 23,
    SemanticInfoHover = 24,
    SemanticInfoActive = 25,
    SemanticInfoSubtle = 26,
    SemanticInfoText = 27,
    SurfaceBgBase = 28,
    SurfaceBgSubtle = 29,
    SurfaceBgEmphasis = 30,
    SurfaceSurface = 31,
    SurfaceBorder = 32,
    SurfaceBorderSubtle = 33,
    TextPrimary = 34,
    TextSecondary = 35,
    TextTertiary = 36,
    TextDisabled = 37,
    TextInverse = 38,
    ShadowBase = 39,
    ShadowStrong = 40,
    FocusRingColor = 41,
    FocusRingHalo = 42,
}

impl ThemeSlot {
    pub const COUNT: usize = 43;

    pub const ALL: [Self; Self::COUNT] = [
        Self::BrandPrimary,
        Self::BrandPrimaryHover,
        Self::BrandPrimaryActive,
        Self::BrandPrimarySubtle,
        Self::BrandSecondary,
        Self::BrandSecondaryHover,
        Self::BrandSecondaryActive,
        Self::BrandSecondarySubtle,
        Self::SemanticSuccess,
        Self::SemanticSuccessHover,
        Self::SemanticSuccessActive,
        Self::SemanticSuccessSubtle,
        Self::SemanticSuccessText,
        Self::SemanticWarning,
        Self::SemanticWarningHover,
        Self::SemanticWarningActive,
        Self::SemanticWarningSubtle,
        Self::SemanticWarningText,
        Self::SemanticError,
        Self::SemanticErrorHover,
        Self::SemanticErrorActive,
        Self::SemanticErrorSubtle,
        Self::SemanticErrorText,
        Self::SemanticInfo,
        Self::SemanticInfoHover,
        Self::SemanticInfoActive,
        Self::SemanticInfoSubtle,
        Self::SemanticInfoText,
        Self::SurfaceBgBase,
        Self::SurfaceBgSubtle,
        Self::SurfaceBgEmphasis,
        Self::SurfaceSurface,
        Self::SurfaceBorder,
        Self::SurfaceBorderSubtle,
        Self::TextPrimary,
        Self::TextSecondary,
        Self::TextTertiary,
        Self::TextDisabled,
        Self::TextInverse,
        Self::ShadowBase,
        Self::ShadowStrong,
        Self::FocusRingColor,
        Self::FocusRingHalo,
    ];

    #[must_use]
    pub const fn index(self) -> usize {
        self as usize
    }

    #[must_use]
    pub const fn category(self) -> ThemeSlotCategory {
        match self {
            Self::BrandPrimary
            | Self::BrandPrimaryHover
            | Self::BrandPrimaryActive
            | Self::BrandPrimarySubtle
            | Self::BrandSecondary
            | Self::BrandSecondaryHover
            | Self::BrandSecondaryActive
            | Self::BrandSecondarySubtle => ThemeSlotCategory::Brand,
            Self::SemanticSuccess
            | Self::SemanticSuccessHover
            | Self::SemanticSuccessActive
            | Self::SemanticSuccessSubtle
            | Self::SemanticSuccessText
            | Self::SemanticWarning
            | Self::SemanticWarningHover
            | Self::SemanticWarningActive
            | Self::SemanticWarningSubtle
            | Self::SemanticWarningText
            | Self::SemanticError
            | Self::SemanticErrorHover
            | Self::SemanticErrorActive
            | Self::SemanticErrorSubtle
            | Self::SemanticErrorText
            | Self::SemanticInfo
            | Self::SemanticInfoHover
            | Self::SemanticInfoActive
            | Self::SemanticInfoSubtle
            | Self::SemanticInfoText => ThemeSlotCategory::Semantic,
            Self::SurfaceBgBase
            | Self::SurfaceBgSubtle
            | Self::SurfaceBgEmphasis
            | Self::SurfaceSurface
            | Self::SurfaceBorder
            | Self::SurfaceBorderSubtle => ThemeSlotCategory::Surface,
            Self::TextPrimary
            | Self::TextSecondary
            | Self::TextTertiary
            | Self::TextDisabled
            | Self::TextInverse => ThemeSlotCategory::Text,
            Self::ShadowBase | Self::ShadowStrong => ThemeSlotCategory::Shadow,
            Self::FocusRingColor | Self::FocusRingHalo => ThemeSlotCategory::FocusRing,
        }
    }

    #[must_use]
    pub const fn json_key(self) -> &'static str {
        match self {
            Self::BrandPrimary => "primary",
            Self::BrandPrimaryHover => "primary-hover",
            Self::BrandPrimaryActive => "primary-active",
            Self::BrandPrimarySubtle => "primary-subtle",
            Self::BrandSecondary => "secondary",
            Self::BrandSecondaryHover => "secondary-hover",
            Self::BrandSecondaryActive => "secondary-active",
            Self::BrandSecondarySubtle => "secondary-subtle",
            Self::SemanticSuccess => "success",
            Self::SemanticSuccessHover => "success-hover",
            Self::SemanticSuccessActive => "success-active",
            Self::SemanticSuccessSubtle => "success-subtle",
            Self::SemanticSuccessText => "success-text",
            Self::SemanticWarning => "warning",
            Self::SemanticWarningHover => "warning-hover",
            Self::SemanticWarningActive => "warning-active",
            Self::SemanticWarningSubtle => "warning-subtle",
            Self::SemanticWarningText => "warning-text",
            Self::SemanticError => "error",
            Self::SemanticErrorHover => "error-hover",
            Self::SemanticErrorActive => "error-active",
            Self::SemanticErrorSubtle => "error-subtle",
            Self::SemanticErrorText => "error-text",
            Self::SemanticInfo => "info",
            Self::SemanticInfoHover => "info-hover",
            Self::SemanticInfoActive => "info-active",
            Self::SemanticInfoSubtle => "info-subtle",
            Self::SemanticInfoText => "info-text",
            Self::SurfaceBgBase => "bg-base",
            Self::SurfaceBgSubtle => "bg-subtle",
            Self::SurfaceBgEmphasis => "bg-emphasis",
            Self::SurfaceSurface => "surface",
            Self::SurfaceBorder => "border",
            Self::SurfaceBorderSubtle => "border-subtle",
            Self::TextPrimary => "primary",
            Self::TextSecondary => "secondary",
            Self::TextTertiary => "tertiary",
            Self::TextDisabled => "disabled",
            Self::TextInverse => "inverse",
            Self::ShadowBase => "base",
            Self::ShadowStrong => "strong",
            Self::FocusRingColor => "color",
            Self::FocusRingHalo => "halo",
        }
    }

    #[must_use]
    pub const fn css_var(self) -> &'static str {
        match self {
            Self::BrandPrimary => "--color-brand-primary",
            Self::BrandPrimaryHover => "--color-brand-primary-hover",
            Self::BrandPrimaryActive => "--color-brand-primary-active",
            Self::BrandPrimarySubtle => "--color-brand-primary-subtle",
            Self::BrandSecondary => "--color-brand-secondary",
            Self::BrandSecondaryHover => "--color-brand-secondary-hover",
            Self::BrandSecondaryActive => "--color-brand-secondary-active",
            Self::BrandSecondarySubtle => "--color-brand-secondary-subtle",
            Self::SemanticSuccess => "--color-semantic-success",
            Self::SemanticSuccessHover => "--color-semantic-success-hover",
            Self::SemanticSuccessActive => "--color-semantic-success-active",
            Self::SemanticSuccessSubtle => "--color-semantic-success-subtle",
            Self::SemanticSuccessText => "--color-semantic-success-text",
            Self::SemanticWarning => "--color-semantic-warning",
            Self::SemanticWarningHover => "--color-semantic-warning-hover",
            Self::SemanticWarningActive => "--color-semantic-warning-active",
            Self::SemanticWarningSubtle => "--color-semantic-warning-subtle",
            Self::SemanticWarningText => "--color-semantic-warning-text",
            Self::SemanticError => "--color-semantic-error",
            Self::SemanticErrorHover => "--color-semantic-error-hover",
            Self::SemanticErrorActive => "--color-semantic-error-active",
            Self::SemanticErrorSubtle => "--color-semantic-error-subtle",
            Self::SemanticErrorText => "--color-semantic-error-text",
            Self::SemanticInfo => "--color-semantic-info",
            Self::SemanticInfoHover => "--color-semantic-info-hover",
            Self::SemanticInfoActive => "--color-semantic-info-active",
            Self::SemanticInfoSubtle => "--color-semantic-info-subtle",
            Self::SemanticInfoText => "--color-semantic-info-text",
            Self::SurfaceBgBase => "--color-surface-bg-base",
            Self::SurfaceBgSubtle => "--color-surface-bg-subtle",
            Self::SurfaceBgEmphasis => "--color-surface-bg-emphasis",
            Self::SurfaceSurface => "--color-surface-surface",
            Self::SurfaceBorder => "--color-surface-border",
            Self::SurfaceBorderSubtle => "--color-surface-border-subtle",
            Self::TextPrimary => "--color-text-primary",
            Self::TextSecondary => "--color-text-secondary",
            Self::TextTertiary => "--color-text-tertiary",
            Self::TextDisabled => "--color-text-disabled",
            Self::TextInverse => "--color-text-inverse",
            Self::ShadowBase => "--color-shadow-base",
            Self::ShadowStrong => "--color-shadow-strong",
            Self::FocusRingColor => "--color-focus-ring-color",
            Self::FocusRingHalo => "--color-focus-ring-halo",
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::BrandPrimary => "Brand primary (base)",
            Self::BrandPrimaryHover => "Brand primary — hover",
            Self::BrandPrimaryActive => "Brand primary — active / pressed",
            Self::BrandPrimarySubtle => "Brand primary — subtle tint surface",
            Self::BrandSecondary => "Brand secondary (base)",
            Self::BrandSecondaryHover => "Brand secondary — hover",
            Self::BrandSecondaryActive => "Brand secondary — active / pressed",
            Self::BrandSecondarySubtle => "Brand secondary — subtle tint surface",
            Self::SemanticSuccess => "Semantic success (base)",
            Self::SemanticSuccessHover => "Semantic success — hover",
            Self::SemanticSuccessActive => "Semantic success — active",
            Self::SemanticSuccessSubtle => "Semantic success — subtle surface",
            Self::SemanticSuccessText => "Semantic success — text on tinted bg",
            Self::SemanticWarning => "Semantic warning (base)",
            Self::SemanticWarningHover => "Semantic warning — hover",
            Self::SemanticWarningActive => "Semantic warning — active",
            Self::SemanticWarningSubtle => "Semantic warning — subtle surface",
            Self::SemanticWarningText => "Semantic warning — text on tinted bg",
            Self::SemanticError => "Semantic error (base)",
            Self::SemanticErrorHover => "Semantic error — hover",
            Self::SemanticErrorActive => "Semantic error — active",
            Self::SemanticErrorSubtle => "Semantic error — subtle surface",
            Self::SemanticErrorText => "Semantic error — text on tinted bg",
            Self::SemanticInfo => "Semantic info (base)",
            Self::SemanticInfoHover => "Semantic info — hover",
            Self::SemanticInfoActive => "Semantic info — active",
            Self::SemanticInfoSubtle => "Semantic info — subtle surface",
            Self::SemanticInfoText => "Semantic info — text on tinted bg",
            Self::SurfaceBgBase => "Root background — page canvas",
            Self::SurfaceBgSubtle => "Subtle background — panels, sections",
            Self::SurfaceBgEmphasis => "Emphasized background — highlighted regions",
            Self::SurfaceSurface => "Card / modal / elevated container surface",
            Self::SurfaceBorder => "Default border / divider",
            Self::SurfaceBorderSubtle => "Subtle border — quiet separators",
            Self::TextPrimary => "Primary foreground text",
            Self::TextSecondary => "Secondary text — supporting copy",
            Self::TextTertiary => "Tertiary text — captions, hints",
            Self::TextDisabled => "Disabled text",
            Self::TextInverse => "Inverse text — on dark surfaces",
            Self::ShadowBase => "Shadow tint — default",
            Self::ShadowStrong => "Shadow tint — strong",
            Self::FocusRingColor => "Focus ring color — outer 2px solid ring",
            Self::FocusRingHalo => "Focus halo — inner 4px subtle bg tint",
        }
    }

    #[must_use]
    pub const fn has_alpha(self) -> bool {
        matches!(self, Self::ShadowBase | Self::ShadowStrong | Self::FocusRingHalo)
    }
}

/// 8-knob Seed parameters for deriving a complete `creo-ui` theme family.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeSeed {
    /// Knob 1: Brand primary hue (`0.0..=360.0`).
    pub primary_hue: f64,
    /// Knob 2: Brand primary chroma (`0.02..=0.24`).
    pub primary_chroma: f64,
    /// Knob 3: Brand secondary hue (`0.0..=360.0`).
    pub secondary_hue: f64,
    /// Knob 4: Brand secondary chroma (`0.02..=0.24`).
    pub secondary_chroma: f64,
    /// Knob 5: Neutral surface/text hue (`0.0..=360.0`).
    pub neutral_hue: f64,
    /// Knob 6: Neutral surface tint chroma (`0.0..=0.05`).
    pub neutral_chroma: f64,
    /// Knob 7: Contrast factor (`0.75..=1.25`, `1.0` = baseline).
    pub contrast: f64,
    /// Knob 8: Surface depth / elevation spread (`0.75..=1.25`, `1.0` = baseline).
    pub surface_depth: f64,
    /// Active preview variant (`Dark` or `Light`).
    pub mode: ThemeMode,
}

/// Metadata for each of the 8 Seed parameters (for ROTO knobs & sliders).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeedParamSpec {
    pub index: usize,
    pub id: &'static str,
    pub label: &'static str,
    pub short: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub unit: &'static str,
}

impl ThemeSeed {
    pub const PARAM_COUNT: usize = 8;

    pub const PARAMS: [SeedParamSpec; Self::PARAM_COUNT] = [
        SeedParamSpec {
            index: 0,
            id: "primary_hue",
            label: "Primary Hue",
            short: "PRI H",
            min: 0.0,
            max: 360.0,
            step: 1.0,
            unit: "°",
        },
        SeedParamSpec {
            index: 1,
            id: "primary_chroma",
            label: "Primary Chroma",
            short: "PRI C",
            min: 0.02,
            max: 0.24,
            step: 0.005,
            unit: "",
        },
        SeedParamSpec {
            index: 2,
            id: "secondary_hue",
            label: "Secondary Hue",
            short: "SEC H",
            min: 0.0,
            max: 360.0,
            step: 1.0,
            unit: "°",
        },
        SeedParamSpec {
            index: 3,
            id: "secondary_chroma",
            label: "Secondary Chroma",
            short: "SEC C",
            min: 0.02,
            max: 0.24,
            step: 0.005,
            unit: "",
        },
        SeedParamSpec {
            index: 4,
            id: "neutral_hue",
            label: "Neutral Hue",
            short: "NEU H",
            min: 0.0,
            max: 360.0,
            step: 1.0,
            unit: "°",
        },
        SeedParamSpec {
            index: 5,
            id: "neutral_chroma",
            label: "Neutral Tint",
            short: "NEU C",
            min: 0.0,
            max: 0.05,
            step: 0.002,
            unit: "",
        },
        SeedParamSpec {
            index: 6,
            id: "contrast",
            label: "Contrast",
            short: "CNTRST",
            min: 0.75,
            max: 1.25,
            step: 0.02,
            unit: "x",
        },
        SeedParamSpec {
            index: 7,
            id: "surface_depth",
            label: "Surface Depth",
            short: "DEPTH",
            min: 0.75,
            max: 1.25,
            step: 0.02,
            unit: "x",
        },
    ];

    /// Creo (Mint) family starting seed.
    #[must_use]
    pub const fn mint(mode: ThemeMode) -> Self {
        Self {
            primary_hue: 160.0,
            primary_chroma: 0.12,
            secondary_hue: 300.0,
            secondary_chroma: 0.12,
            neutral_hue: 260.0,
            neutral_chroma: 0.02,
            contrast: 1.0,
            surface_depth: 1.0,
            mode,
        }
    }

    /// Sora (Sky Blue) family starting seed.
    #[must_use]
    pub const fn sora(mode: ThemeMode) -> Self {
        Self {
            primary_hue: 230.0,
            primary_chroma: 0.14,
            secondary_hue: 195.0,
            secondary_chroma: 0.11,
            neutral_hue: 240.0,
            neutral_chroma: 0.02,
            contrast: 1.0,
            surface_depth: 1.0,
            mode,
        }
    }

    /// Contrast / Paradox family starting seed.
    #[must_use]
    pub const fn contrast(mode: ThemeMode) -> Self {
        Self {
            primary_hue: 270.0,
            primary_chroma: 0.17,
            secondary_hue: 335.0,
            secondary_chroma: 0.16,
            neutral_hue: 270.0,
            neutral_chroma: 0.025,
            contrast: 1.08,
            surface_depth: 1.05,
            mode,
        }
    }

    /// Old School (Retro Teal + Orange) family starting seed.
    #[must_use]
    pub const fn oldschool(mode: ThemeMode) -> Self {
        Self {
            primary_hue: 145.0,
            primary_chroma: 0.11,
            secondary_hue: 55.0,
            secondary_chroma: 0.14,
            neutral_hue: 80.0,
            neutral_chroma: 0.02,
            contrast: 0.96,
            surface_depth: 1.0,
            mode,
        }
    }

    /// Get the value of Seed parameter `index` (`0..8`).
    #[must_use]
    pub fn param(&self, index: usize) -> f64 {
        match index {
            0 => self.primary_hue,
            1 => self.primary_chroma,
            2 => self.secondary_hue,
            3 => self.secondary_chroma,
            4 => self.neutral_hue,
            5 => self.neutral_chroma,
            6 => self.contrast,
            7 => self.surface_depth,
            _ => 0.0,
        }
    }

    /// Set Seed parameter `index` (`0..8`), clamped to its [`SeedParamSpec`] range.
    pub fn set_param(&mut self, index: usize, value: f64) {
        if !value.is_finite() || index >= Self::PARAM_COUNT {
            return;
        }
        let spec = Self::PARAMS[index];
        let v = value.clamp(spec.min, spec.max);
        match index {
            0 => self.primary_hue = normalize_hue(v),
            1 => self.primary_chroma = v,
            2 => self.secondary_hue = normalize_hue(v),
            3 => self.secondary_chroma = v,
            4 => self.neutral_hue = normalize_hue(v),
            5 => self.neutral_chroma = v,
            6 => self.contrast = v,
            7 => self.surface_depth = v,
            _ => {}
        }
    }

    #[must_use]
    pub fn with_mode(mut self, mode: ThemeMode) -> Self {
        self.mode = mode;
        self
    }
}

impl Default for ThemeSeed {
    fn default() -> Self {
        Self::mint(ThemeMode::Dark)
    }
}

/// Optional per-slot OKLCH overrides layered on top of derived Seed slots.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SlotOverrides {
    entries: BTreeMap<ThemeSlot, Oklch>,
}

impl SlotOverrides {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn get(&self, slot: ThemeSlot) -> Option<Oklch> {
        self.entries.get(&slot).copied()
    }

    pub fn set(&mut self, slot: ThemeSlot, color: Oklch) {
        self.entries.insert(slot, color);
    }

    pub fn clear(&mut self, slot: ThemeSlot) -> bool {
        self.entries.remove(&slot).is_some()
    }

    pub fn clear_all(&mut self) {
        self.entries.clear();
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn contains(&self, slot: ThemeSlot) -> bool {
        self.entries.contains_key(&slot)
    }
}

/// Single WCAG 2.1 contrast audit pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContrastCheck {
    pub label: &'static str,
    pub fg: ThemeSlot,
    pub bg: ThemeSlot,
    pub ratio: f64,
    pub level: WcagLevel,
    pub min_required: f64,
}

impl ContrastCheck {
    #[must_use]
    pub fn passes(self) -> bool {
        self.ratio >= self.min_required
    }
}

/// Complete derived theme: 43 OKLCH slots + hero gradient + `CreoTheme` + WCAG checks.
#[derive(Debug, Clone, PartialEq)]
pub struct DerivedTheme {
    pub mode: ThemeMode,
    pub slots: [Oklch; ThemeSlot::COUNT],
    pub hero_gradient: String,
    pub creo_theme: CreoTheme,
    pub checks: Vec<ContrastCheck>,
}

impl DerivedTheme {
    #[must_use]
    pub fn slot(&self, slot: ThemeSlot) -> Oklch {
        self.slots[slot.index()]
    }

    #[must_use]
    pub fn rgb(&self, slot: ThemeSlot) -> Rgb {
        self.slots[slot.index()].to_rgb()
    }

    /// All 44 CSS custom properties (`--color-*`) ready for live injection.
    #[must_use]
    pub fn css_vars(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::with_capacity(ThemeSlot::COUNT + 1);
        for slot in ThemeSlot::ALL {
            out.push((slot.css_var(), self.slots[slot.index()].to_css_string()));
        }
        out.push(("--color-gradient-hero", self.hero_gradient.clone()));
        out
    }

    /// Emit `[data-theme="{theme_id}"] { ... }` CSS block.
    #[must_use]
    pub fn to_css_block(&self, theme_id: &str) -> String {
        let safe_id = sanitize_theme_id(theme_id);
        let mut out = String::new();
        let _ = writeln!(out, "[data-theme=\"{safe_id}\"] {{");
        for (var, val) in self.css_vars() {
            let _ = writeln!(out, "  {var}: {val};");
        }
        out.push_str("}\n");
        out
    }

    /// Emit W3C DTCG JSON matching `tokens/color/themes/{theme_id}.json`.
    #[must_use]
    pub fn to_dtcg_json(&self, theme_id: &str) -> String {
        let safe_id = sanitize_theme_id(theme_id);
        let mut out = String::with_capacity(6 * 1024);
        out.push_str("{\n");
        out.push_str("  \"color\": {\n");
        out.push_str("    \"themes\": {\n");
        let _ = writeln!(out, "      \"{}\": {{", json_escape(&safe_id));

        let groups: [(ThemeSlotCategory, &[ThemeSlot]); 6] = [
            (
                ThemeSlotCategory::Brand,
                &[
                    ThemeSlot::BrandPrimary,
                    ThemeSlot::BrandPrimaryHover,
                    ThemeSlot::BrandPrimaryActive,
                    ThemeSlot::BrandPrimarySubtle,
                    ThemeSlot::BrandSecondary,
                    ThemeSlot::BrandSecondaryHover,
                    ThemeSlot::BrandSecondaryActive,
                    ThemeSlot::BrandSecondarySubtle,
                ],
            ),
            (
                ThemeSlotCategory::Semantic,
                &[
                    ThemeSlot::SemanticSuccess,
                    ThemeSlot::SemanticSuccessHover,
                    ThemeSlot::SemanticSuccessActive,
                    ThemeSlot::SemanticSuccessSubtle,
                    ThemeSlot::SemanticSuccessText,
                    ThemeSlot::SemanticWarning,
                    ThemeSlot::SemanticWarningHover,
                    ThemeSlot::SemanticWarningActive,
                    ThemeSlot::SemanticWarningSubtle,
                    ThemeSlot::SemanticWarningText,
                    ThemeSlot::SemanticError,
                    ThemeSlot::SemanticErrorHover,
                    ThemeSlot::SemanticErrorActive,
                    ThemeSlot::SemanticErrorSubtle,
                    ThemeSlot::SemanticErrorText,
                    ThemeSlot::SemanticInfo,
                    ThemeSlot::SemanticInfoHover,
                    ThemeSlot::SemanticInfoActive,
                    ThemeSlot::SemanticInfoSubtle,
                    ThemeSlot::SemanticInfoText,
                ],
            ),
            (
                ThemeSlotCategory::Surface,
                &[
                    ThemeSlot::SurfaceBgBase,
                    ThemeSlot::SurfaceBgSubtle,
                    ThemeSlot::SurfaceBgEmphasis,
                    ThemeSlot::SurfaceSurface,
                    ThemeSlot::SurfaceBorder,
                    ThemeSlot::SurfaceBorderSubtle,
                ],
            ),
            (
                ThemeSlotCategory::Text,
                &[
                    ThemeSlot::TextPrimary,
                    ThemeSlot::TextSecondary,
                    ThemeSlot::TextTertiary,
                    ThemeSlot::TextDisabled,
                    ThemeSlot::TextInverse,
                ],
            ),
            (
                ThemeSlotCategory::Shadow,
                &[ThemeSlot::ShadowBase, ThemeSlot::ShadowStrong],
            ),
            (
                ThemeSlotCategory::FocusRing,
                &[ThemeSlot::FocusRingColor, ThemeSlot::FocusRingHalo],
            ),
        ];

        for (cat, slots) in groups {
            let _ = writeln!(out, "        \"{}\": {{", cat.json_group());
            for (idx, slot) in slots.iter().enumerate() {
                let val = self.slots[slot.index()].to_css_string();
                let comma = if idx + 1 < slots.len() { "," } else { "" };
                let _ = writeln!(out, "          \"{}\": {{", slot.json_key());
                let _ = writeln!(out, "            \"$value\": \"{}\",", json_escape(&val));
                out.push_str("            \"$type\": \"color\",\n");
                let _ = writeln!(
                    out,
                    "            \"$description\": \"{}\"",
                    json_escape(slot.description())
                );
                let _ = writeln!(out, "          }}{comma}");
            }
            out.push_str("        },\n");
        }

        // gradient.hero (last group, no trailing comma)
        out.push_str("        \"gradient\": {\n");
        out.push_str("          \"hero\": {\n");
        let _ = writeln!(
            out,
            "            \"$value\": \"{}\",",
            json_escape(&self.hero_gradient)
        );
        out.push_str("            \"$type\": \"color\",\n");
        out.push_str("            \"$description\": \"Hero gradient — marketing / splash surfaces\"\n");
        out.push_str("          }\n");
        out.push_str("        }\n");

        out.push_str("      }\n");
        out.push_str("    }\n");
        out.push_str("  }\n");
        out.push_str("}\n");
        out
    }

    #[must_use]
    pub fn failing_check_count(&self) -> usize {
        self.checks.iter().filter(|c| !c.passes()).count()
    }
}

/// Sanitize a user-entered theme family or id into a valid kebab-case slug.
#[must_use]
pub fn sanitize_theme_id(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_dash = false;
        } else if (lower == '-' || lower == '_' || lower == ' ') && !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "custom".to_string()
    } else {
        out
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) <= 0x1F => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

fn finite_clamp(v: f64, min: f64, max: f64, default: f64) -> f64 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        default
    }
}

/// Derive a full 43-slot + hero-gradient theme from [`ThemeSeed`] and [`SlotOverrides`].
#[must_use]
pub fn derive_theme(seed: &ThemeSeed, overrides: &SlotOverrides) -> DerivedTheme {
    let mut slots = match seed.mode {
        ThemeMode::Dark => derive_dark_slots(seed),
        ThemeMode::Light => derive_light_slots(seed),
    };

    for slot in ThemeSlot::ALL {
        if let Some(ov) = overrides.get(slot) {
            slots[slot.index()] = ov;
        }
    }

    let hero_gradient = derive_hero_gradient(seed);
    let creo_theme = materialize_creo_theme(seed.mode, &slots);
    let checks = audit_contrast(&slots);

    DerivedTheme {
        mode: seed.mode,
        slots,
        hero_gradient,
        creo_theme,
        checks,
    }
}

/// Derive both `dark` and `light` themes from the same [`ThemeSeed`].
#[must_use]
pub fn derive_theme_pair(
    seed: &ThemeSeed,
    dark_overrides: &SlotOverrides,
    light_overrides: &SlotOverrides,
) -> (DerivedTheme, DerivedTheme) {
    let dark = derive_theme(&seed.with_mode(ThemeMode::Dark), dark_overrides);
    let light = derive_theme(&seed.with_mode(ThemeMode::Light), light_overrides);
    (dark, light)
}

fn derive_dark_slots(s: &ThemeSeed) -> [Oklch; ThemeSlot::COUNT] {
    let ph = normalize_hue(s.primary_hue);
    let pc = finite_clamp(s.primary_chroma, 0.02, 0.24, 0.12);
    let sh = normalize_hue(s.secondary_hue);
    let sc = finite_clamp(s.secondary_chroma, 0.02, 0.24, 0.12);
    let nh = normalize_hue(s.neutral_hue);
    let nc = finite_clamp(s.neutral_chroma, 0.0, 0.05, 0.02);
    let cf = finite_clamp(s.contrast, 0.75, 1.25, 1.0);
    let df = finite_clamp(s.surface_depth, 0.75, 1.25, 1.0);

    // Base surface ladder: bg-base=0.15 at depth=1.0; higher depth deepens canvas & widens steps.
    let bg_base_l = (0.15 - (df - 1.0) * 0.08).clamp(0.08, 0.22);
    let bg_subtle_l = (bg_base_l + 0.03 * df).clamp(0.11, 0.28);
    let surface_l = (bg_base_l + 0.05 * df).clamp(0.13, 0.32);
    let bg_emphasis_l = (bg_base_l + 0.13 * df).clamp(0.20, 0.42);
    let border_subtle_l = (bg_base_l + 0.10 * cf).clamp(0.18, 0.40);
    let border_l = (bg_base_l + 0.15 * cf).clamp(0.22, 0.48);

    // Foreground text ladder scaled by contrast factor.
    let text_primary_l = (0.95 + (cf - 1.0) * 0.12).clamp(0.84, 0.99);
    let text_secondary_l = (0.75 + (cf - 1.0) * 0.16).clamp(0.62, 0.88);
    let text_tertiary_l = (0.60 + (cf - 1.0) * 0.14).clamp(0.48, 0.72);
    let text_disabled_l = (0.45 + (cf - 1.0) * 0.08).clamp(0.36, 0.56);
    let text_c = (nc * 0.5).min(0.015);

    let pri_l = (0.75 + (cf - 1.0) * 0.08).clamp(0.66, 0.86);
    let sec_l = (0.70 + (cf - 1.0) * 0.08).clamp(0.62, 0.82);
    let focus_l = (0.85 + (cf - 1.0) * 0.08).clamp(0.78, 0.94);

    let mut slots = [Oklch::new(0.0, 0.0, 0.0); ThemeSlot::COUNT];

    // Brand
    slots[ThemeSlot::BrandPrimary.index()] = Oklch::new(pri_l, pc, ph);
    slots[ThemeSlot::BrandPrimaryHover.index()] = Oklch::new((pri_l + 0.05).min(0.95), pc + 0.01, ph);
    slots[ThemeSlot::BrandPrimaryActive.index()] = Oklch::new((pri_l - 0.05).max(0.45), (pc - 0.01).max(0.01), ph);
    slots[ThemeSlot::BrandPrimarySubtle.index()] = Oklch::new((bg_base_l + 0.10).min(0.32), (pc * 0.42).min(0.07), ph);

    slots[ThemeSlot::BrandSecondary.index()] = Oklch::new(sec_l, sc, sh);
    slots[ThemeSlot::BrandSecondaryHover.index()] = Oklch::new((sec_l + 0.05).min(0.95), sc + 0.01, sh);
    slots[ThemeSlot::BrandSecondaryActive.index()] = Oklch::new((sec_l - 0.05).max(0.45), (sc - 0.01).max(0.01), sh);
    slots[ThemeSlot::BrandSecondarySubtle.index()] = Oklch::new((bg_base_l + 0.10).min(0.32), (sc * 0.42).min(0.07), sh);

    // Semantic (standardized hues 145 / 85 / 25 / 240, lightness harmonised with contrast)
    fill_semantic_dark(&mut slots, ThemeSlot::SemanticSuccess, 0.70, 0.15, 145.0, 0.80, 0.12, bg_base_l, cf);
    fill_semantic_dark(&mut slots, ThemeSlot::SemanticWarning, 0.75, 0.14, 85.0, 0.85, 0.10, bg_base_l, cf);
    fill_semantic_dark(&mut slots, ThemeSlot::SemanticError, 0.70, 0.18, 25.0, 0.85, 0.12, bg_base_l, cf);
    fill_semantic_dark(&mut slots, ThemeSlot::SemanticInfo, 0.70, 0.12, 240.0, 0.85, 0.10, bg_base_l, cf);

    // Surface
    slots[ThemeSlot::SurfaceBgBase.index()] = Oklch::new(bg_base_l, nc, nh);
    slots[ThemeSlot::SurfaceBgSubtle.index()] = Oklch::new(bg_subtle_l, nc, nh);
    slots[ThemeSlot::SurfaceBgEmphasis.index()] = Oklch::new(bg_emphasis_l, nc, nh);
    slots[ThemeSlot::SurfaceSurface.index()] = Oklch::new(surface_l, nc, nh);
    slots[ThemeSlot::SurfaceBorder.index()] = Oklch::new(border_l, nc, nh);
    slots[ThemeSlot::SurfaceBorderSubtle.index()] = Oklch::new(border_subtle_l, nc * 0.75, nh);

    // Text
    slots[ThemeSlot::TextPrimary.index()] = Oklch::new(text_primary_l, text_c, nh);
    slots[ThemeSlot::TextSecondary.index()] = Oklch::new(text_secondary_l, text_c, nh);
    slots[ThemeSlot::TextTertiary.index()] = Oklch::new(text_tertiary_l, text_c, nh);
    slots[ThemeSlot::TextDisabled.index()] = Oklch::new(text_disabled_l, text_c, nh);
    slots[ThemeSlot::TextInverse.index()] = Oklch::new(bg_base_l, nc, nh);

    // Shadow
    slots[ThemeSlot::ShadowBase.index()] = Oklch::with_alpha(0.0, 0.0, 0.0, 0.30);
    slots[ThemeSlot::ShadowStrong.index()] = Oklch::with_alpha(0.0, 0.0, 0.0, 0.50);

    // Focus ring
    let focus_c = (pc + 0.02).min(0.24);
    slots[ThemeSlot::FocusRingColor.index()] = Oklch::new(focus_l, focus_c, ph);
    slots[ThemeSlot::FocusRingHalo.index()] = Oklch::with_alpha(focus_l, focus_c, ph, 0.18);

    slots
}

fn fill_semantic_dark(
    slots: &mut [Oklch; ThemeSlot::COUNT],
    base_slot: ThemeSlot,
    base_l: f64,
    base_c: f64,
    hue: f64,
    text_l: f64,
    text_c: f64,
    bg_base_l: f64,
    cf: f64,
) {
    let i = base_slot.index();
    let l = (base_l + (cf - 1.0) * 0.06).clamp(0.60, 0.85);
    let tl = (text_l + (cf - 1.0) * 0.06).clamp(0.75, 0.94);
    slots[i] = Oklch::new(l, base_c, hue);
    slots[i + 1] = Oklch::new((l + 0.05).min(0.95), base_c + 0.01, hue);
    slots[i + 2] = Oklch::new((l - 0.05).max(0.45), (base_c - 0.01).max(0.02), hue);
    slots[i + 3] = Oklch::new((bg_base_l + 0.10).min(0.32), (base_c * 0.38).min(0.06), hue);
    slots[i + 4] = Oklch::new(tl, text_c, hue);
}

fn derive_light_slots(s: &ThemeSeed) -> [Oklch; ThemeSlot::COUNT] {
    let ph = normalize_hue(s.primary_hue);
    let pc = finite_clamp(s.primary_chroma + 0.02, 0.03, 0.25, 0.14);
    let sh = normalize_hue(s.secondary_hue);
    let sc = finite_clamp(s.secondary_chroma + 0.03, 0.03, 0.25, 0.15);
    let nh = normalize_hue(s.neutral_hue);
    let nc = finite_clamp(s.neutral_chroma * 0.5, 0.0, 0.025, 0.01);
    let cf = finite_clamp(s.contrast, 0.75, 1.25, 1.0);
    let df = finite_clamp(s.surface_depth, 0.75, 1.25, 1.0);

    let bg_base_l = (0.99 - (df - 1.0) * 0.03).clamp(0.94, 1.0);
    let bg_subtle_l = (bg_base_l - 0.02 * df).clamp(0.90, 0.99);
    let bg_emphasis_l = (bg_base_l - 0.09 * df).clamp(0.82, 0.95);
    let surface_l = 1.0;
    let border_l = (0.88 - (cf - 1.0) * 0.10).clamp(0.74, 0.93);
    let border_subtle_l = (0.92 - (cf - 1.0) * 0.06).clamp(0.82, 0.96);

    let text_primary_l = (0.20 - (cf - 1.0) * 0.10).clamp(0.10, 0.30);
    let text_secondary_l = (0.40 - (cf - 1.0) * 0.12).clamp(0.28, 0.52);
    let text_tertiary_l = (0.55 - (cf - 1.0) * 0.10).clamp(0.42, 0.66);
    let text_disabled_l = (0.70 - (cf - 1.0) * 0.06).clamp(0.58, 0.78);

    let pri_l = (0.58 - (cf - 1.0) * 0.08).clamp(0.44, 0.72);
    let sec_l = (0.60 - (cf - 1.0) * 0.08).clamp(0.46, 0.72);
    let focus_l = (0.45 - (cf - 1.0) * 0.06).clamp(0.34, 0.55);

    let mut slots = [Oklch::new(0.0, 0.0, 0.0); ThemeSlot::COUNT];

    // Brand
    slots[ThemeSlot::BrandPrimary.index()] = Oklch::new(pri_l, pc, ph);
    slots[ThemeSlot::BrandPrimaryHover.index()] = Oklch::new((pri_l - 0.05).max(0.32), (pc + 0.01).min(0.26), ph);
    slots[ThemeSlot::BrandPrimaryActive.index()] = Oklch::new((pri_l - 0.10).max(0.28), (pc + 0.02).min(0.27), ph);
    slots[ThemeSlot::BrandPrimarySubtle.index()] = Oklch::new(0.95, 0.05, ph);

    slots[ThemeSlot::BrandSecondary.index()] = Oklch::new(sec_l, sc, sh);
    slots[ThemeSlot::BrandSecondaryHover.index()] = Oklch::new((sec_l - 0.05).max(0.32), (sc + 0.01).min(0.26), sh);
    slots[ThemeSlot::BrandSecondaryActive.index()] = Oklch::new((sec_l - 0.10).max(0.28), (sc + 0.02).min(0.27), sh);
    slots[ThemeSlot::BrandSecondarySubtle.index()] = Oklch::new(0.95, 0.05, sh);

    // Semantic
    fill_semantic_light(&mut slots, ThemeSlot::SemanticSuccess, 0.62, 0.17, 145.0, 0.35, 0.12, cf);
    fill_semantic_light(&mut slots, ThemeSlot::SemanticWarning, 0.72, 0.16, 85.0, 0.40, 0.12, cf);
    fill_semantic_light(&mut slots, ThemeSlot::SemanticError, 0.60, 0.20, 25.0, 0.38, 0.14, cf);
    fill_semantic_light(&mut slots, ThemeSlot::SemanticInfo, 0.60, 0.15, 240.0, 0.38, 0.12, cf);

    // Surface
    slots[ThemeSlot::SurfaceBgBase.index()] = Oklch::new(bg_base_l, nc * 0.3, nh);
    slots[ThemeSlot::SurfaceBgSubtle.index()] = Oklch::new(bg_subtle_l, nc * 0.5, nh);
    slots[ThemeSlot::SurfaceBgEmphasis.index()] = Oklch::new(bg_emphasis_l, nc, nh);
    slots[ThemeSlot::SurfaceSurface.index()] = Oklch::new(surface_l, 0.0, nh);
    slots[ThemeSlot::SurfaceBorder.index()] = Oklch::new(border_l, nc, nh);
    slots[ThemeSlot::SurfaceBorderSubtle.index()] = Oklch::new(border_subtle_l, nc * 0.5, nh);

    // Text
    slots[ThemeSlot::TextPrimary.index()] = Oklch::new(text_primary_l, (nc * 1.5).min(0.025), nh);
    slots[ThemeSlot::TextSecondary.index()] = Oklch::new(text_secondary_l, (nc * 1.5).min(0.025), nh);
    slots[ThemeSlot::TextTertiary.index()] = Oklch::new(text_tertiary_l, nc, nh);
    slots[ThemeSlot::TextDisabled.index()] = Oklch::new(text_disabled_l, nc, nh);
    slots[ThemeSlot::TextInverse.index()] = Oklch::new(0.98, 0.0, nh);

    // Shadow
    slots[ThemeSlot::ShadowBase.index()] = Oklch::with_alpha(0.20, nc, nh, 0.08);
    slots[ThemeSlot::ShadowStrong.index()] = Oklch::with_alpha(0.20, nc, nh, 0.15);

    // Focus ring
    let focus_c = (pc + 0.02).min(0.24);
    slots[ThemeSlot::FocusRingColor.index()] = Oklch::new(focus_l, focus_c, ph);
    slots[ThemeSlot::FocusRingHalo.index()] = Oklch::with_alpha(focus_l, focus_c, ph, 0.18);

    slots
}

fn fill_semantic_light(
    slots: &mut [Oklch; ThemeSlot::COUNT],
    base_slot: ThemeSlot,
    base_l: f64,
    base_c: f64,
    hue: f64,
    text_l: f64,
    text_c: f64,
    cf: f64,
) {
    let i = base_slot.index();
    let l = (base_l - (cf - 1.0) * 0.05).clamp(0.45, 0.78);
    let tl = (text_l - (cf - 1.0) * 0.06).clamp(0.25, 0.48);
    slots[i] = Oklch::new(l, base_c, hue);
    slots[i + 1] = Oklch::new((l - 0.05).max(0.35), (base_c + 0.01).min(0.25), hue);
    slots[i + 2] = Oklch::new((l - 0.10).max(0.30), (base_c + 0.02).min(0.26), hue);
    slots[i + 3] = Oklch::new(0.95, 0.05, hue);
    slots[i + 4] = Oklch::new(tl, text_c, hue);
}

fn derive_hero_gradient(s: &ThemeSeed) -> String {
    let h1 = normalize_hue(s.primary_hue);
    let h2 = normalize_hue(s.primary_hue + 15.0);
    let h3 = normalize_hue(s.primary_hue + 5.0);
    let (c1, c2, c3) = match s.mode {
        ThemeMode::Dark => (
            Oklch::new(0.20, 0.04, h1),
            Oklch::new(0.18, 0.03, h2),
            Oklch::new(0.22, 0.05, h3),
        ),
        ThemeMode::Light => (
            Oklch::new(0.92, 0.08, h1),
            Oklch::new(0.94, 0.06, h2),
            Oklch::new(0.90, 0.10, h3),
        ),
    };
    format!(
        "linear-gradient(135deg, {} 0%, {} 50%, {} 100%)",
        c1.to_css_string(),
        c2.to_css_string(),
        c3.to_css_string()
    )
}

fn materialize_creo_theme(mode: ThemeMode, slots: &[Oklch; ThemeSlot::COUNT]) -> CreoTheme {
    let r = |slot: ThemeSlot| slots[slot.index()].to_rgb();
    CreoTheme {
        id: match mode {
            ThemeMode::Dark => "custom-dark",
            ThemeMode::Light => "custom-light",
        },
        brand_primary: r(ThemeSlot::BrandPrimary),
        brand_primary_hover: r(ThemeSlot::BrandPrimaryHover),
        brand_primary_active: r(ThemeSlot::BrandPrimaryActive),
        brand_primary_subtle: r(ThemeSlot::BrandPrimarySubtle),
        brand_secondary: r(ThemeSlot::BrandSecondary),
        brand_secondary_hover: r(ThemeSlot::BrandSecondaryHover),
        brand_secondary_active: r(ThemeSlot::BrandSecondaryActive),
        brand_secondary_subtle: r(ThemeSlot::BrandSecondarySubtle),
        semantic_success: r(ThemeSlot::SemanticSuccess),
        semantic_success_hover: r(ThemeSlot::SemanticSuccessHover),
        semantic_success_active: r(ThemeSlot::SemanticSuccessActive),
        semantic_success_subtle: r(ThemeSlot::SemanticSuccessSubtle),
        semantic_success_text: r(ThemeSlot::SemanticSuccessText),
        semantic_warning: r(ThemeSlot::SemanticWarning),
        semantic_warning_hover: r(ThemeSlot::SemanticWarningHover),
        semantic_warning_active: r(ThemeSlot::SemanticWarningActive),
        semantic_warning_subtle: r(ThemeSlot::SemanticWarningSubtle),
        semantic_warning_text: r(ThemeSlot::SemanticWarningText),
        semantic_error: r(ThemeSlot::SemanticError),
        semantic_error_hover: r(ThemeSlot::SemanticErrorHover),
        semantic_error_active: r(ThemeSlot::SemanticErrorActive),
        semantic_error_subtle: r(ThemeSlot::SemanticErrorSubtle),
        semantic_error_text: r(ThemeSlot::SemanticErrorText),
        semantic_info: r(ThemeSlot::SemanticInfo),
        semantic_info_hover: r(ThemeSlot::SemanticInfoHover),
        semantic_info_active: r(ThemeSlot::SemanticInfoActive),
        semantic_info_subtle: r(ThemeSlot::SemanticInfoSubtle),
        semantic_info_text: r(ThemeSlot::SemanticInfoText),
        surface_bg_base: r(ThemeSlot::SurfaceBgBase),
        surface_bg_subtle: r(ThemeSlot::SurfaceBgSubtle),
        surface_bg_emphasis: r(ThemeSlot::SurfaceBgEmphasis),
        surface_surface: r(ThemeSlot::SurfaceSurface),
        surface_border: r(ThemeSlot::SurfaceBorder),
        surface_border_subtle: r(ThemeSlot::SurfaceBorderSubtle),
        text_primary: r(ThemeSlot::TextPrimary),
        text_secondary: r(ThemeSlot::TextSecondary),
        text_tertiary: r(ThemeSlot::TextTertiary),
        text_disabled: r(ThemeSlot::TextDisabled),
        text_inverse: r(ThemeSlot::TextInverse),
        shadow_base: r(ThemeSlot::ShadowBase),
        shadow_strong: r(ThemeSlot::ShadowStrong),
        focus_ring_color: r(ThemeSlot::FocusRingColor),
        focus_ring_halo: r(ThemeSlot::FocusRingHalo),
    }
}

fn audit_contrast(slots: &[Oklch; ThemeSlot::COUNT]) -> Vec<ContrastCheck> {
    let pairs: [(&'static str, ThemeSlot, ThemeSlot, f64); 7] = [
        ("Text / Base", ThemeSlot::TextPrimary, ThemeSlot::SurfaceBgBase, 7.0),
        ("Subtext / Base", ThemeSlot::TextSecondary, ThemeSlot::SurfaceBgBase, 4.5),
        ("Text / Card", ThemeSlot::TextPrimary, ThemeSlot::SurfaceSurface, 7.0),
        ("Brand / Base", ThemeSlot::BrandPrimary, ThemeSlot::SurfaceBgBase, 3.0),
        ("Focus / Base", ThemeSlot::FocusRingColor, ThemeSlot::SurfaceBgBase, 4.5),
        ("Success / Subtle", ThemeSlot::SemanticSuccessText, ThemeSlot::SemanticSuccessSubtle, 4.5),
        ("Error / Subtle", ThemeSlot::SemanticErrorText, ThemeSlot::SemanticErrorSubtle, 4.5),
    ];
    pairs
        .into_iter()
        .map(|(label, fg, bg, min_required)| {
            let ratio = contrast_ratio(slots[fg.index()].to_rgb(), slots[bg.index()].to_rgb());
            ContrastCheck {
                label,
                fg,
                bg,
                ratio,
                level: WcagLevel::from_ratio(ratio),
                min_required,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklch_to_rgb_matches_mint_dark_generated_tokens() {
        // Golden parity against transforms/color-utils.js & generated/themes.rs
        let mint_primary = Oklch::parse("oklch(0.75 0.12 160)").unwrap();
        assert_eq!(mint_primary.to_rgb(), CreoTheme::MINT_DARK.brand_primary);

        let mint_bg = Oklch::parse("oklch(0.15 0.02 260)").unwrap();
        assert_eq!(mint_bg.to_rgb(), CreoTheme::MINT_DARK.surface_bg_base);

        let mint_secondary = Oklch::parse("oklch(0.7 0.12 300)").unwrap();
        assert_eq!(mint_secondary.to_rgb(), CreoTheme::MINT_DARK.brand_secondary);

        let focus_halo = Oklch::parse("oklch(0.85 0.14 160 / 0.18)").unwrap();
        assert_eq!(focus_halo.to_rgb(), CreoTheme::MINT_DARK.focus_ring_halo);
    }

    #[test]
    fn oklch_parse_and_format_roundtrip() {
        let c = Oklch::parse("oklch(0.75 0.12 160)").unwrap();
        assert_eq!(c.to_css_string(), "oklch(0.75 0.12 160)");

        let alpha = Oklch::parse("oklch(0.85 0.14 160 / 0.18)").unwrap();
        assert_eq!(alpha.to_css_string(), "oklch(0.85 0.14 160 / 0.18)");

        assert!(Oklch::parse("rgb(0, 0, 0)").is_none());
        assert!(Oklch::parse("oklch(0.5 0.1)").is_none());
    }

    #[test]
    fn oklch_mix_takes_shortest_hue_path() {
        let a = Oklch::new(0.5, 0.1, 350.0);
        let b = Oklch::new(0.5, 0.1, 10.0);
        let mid = a.mix(b, 0.5);
        assert!(mid.h.abs() < 1e-6 || (mid.h - 360.0).abs() < 1e-6, "h={}", mid.h);
    }

    #[test]
    fn wcag_contrast_black_white_is_21_aaa() {
        let ratio = contrast_ratio(Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
        assert!((ratio - 21.0).abs() < 0.01);
        assert_eq!(WcagLevel::from_ratio(ratio), WcagLevel::Aaa);
    }

    #[test]
    fn all_four_preset_seeds_pass_wcag_in_both_dark_and_light() {
        let seeds = [
            ThemeSeed::mint(ThemeMode::Dark),
            ThemeSeed::sora(ThemeMode::Dark),
            ThemeSeed::contrast(ThemeMode::Dark),
            ThemeSeed::oldschool(ThemeMode::Dark),
        ];
        for seed in seeds {
            let (dark, light) = derive_theme_pair(&seed, &SlotOverrides::new(), &SlotOverrides::new());
            assert_eq!(
                dark.failing_check_count(),
                0,
                "dark preset failed WCAG: {:?}",
                dark.checks
            );
            assert_eq!(
                light.failing_check_count(),
                0,
                "light preset failed WCAG: {:?}",
                light.checks
            );
        }
    }

    #[test]
    fn slot_overrides_replace_only_targeted_slot() {
        let seed = ThemeSeed::mint(ThemeMode::Dark);
        let base = derive_theme(&seed, &SlotOverrides::new());

        let mut ov = SlotOverrides::new();
        let custom_accent = Oklch::new(0.72, 0.20, 45.0);
        ov.set(ThemeSlot::BrandPrimary, custom_accent);

        let derived = derive_theme(&seed, &ov);
        assert_eq!(derived.slot(ThemeSlot::BrandPrimary), custom_accent);
        assert_eq!(derived.creo_theme.brand_primary, custom_accent.to_rgb());
        assert_eq!(
            derived.slot(ThemeSlot::SurfaceBgBase),
            base.slot(ThemeSlot::SurfaceBgBase)
        );
    }

    #[test]
    fn dtcg_json_contains_all_43_slots_and_hero_gradient() {
        let derived = derive_theme(&ThemeSeed::mint(ThemeMode::Dark), &SlotOverrides::new());
        let json = derived.to_dtcg_json("amber-dark");
        assert!(json.contains("\"amber-dark\""));
        assert!(json.contains("\"gradient\""));
        assert!(json.contains("\"hero\""));
        for slot in ThemeSlot::ALL {
            assert!(
                json.contains(&format!("\"{}\"", slot.json_key())),
                "missing slot {}",
                slot.json_key()
            );
        }
        assert_eq!(derived.css_vars().len(), ThemeSlot::COUNT + 1);
    }

    #[test]
    fn sanitize_theme_id_normalizes_input() {
        assert_eq!(sanitize_theme_id("  Amber Sunset! "), "amber-sunset");
        assert_eq!(sanitize_theme_id("___"), "custom");
        assert_eq!(sanitize_theme_id("nord_2026"), "nord-2026");
    }

    #[test]
    fn non_finite_inputs_and_control_chars_never_corrupt_output() {
        let bad = Oklch::with_alpha(f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::NAN);
        assert_eq!(bad.to_css_string(), "oklch(0 0 0)");

        let mut seed = ThemeSeed::mint(ThemeMode::Dark);
        seed.primary_hue = f64::NAN;
        seed.contrast = f64::INFINITY;
        let mut derived = derive_theme(&seed, &SlotOverrides::new());
        derived.hero_gradient = "ok\x00\x1fgrad".to_string();
        let json = derived.to_dtcg_json("safe");
        assert!(!json.contains("NaN"));
        assert!(!json.contains("Infinity"));
        for slot in ThemeSlot::ALL {
            let css = derived.slot(slot).to_css_string();
            assert!(!css.contains("NaN") && !css.contains("inf"), "bad css: {css}");
        }
        assert!(json.contains("\\u0000\\u001f"));
    }
}
