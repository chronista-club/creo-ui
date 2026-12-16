//! Physical Control Shape contract (`Knob` / `Fader` / `Button` + `MiniLcd` + `ControlColor`)
//! and 1-line GPUI View Mixin (`.controls(...)` / `cx.control(&SPEC)`).
//!
//! Spec: `mem_1Ci5qip7DjFcXFq2uomTGr` (VP × creo-ui × lnx).

use std::marker::PhantomData;

use creo_ui::{CreoTheme, tokens::Rgb};
use gpui::{App, Div, InteractiveElement, MouseButton, SharedString, Stateful, Styled, Window};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    editor_host::{
        CreoAppEditorExt, EditorFieldConstraints, EditorFieldSpec, EditorHostCore, EditorMode,
        apply_editor_outline_styled,
    },
    primitives::slider::{decimals_of, round_to_decimals},
    theme::{CreoAppThemeExt, to_rgba},
};

/// Wire-level physical control shape hint attached to [`EditorFieldSpec`] / `LinkField`.
///
/// Strictly limited to 3 interaction families (`Knob`, `Fader`, `Button::{Toggle, Trigger}`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum ControlShape {
    /// Rotary control (continuous, bipolar center-detent, or discrete steps).
    Knob,
    /// Linear stroke control (width, height, padding, opacity, level).
    Fader,
    /// Latching ON/OFF button.
    Toggle,
    /// Momentary single-shot trigger action.
    Trigger,
}

impl ControlShape {
    /// Returns `true` when this shape maps to a continuous or discrete rotary/linear hardware slot.
    #[inline]
    #[must_use]
    pub const fn is_continuous_or_stepped(self) -> bool {
        matches!(self, Self::Knob | Self::Fader)
    }

    /// Returns `true` when this shape requires Soft-Takeover Pickup on non-motorized hardware.
    #[inline]
    #[must_use]
    pub const fn needs_pickup_when_non_motorized(self) -> bool {
        matches!(self, Self::Knob | Self::Fader)
    }
}

/// Semantic accent color resolved dynamically from the active [`CreoTheme`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum ControlSemanticColor {
    Brand,
    Info,
    Success,
    Warning,
    Error,
}

impl ControlSemanticColor {
    #[inline]
    #[must_use]
    pub const fn resolve_rgb(self, theme: &CreoTheme) -> Rgb {
        match self {
            Self::Brand => theme.brand_primary,
            Self::Info => theme.semantic_info,
            Self::Success => theme.semantic_success,
            Self::Warning => theme.semantic_warning,
            Self::Error => theme.semantic_error,
        }
    }
}

/// Color display attribute attached to any control (`Rgb` or theme semantic color).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlColor {
    Rgb(Rgb),
    Semantic(ControlSemanticColor),
}

impl ControlColor {
    #[inline]
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::Rgb(Rgb::new(r, g, b))
    }

    #[inline]
    #[must_use]
    pub const fn resolve_rgb(self, theme: &CreoTheme) -> Rgb {
        match self {
            Self::Rgb(rgb) => rgb,
            Self::Semantic(sem) => sem.resolve_rgb(theme),
        }
    }

    #[must_use]
    pub fn to_hex(self, theme: &CreoTheme) -> String {
        let c = self.resolve_rgb(theme);
        format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
    }
}

/// Fixed 8-color scribble-strip palette of Behringer X-Touch (MCU `0x72` command).
///
/// Order matches `lnx-gear::gear_profile::xtouch::STRIP_COLORS`:
/// `0=Off, 1=Red, 2=Green, 3=Yellow, 4=Blue, 5=Purple, 6=Cyan, 7=White`.
pub const XTOUCH_STRIP_PALETTE: [u32; 8] = [
    0x000000, 0xFF0000, 0x00FF00, 0xFFFF00, 0x0000FF, 0xFF00FF, 0x00FFFF, 0xFFFFFF,
];

/// Quantized hardware color representation across device tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantizedHardwareColor {
    /// Full 24-bit RGB (screen / full-color LED hardware).
    FullRgb(Rgb),
    /// Behringer X-Touch 8-color scribble strip index (`0..=7`).
    XTouch8(u8),
    /// Single-color LED ON/OFF (e.g. nanoKONTROL2 / LPD8).
    MonochromeLed(bool),
}

/// Quantize `rgb` into the nearest Behringer X-Touch 8-color strip index (`0..=7`).
#[must_use]
pub fn quantize_rgb_to_xtouch8(rgb: Rgb) -> u8 {
    let mut best_index = 0usize;
    let mut best_dist = i64::MAX;
    for (idx, &hex) in XTOUCH_STRIP_PALETTE.iter().enumerate() {
        let cr = ((hex >> 16) & 0xFF) as i64;
        let cg = ((hex >> 8) & 0xFF) as i64;
        let cb = (hex & 0xFF) as i64;
        let dr = i64::from(rgb.r) - cr;
        let dg = i64::from(rgb.g) - cg;
        let db = i64::from(rgb.b) - cb;
        let dist = dr * dr + dg * dg + db * db;
        if dist < best_dist {
            best_dist = dist;
            best_index = idx;
        }
    }
    best_index as u8
}

/// Quantize `rgb` into a monochrome LED ON/OFF state based on perceived luminance.
#[inline]
#[must_use]
pub fn quantize_rgb_to_monochrome_led(rgb: Rgb) -> bool {
    let lum = 0.2126 * f32::from(rgb.r) + 0.7152 * f32::from(rgb.g) + 0.0722 * f32::from(rgb.b);
    lum >= 24.0
}

/// Mini LCD display contract shared 1:1 between physical track LCDs (ROTO / X-Touch)
/// and Creo Inspector's Ground (`地`) UI layer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MiniLcd {
    /// Optional explicit `1..=12` printable-ASCII short key (e.g. `"SIDEBAR W"`).
    pub short: Option<String>,
}

impl MiniLcd {
    #[must_use]
    pub fn new(short: impl Into<String>) -> Self {
        Self {
            short: normalize_short_ascii_12(&short.into()),
        }
    }

