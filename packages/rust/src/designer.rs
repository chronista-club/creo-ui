//! Pure OKLCH ThemeDesigner & Creo Theme Protocol v1 (`protocol/themes/*.kdl`) core.
//!
//! Supports the 2-stage authoring flow:
//! 1. **5-Color Palette (`c1..c5`)**: Harmonychord modulation, individual OKLCH tweaking,
//!    per-swatch locking, and deterministic golden-angle shuffle.
//! 2. **Role Binding & Derivation**: Auto-recommended + 1-click swappable role bindings
//!    (`canvas`, `ink`, `primary`, `secondary`, `tertiary`) expanding deterministically
//!    into all 52 color slots + `gradient.hero`, [`CreoTheme`], WCAG 2.1 checks,
//!    W3C DTCG JSON, and KDL v2 manifests.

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
        let t = finite_clamp(t, 0.0, 1.0, 0.5);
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

fn finite_clamp(v: f64, min: f64, max: f64, default: f64) -> f64 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        default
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

/// Category grouping for the 52 OKLCH color slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThemeSlotCategory {
    Palette,
    Brand,
    Surface,
    Text,
    Semantic,
    FocusRing,
    Shadow,
}

impl ThemeSlotCategory {
    pub const ALL: [Self; 7] = [
        Self::Palette,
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
            Self::Palette => "Palette",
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
            Self::Palette => "palette",
            Self::Brand => "brand",
            Self::Semantic => "semantic",
            Self::Surface => "surface",
            Self::Text => "text",
            Self::Shadow => "shadow",
            Self::FocusRing => "focus-ring",
        }
    }
}

/// All 52 color slots matching `CreoTheme` and `transforms/protocol-compiler.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(usize)]
pub enum ThemeSlot {
    PaletteC1 = 0,
    PaletteC2 = 1,
    PaletteC3 = 2,
    PaletteC4 = 3,
    PaletteC5 = 4,
    BrandPrimary = 5,
    BrandPrimaryHover = 6,
    BrandPrimaryActive = 7,
    BrandPrimarySubtle = 8,
    BrandSecondary = 9,
    BrandSecondaryHover = 10,
    BrandSecondaryActive = 11,
    BrandSecondarySubtle = 12,
    BrandTertiary = 13,
    BrandTertiaryHover = 14,
    BrandTertiaryActive = 15,
    BrandTertiarySubtle = 16,
    SemanticSuccess = 17,
    SemanticSuccessHover = 18,
    SemanticSuccessActive = 19,
    SemanticSuccessSubtle = 20,
    SemanticSuccessText = 21,
    SemanticWarning = 22,
    SemanticWarningHover = 23,
    SemanticWarningActive = 24,
    SemanticWarningSubtle = 25,
    SemanticWarningText = 26,
    SemanticError = 27,
    SemanticErrorHover = 28,
    SemanticErrorActive = 29,
    SemanticErrorSubtle = 30,
    SemanticErrorText = 31,
    SemanticInfo = 32,
    SemanticInfoHover = 33,
    SemanticInfoActive = 34,
    SemanticInfoSubtle = 35,
    SemanticInfoText = 36,
    SurfaceBgBase = 37,
    SurfaceBgSubtle = 38,
    SurfaceBgEmphasis = 39,
    SurfaceSurface = 40,
    SurfaceBorder = 41,
    SurfaceBorderSubtle = 42,
    TextPrimary = 43,
    TextSecondary = 44,
    TextTertiary = 45,
    TextDisabled = 46,
    TextInverse = 47,
    ShadowBase = 48,
    ShadowStrong = 49,
    FocusRingColor = 50,
    FocusRingHalo = 51,
}

impl ThemeSlot {
    pub const COUNT: usize = 52;

    pub const ALL: [Self; Self::COUNT] = [
        Self::PaletteC1,
        Self::PaletteC2,
        Self::PaletteC3,
        Self::PaletteC4,
        Self::PaletteC5,
        Self::BrandPrimary,
        Self::BrandPrimaryHover,
        Self::BrandPrimaryActive,
        Self::BrandPrimarySubtle,
        Self::BrandSecondary,
        Self::BrandSecondaryHover,
        Self::BrandSecondaryActive,
        Self::BrandSecondarySubtle,
        Self::BrandTertiary,
        Self::BrandTertiaryHover,
        Self::BrandTertiaryActive,
        Self::BrandTertiarySubtle,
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
            Self::PaletteC1
            | Self::PaletteC2
            | Self::PaletteC3
            | Self::PaletteC4
            | Self::PaletteC5 => ThemeSlotCategory::Palette,
            Self::BrandPrimary
            | Self::BrandPrimaryHover
            | Self::BrandPrimaryActive
            | Self::BrandPrimarySubtle
            | Self::BrandSecondary
            | Self::BrandSecondaryHover
            | Self::BrandSecondaryActive
            | Self::BrandSecondarySubtle
            | Self::BrandTertiary
            | Self::BrandTertiaryHover
            | Self::BrandTertiaryActive
            | Self::BrandTertiarySubtle => ThemeSlotCategory::Brand,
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
            Self::PaletteC1 => "c1",
            Self::PaletteC2 => "c2",
            Self::PaletteC3 => "c3",
            Self::PaletteC4 => "c4",
            Self::PaletteC5 => "c5",
            Self::BrandPrimary => "primary",
            Self::BrandPrimaryHover => "primary-hover",
            Self::BrandPrimaryActive => "primary-active",
            Self::BrandPrimarySubtle => "primary-subtle",
            Self::BrandSecondary => "secondary",
            Self::BrandSecondaryHover => "secondary-hover",
            Self::BrandSecondaryActive => "secondary-active",
            Self::BrandSecondarySubtle => "secondary-subtle",
            Self::BrandTertiary => "tertiary",
            Self::BrandTertiaryHover => "tertiary-hover",
            Self::BrandTertiaryActive => "tertiary-active",
            Self::BrandTertiarySubtle => "tertiary-subtle",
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
    pub const fn protocol_key(self) -> &'static str {
        match self {
            Self::PaletteC1 => "palette.c1",
            Self::PaletteC2 => "palette.c2",
            Self::PaletteC3 => "palette.c3",
            Self::PaletteC4 => "palette.c4",
            Self::PaletteC5 => "palette.c5",
            Self::BrandPrimary => "brand.primary",
            Self::BrandPrimaryHover => "brand.primary-hover",
            Self::BrandPrimaryActive => "brand.primary-active",
            Self::BrandPrimarySubtle => "brand.primary-subtle",
            Self::BrandSecondary => "brand.secondary",
            Self::BrandSecondaryHover => "brand.secondary-hover",
            Self::BrandSecondaryActive => "brand.secondary-active",
            Self::BrandSecondarySubtle => "brand.secondary-subtle",
            Self::BrandTertiary => "brand.tertiary",
            Self::BrandTertiaryHover => "brand.tertiary-hover",
            Self::BrandTertiaryActive => "brand.tertiary-active",
            Self::BrandTertiarySubtle => "brand.tertiary-subtle",
            Self::SemanticSuccess => "semantic.success",
            Self::SemanticSuccessHover => "semantic.success-hover",
            Self::SemanticSuccessActive => "semantic.success-active",
            Self::SemanticSuccessSubtle => "semantic.success-subtle",
            Self::SemanticSuccessText => "semantic.success-text",
            Self::SemanticWarning => "semantic.warning",
            Self::SemanticWarningHover => "semantic.warning-hover",
            Self::SemanticWarningActive => "semantic.warning-active",
            Self::SemanticWarningSubtle => "semantic.warning-subtle",
            Self::SemanticWarningText => "semantic.warning-text",
            Self::SemanticError => "semantic.error",
            Self::SemanticErrorHover => "semantic.error-hover",
            Self::SemanticErrorActive => "semantic.error-active",
            Self::SemanticErrorSubtle => "semantic.error-subtle",
            Self::SemanticErrorText => "semantic.error-text",
            Self::SemanticInfo => "semantic.info",
            Self::SemanticInfoHover => "semantic.info-hover",
            Self::SemanticInfoActive => "semantic.info-active",
            Self::SemanticInfoSubtle => "semantic.info-subtle",
            Self::SemanticInfoText => "semantic.info-text",
            Self::SurfaceBgBase => "surface.bg-base",
            Self::SurfaceBgSubtle => "surface.bg-subtle",
            Self::SurfaceBgEmphasis => "surface.bg-emphasis",
            Self::SurfaceSurface => "surface.surface",
            Self::SurfaceBorder => "surface.border",
            Self::SurfaceBorderSubtle => "surface.border-subtle",
            Self::TextPrimary => "text.primary",
            Self::TextSecondary => "text.secondary",
            Self::TextTertiary => "text.tertiary",
            Self::TextDisabled => "text.disabled",
            Self::TextInverse => "text.inverse",
            Self::ShadowBase => "shadow.base",
            Self::ShadowStrong => "shadow.strong",
            Self::FocusRingColor => "focus-ring.color",
            Self::FocusRingHalo => "focus-ring.halo",
        }
    }

