//! Color swatch preview primitive (`CreoColorSwatch`) parsing CSS hex, `rgb()`, and `oklch()`.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::rc::Rc;

use creo_ui::tokens::{self, Rgb};
use gpui::{
    App, ClickEvent, CursorStyle, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
};

use crate::theme::{CreoAppThemeExt, apply_creo_ui_font, logical_px, to_rgba};

fn parse_unit_alpha(raw: &str) -> Option<u8> {
    let s = raw.trim();
    let ratio = if let Some(pct) = s.strip_suffix('%') {
        pct.trim().parse::<f64>().ok()? / 100.0
    } else {
        s.parse::<f64>().ok()?
    };
    if !ratio.is_finite() {
        return None;
    }
    Some((ratio.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn parse_rgb_channel(raw: &str) -> Option<u8> {
    let s = raw.trim();
    let v = if let Some(pct) = s.strip_suffix('%') {
        pct.trim().parse::<f64>().ok()? * 2.55
    } else {
        s.parse::<f64>().ok()?
    };
    if !v.is_finite() {
        return None;
    }
    Some(v.clamp(0.0, 255.0).round() as u8)
}

fn parse_hex(hex: &str) -> Option<Rgb> {
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        3 | 4 => {
            let mut bytes = [0xff_u8; 4];
            for (i, ch) in hex.chars().enumerate() {
                let d = ch.to_digit(16)? as u8;
                bytes[i] = (d << 4) | d;
            }
            Some(Rgb {
                r: bytes[0],
                g: bytes[1],
                b: bytes[2],
                a: bytes[3],
            })
        }
        6 | 8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = if hex.len() == 8 {
                u8::from_str_radix(&hex[6..8], 16).ok()?
            } else {
                0xff
            };
            Some(Rgb { r, g, b, a })
        }
        _ => None,
    }
}

fn parse_rgb_fn(inner: &str) -> Option<Rgb> {
    if inner.contains(',') {
        let parts: Vec<&str> = inner.split(',').collect();
        if parts.len() != 3 && parts.len() != 4 {
            return None;
        }
        let r = parse_rgb_channel(parts[0])?;
        let g = parse_rgb_channel(parts[1])?;
        let b = parse_rgb_channel(parts[2])?;
        let a = if parts.len() == 4 {
            parse_unit_alpha(parts[3])?
        } else {
            255
        };
        Some(Rgb { r, g, b, a })
    } else {
        let (rgb_part, alpha_part) = match inner.split_once('/') {
            Some((lhs, rhs)) => (lhs, Some(rhs)),
            None => (inner, None),
        };
        let chans: Vec<&str> = rgb_part.split_whitespace().collect();
        if chans.len() != 3 {
            return None;
        }
        let r = parse_rgb_channel(chans[0])?;
        let g = parse_rgb_channel(chans[1])?;
        let b = parse_rgb_channel(chans[2])?;
        let a = match alpha_part {
            Some(raw) => parse_unit_alpha(raw)?,
            None => 255,
        };
        Some(Rgb { r, g, b, a })
    }
}

fn linear_to_srgb_u8(c: f64) -> u8 {
    let clamped = c.clamp(0.0, 1.0);
    let encoded = if clamped <= 0.003_130_8 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (encoded.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn parse_hue_radians(raw: &str) -> Option<f64> {
    let s = raw.trim().to_ascii_lowercase();
    let deg = if let Some(v) = s.strip_suffix("deg") {
        v.trim().parse::<f64>().ok()?
    } else if let Some(v) = s.strip_suffix("turn") {
        v.trim().parse::<f64>().ok()? * 360.0
    } else if let Some(v) = s.strip_suffix("rad") {
        return v.trim().parse::<f64>().ok().filter(|rad| rad.is_finite());
    } else {
        s.parse::<f64>().ok()?
    };
    if !deg.is_finite() {
        return None;
    }
    Some(deg.to_radians())
}

fn parse_oklch_fn(inner: &str) -> Option<Rgb> {
    let (lch_part, alpha_part) = match inner.split_once('/') {
        Some((lhs, rhs)) => (lhs, Some(rhs)),
        None => (inner, None),
    };
    let tokens: Vec<&str> = lch_part.split_whitespace().collect();
    if tokens.len() != 3 {
        return None;
    }
    let l = if let Some(pct) = tokens[0].strip_suffix('%') {
        pct.trim().parse::<f64>().ok()? / 100.0
    } else {
        tokens[0].parse::<f64>().ok()?
    };
    let c = tokens[1].parse::<f64>().ok()?;
    if !l.is_finite() || !c.is_finite() || c < 0.0 {
        return None;
    }
    let h_rad = parse_hue_radians(tokens[2])?;
    let a_ok = c * h_rad.cos();
    let b_ok = c * h_rad.sin();

    let l_ = l + 0.396_337_777_4 * a_ok + 0.215_803_757_3 * b_ok;
    let m_ = l - 0.105_561_345_8 * a_ok - 0.063_854_172_8 * b_ok;
    let s_ = l - 0.089_484_177_5 * a_ok - 1.291_485_548_0 * b_ok;

    let l3 = l_ * l_ * l_;
    let m3 = m_ * m_ * m_;
    let s3 = s_ * s_ * s_;

    let r_lin = 4.076_741_662_1 * l3 - 3.307_711_591_3 * m3 + 0.230_969_929_2 * s3;
    let g_lin = -1.268_438_004_6 * l3 + 2.609_757_401_1 * m3 - 0.341_319_396_5 * s3;
    let b_lin = -0.004_196_086_3 * l3 - 0.703_418_614_7 * m3 + 1.707_614_701_0 * s3;

    let alpha = match alpha_part {
        Some(raw) => parse_unit_alpha(raw)?,
        None => 255,
    };

    Some(Rgb {
        r: linear_to_srgb_u8(r_lin),
        g: linear_to_srgb_u8(g_lin),
        b: linear_to_srgb_u8(b_lin),
        a: alpha,
    })
}

/// Parse a CSS `#hex`, `rgb(...)` / `rgba(...)`, or `oklch(...)` string into 8-bit sRGB [`Rgb`].
#[must_use]
pub fn parse_css_color_preview(input: &str) -> Option<Rgb> {
    let trimmed = input.trim();
    if let Some(hex) = trimmed.strip_prefix('#') {
        return parse_hex(hex);
    }
    let lower = trimmed.to_ascii_lowercase();
    let inner = lower.strip_suffix(')')?;
    if let Some(rest) = inner
        .strip_prefix("rgba(")
        .or_else(|| inner.strip_prefix("rgb("))
    {
        return parse_rgb_fn(rest);
    }
    if let Some(rest) = inner.strip_prefix("oklch(") {
        return parse_oklch_fn(rest);
    }
    None
}

type SwatchClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct CreoColorSwatch {
    id: ElementId,
    label: Option<SharedString>,
    css_color: SharedString,
    selected: bool,
    on_click: Option<SwatchClickHandler>,
}

impl CreoColorSwatch {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, css_color: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: None,
            css_color: css_color.into(),
            selected: false,
            on_click: None,
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CreoColorSwatch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let preview_rgba = parse_css_color_preview(self.css_color.as_ref())
            .map_or_else(|| to_rgba(theme.surface_bg_emphasis), to_rgba);
        let border = if self.selected {
            to_rgba(theme.brand_primary)
        } else {
            to_rgba(theme.surface_border)
        };
        let focus_ring = to_rgba(theme.focus_ring_color);

        let tile = div()
            .w(logical_px(20.0))
            .h(logical_px(20.0))
            .rounded(logical_px(tokens::RADIUS_XS))
            .bg(preview_rgba)
            .border_1()
            .border_color(to_rgba(theme.surface_border));

        let mut text_col = div().flex().flex_col();
        if let Some(label) = self.label {
            text_col = text_col.child(
                div()
                    .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                    .text_color(to_rgba(theme.text_primary))
                    .child(label),
            );
        }
        text_col = text_col.child(
            div()
                .font(cx.resolve_creo_mono_font())
                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                .text_color(to_rgba(theme.text_secondary))
                .child(self.css_color),
        );

        let mut row = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(logical_px(tokens::SPACING_S))
            .px(logical_px(tokens::SPACING_S))
            .py(logical_px(tokens::SPACING_XS))
            .rounded(logical_px(tokens::RADIUS_S))
            .bg(to_rgba(theme.surface_bg_subtle))
            .border_1()
            .border_color(border)
            .child(tile)
            .child(text_col);

        if let Some(handler) = self.on_click {
            let hover_bg = to_rgba(theme.surface_bg_emphasis);
            row = row
                .role(Role::Button)
                .focusable()
                .tab_stop(true)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .focus_visible(move |s| s.border_2().border_color(focus_ring))
                .on_click(move |ev, window, cx| handler(ev, window, cx));
        } else {
            row = row.cursor(CursorStyle::Arrow);
        }

        apply_creo_ui_font(row, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_short_and_long_formats() {
        assert_eq!(
            parse_css_color_preview("#0f8"),
            Some(Rgb {
                r: 0x00,
                g: 0xff,
                b: 0x88,
                a: 0xff
            })
        );
        assert_eq!(
            parse_css_color_preview("#1a2b3c80"),
            Some(Rgb {
                r: 0x1a,
                g: 0x2b,
                b: 0x3c,
                a: 0x80
            })
        );
    }

    #[test]
    fn parses_rgb_and_rgba_comma_or_space_syntax() {
        assert_eq!(
            parse_css_color_preview("rgb(255, 128, 0)"),
            Some(Rgb {
                r: 255,
                g: 128,
                b: 0,
                a: 255
            })
        );
        let semi = parse_css_color_preview("rgb(10 20 30 / 50%)").expect("space syntax");
        assert_eq!((semi.r, semi.g, semi.b), (10, 20, 30));
        assert!((i16::from(semi.a) - 128).abs() <= 1);
    }

    #[test]
    fn parses_oklch_literals_into_srgb() {
        let mint = parse_css_color_preview("oklch(0.75 0.12 160)").expect("oklch mint");
        assert!(mint.g > mint.r && mint.g > 150, "mint={mint:?}");
        assert_eq!(mint.a, 255);

        let alpha = parse_css_color_preview("oklch(75% 0.12 160deg / 0.5)").expect("oklch alpha");
        assert_eq!((alpha.r, alpha.g, alpha.b), (mint.r, mint.g, mint.b));
        assert!((i16::from(alpha.a) - 128).abs() <= 1);
    }

    #[test]
    fn rejects_unresolvable_css_vars_multibyte_utf8_signs_and_nan_radians() {
        assert_eq!(parse_css_color_preview(""), None);
        assert_eq!(parse_css_color_preview("var(--color-brand-primary)"), None);
        assert_eq!(parse_css_color_preview("#12345"), None);
        assert_eq!(parse_css_color_preview("#あか"), None);
        assert_eq!(parse_css_color_preview("#日本語"), None);
        assert_eq!(parse_css_color_preview("#+a+b+c"), None);
        assert_eq!(parse_css_color_preview("oklch(0.7 0.1 NaNrad)"), None);
    }
}