    /// Resolve the canonical `1..=12` printable-ASCII key for hardware LCD & Inspector Ground.
    #[must_use]
    pub fn resolve_label(
        &self,
        label: &str,
        field_id: &str,
        css_var: Option<&str>,
        seat_num: usize,
    ) -> String {
        derive_mini_lcd_label(self.short.as_deref(), label, field_id, css_var, seat_num)
    }
}

fn is_printable_ascii(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| (0x20..=0x7E).contains(&b))
}

fn clip_ascii_12(s: &str) -> String {
    let clipped: String = s
        .chars()
        .filter(|c| c.is_ascii() && !c.is_ascii_control())
        .take(12)
        .collect();
    clipped.trim().to_string()
}

/// Normalize a raw short label to `1..=12` printable ASCII characters with collapsed spaces.
#[must_use]
pub fn normalize_short_ascii_12(raw: &str) -> Option<String> {
    let mut collapsed = String::new();
    let mut prev_space = true;
    for ch in raw.chars() {
        if !ch.is_ascii() || ch.is_ascii_control() {
            continue;
        }
        if ch.is_ascii_whitespace() {
            if !prev_space {
                collapsed.push(' ');
                prev_space = true;
            }
        } else {
            collapsed.push(ch);
            prev_space = false;
        }
    }
    let out = clip_ascii_12(collapsed.trim());
    (!out.is_empty()).then_some(out)
}

fn split_identifier_words(segment: &str) -> Vec<String> {
    let mut words = Vec::new();
    for token in segment.split(|c: char| !c.is_ascii_alphanumeric()) {
        if token.is_empty() {
            continue;
        }
        let bytes = token.as_bytes();
        let mut start = 0usize;
        for i in 1..bytes.len() {
            let prev = bytes[i - 1];
            let curr = bytes[i];
            let lower_or_digit_to_upper =
                (prev.is_ascii_lowercase() || prev.is_ascii_digit()) && curr.is_ascii_uppercase();
            let acronym_to_word = prev.is_ascii_uppercase()
                && curr.is_ascii_uppercase()
                && bytes.get(i + 1).is_some_and(u8::is_ascii_lowercase);
            if lower_or_digit_to_upper || acronym_to_word {
                words.push(token[start..i].to_ascii_uppercase());
                start = i;
            }
        }
        words.push(token[start..].to_ascii_uppercase());
    }
    words
}

fn abbreviate_lcd_word(word: &str) -> &str {
    match word {
        "POINT" => "PT",
        "SELECTION" => "SEL",
        "BACKGROUND" => "BG",
        "FOREGROUND" => "FG",
        "TYPOGRAPHY" => "TYPE",
        "INTENSITY" => "INTENS",
        "SHARPNESS" => "SHARP",
        "BRIGHTNESS" => "BRIGHT",
        "SATURATION" => "SAT",
        "FREQUENCY" => "FREQ",
        "AMPLITUDE" => "AMP",
        "DURATION" => "DUR",
        "VELOCITY" => "VEL",
        "OPACITY" => "OPAC",
        "PADDING" => "PAD",
        "MARGIN" => "MARG",
        "RADIUS" => "RAD",
        "BORDER" => "BDR",
        _ => word,
    }
}

fn humanize_identifier_12(raw: &str) -> Option<String> {
    let cleaned = raw
        .trim()
        .trim_start_matches('-')
        .trim_start_matches('_')
        .replace("__", ".");
    let ascii: String = cleaned
        .chars()
        .filter(|c| c.is_ascii() && !c.is_ascii_control())
        .collect();
    let ascii = ascii.trim();
    if ascii.is_empty() {
        return None;
    }

    let path_segments: Vec<&str> = ascii.split('.').filter(|p| !p.is_empty()).collect();
    if path_segments.is_empty() {
        return None;
    }
    let tail_slice = if path_segments.len() >= 2 {
        &path_segments[path_segments.len() - 2..]
    } else {
        &path_segments[..]
    };

    let mut words: Vec<String> = tail_slice
        .iter()
        .flat_map(|seg| split_identifier_words(seg))
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        return None;
    }

    let joined = words.join(" ");
    if joined.len() <= 12 {
        return Some(joined);
    }

    if words.len() >= 2
        && matches!(
            words.last().map(String::as_str),
            Some("SEC" | "MS" | "PX" | "PCT" | "VAL")
        )
    {
        words.pop();
        let without_unit = words.join(" ");
        if without_unit.len() <= 12 {
            return Some(without_unit);
        }
    }

    for idx in 0..words.len() {
        let abbr = abbreviate_lcd_word(&words[idx]);
        if abbr != words[idx] {
            words[idx] = abbr.to_owned();
            let candidate = words.join(" ");
            if candidate.len() <= 12 {
                return Some(candidate);
            }
        }
    }

    if words.len() >= 2 {
        let non_last = words.len() - 1;
        for idx in 0..non_last {
            if words[idx].len() > 3 {
                words[idx].truncate(3);
            }
            let candidate = words.join(" ");
            if candidate.len() <= 12 {
                return Some(candidate);
            }
        }
    }

    let clipped = clip_ascii_12(&words.join(" "));
    (!clipped.is_empty()).then_some(clipped)
}

/// Single SSOT derivation for a `1..=12` printable-ASCII key shared 1:1 between
/// physical Mini LCDs (ROTO-CONTROL / X-Touch) and Creo Inspector Ground UI.
#[must_use]
pub fn derive_mini_lcd_label(
    short: Option<&str>,
    label: &str,
    field_id: &str,
    css_var: Option<&str>,
    seat_num: usize,
) -> String {
    if let Some(explicit) = short.and_then(normalize_short_ascii_12) {
        return explicit;
    }

    let trimmed = label.trim();
    if is_printable_ascii(trimmed) {
        let out = clip_ascii_12(trimmed);
        if !out.is_empty() {
            return out;
        }
    }

    for candidate in [Some(field_id), css_var] {
        if let Some(humanized) = candidate.and_then(humanize_identifier_12) {
            return humanized;
        }
    }

    format!("KNOB {seat_num}")
}