    #[must_use]
    pub fn from_protocol_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.protocol_key() == key)
    }

    #[must_use]
    pub const fn css_var(self) -> &'static str {
        match self {
            Self::PaletteC1 => "--color-palette-c1",
            Self::PaletteC2 => "--color-palette-c2",
            Self::PaletteC3 => "--color-palette-c3",
            Self::PaletteC4 => "--color-palette-c4",
            Self::PaletteC5 => "--color-palette-c5",
            Self::BrandPrimary => "--color-brand-primary",
            Self::BrandPrimaryHover => "--color-brand-primary-hover",
            Self::BrandPrimaryActive => "--color-brand-primary-active",
            Self::BrandPrimarySubtle => "--color-brand-primary-subtle",
            Self::BrandSecondary => "--color-brand-secondary",
            Self::BrandSecondaryHover => "--color-brand-secondary-hover",
            Self::BrandSecondaryActive => "--color-brand-secondary-active",
            Self::BrandSecondarySubtle => "--color-brand-secondary-subtle",
            Self::BrandTertiary => "--color-brand-tertiary",
            Self::BrandTertiaryHover => "--color-brand-tertiary-hover",
            Self::BrandTertiaryActive => "--color-brand-tertiary-active",
            Self::BrandTertiarySubtle => "--color-brand-tertiary-subtle",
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
            Self::PaletteC1 => "Theme palette pillar 1",
            Self::PaletteC2 => "Theme palette pillar 2",
            Self::PaletteC3 => "Theme palette pillar 3",
            Self::PaletteC4 => "Theme palette pillar 4",
            Self::PaletteC5 => "Theme palette pillar 5",
            Self::BrandPrimary => "Brand primary (base)",
            Self::BrandPrimaryHover => "Brand primary — hover",
            Self::BrandPrimaryActive => "Brand primary — active / pressed",
            Self::BrandPrimarySubtle => "Brand primary — subtle tint surface",
            Self::BrandSecondary => "Brand secondary (base)",
            Self::BrandSecondaryHover => "Brand secondary — hover",
            Self::BrandSecondaryActive => "Brand secondary — active / pressed",
            Self::BrandSecondarySubtle => "Brand secondary — subtle tint surface",
            Self::BrandTertiary => "Brand tertiary (base)",
            Self::BrandTertiaryHover => "Brand tertiary — hover",
            Self::BrandTertiaryActive => "Brand tertiary — active / pressed",
            Self::BrandTertiarySubtle => "Brand tertiary — subtle tint surface",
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
        matches!(
            self,
            Self::ShadowBase | Self::ShadowStrong | Self::FocusRingHalo
        )
    }
}

/// Semantic UI roles bound to indices (`0..5`) of a 5-color [`ThemeProtocolSpec::palette`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeRole {
    Canvas,
    Ink,
    Primary,
    Secondary,
    Tertiary,
}

impl ThemeRole {
    pub const ALL: [Self; 5] = [
        Self::Canvas,
        Self::Ink,
        Self::Primary,
        Self::Secondary,
        Self::Tertiary,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Canvas => "Canvas (地)",
            Self::Ink => "Ink (文字)",
            Self::Primary => "Primary (主)",
            Self::Secondary => "Secondary (副)",
            Self::Tertiary => "Tertiary (差)",
        }
    }

    #[must_use]
    pub const fn short(self) -> &'static str {
        match self {
            Self::Canvas => "CANVAS",
            Self::Ink => "INK",
            Self::Primary => "PRI",
            Self::Secondary => "SEC",
            Self::Tertiary => "TER",
        }
    }
}

/// Mapping from UI roles to 0-based indices (`0..5`) in a 5-color palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoleBindings {
    pub canvas: usize,
    pub ink: usize,
    pub primary: usize,
    pub secondary: usize,
    pub tertiary: usize,
}

impl Default for RoleBindings {
    fn default() -> Self {
        Self {
            canvas: 0,
            ink: 1,
            primary: 2,
            secondary: 3,
            tertiary: 4,
        }
    }
}

impl RoleBindings {
    /// Recommend role assignments from a 5-color OKLCH palette based on lightness & chroma.
    ///
    /// Matches `recommendRolesForPalette` in `transforms/protocol-compiler.ts`.
    #[must_use]
    pub fn recommend(palette: &[Oklch; 5]) -> Self {
        let mut by_canvas = [0usize, 1, 2, 3, 4];
        by_canvas.sort_by(|&a, &b| {
            let sa = palette[a].l + palette[a].c * 2.2;
            let sb = palette[b].l + palette[b].c * 2.2;
            sa.total_cmp(&sb)
        });
        let canvas = by_canvas[0];

        let mut rem: Vec<usize> = (0..5).filter(|&i| i != canvas).collect();
        rem.sort_by(|&a, &b| {
            let sa = (palette[a].l - palette[canvas].l).abs() - palette[a].c * 1.5;
            let sb = (palette[b].l - palette[canvas].l).abs() - palette[b].c * 1.5;
            sb.total_cmp(&sa)
        });
        let ink = rem[0];

        let mut accents: Vec<usize> = rem.into_iter().filter(|&i| i != ink).collect();
        accents.sort_by(|&a, &b| palette[b].c.total_cmp(&palette[a].c));

        Self {
            canvas,
            ink,
            primary: accents.first().copied().unwrap_or(2),
            secondary: accents.get(1).copied().unwrap_or(3),
            tertiary: accents.get(2).copied().unwrap_or(4),
        }
    }