/// Format a control value identically for Mini LCD readout and Inspector Ground UI.
#[must_use]
pub fn format_mini_lcd_value(value: &Value, step: Option<f64>, unit: Option<&str>) -> String {
    match value {
        Value::Number(n) => {
            let num = n.as_f64().unwrap_or(0.0);
            let decimals = step.map_or(2, decimals_of);
            let rounded = round_to_decimals(num, decimals);
            let num_str = if decimals == 0 {
                format!("{rounded:.0}")
            } else {
                let s = format!("{rounded:.decimals$}");
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            };
            match unit.filter(|u| !u.is_empty()) {
                Some(u) => format!("{num_str}{u}"),
                None => num_str,
            }
        }
        Value::Bool(b) => if *b { "ON" } else { "OFF" }.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Detailed interaction kind for the 3 physical control primitives.
#[derive(Debug, Clone, PartialEq)]
pub enum ControlKind {
    /// Rotary knob: continuous (`min..=max`, optional bipolar `center_detent`) or stepped choices.
    Knob {
        initial: Value,
        min: Option<f64>,
        max: Option<f64>,
        step: Option<f64>,
        unit: Option<String>,
        center_detent: Option<bool>,
        steps: Option<Vec<String>>,
    },
    /// Linear fader stroke (`min..=max`, `step`, `unit`).
    Fader {
        initial: f64,
        min: f64,
        max: f64,
        step: Option<f64>,
        unit: Option<String>,
    },
    /// Button: latching `Toggle` (`bool`) or momentary `Trigger` action.
    Button { mode: ButtonControlMode },
}

/// Button interaction mode (`Toggle` or `Trigger`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonControlMode {
    Toggle { initial: bool },
    Trigger,
}

impl ControlKind {
    #[inline]
    #[must_use]
    pub const fn shape(&self) -> ControlShape {
        match self {
            Self::Knob { .. } => ControlShape::Knob,
            Self::Fader { .. } => ControlShape::Fader,
            Self::Button {
                mode: ButtonControlMode::Toggle { .. },
            } => ControlShape::Toggle,
            Self::Button {
                mode: ButtonControlMode::Trigger,
            } => ControlShape::Trigger,
        }
    }

    #[inline]
    #[must_use]
    pub const fn is_hardware_bindable(&self) -> bool {
        match self {
            Self::Knob { .. } | Self::Fader { .. } | Self::Button { .. } => true,
        }
    }
}

/// Type-erased declarative control definition passed to `.controls(id, label, &[...], window, cx)`.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlDef {
    pub id: String,
    pub label: String,
    pub kind: ControlKind,
    pub lcd: MiniLcd,
    pub color: Option<ControlColor>,
    pub css_var: Option<String>,
    pub is_global: bool,
}