    #[must_use]
    pub const fn get(self, role: ThemeRole) -> usize {
        match role {
            ThemeRole::Canvas => self.canvas % 5,
            ThemeRole::Ink => self.ink % 5,
            ThemeRole::Primary => self.primary % 5,
            ThemeRole::Secondary => self.secondary % 5,
            ThemeRole::Tertiary => self.tertiary % 5,
        }
    }

    pub fn set(&mut self, role: ThemeRole, swatch_idx: usize) {
        let clamped = swatch_idx.min(4);
        match role {
            ThemeRole::Canvas => self.canvas = clamped,
            ThemeRole::Ink => self.ink = clamped,
            ThemeRole::Primary => self.primary = clamped,
            ThemeRole::Secondary => self.secondary = clamped,
            ThemeRole::Tertiary => self.tertiary = clamped,
        }
    }

    /// Cycle `Primary -> Secondary -> Tertiary -> Primary` for 1-click accent exploration.
    pub fn rotate_accents(&mut self) {
        let old_p = self.primary;
        self.primary = self.secondary;
        self.secondary = self.tertiary;
        self.tertiary = old_p;
    }

    /// Swap `Primary` and `Secondary`.
    pub fn swap_primary_secondary(&mut self) {
        core::mem::swap(&mut self.primary, &mut self.secondary);
    }
}

/// 4-parameter chord harmony controller for Step 1 (`1. Palette` Studio).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaletteHarmony {
    /// Base hue (`0..360°`).
    pub base_hue: f64,
    /// Hue spread angle (`15..180°`).
    pub hue_spread: f64,
    /// Accent chroma target (`0.04..0.24`).
    pub chroma_balance: f64,
    /// Lightness separation rhythm (`0.60..1.30`).
    pub lightness_rhythm: f64,
}

impl Default for PaletteHarmony {
    fn default() -> Self {
        Self {
            base_hue: 160.0,
            hue_spread: 140.0,
            chroma_balance: 0.13,
            lightness_rhythm: 1.0,
        }
    }
}

impl PaletteHarmony {
    /// Infer approximate harmony parameters from an existing 5-color palette.
    #[must_use]
    pub fn from_palette(p: &[Oklch; 5]) -> Self {
        let base_hue = normalize_hue(p[2].h);
        let raw_diff = (normalize_hue(p[3].h) - base_hue).rem_euclid(360.0);
        let spread = if raw_diff > 180.0 {
            360.0 - raw_diff
        } else {
            raw_diff
        }
        .clamp(15.0, 180.0);
        let avg_c = ((p[2].c + p[3].c + p[4].c) / 3.0).clamp(0.04, 0.24);
        Self {
            base_hue,
            hue_spread: spread,
            chroma_balance: avg_c,
            lightness_rhythm: 1.0,
        }
    }

    /// Modulate unlocked swatches of `palette` harmoniously like a musical chord.
    pub fn apply_to_palette(self, palette: &mut [Oklch; 5], locked: [bool; 5]) {
        let bh = normalize_hue(self.base_hue);
        let sp = finite_clamp(self.hue_spread, 15.0, 180.0, 120.0);
        let cb = finite_clamp(self.chroma_balance, 0.04, 0.24, 0.13);
        let lr = finite_clamp(self.lightness_rhythm, 0.60, 1.30, 1.0);

        let q3 = |v: f64| (v * 1000.0).round() / 1000.0;
        let q1 = |v: f64| normalize_hue((v * 10.0).round() / 10.0);
        let neutral_h = q1(bh + 100.0);
        let candidates = [
            Oklch::new(
                q3((0.15 / lr).clamp(0.09, 0.24)),
                q3((cb * 0.16).clamp(0.008, 0.04)),
                neutral_h,
            ),
            Oklch::new(q3((0.95 * lr).clamp(0.88, 0.99)), 0.01, neutral_h),
            Oklch::new(q3((0.74 * lr).clamp(0.58, 0.86)), q3(cb), q1(bh)),
            Oklch::new(
                q3((0.70 * lr).clamp(0.56, 0.84)),
                q3((cb * 1.05).min(0.24)),
                q1(bh + sp),
            ),
            Oklch::new(
                q3((0.76 * lr).clamp(0.60, 0.88)),
                q3((cb * 0.92).max(0.04)),
                q1(bh - sp * 0.62),
            ),
        ];
        for i in 0..5 {
            if !locked[i] {
                palette[i] = candidates[i];
            }
        }
    }
}

/// Deterministic golden-angle palette shuffle for unlocked swatches (Coolors-style exploration).
pub fn shuffle_unlocked_palette(
    palette: &mut [Oklch; 5],
    locked: [bool; 5],
    seq: u64,
) -> PaletteHarmony {
    // Golden angle 137.50776° + harmonic spread table
    let s = seq.wrapping_add(1) as f64;
    let anchor_hue = if let Some(idx) = (0..5).find(|&i| locked[i] && palette[i].c > 0.04) {
        normalize_hue(palette[idx].h + s * 47.0)
    } else {
        normalize_hue(160.0 + s * 137.507_764)
    };
    const SPREADS: [f64; 6] = [38.0, 72.0, 115.0, 145.0, 170.0, 95.0];
    const CHROMAS: [f64; 5] = [0.11, 0.14, 0.17, 0.125, 0.155];
    const RHYTHMS: [f64; 4] = [0.95, 1.0, 1.06, 0.92];

    let harmony = PaletteHarmony {
        base_hue: anchor_hue,
        hue_spread: SPREADS[(seq as usize) % SPREADS.len()],
        chroma_balance: CHROMAS[(seq as usize) % CHROMAS.len()],
        lightness_rhythm: RHYTHMS[(seq as usize) % RHYTHMS.len()],
    };
    harmony.apply_to_palette(palette, locked);
    harmony
}

/// Optional per-slot OKLCH overrides layered on top of derived slots.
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

    pub fn iter(&self) -> impl Iterator<Item = (ThemeSlot, Oklch)> + '_ {
        self.entries.iter().map(|(&k, &v)| (k, v))
    }
}

/// Creo Theme Protocol v1 SSOT specification (`protocol/themes/{id}.kdl`).
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeProtocolSpec {
    pub id: String,
    pub name: String,
    pub flavor: String,
    pub palette: [Oklch; 5],
    pub roles: RoleBindings,
    pub contrast: f64,
    pub surface_depth: f64,
    pub dark_overrides: SlotOverrides,
    pub light_overrides: SlotOverrides,
    pub dark_hero_override: Option<String>,
    pub light_hero_override: Option<String>,
}

impl Default for ThemeProtocolSpec {
    fn default() -> Self {
        Self::mint()
    }
}