impl ControlDef {
    /// Declare a continuous rotary knob (`min..=max`).
    #[must_use]
    pub fn knob(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f64,
        min: f64,
        max: f64,
    ) -> Self {
        let safe_init = if initial.is_finite() { initial } else { 0.0 };
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Knob {
                initial: json!(safe_init),
                min: min.is_finite().then_some(min),
                max: max.is_finite().then_some(max),
                step: None,
                unit: None,
                center_detent: None,
                steps: None,
            },
            lcd: MiniLcd::default(),
            color: None,
            css_var: None,
            is_global: false,
        }
    }

    /// Declare a bipolar rotary knob with physical center-detent click (`center_detent = true`).
    #[must_use]
    pub fn bipolar_knob(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f64,
        min: f64,
        max: f64,
    ) -> Self {
        Self::knob(id, label, initial, min, max).center_detent(true)
    }

    /// Declare a stepped rotary selector knob (`2..=16` choices).
    #[must_use]
    pub fn stepped_knob<S: Into<String>>(
        id: impl Into<String>,
        label: impl Into<String>,
        steps: impl IntoIterator<Item = S>,
        initial: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Knob {
                initial: Value::String(initial.into()),
                min: None,
                max: None,
                step: None,
                unit: None,
                center_detent: None,
                steps: Some(steps.into_iter().map(Into::into).collect()),
            },
            lcd: MiniLcd::default(),
            color: None,
            css_var: None,
            is_global: false,
        }
    }

    /// Declare a linear fader (`min..=max`) for stroke / dimension / opacity / level controls.
    #[must_use]
    pub fn fader(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f64,
        min: f64,
        max: f64,
    ) -> Self {
        let safe_init = if initial.is_finite() { initial } else { 0.0 };
        let safe_min = if min.is_finite() { min } else { 0.0 };
        let safe_max = if max.is_finite() { max } else { 100.0 };
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Fader {
                initial: safe_init,
                min: safe_min,
                max: safe_max,
                step: None,
                unit: None,
            },
            lcd: MiniLcd::default(),
            color: None,
            css_var: None,
            is_global: false,
        }
    }

    /// Declare a latching ON/OFF toggle button.
    #[must_use]
    pub fn toggle(id: impl Into<String>, label: impl Into<String>, initial: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Button {
                mode: ButtonControlMode::Toggle { initial },
            },
            lcd: MiniLcd::default(),
            color: None,
            css_var: None,
            is_global: false,
        }
    }

    /// Declare a momentary single-shot trigger button.
    #[must_use]
    pub fn trigger(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: ControlKind::Button {
                mode: ButtonControlMode::Trigger,
            },
            lcd: MiniLcd::default(),
            color: None,
            css_var: None,
            is_global: false,
        }
    }

    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        let valid = (step.is_finite() && step > 0.0).then_some(step);
        match &mut self.kind {
            ControlKind::Knob { step: s, .. } | ControlKind::Fader { step: s, .. } => *s = valid,
            ControlKind::Button { .. } => {}
        }
        self
    }

    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        let u = Some(unit.into());
        match &mut self.kind {
            ControlKind::Knob { unit: target, .. } | ControlKind::Fader { unit: target, .. } => {
                *target = u;
            }
            ControlKind::Button { .. } => {}
        }
        self
    }

    #[must_use]
    pub fn center_detent(mut self, enabled: bool) -> Self {
        if let ControlKind::Knob { center_detent, .. } = &mut self.kind {
            *center_detent = Some(enabled);
        }
        self
    }

    /// Set the explicit `1..=12` ASCII Mini LCD short key.
    #[must_use]
    pub fn lcd(mut self, short: impl Into<String>) -> Self {
        self.lcd = MiniLcd::new(short);
        self
    }

    /// Set a direct or semantic accent color for hardware & Inspector cues.
    #[must_use]
    pub fn color(mut self, color: ControlColor) -> Self {
        self.color = Some(color);
        self
    }

    #[must_use]
    pub fn semantic_color(self, color: ControlSemanticColor) -> Self {
        self.color(ControlColor::Semantic(color))
    }

    #[must_use]
    pub fn rgb(self, r: u8, g: u8, b: u8) -> Self {
        self.color(ControlColor::rgb(r, g, b))
    }

    #[must_use]
    pub fn css_var(mut self, css_var: impl Into<String>) -> Self {
        self.css_var = Some(css_var.into());
        self
    }

    /// Mark this control as a `global` (surface-wide) control rather than component-scoped.
    #[must_use]
    pub const fn global(mut self) -> Self {
        self.is_global = true;
        self
    }

    /// Convert into wire-compatible [`EditorFieldSpec`] preserving `controlShape`, `centerDetent`,
    /// `short` (Mini LCD key), and `accent` (`#RRGGBB`).
    #[must_use]
    pub fn to_editor_field_spec(
        &self,
        group: Option<&str>,
        order: i64,
        theme: Option<&CreoTheme>,
    ) -> EditorFieldSpec {
        let mut spec = match &self.kind {
            ControlKind::Knob {
                initial,
                min,
                max,
                step,
                unit,
                center_detent,
                steps,
            } => {
                let mut f = if let Some(opts) = steps {
                    let init_str = initial.as_str().unwrap_or("");
                    let safe_str = if !opts.is_empty() && !opts.iter().any(|o| o == init_str) {
                        opts[0].as_str()
                    } else {
                        init_str
                    };
                    EditorFieldSpec::select(&self.id, &self.label, opts.clone(), safe_str)
                } else {
                    let raw_init = initial.as_f64().unwrap_or(0.0);
                    let clamped_init = clamp_and_snap_number(self, raw_init);
                    let mut n = EditorFieldSpec::number(
                        &self.id,
                        &self.label,
                        clamped_init,
                        min.unwrap_or(0.0),
                        max.unwrap_or(100.0),
                        step.unwrap_or(0.0),
                    );
                    if let Some(c) = &mut n.constraints {
                        c.min = *min;
                        c.max = *max;
                        c.step = *step;
                        c.unit = unit.clone();
                    }
                    n
                };
                f.control_shape = Some(ControlShape::Knob);
                f.center_detent = *center_detent;
                f
            }
            ControlKind::Fader {
                initial,
                min,
                max,
                step,
                unit,
            } => {
                let clamped_init = clamp_and_snap_number(self, *initial);
                let mut f = EditorFieldSpec::number(
                    &self.id,
                    &self.label,
                    clamped_init,
                    *min,
                    *max,
                    step.unwrap_or(0.0),
                );
                f.constraints = Some(EditorFieldConstraints {
                    min: min.is_finite().then_some(*min),
                    max: max.is_finite().then_some(*max),
                    step: step.filter(|s| s.is_finite() && *s > 0.0),
                    unit: unit.clone(),
                    options: None,
                });
                f.control_shape = Some(ControlShape::Fader);
                f
            }
            ControlKind::Button {
                mode: ButtonControlMode::Toggle { initial },
            } => {
                let mut f = EditorFieldSpec::boolean(&self.id, &self.label, *initial);
                f.control_shape = Some(ControlShape::Toggle);
                f
            }
            ControlKind::Button {
                mode: ButtonControlMode::Trigger,
            } => {
                let mut f = EditorFieldSpec::trigger(&self.id, &self.label);
                f.control_shape = Some(ControlShape::Trigger);
                f
            }
        };

        spec.semantic = if self.is_global {
            "global".to_string()
        } else {
            "tool".to_string()
        };
        spec.scope = Some(if self.is_global {
            "token".to_string()
        } else {
            "component".to_string()
        });
        if self.is_global {
            spec.group = Some("global".to_string());
        } else if let Some(g) = group {
            spec.group = Some(g.to_string());
        }
        spec.order = if self.is_global { None } else { Some(order) };
        if let Some(short) = &self.lcd.short {
            spec.short = Some(short.clone());
        }
        if let Some(color) = self.color {
            let resolved_theme = theme.unwrap_or(&CreoTheme::MINT_DARK);
            spec.accent = Some(color.to_hex(resolved_theme));
        }
        if let Some(var) = &self.css_var {
            spec.css_var = Some(var.clone());
        }
        spec
    }
}

/// Strongly typed control specification allowing `cx.control(&SPEC)` to return a clamped,
/// type-safe live value directly inside a GPUI View's `render()`.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlSpec<T> {
    def: ControlDef,
    _marker: PhantomData<T>,
}

impl<T> ControlSpec<T> {
    #[inline]
    #[must_use]
    pub fn id(&self) -> &str {
        &self.def.id
    }

    #[inline]
    #[must_use]
    pub fn label(&self) -> &str {
        &self.def.label
    }

    #[inline]
    #[must_use]
    pub fn def(&self) -> ControlDef {
        self.def.clone()
    }