impl ThemeProtocolSpec {
    #[must_use]
    pub fn mint() -> Self {
        Self {
            id: "mint".into(),
            name: "Creo".into(),
            flavor: "Default mint green accent — 萌芽、創造の原色".into(),
            palette: [
                Oklch::new(0.15, 0.02, 260.0),
                Oklch::new(0.95, 0.01, 260.0),
                Oklch::new(0.75, 0.12, 160.0),
                Oklch::new(0.70, 0.12, 300.0),
                Oklch::new(0.75, 0.11, 195.0),
            ],
            roles: RoleBindings::default(),
            contrast: 1.0,
            surface_depth: 1.0,
            dark_overrides: SlotOverrides::new(),
            light_overrides: SlotOverrides::new(),
            dark_hero_override: None,
            light_hero_override: None,
        }
    }

    #[must_use]
    pub fn sora() -> Self {
        Self {
            id: "sora".into(),
            name: "空 (Sora)".into(),
            flavor: "Sky-inspired theme with sky blue & dawn gold — 空の開放、澄明".into(),
            palette: [
                Oklch::new(0.12, 0.025, 240.0),
                Oklch::new(0.94, 0.01, 240.0),
                Oklch::new(0.70, 0.10, 230.0),
                Oklch::new(0.72, 0.12, 50.0),
                Oklch::new(0.76, 0.11, 195.0),
            ],
            roles: RoleBindings::default(),
            contrast: 1.0,
            surface_depth: 1.0,
            dark_overrides: SlotOverrides::new(),
            light_overrides: SlotOverrides::new(),
            dark_hero_override: None,
            light_hero_override: None,
        }
    }

    #[must_use]
    pub fn contrast() -> Self {
        Self {
            id: "contrast".into(),
            name: "Contrast / Paradox".into(),
            flavor: "Vibrant purple × pink × cyan — 矛盾が同居する緊張".into(),
            palette: [
                Oklch::new(0.16, 0.06, 280.0),
                Oklch::new(0.95, 0.01, 280.0),
                Oklch::new(0.62, 0.16, 270.0),
                Oklch::new(0.72, 0.18, 335.0),
                Oklch::new(0.76, 0.15, 195.0),
            ],
            roles: RoleBindings::default(),
            contrast: 1.0,
            surface_depth: 1.0,
            dark_overrides: SlotOverrides::new(),
            light_overrides: SlotOverrides::new(),
            dark_hero_override: None,
            light_hero_override: None,
        }
    }

    #[must_use]
    pub fn oldschool() -> Self {
        Self {
            id: "oldschool".into(),
            name: "Old School".into(),
            flavor: "Retro natural teal × orange — 郷愁、ナチュラル".into(),
            palette: [
                Oklch::new(0.16, 0.02, 80.0),
                Oklch::new(0.92, 0.01, 80.0),
                Oklch::new(0.68, 0.12, 145.0),
                Oklch::new(0.75, 0.16, 55.0),
                Oklch::new(0.72, 0.10, 100.0),
            ],
            roles: RoleBindings::default(),
            contrast: 1.0,
            surface_depth: 1.0,
            dark_overrides: SlotOverrides::new(),
            light_overrides: SlotOverrides::new(),
            dark_hero_override: None,
            light_hero_override: None,
        }
    }

    /// Emit canonical KDL v2 text matching `transforms/protocol-compiler.ts`.
    #[must_use]
    pub fn to_kdl_string(&self) -> String {
        let safe_id = sanitize_theme_id(&self.id);
        let display_name = if self.name.trim().is_empty() {
            safe_id.clone()
        } else {
            self.name.clone()
        };
        let mut out = String::with_capacity(1024);
        out.push_str("// Creo Theme Protocol v1 — Single Source of Truth\n");
        let _ = writeln!(
            out,
            "theme \"{}\" name=\"{}\" {{",
            kdl_escape(&safe_id),
            kdl_escape(&display_name)
        );
        if !self.flavor.trim().is_empty() {
            let _ = writeln!(out, "  flavor \"{}\"\n", kdl_escape(&self.flavor));
        }
        out.push_str("  palette {\n");
        for (i, c) in self.palette.iter().enumerate() {
            let _ = writeln!(out, "    c{} \"{}\"", i + 1, c.to_css_string());
        }
        out.push_str("  }\n\n");

        let r = self.roles;
        let _ = writeln!(
            out,
            "  roles canvas={} ink={} primary={} secondary={} tertiary={}",
            (r.canvas % 5) + 1,
            (r.ink % 5) + 1,
            (r.primary % 5) + 1,
            (r.secondary % 5) + 1,
            (r.tertiary % 5) + 1
        );
        let _ = writeln!(
            out,
            "  tuning contrast={} surface-depth={}",
            fmt_num(finite_clamp(self.contrast, 0.75, 1.25, 1.0), 2),
            fmt_num(finite_clamp(self.surface_depth, 0.75, 1.25, 1.0), 2)
        );

        for (mode_str, ov, hero_ov) in [
            ("dark", &self.dark_overrides, &self.dark_hero_override),
            ("light", &self.light_overrides, &self.light_hero_override),
        ] {
            if ov.is_empty() && hero_ov.is_none() {
                let _ = writeln!(out, "  overrides mode=\"{mode_str}\" {{}}");
            } else {
                out.push('\n');
                let _ = writeln!(out, "  overrides mode=\"{mode_str}\" {{");
                for (slot, col) in ov.iter() {
                    let _ = writeln!(
                        out,
                        "    slot \"{}\" \"{}\"",
                        slot.protocol_key(),
                        kdl_escape(&col.to_css_string())
                    );
                }
                if let Some(hero) = hero_ov {
                    let _ = writeln!(out, "    slot \"gradient.hero\" \"{}\"", kdl_escape(hero));
                }
                out.push_str("  }\n");
            }
        }
        out.push_str("}\n");
        out
    }