    #[inline]
    #[must_use]
    pub fn as_def(&self) -> &ControlDef {
        &self.def
    }

    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.def = self.def.step(step);
        self
    }

    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.def = self.def.unit(unit);
        self
    }

    #[must_use]
    pub fn center_detent(mut self, enabled: bool) -> Self {
        self.def = self.def.center_detent(enabled);
        self
    }

    #[must_use]
    pub fn lcd(mut self, short: impl Into<String>) -> Self {
        self.def = self.def.lcd(short);
        self
    }

    #[must_use]
    pub fn color(mut self, color: ControlColor) -> Self {
        self.def = self.def.color(color);
        self
    }

    #[must_use]
    pub fn semantic_color(mut self, color: ControlSemanticColor) -> Self {
        self.def = self.def.semantic_color(color);
        self
    }

    #[must_use]
    pub fn rgb(mut self, r: u8, g: u8, b: u8) -> Self {
        self.def = self.def.rgb(r, g, b);
        self
    }

    #[must_use]
    pub fn css_var(mut self, css_var: impl Into<String>) -> Self {
        self.def = self.def.css_var(css_var);
        self
    }

    #[must_use]
    pub fn global(mut self) -> Self {
        self.def = self.def.global();
        self
    }
}

impl<T> From<&ControlSpec<T>> for ControlDef {
    fn from(spec: &ControlSpec<T>) -> Self {
        spec.def.clone()
    }
}

impl<T> From<ControlSpec<T>> for ControlDef {
    fn from(spec: ControlSpec<T>) -> Self {
        spec.def
    }
}

impl ControlSpec<f32> {
    #[must_use]
    pub fn knob(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f32,
        min: f32,
        max: f32,
    ) -> Self {
        Self {
            def: ControlDef::knob(
                id,
                label,
                f64::from(initial),
                f64::from(min),
                f64::from(max),
            ),
            _marker: PhantomData,
        }
    }

    #[must_use]
    pub fn bipolar_knob(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f32,
        min: f32,
        max: f32,
    ) -> Self {
        Self {
            def: ControlDef::bipolar_knob(
                id,
                label,
                f64::from(initial),
                f64::from(min),
                f64::from(max),
            ),
            _marker: PhantomData,
        }
    }

    #[must_use]
    pub fn fader(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f32,
        min: f32,
        max: f32,
    ) -> Self {
        Self {
            def: ControlDef::fader(
                id,
                label,
                f64::from(initial),
                f64::from(min),
                f64::from(max),
            ),
            _marker: PhantomData,
        }
    }
}

impl ControlSpec<f64> {
    #[must_use]
    pub fn knob_f64(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f64,
        min: f64,
        max: f64,
    ) -> Self {
        Self {
            def: ControlDef::knob(id, label, initial, min, max),
            _marker: PhantomData,
        }
    }

    #[must_use]
    pub fn fader_f64(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f64,
        min: f64,
        max: f64,
    ) -> Self {
        Self {
            def: ControlDef::fader(id, label, initial, min, max),
            _marker: PhantomData,
        }
    }
}

impl ControlSpec<bool> {
    #[must_use]
    pub fn toggle(id: impl Into<String>, label: impl Into<String>, initial: bool) -> Self {
        Self {
            def: ControlDef::toggle(id, label, initial),
            _marker: PhantomData,
        }
    }
}

impl ControlSpec<String> {
    #[must_use]
    pub fn stepped_knob<S: Into<String>>(
        id: impl Into<String>,
        label: impl Into<String>,
        steps: impl IntoIterator<Item = S>,
        initial: impl Into<String>,
    ) -> Self {
        Self {
            def: ControlDef::stepped_knob(id, label, steps, initial),
            _marker: PhantomData,
        }
    }
}

impl ControlSpec<u64> {
    /// Momentary trigger button whose read value is the monotonic firing count (`0` initially).
    #[must_use]
    pub fn trigger(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            def: ControlDef::trigger(id, label),
            _marker: PhantomData,
        }
    }
}

fn clamp_and_snap_number(def: &ControlDef, raw: f64) -> f64 {
    let (initial, min_b, max_b, step_b) = match &def.kind {
        ControlKind::Knob {
            initial,
            min,
            max,
            step,
            ..
        } => (initial.as_f64().unwrap_or(0.0), *min, *max, *step),
        ControlKind::Fader {
            initial,
            min,
            max,
            step,
            ..
        } => (
            *initial,
            min.is_finite().then_some(*min),
            max.is_finite().then_some(*max),
            *step,
        ),
        ControlKind::Button { .. } => (0.0, None, None, None),
    };

    let mut val = if raw.is_finite() { raw } else { initial };
    if let (Some(min), Some(max)) = (min_b, max_b)
        && min > max
    {
        return min;
    }
    if let Some(min) = min_b {
        val = val.max(min);
    }
    if let Some(max) = max_b {
        val = val.min(max);
    }
    if let Some(step) = step_b.filter(|s| s.is_finite() && *s > 0.0) {
        let base = min_b.unwrap_or(0.0);
        let mut snapped = base + ((val - base) / step).round() * step;
        if let Some(min) = min_b {
            snapped = snapped.max(min);
        }
        if let Some(max) = max_b {
            snapped = snapped.min(max);
        }
        val = round_to_decimals(snapped, decimals_of(step));
    }
    if val == 0.0 {
        val = 0.0;
    }
    val
}

/// Trait implemented for value types readable via `cx.control(&SPEC)`.
pub trait ControlValue: Sized {
    fn fallback_value(def: &ControlDef) -> Self;
    fn read_from_core(core: &EditorHostCore, def: &ControlDef) -> Self;
}

impl ControlValue for f64 {
    fn fallback_value(def: &ControlDef) -> Self {
        let init = match &def.kind {
            ControlKind::Knob { initial, .. } => initial.as_f64().unwrap_or(0.0),
            ControlKind::Fader { initial, .. } => *initial,
            ControlKind::Button { .. } => 0.0,
        };
        clamp_and_snap_number(def, init)
    }

    fn read_from_core(core: &EditorHostCore, def: &ControlDef) -> Self {
        let fallback = Self::fallback_value(def);
        let raw = core.get_number(&def.id, fallback);
        clamp_and_snap_number(def, raw)
    }
}

fn clamp_f64_to_finite_f32(v: f64, fallback: f32) -> f32 {
    let safe_fb = if fallback.is_finite() { fallback } else { 0.0 };
    if !v.is_finite() {
        return safe_fb;
    }
    let clamped = v.clamp(f64::from(f32::MIN), f64::from(f32::MAX)) as f32;
    if clamped.is_finite() {
        clamped
    } else {
        safe_fb
    }
}

impl ControlValue for f32 {
    fn fallback_value(def: &ControlDef) -> Self {
        let fb64 = <f64 as ControlValue>::fallback_value(def);
        clamp_f64_to_finite_f32(fb64, 0.0)
    }

    fn read_from_core(core: &EditorHostCore, def: &ControlDef) -> Self {
        let fb = Self::fallback_value(def);
        let v64 = <f64 as ControlValue>::read_from_core(core, def);
        clamp_f64_to_finite_f32(v64, fb)
    }
}

impl ControlValue for bool {
    fn fallback_value(def: &ControlDef) -> Self {
        match &def.kind {
            ControlKind::Button {
                mode: ButtonControlMode::Toggle { initial },
            } => *initial,
            _ => false,
        }
    }

    fn read_from_core(core: &EditorHostCore, def: &ControlDef) -> Self {
        core.get_bool(&def.id, Self::fallback_value(def))
    }
}

impl ControlValue for String {
    fn fallback_value(def: &ControlDef) -> Self {
        match &def.kind {
            ControlKind::Knob { initial, steps, .. } => {
                let raw = initial.as_str().unwrap_or("");
                if let Some(opts) = steps
                    && !opts.is_empty()
                    && !opts.iter().any(|o| o == raw)
                {
                    return opts[0].clone();
                }
                raw.to_string()
            }
            _ => String::new(),
        }
    }

    fn read_from_core(core: &EditorHostCore, def: &ControlDef) -> Self {
        let fallback = Self::fallback_value(def);
        let candidate = core.get_string(&def.id, &fallback);
        if let ControlKind::Knob {
            steps: Some(opts), ..
        } = &def.kind
            && !opts.is_empty()
            && !opts.iter().any(|o| o == &candidate)
        {
            return fallback;
        }
        candidate
    }
}

impl ControlValue for u64 {
    fn fallback_value(_def: &ControlDef) -> Self {
        0
    }

    fn read_from_core(core: &EditorHostCore, def: &ControlDef) -> Self {
        core.get_value(&def.id).and_then(Value::as_u64).unwrap_or(0)
    }
}

/// Extension trait on `gpui::App` (and `Context<T>` via `Deref`) for reading typed, clamped control values.
pub trait CreoControlReaderExt {
    /// Read the live, clamped value of `spec` from the active [`CreoEditorHost`],
    /// falling back to `spec`'s clamped initial value when offline or unregistered.
    fn control<T: ControlValue>(&self, spec: &ControlSpec<T>) -> T;

    /// Returns `true` once each time a `Trigger` control's firing counter changes from `last_seen`.
    fn consume_trigger(&self, spec: &ControlSpec<u64>, last_seen: &mut u64) -> bool {
        let cur = self.control(spec);
        if cur != *last_seen {
            *last_seen = cur;
            true
        } else {
            false
        }
    }
}

impl CreoControlReaderExt for App {
    fn control<T: ControlValue>(&self, spec: &ControlSpec<T>) -> T {
        if let Some(host) = self.creo_editor_host() {
            T::read_from_core(host.read(self).core(), spec.as_def())
        } else {
            T::fallback_value(spec.as_def())
        }
    }
}