    /// Parse a KDL v2 `protocol/themes/{id}.kdl` manifest using `kdl-rs`.
    #[cfg(feature = "kdl")]
    pub fn parse_kdl(source: &str) -> Result<Self, String> {
        let doc: kdl::KdlDocument = source.parse().map_err(|e| format!("KDL parse error: {e}"))?;
        let theme_node = doc
            .get("theme")
            .ok_or_else(|| "KDL missing root `theme` node".to_string())?;
        let id = theme_node
            .get(0)
            .and_then(kdl::KdlValue::as_string)
            .map(str::trim)
            .filter(|s| is_valid_theme_slug(s))
            .ok_or_else(|| {
                "`theme` id must be lowercase kebab-case ([a-z0-9-]+)".to_string()
            })?
            .to_string();
        let name = theme_node
            .get("name")
            .and_then(kdl::KdlValue::as_string)
            .unwrap_or(&id)
            .to_string();

        let children = theme_node
            .children()
            .ok_or_else(|| format!("theme `{id}` missing body"))?;
        let flavor = children
            .get("flavor")
            .and_then(|n| n.get(0))
            .and_then(kdl::KdlValue::as_string)
            .unwrap_or("")
            .to_string();

        let pal_children = children
            .get("palette")
            .and_then(kdl::KdlNode::children)
            .ok_or_else(|| format!("theme `{id}` missing `palette` block"))?;
        let mut palette = [Oklch::new(0.0, 0.0, 0.0); 5];
        for (i, key) in ["c1", "c2", "c3", "c4", "c5"].into_iter().enumerate() {
            let raw = pal_children
                .get(key)
                .and_then(|n| n.get(0))
                .and_then(kdl::KdlValue::as_string)
                .ok_or_else(|| format!("theme `{id}` palette missing `{key}`"))?;
            palette[i] = Oklch::parse(raw)
                .ok_or_else(|| format!("theme `{id}` invalid OKLCH for `{key}`: {raw}"))?;
        }

        let mut roles = RoleBindings::recommend(&palette);
        if let Some(rn) = children.get("roles") {
            let read_role = |prop: &str, fallback: usize| -> Result<usize, String> {
                let Some(val) = rn.get(prop) else {
                    return Ok(fallback);
                };
                let n = val
                    .as_integer()
                    .ok_or_else(|| format!("roles.{prop} must be integer 1..5"))?;
                if !(1..=5).contains(&n) {
                    return Err(format!("roles.{prop} must be 1..5 (got {n})"));
                }
                Ok((n - 1) as usize)
            };
            roles = RoleBindings {
                canvas: read_role("canvas", roles.canvas)?,
                ink: read_role("ink", roles.ink)?,
                primary: read_role("primary", roles.primary)?,
                secondary: read_role("secondary", roles.secondary)?,
                tertiary: read_role("tertiary", roles.tertiary)?,
            };
        }

        let mut contrast = 1.0;
        let mut surface_depth = 1.0;
        if let Some(tn) = children.get("tuning") {
            let as_num = |v: &kdl::KdlValue| {
                v.as_float()
                    .or_else(|| v.as_integer().map(|i| i as f64))
            };
            if let Some(c) = tn.get("contrast").and_then(as_num) {
                contrast = finite_clamp(c, 0.75, 1.25, 1.0);
            }
            if let Some(d) = tn.get("surface-depth").and_then(as_num) {
                surface_depth = finite_clamp(d, 0.75, 1.25, 1.0);
            }
        }

        let mut dark_overrides = SlotOverrides::new();
        let mut light_overrides = SlotOverrides::new();
        let mut dark_hero_override = None;
        let mut light_hero_override = None;

        for node in children.nodes() {
            if node.name().value() != "overrides" {
                continue;
            }
            let mode = node
                .get("mode")
                .and_then(kdl::KdlValue::as_string)
                .unwrap_or("");
            let (target_ov, target_hero) = match mode {
                "dark" => (&mut dark_overrides, &mut dark_hero_override),
                "light" => (&mut light_overrides, &mut light_hero_override),
                other => return Err(format!("invalid overrides mode `{other}`")),
            };
            if let Some(ov_children) = node.children() {
                for s_node in ov_children.nodes() {
                    if s_node.name().value() != "slot" {
                        continue;
                    }
                    let Some(k) = s_node.get(0).and_then(kdl::KdlValue::as_string) else {
                        continue;
                    };
                    let Some(v) = s_node.get(1).and_then(kdl::KdlValue::as_string) else {
                        continue;
                    };
                    if k == "gradient.hero" {
                        *target_hero = Some(v.to_string());
                    } else if let Some(slot) = ThemeSlot::from_protocol_key(k) {
                        let parsed = Oklch::parse(v)
                            .ok_or_else(|| format!("invalid override OKLCH `{k}`: {v}"))?;
                        target_ov.set(slot, parsed);
                    } else {
                        return Err(format!("unknown override slot `{k}`"));
                    }
                }
            }
        }

        Ok(Self {
            id,
            name,
            flavor,
            palette,
            roles,
            contrast,
            surface_depth,
            dark_overrides,
            light_overrides,
            dark_hero_override,
            light_hero_override,
        })
    }
}

/// Check whether `id` is a valid lowercase kebab-case theme slug (`[a-z0-9]+(-[a-z0-9]+)*`).
#[must_use]
pub fn is_valid_theme_slug(id: &str) -> bool {
    if id.is_empty() || id.starts_with('-') || id.ends_with('-') || id.contains("--") {
        return false;
    }
    id.bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn kdl_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let code = ch as u32;
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            _ if code <= 0x1F || code == 0x7F => {
                let _ = write!(out, "\\u{{{code:x}}}");
            }
            c => out.push(c),
        }
    }
    out
}

/// Derive all 52 color slots + hero gradient from [`ThemeProtocolSpec`] for `mode`.
///
/// Kept 100% mathematically identical to `deriveThemeFromProtocol` in `transforms/protocol-compiler.ts`.
#[must_use]
pub fn derive_from_protocol(spec: &ThemeProtocolSpec, mode: ThemeMode) -> DerivedTheme {
    let p = &spec.palette;
    let canvas = p[spec.roles.canvas % 5];
    let ink = p[spec.roles.ink % 5];
    let pri = p[spec.roles.primary % 5];
    let sec = p[spec.roles.secondary % 5];
    let ter = p[spec.roles.tertiary % 5];

    let cf = finite_clamp(spec.contrast, 0.75, 1.25, 1.0);
    let df = finite_clamp(spec.surface_depth, 0.75, 1.25, 1.0);

    let nh = normalize_hue(canvas.h);
    let nc = finite_clamp(canvas.c, 0.0, 0.08, 0.02);
    let ink_h = if ink.c > 0.005 {
        normalize_hue(ink.h)
    } else {
        nh
    };

    let mut slots = [Oklch::new(0.0, 0.0, 0.0); ThemeSlot::COUNT];
    for i in 0..5 {
        slots[i] = p[i];
    }

    match mode {
        ThemeMode::Dark => {
            let base_dark_l = if canvas.l <= 0.35 {
                finite_clamp(canvas.l, 0.08, 0.25, 0.15)
            } else {
                0.15
            };
            let bg_base_l = finite_clamp(base_dark_l - (df - 1.0) * 0.08, 0.08, 0.24, 0.15);
            let bg_subtle_l = finite_clamp(bg_base_l + 0.03 * df, 0.11, 0.30, 0.18);
            let surface_l = finite_clamp(bg_base_l + 0.05 * df, 0.13, 0.34, 0.20);
            let bg_emphasis_l = finite_clamp(bg_base_l + 0.13 * df, 0.20, 0.44, 0.28);
            let border_subtle_l = finite_clamp(bg_base_l + 0.10 * cf, 0.18, 0.42, 0.25);
            let border_l = finite_clamp(bg_base_l + 0.15 * cf, 0.22, 0.50, 0.30);

            let base_ink_l = if ink.l >= 0.75 {
                finite_clamp(ink.l, 0.85, 0.99, 0.95)
            } else {
                0.95
            };
            let text_pri_l = finite_clamp(base_ink_l + (cf - 1.0) * 0.10, 0.84, 0.99, 0.95);
            let text_sec_l = finite_clamp(text_pri_l - 0.20, 0.60, 0.88, 0.75);
            let text_ter_l = finite_clamp(text_pri_l - 0.35, 0.45, 0.74, 0.60);
            let text_dis_l = finite_clamp(text_pri_l - 0.50, 0.34, 0.58, 0.45);
            let text_c = finite_clamp(ink.c, 0.0, 0.02, 0.01);

            fill_brand_dark(&mut slots, ThemeSlot::BrandPrimary, pri, bg_base_l, cf);
            fill_brand_dark(&mut slots, ThemeSlot::BrandSecondary, sec, bg_base_l, cf);
            fill_brand_dark(&mut slots, ThemeSlot::BrandTertiary, ter, bg_base_l, cf);

            fill_semantic_dark(&mut slots, ThemeSlot::SemanticSuccess, 0.70, 0.15, 145.0, 0.80, 0.12, bg_base_l, cf);
            fill_semantic_dark(&mut slots, ThemeSlot::SemanticWarning, 0.75, 0.14, 85.0, 0.85, 0.10, bg_base_l, cf);
            fill_semantic_dark(&mut slots, ThemeSlot::SemanticError, 0.70, 0.18, 25.0, 0.85, 0.12, bg_base_l, cf);
            fill_semantic_dark(&mut slots, ThemeSlot::SemanticInfo, 0.70, 0.12, 240.0, 0.85, 0.10, bg_base_l, cf);

            slots[ThemeSlot::SurfaceBgBase.index()] = Oklch::new(bg_base_l, nc, nh);
            slots[ThemeSlot::SurfaceBgSubtle.index()] = Oklch::new(bg_subtle_l, nc, nh);
            slots[ThemeSlot::SurfaceBgEmphasis.index()] = Oklch::new(bg_emphasis_l, nc, nh);
            slots[ThemeSlot::SurfaceSurface.index()] = Oklch::new(surface_l, nc, nh);
            slots[ThemeSlot::SurfaceBorder.index()] = Oklch::new(border_l, nc, nh);
            slots[ThemeSlot::SurfaceBorderSubtle.index()] = Oklch::new(border_subtle_l, nc * 0.75, nh);

            slots[ThemeSlot::TextPrimary.index()] = Oklch::new(text_pri_l, text_c, ink_h);
            slots[ThemeSlot::TextSecondary.index()] = Oklch::new(text_sec_l, text_c, ink_h);
            slots[ThemeSlot::TextTertiary.index()] = Oklch::new(text_ter_l, text_c, ink_h);
            slots[ThemeSlot::TextDisabled.index()] = Oklch::new(text_dis_l, text_c, ink_h);
            slots[ThemeSlot::TextInverse.index()] = Oklch::new(bg_base_l, nc, nh);

            slots[ThemeSlot::ShadowBase.index()] = Oklch::with_alpha(0.0, 0.0, 0.0, 0.30);
            slots[ThemeSlot::ShadowStrong.index()] = Oklch::with_alpha(0.0, 0.0, 0.0, 0.50);

            let focus_l = finite_clamp(0.85 + (cf - 1.0) * 0.08, 0.78, 0.94, 0.85);
            let focus_c = (finite_clamp(pri.c, 0.02, 0.24, 0.12) + 0.02).min(0.24);
            let focus_h = normalize_hue(pri.h);
            slots[ThemeSlot::FocusRingColor.index()] = Oklch::new(focus_l, focus_c, focus_h);
            slots[ThemeSlot::FocusRingHalo.index()] = Oklch::with_alpha(focus_l, focus_c, focus_h, 0.18);
        }
        ThemeMode::Light => {
            let nc_light = finite_clamp(nc * 0.5, 0.0, 0.025, 0.01);
            let bg_base_l = finite_clamp(0.99 - (df - 1.0) * 0.03, 0.94, 1.0, 0.99);
            let bg_subtle_l = finite_clamp(bg_base_l - 0.02 * df, 0.90, 0.99, 0.97);
            let bg_emphasis_l = finite_clamp(bg_base_l - 0.09 * df, 0.82, 0.95, 0.90);
            let border_l = finite_clamp(0.88 - (cf - 1.0) * 0.10, 0.74, 0.93, 0.88);
            let border_subtle_l = finite_clamp(0.92 - (cf - 1.0) * 0.06, 0.82, 0.96, 0.92);

            let text_pri_l = finite_clamp(0.20 - (cf - 1.0) * 0.10, 0.10, 0.30, 0.20);
            let text_sec_l = finite_clamp(0.40 - (cf - 1.0) * 0.12, 0.28, 0.52, 0.40);
            let text_ter_l = finite_clamp(0.55 - (cf - 1.0) * 0.10, 0.42, 0.66, 0.55);
            let text_dis_l = finite_clamp(0.70 - (cf - 1.0) * 0.06, 0.58, 0.78, 0.70);

            fill_brand_light(&mut slots, ThemeSlot::BrandPrimary, pri, cf);
            fill_brand_light(&mut slots, ThemeSlot::BrandSecondary, sec, cf);
            fill_brand_light(&mut slots, ThemeSlot::BrandTertiary, ter, cf);

            fill_semantic_light(&mut slots, ThemeSlot::SemanticSuccess, 0.62, 0.17, 145.0, 0.35, 0.12, cf);
            fill_semantic_light(&mut slots, ThemeSlot::SemanticWarning, 0.72, 0.16, 85.0, 0.40, 0.12, cf);
            fill_semantic_light(&mut slots, ThemeSlot::SemanticError, 0.60, 0.20, 25.0, 0.38, 0.14, cf);
            fill_semantic_light(&mut slots, ThemeSlot::SemanticInfo, 0.60, 0.15, 240.0, 0.38, 0.12, cf);

            slots[ThemeSlot::SurfaceBgBase.index()] = Oklch::new(bg_base_l, nc_light * 0.3, nh);
            slots[ThemeSlot::SurfaceBgSubtle.index()] = Oklch::new(bg_subtle_l, nc_light * 0.5, nh);
            slots[ThemeSlot::SurfaceBgEmphasis.index()] = Oklch::new(bg_emphasis_l, nc_light, nh);
            slots[ThemeSlot::SurfaceSurface.index()] = Oklch::new(1.0, 0.0, nh);
            slots[ThemeSlot::SurfaceBorder.index()] = Oklch::new(border_l, nc_light, nh);
            slots[ThemeSlot::SurfaceBorderSubtle.index()] = Oklch::new(border_subtle_l, nc_light * 0.5, nh);

            slots[ThemeSlot::TextPrimary.index()] = Oklch::new(text_pri_l, (nc_light * 1.5).min(0.025), ink_h);
            slots[ThemeSlot::TextSecondary.index()] = Oklch::new(text_sec_l, (nc_light * 1.5).min(0.025), ink_h);
            slots[ThemeSlot::TextTertiary.index()] = Oklch::new(text_ter_l, nc_light, ink_h);
            slots[ThemeSlot::TextDisabled.index()] = Oklch::new(text_dis_l, nc_light, ink_h);
            slots[ThemeSlot::TextInverse.index()] = Oklch::new(0.98, 0.0, nh);

            slots[ThemeSlot::ShadowBase.index()] = Oklch::with_alpha(0.20, nc_light, nh, 0.08);
            slots[ThemeSlot::ShadowStrong.index()] = Oklch::with_alpha(0.20, nc_light, nh, 0.15);

            let focus_l = finite_clamp(0.45 - (cf - 1.0) * 0.06, 0.34, 0.55, 0.45);
            let focus_c = (finite_clamp(pri.c, 0.02, 0.24, 0.12) + 0.04).min(0.24);
            let focus_h = normalize_hue(pri.h);
            slots[ThemeSlot::FocusRingColor.index()] = Oklch::new(focus_l, focus_c, focus_h);
            slots[ThemeSlot::FocusRingHalo.index()] = Oklch::with_alpha(focus_l, focus_c, focus_h, 0.18);
        }
    }

    let (ov, hero_ov) = match mode {
        ThemeMode::Dark => (&spec.dark_overrides, &spec.dark_hero_override),
        ThemeMode::Light => (&spec.light_overrides, &spec.light_hero_override),
    };
    for slot in ThemeSlot::ALL {
        if let Some(col) = ov.get(slot) {
            slots[slot.index()] = col;
        }
    }

    let h1 = normalize_hue(pri.h);
    let h2 = normalize_hue(ter.h);
    let h3 = normalize_hue(sec.h);
    let hero_gradient = hero_ov.clone().unwrap_or_else(|| {
        let (c1, c2, c3) = match mode {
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
    });

    let creo_theme = materialize_creo_theme(mode, &slots);
    let checks = audit_contrast(&slots);

    DerivedTheme {
        mode,
        slots,
        hero_gradient,
        creo_theme,
        checks,
    }
}

fn fill_brand_dark(
    slots: &mut [Oklch; ThemeSlot::COUNT],
    base_slot: ThemeSlot,
    col: Oklch,
    bg_base_l: f64,
    cf: f64,
) {
    let i = base_slot.index();
    let l = finite_clamp(
        finite_clamp(col.l, 0.58, 0.84, 0.72) + (cf - 1.0) * 0.06,
        0.58,
        0.88,
        0.72,
    );
    let c = finite_clamp(col.c, 0.02, 0.26, 0.12);
    let h = normalize_hue(col.h);
    slots[i] = Oklch::new(l, c, h);
    slots[i + 1] = Oklch::new((l + 0.05).min(0.95), (c + 0.01).min(0.28), h);
    slots[i + 2] = Oklch::new((l - 0.05).max(0.42), (c - 0.01).max(0.01), h);
    slots[i + 3] = Oklch::new((bg_base_l + 0.10).min(0.32), (c * 0.42).min(0.07), h);
}

fn fill_brand_light(
    slots: &mut [Oklch; ThemeSlot::COUNT],
    base_slot: ThemeSlot,
    col: Oklch,
    cf: f64,
) {
    let i = base_slot.index();
    let base_target = finite_clamp(col.l - 0.12, 0.48, 0.72, 0.58);
    let l = finite_clamp(base_target - (cf - 1.0) * 0.06, 0.44, 0.75, 0.58);
    let c = finite_clamp(col.c + 0.02, 0.03, 0.26, 0.14);
    let h = normalize_hue(col.h);
    slots[i] = Oklch::new(l, c, h);
    slots[i + 1] = Oklch::new((l - 0.05).max(0.32), (c + 0.01).min(0.27), h);
    slots[i + 2] = Oklch::new((l - 0.10).max(0.28), (c + 0.02).min(0.28), h);
    slots[i + 3] = Oklch::new(0.95, 0.05, h);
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
    let l = finite_clamp(base_l + (cf - 1.0) * 0.06, 0.60, 0.85, base_l);
    let tl = finite_clamp(text_l + (cf - 1.0) * 0.06, 0.75, 0.94, text_l);
    slots[i] = Oklch::new(l, base_c, hue);
    slots[i + 1] = Oklch::new((l + 0.05).min(0.95), base_c + 0.01, hue);
    slots[i + 2] = Oklch::new((l - 0.05).max(0.45), (base_c - 0.01).max(0.02), hue);
    slots[i + 3] = Oklch::new((bg_base_l + 0.10).min(0.32), (base_c * 0.38).min(0.06), hue);
    slots[i + 4] = Oklch::new(tl, text_c, hue);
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
    let l = finite_clamp(base_l - (cf - 1.0) * 0.05, 0.45, 0.78, base_l);
    let tl = finite_clamp(text_l - (cf - 1.0) * 0.06, 0.25, 0.48, text_l);
    slots[i] = Oklch::new(l, base_c, hue);
    slots[i + 1] = Oklch::new((l - 0.05).max(0.35), (base_c + 0.01).min(0.25), hue);
    slots[i + 2] = Oklch::new((l - 0.10).max(0.30), (base_c + 0.02).min(0.26), hue);
    slots[i + 3] = Oklch::new(0.95, 0.05, hue);
    slots[i + 4] = Oklch::new(tl, text_c, hue);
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

/// Complete derived theme: 52 OKLCH slots + hero gradient + `CreoTheme` + WCAG checks.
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

    /// All 53 CSS custom properties (`--color-*`) ready for live injection.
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
        let mut out = String::with_capacity(8 * 1024);
        out.push_str("{\n");
        out.push_str("  \"color\": {\n");
        out.push_str("    \"themes\": {\n");
        let _ = writeln!(out, "      \"{}\": {{", json_escape(&safe_id));

        let groups: [(ThemeSlotCategory, &[ThemeSlot]); 7] = [
            (
                ThemeSlotCategory::Palette,
                &[
                    ThemeSlot::PaletteC1,
                    ThemeSlot::PaletteC2,
                    ThemeSlot::PaletteC3,
                    ThemeSlot::PaletteC4,
                    ThemeSlot::PaletteC5,
                ],
            ),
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
                    ThemeSlot::BrandTertiary,
                    ThemeSlot::BrandTertiaryHover,
                    ThemeSlot::BrandTertiaryActive,
                    ThemeSlot::BrandTertiarySubtle,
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

        out.push_str("        \"gradient\": {\n");
        out.push_str("          \"hero\": {\n");
        let _ = writeln!(
            out,
            "            \"$value\": \"{}\",",
            json_escape(&self.hero_gradient)
        );
        out.push_str("            \"$type\": \"color\",\n");
        out.push_str(
            "            \"$description\": \"Hero gradient — marketing / splash surfaces\"\n",
        );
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

fn materialize_creo_theme(mode: ThemeMode, slots: &[Oklch; ThemeSlot::COUNT]) -> CreoTheme {
    let r = |slot: ThemeSlot| slots[slot.index()].to_rgb();
    CreoTheme {
        id: match mode {
            ThemeMode::Dark => "custom-dark",
            ThemeMode::Light => "custom-light",
        },
        palette_c1: r(ThemeSlot::PaletteC1),
        palette_c2: r(ThemeSlot::PaletteC2),
        palette_c3: r(ThemeSlot::PaletteC3),
        palette_c4: r(ThemeSlot::PaletteC4),
        palette_c5: r(ThemeSlot::PaletteC5),
        brand_primary: r(ThemeSlot::BrandPrimary),
        brand_primary_hover: r(ThemeSlot::BrandPrimaryHover),
        brand_primary_active: r(ThemeSlot::BrandPrimaryActive),
        brand_primary_subtle: r(ThemeSlot::BrandPrimarySubtle),
        brand_secondary: r(ThemeSlot::BrandSecondary),
        brand_secondary_hover: r(ThemeSlot::BrandSecondaryHover),
        brand_secondary_active: r(ThemeSlot::BrandSecondaryActive),
        brand_secondary_subtle: r(ThemeSlot::BrandSecondarySubtle),
        brand_tertiary: r(ThemeSlot::BrandTertiary),
        brand_tertiary_hover: r(ThemeSlot::BrandTertiaryHover),
        brand_tertiary_active: r(ThemeSlot::BrandTertiaryActive),
        brand_tertiary_subtle: r(ThemeSlot::BrandTertiarySubtle),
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
        (
            "Success / Subtle",
            ThemeSlot::SemanticSuccessText,
            ThemeSlot::SemanticSuccessSubtle,
            4.5,
        ),
        (
            "Error / Subtle",
            ThemeSlot::SemanticErrorText,
            ThemeSlot::SemanticErrorSubtle,
            4.5,
        ),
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
        let mint_primary = Oklch::parse("oklch(0.75 0.12 160)").unwrap();
        assert_eq!(mint_primary.to_rgb(), CreoTheme::MINT_DARK.brand_primary);

        let mint_bg = Oklch::parse("oklch(0.15 0.02 260)").unwrap();
        assert_eq!(mint_bg.to_rgb(), CreoTheme::MINT_DARK.surface_bg_base);
        assert_eq!(mint_bg.to_rgb(), CreoTheme::MINT_DARK.palette_c1);

        let focus_halo = Oklch::parse("oklch(0.85 0.14 160 / 0.18)").unwrap();
        assert_eq!(focus_halo.to_rgb(), CreoTheme::MINT_DARK.focus_ring_halo);
    }

    #[test]
    fn oklch_parse_format_and_mix_work() {
        let c = Oklch::parse("oklch(0.75 0.12 160)").unwrap();
        assert_eq!(c.to_css_string(), "oklch(0.75 0.12 160)");
        let alpha = Oklch::parse("oklch(0.85 0.14 160 / 0.18)").unwrap();
        assert_eq!(alpha.to_css_string(), "oklch(0.85 0.14 160 / 0.18)");

        let a = Oklch::new(0.5, 0.1, 350.0);
        let b = Oklch::new(0.5, 0.1, 10.0);
        let mid = a.mix(b, 0.5);
        assert!(mid.h.abs() < 1e-6 || (mid.h - 360.0).abs() < 1e-6);
    }

    #[test]
    fn all_four_protocol_presets_pass_wcag_and_emit_53_css_vars() {
        for spec in [
            ThemeProtocolSpec::mint(),
            ThemeProtocolSpec::sora(),
            ThemeProtocolSpec::contrast(),
            ThemeProtocolSpec::oldschool(),
        ] {
            for mode in [ThemeMode::Dark, ThemeMode::Light] {
                let derived = derive_from_protocol(&spec, mode);
                assert_eq!(
                    derived.failing_check_count(),
                    0,
                    "{} {:?} failed WCAG: {:?}",
                    spec.id,
                    mode,
                    derived.checks
                );
                assert_eq!(derived.css_vars().len(), ThemeSlot::COUNT + 1);
            }
        }
    }

    #[test]
    fn role_recommendation_and_palette_shuffle_respect_locks() {
        let mut pal = ThemeProtocolSpec::mint().palette;
        let locked_c1 = pal[0];
        let locked_c3 = pal[2];
        let locks = [true, false, true, false, false];
        let _ = shuffle_unlocked_palette(&mut pal, locks, 3);
        assert_eq!(pal[0], locked_c1);
        assert_eq!(pal[2], locked_c3);

        let rec = RoleBindings::recommend(&pal);
        assert_eq!(rec.canvas, 0);
    }

    #[test]
    fn non_finite_inputs_and_control_chars_never_corrupt_output() {
        let bad = Oklch::with_alpha(f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::NAN);
        assert_eq!(bad.to_css_string(), "oklch(0 0 0)");

        let mut spec = ThemeProtocolSpec::mint();
        spec.contrast = f64::INFINITY;
        spec.palette[2].h = f64::NAN;
        let mut derived = derive_from_protocol(&spec, ThemeMode::Dark);
        derived.hero_gradient = "ok\x00\x1fgrad".to_string();
        let json = derived.to_dtcg_json("safe");
        assert!(!json.contains("NaN"));
        assert!(!json.contains("Infinity"));
        assert!(json.contains("\\u0000\\u001f"));
    }

    #[cfg(feature = "kdl")]
    #[test]
    fn rust_kdl_protocol_matches_compiled_dtcg_json_byte_for_byte_across_all_8_themes() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for fam in ["mint", "sora", "contrast", "oldschool"] {
            let kdl_path = root.join(format!("protocol/themes/{fam}.kdl"));
            let raw_kdl = std::fs::read_to_string(&kdl_path).expect("read kdl");
            let spec = ThemeProtocolSpec::parse_kdl(&raw_kdl).expect("parse kdl");

            // Roundtrip KDL check
            let reparsed = ThemeProtocolSpec::parse_kdl(&spec.to_kdl_string()).expect("reparse kdl");
            assert_eq!(reparsed, spec);

            for mode in [ThemeMode::Dark, ThemeMode::Light] {
                let tid = format!("{fam}-{}", mode.suffix());
                let rust_json = derive_from_protocol(&spec, mode).to_dtcg_json(&tid);
                let disk_json = std::fs::read_to_string(
                    root.join(format!("tokens/color/themes/{tid}.json")),
                )
                .expect("read compiled dtcg json");
                assert_eq!(
                    rust_json, disk_json,
                    "Rust vs JS protocol compiler drift on {tid}"
                );
            }
        }
    }

    #[cfg(feature = "kdl")]
    #[test]
    fn kdl_escaping_and_slug_validation_roundtrip_and_reject_bad_inputs() {
        let mut spec = ThemeProtocolSpec::mint();
        spec.flavor = "Line1\nLine2\t\"q\"\x07".into();
        let reparsed = ThemeProtocolSpec::parse_kdl(&spec.to_kdl_string()).expect("roundtrip");
        assert_eq!(reparsed.flavor, spec.flavor);

        assert!(ThemeProtocolSpec::parse_kdl("theme \"../evil\" { palette {} }").is_err());
        assert!(
            ThemeProtocolSpec::parse_kdl(
                "theme \"bad\" { palette { c1 \"oklch(0 0 0)\" c2 \"oklch(0 0 0)\" c3 \"oklch(0 0 0)\" c4 \"oklch(0 0 0)\" c5 \"oklch(0 0 0)\" } overrides mode=\"dark\" { slot \"brand.unknown\" \"oklch(0.5 0.1 10)\" } }"
            )
            .is_err()
        );
    }
}