/// 1-line GPUI View Mixin attaching Physical Control Shapes, automatic `CreoEditorHost` registration,
/// `Live + Pick` 2px blue outline (`apply_editor_outline`), and click `SelectNode` wiring.
pub trait CreoInspectableExt {
    /// Register `(node_id, label, controls)` on the active [`CreoEditorHost`] (deferred safely if needed)
    /// and wire `Live + Pick` hover/selection 2px outline + click `SelectNode`.
    fn controls(
        self,
        node_id: impl Into<String>,
        label: impl Into<String>,
        controls: &[ControlDef],
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div>;

    /// Alias for [`CreoInspectableExt::controls`].
    fn inspectable(
        self,
        node_id: impl Into<String>,
        label: impl Into<String>,
        controls: &[ControlDef],
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div>
    where
        Self: Sized,
    {
        self.controls(node_id, label, controls, window, cx)
    }
}

impl CreoInspectableExt for Div {
    fn controls(
        self,
        node_id: impl Into<String>,
        label: impl Into<String>,
        controls: &[ControlDef],
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let node_id = node_id.into();
        let label = label.into();
        let el_id = SharedString::from(format!("creo-inspectable-{node_id}"));
        let stateful = self.id(el_id);
        apply_inspectable_mixin(stateful, node_id, label, controls, window, cx)
    }
}

impl CreoInspectableExt for Stateful<Div> {
    fn controls(
        self,
        node_id: impl Into<String>,
        label: impl Into<String>,
        controls: &[ControlDef],
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        apply_inspectable_mixin(self, node_id.into(), label.into(), controls, window, cx)
    }
}

fn apply_inspectable_mixin(
    mut el: Stateful<Div>,
    node_id: String,
    label: String,
    controls: &[ControlDef],
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let Some(host) = cx.creo_editor_host() else {
        return el;
    };

    // Use the App-wide default theme for registration & diff checks so multiple windows with
    // distinct per-window themes never ping-pong `accent` hex updates on a shared `CreoEditorHost`.
    let app_theme = cx.creo_theme();
    let window_theme = cx.creo_theme_for_window(window);

    let (needs_register, mode, picking, is_selected) = {
        let host_ref = host.read(cx);
        let core = host_ref.core();
        let needs_reg =
            !core.is_control_node_registered(&node_id, &label, controls, Some(&app_theme));
        let mode = core.mode();
        let picking = core.picking();
        let selected =
            mode == EditorMode::On && core.selection().is_some_and(|sel| sel.target_id == node_id);
        (needs_reg, mode, picking, selected)
    };

    if needs_register {
        let host_for_reg = host.clone();
        let nid_reg = node_id.clone();
        let lbl_reg = label;
        let defs_reg = controls.to_vec();
        window.defer(cx, move |_win, cx| {
            let reg_theme = cx.creo_theme();
            host_for_reg.update(cx, |h, cx| {
                h.register_control_node(&nid_reg, &lbl_reg, &defs_reg, Some(&reg_theme), cx);
            });
        });
    }

    el = apply_editor_outline_styled(el, is_selected, false, &window_theme);

    if mode == EditorMode::On && picking {
        let mut hover_color = to_rgba(window_theme.semantic_info_hover);
        hover_color.a *= 0.75;
        let host_for_click = host;
        let nid_click = node_id;
        el = el
            .cursor_pointer()
            .hover(move |s| s.border_2().border_color(hover_color))
            .on_mouse_down(MouseButton::Left, move |_ev, _win, cx| {
                cx.stop_propagation();
                host_for_click.update(cx, |h, cx| {
                    h.select_node_local(&nid_click, cx);
                });
            });
    }

    el
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_shapes_convert_to_wire_specs_with_lcd_and_color_attributes() {
        let knob = ControlSpec::bipolar_knob("rhythm.gravity", "重力", 0.0, -1.0, 1.0)
            .step(0.05)
            .lcd("GRAVITY")
            .semantic_color(ControlSemanticColor::Brand);
        let fader = ControlSpec::fader("sidebar.width", "サイドバー幅", 304.0, 200.0, 520.0)
            .step(4.0)
            .unit("px")
            .lcd("SIDEBAR W")
            .rgb(90, 178, 255);
        let stepped = ControlSpec::stepped_knob("rhythm.dir", "方向", ["left", "right"], "right")
            .lcd("FLOW DIR");
        let toggle = ControlSpec::toggle("sidebar.now", "Now 表示", true).lcd("SHOW NOW");
        let trigger = ControlSpec::trigger("panel.reset", "パネル初期化").lcd("RESET");

        let theme = CreoTheme::MINT_DARK;
        let defs: Vec<ControlDef> = vec![
            knob.def(),
            fader.def(),
            stepped.def(),
            toggle.def(),
            trigger.def(),
        ];

        let specs: Vec<EditorFieldSpec> = defs
            .iter()
            .enumerate()
            .map(|(i, d)| d.to_editor_field_spec(Some("sidebar"), i as i64, Some(&theme)))
            .collect();

        assert_eq!(specs[0].control_shape, Some(ControlShape::Knob));
        assert_eq!(specs[0].center_detent, Some(true));
        assert_eq!(specs[0].short.as_deref(), Some("GRAVITY"));
        assert_eq!(
            specs[0].accent.as_deref(),
            Some(
                ControlColor::Semantic(ControlSemanticColor::Brand)
                    .to_hex(&theme)
                    .as_str()
            )
        );

        assert_eq!(specs[1].control_shape, Some(ControlShape::Fader));
        assert_eq!(specs[1].accent.as_deref(), Some("#5ab2ff"));
        assert_eq!(
            specs[1]
                .constraints
                .as_ref()
                .and_then(|c| c.unit.as_deref()),
            Some("px")
        );

        assert_eq!(specs[2].field_type, "select");
        assert_eq!(specs[2].control_shape, Some(ControlShape::Knob));

        assert_eq!(specs[3].field_type, "boolean");
        assert_eq!(specs[3].control_shape, Some(ControlShape::Toggle));

        assert_eq!(specs[4].field_type, "trigger");
        assert_eq!(specs[4].control_shape, Some(ControlShape::Trigger));
    }

    #[test]
    fn color_quantization_maps_to_xtouch_8_colors_and_monochrome_led() {
        assert_eq!(quantize_rgb_to_xtouch8(Rgb::new(0, 0, 0)), 0); // Off
        assert_eq!(quantize_rgb_to_xtouch8(Rgb::new(240, 20, 20)), 1); // Red
        assert_eq!(quantize_rgb_to_xtouch8(Rgb::new(20, 230, 40)), 2); // Green
        assert_eq!(quantize_rgb_to_xtouch8(Rgb::new(250, 235, 30)), 3); // Yellow
        assert_eq!(quantize_rgb_to_xtouch8(Rgb::new(20, 40, 240)), 4); // Blue
        assert_eq!(quantize_rgb_to_xtouch8(Rgb::new(230, 30, 240)), 5); // Purple
        assert_eq!(quantize_rgb_to_xtouch8(Rgb::new(68, 194, 181)), 6); // Cyan (mint)
        assert_eq!(quantize_rgb_to_xtouch8(Rgb::new(245, 245, 245)), 7); // White

        assert!(!quantize_rgb_to_monochrome_led(Rgb::new(0, 0, 0)));
        assert!(quantize_rgb_to_monochrome_led(Rgb::new(68, 194, 181)));
    }

    #[test]
    fn mini_lcd_derivation_and_value_formatting_are_deterministic_ssot() {
        assert_eq!(
            derive_mini_lcd_label(Some("  SIDEBAR   WIDTH_EXTRA  "), "幅", "w", None, 1),
            "SIDEBAR WIDT"
        );
        assert_eq!(
            derive_mini_lcd_label(None, "日本語ラベル", "pointIntensity", None, 1),
            "PT INTENSITY"
        );
        assert_eq!(
            format_mini_lcd_value(&json!(304.0), Some(4.0), Some("px")),
            "304px"
        );
        assert_eq!(
            format_mini_lcd_value(&json!(0.83), Some(0.01), None),
            "0.83"
        );
        assert_eq!(format_mini_lcd_value(&json!(true), None, None), "ON");
        assert_eq!(format_mini_lcd_value(&json!(false), None, None), "OFF");
    }

    #[test]
    fn typed_control_readers_clamp_snap_and_register_idempotently() {
        let width_spec = ControlSpec::fader("sidebar.width", "Sidebar Width", 304.0, 200.0, 520.0)
            .step(4.0)
            .unit("px")
            .lcd("SIDEBAR W");
        let show_spec = ControlSpec::toggle("sidebar.show", "Show Now", true);
        let dir_spec = ControlSpec::stepped_knob("sidebar.dir", "Dir", ["left", "right"], "right");
        let reset_spec = ControlSpec::trigger("sidebar.reset", "Reset");

        let defs = vec![
            width_spec.def(),
            show_spec.def(),
            dir_spec.def(),
            reset_spec.def(),
        ];

        let mut core = EditorHostCore::default();
        // Before registration, typed readers fall back safely to clamped initial values.
        assert_eq!(core.control(&width_spec), 304.0_f32);
        assert!(core.control(&show_spec));
        assert_eq!(core.control(&dir_spec), "right");
        assert_eq!(core.control(&reset_spec), 0_u64);

        // First registration adds fields + tree node + knob_count + node_fields binding.
        assert!(core.register_control_node("sidebar", "Sidebar", &defs, None));
        assert!(core.is_control_node_registered("sidebar", "Sidebar", &defs, None));
        // Second identical registration is a zero-cost idempotent no-op.
        assert!(!core.register_control_node("sidebar", "Sidebar", &defs, None));

        assert_eq!(core.tree().len(), 1);
        assert_eq!(core.tree()[0].id, "sidebar");
        assert_eq!(core.tree()[0].knob_count, 4);

        // Remote set clamps & snaps to step grid, and trigger fires monotonically.
        core.set_value("sidebar.width", json!(999.0)).unwrap();
        assert_eq!(core.control(&width_spec), 520.0_f32);
        core.set_value("sidebar.width", json!(203.0)).unwrap();
        assert_eq!(core.control(&width_spec), 204.0_f32);
        core.set_value("sidebar.show", json!(false)).unwrap();
        assert!(!core.control(&show_spec));
        core.set_value("sidebar.dir", json!("left")).unwrap();
        assert_eq!(core.control(&dir_spec), "left");
        core.set_value("sidebar.reset", json!(true)).unwrap();
        assert_eq!(core.control(&reset_spec), 1_u64);
        core.set_value("sidebar.reset", json!(true)).unwrap();
        assert_eq!(core.control(&reset_spec), 2_u64);
    }

    #[test]
    fn nested_tree_update_shared_global_fields_explicit_false_detent_and_non_finite_initials_are_safe()
     {
        use crate::editor_host::EditorTreeNode;

        let mut core = EditorHostCore::default();
        core.set_tree(vec![
            EditorTreeNode::new("root", "root", "Root").children(vec![EditorTreeNode::new(
                "card",
                "card",
                "Old Label",
            )]),
        ]);

        let shared_bpm = ControlSpec::knob("rhythm.bpm", "BPM", 82.7, 30.0, 240.0).global();
        let pan_no_detent =
            ControlSpec::knob("card.pan", "Pan", 0.0, -1.0, 1.0).center_detent(false);
        let nan_fader = ControlSpec::fader("card.opacity", "Opacity", f32::NAN, 0.0, 1.0);

        let card_defs = vec![shared_bpm.def(), pan_no_detent.def(), nan_fader.def()];
        let other_defs = vec![
            shared_bpm.def(),
            ControlSpec::toggle("other.on", "On", true).def(),
        ];

        // Nested "card" updates in-place instead of appending a duplicate top-level node or looping.
        assert!(core.register_control_node("card", "New Label", &card_defs, None));
        assert!(core.is_control_node_registered("card", "New Label", &card_defs, None));
        assert!(!core.register_control_node("card", "New Label", &card_defs, None));
        assert_eq!(core.tree().len(), 1);
        assert_eq!(core.tree()[0].children[0].label, "New Label");

        // Second node sharing `shared_bpm` does not invalidate `card` registration or drop shared value on update.
        core.set_value("rhythm.bpm", json!(120.0)).unwrap();
        assert!(core.register_control_node("other", "Other", &other_defs, None));
        assert!(core.is_control_node_registered("card", "New Label", &card_defs, None));
        assert!(core.is_control_node_registered("other", "Other", &other_defs, None));

        // Removing `shared_bpm` from `other` preserves `rhythm.bpm` and its user-edited value for `card`!
        let other_trimmed = vec![ControlSpec::toggle("other.on", "On", true).def()];
        assert!(core.register_control_node("other", "Other", &other_trimmed, None));
        assert_eq!(core.control(&shared_bpm), 120.0_f32);

        // Explicit `center_detent(false)` survives wire serialization as `Some(false)`.
        assert_eq!(
            core.field("card.pan").and_then(|f| f.center_detent),
            Some(false)
        );
        // Non-finite initial is sanitized to finite clamped number.
        assert_eq!(core.control(&nan_fader), 0.0_f32);
        assert!(
            core.field("card.opacity")
                .and_then(|f| f.initial.as_f64())
                .is_some_and(f64::is_finite)
        );

        // Extreme f64 > f32::MAX on unbounded f32 spec and subnormal tiny step never produce Inf/NaN.
        let unbounded_f32 =
            ControlSpec::<f32>::knob("huge.f32", "Huge", 1.0, f32::NAN, f32::INFINITY);
        let tiny_step =
            ControlSpec::<f64>::knob_f64("tiny.step", "Tiny", 0.5, 0.0, 1.0).step(1e-320);
        assert!(core.register_control_node(
            "extreme",
            "Extreme",
            &[unbounded_f32.def(), tiny_step.def()],
            None
        ));
        core.set_value("huge.f32", json!(1e100)).unwrap();
        assert!(core.control(&unbounded_f32).is_finite());
        assert!(core.control(&tiny_step).is_finite());
    }
}
