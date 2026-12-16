//! Numeric slider primitive + `1`..=`8` physical MIDI knob badge (`CreoKnobBadge`) for Inspector UIs.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::cell::Cell;
use std::rc::Rc;

use creo_ui::{CreoTheme, designer::Oklch, tokens};
use gpui::{
    App, Bounds, ContentMask, CursorStyle, Div, Element, ElementId, GlobalElementId,
    InteractiveElement, IntoElement, LayoutId, MouseButton, ParentElement, Pixels, RenderOnce,
    Rgba, Role, SharedString, StatefulInteractiveElement, Style, Styled, Window, div, fill,
    linear_color_stop, linear_gradient, point, px, relative, size,
};

use crate::theme::{
    CreoAppThemeExt, apply_creo_ui_font, logical_px, on_solid_fill, readable_brand_text, to_rgba,
};

const TRACK_SEGMENTS: usize = 24;

#[must_use]
pub(crate) fn ratio_from_mouse_x(mouse_x: f32, track_left: f32, track_width: f32) -> f64 {
    if !mouse_x.is_finite()
        || !track_left.is_finite()
        || !track_width.is_finite()
        || track_width <= 0.0
    {
        return 0.0;
    }
    (f64::from(mouse_x - track_left) / f64::from(track_width)).clamp(0.0, 1.0)
}

/// Track fill mode for `CreoSlider` when `compact_strip(true)`.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CreoSliderTrackGradient {
    /// Tapered energy fill (`0%` subtle tint → current value vivid tip) with `+`/`-` delta gradient.
    #[default]
    Taper,
    /// Full-track multi-stop OKLCH spectrum (e.g. Hue wheel, Chroma ramp, Lightness ramp).
    OklchSpectrum(Vec<Rgba>),
}

impl CreoSliderTrackGradient {
    /// 12-segment (13-stop) 0..360° OKLCH Hue spectrum at fixed `(l, c)`.
    #[must_use]
    pub fn oklch_hue(l: f64, c: f64) -> Self {
        let stops = (0..=12)
            .map(|i| to_rgba(Oklch::new(l, c, f64::from(i) * 30.0).to_rgb()))
            .collect();
        Self::OklchSpectrum(stops)
    }

    /// OKLCH Chroma ramp from `0.0` to `max_c` at fixed `(l, h)`.
    #[must_use]
    pub fn oklch_chroma(l: f64, h: f64, max_c: f64) -> Self {
        let stops = (0..=4)
            .map(|i| {
                let c = max_c * (f64::from(i) / 4.0);
                to_rgba(Oklch::new(l, c, h).to_rgb())
            })
            .collect();
        Self::OklchSpectrum(stops)
    }

    /// OKLCH Lightness ramp from `0.0` to `1.0` at fixed `(c, h)`.
    #[must_use]
    pub fn oklch_lightness(c: f64, h: f64) -> Self {
        let stops = (0..=4)
            .map(|i| {
                let l = f64::from(i) / 4.0;
                to_rgba(Oklch::new(l, c, h).to_rgb())
            })
            .collect();
        Self::OklchSpectrum(stops)
    }
}

/// Hardware-aware visual cue differentiating motorized (ROTO) vs soft-takeover pickup (nK2) knobs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum CreoSliderHardwareCue {
    /// Pure mouse / no hardware knob bound.
    #[default]
    None,
    /// Motorized knob (ROTO-Control): always synchronized; optional haptic centre detent notch at 50%.
    Motorized { centre_indent: bool },
    /// Non-motorized soft-takeover knob (nanoKONTROL2): shows ghost needle + bridge until `armed`.
    Pickup {
        armed: bool,
        physical_norm: Option<f64>,
    },
}

struct ContinuousStripPaintElement {
    bounds_out: Rc<Cell<Option<Bounds<Pixels>>>>,
    norm: f64,
    initial_norm: Option<f64>,
    modified: bool,
    fill_color: Rgba,
    decrease_color: Rgba,
    thumb_tip: Rgba,
    origin_marker: Rgba,
    pickup_color: Rgba,
    track_gradient: CreoSliderTrackGradient,
    hardware_cue: CreoSliderHardwareCue,
}

impl Element for ContinuousStripPaintElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        self.bounds_out.set(Some(bounds));
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let total_w = f32::from(bounds.size.width);
        let total_h = bounds.size.height;
        if !total_w.is_finite() || total_w <= 0.0 {
            return;
        }

        let clamped_norm = (self.norm.clamp(0.0, 1.0)) as f32;
        let fill_x = total_w * clamped_norm;
        let pickup_waiting = matches!(
            self.hardware_cue,
            CreoSliderHardwareCue::Pickup { armed: false, .. }
        );
        let intensity: f32 = if pickup_waiting { 0.48 } else { 1.0 };

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            match &self.track_gradient {
                CreoSliderTrackGradient::OklchSpectrum(stops) if stops.len() >= 2 => {
                    let segs = stops.len() - 1;
                    let seg_w = total_w / (segs as f32);
                    for i in 0..segs {
                        let x0 = seg_w * (i as f32);
                        let w = if i + 1 == segs {
                            (total_w - x0).max(0.0)
                        } else {
                            seg_w + 0.5
                        };
                        let c0 = stops[i].alpha(stops[i].a * intensity);
                        let c1 = stops[i + 1].alpha(stops[i + 1].a * intensity);
                        window.paint_quad(fill(
                            Bounds::new(
                                point(bounds.left() + px(x0), bounds.top()),
                                size(px(w), total_h),
                            ),
                            linear_gradient(
                                90.0,
                                linear_color_stop(c0, 0.0),
                                linear_color_stop(c1, 1.0),
                            ),
                        ));
                    }
                    // High-contrast playhead thumb over spectrum (safe even for tiny widths < 4px)
                    let inset = 2.0_f32.min(total_w * 0.5);
                    let playhead_x = fill_x.clamp(inset, (total_w - inset).max(inset));
                    window.paint_quad(fill(
                        Bounds::new(
                            point(
                                bounds.left() + px((playhead_x - 2.5).max(0.0)),
                                bounds.top(),
                            ),
                            size(px(5.0), total_h),
                        ),
                        Rgba {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.55,
                        },
                    ));
                    window.paint_quad(fill(
                        Bounds::new(
                            point(
                                bounds.left() + px((playhead_x - 1.25).max(0.0)),
                                bounds.top(),
                            ),
                            size(px(2.5), total_h),
                        ),
                        Rgba {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: 0.96,
                        },
                    ));
                }
                _ => {
                    // Tapered energy gradient from 0% → current value
                    if clamped_norm > 1e-5 {
                        let fill_w = fill_x.max(2.0).min(total_w);
                        let start_c = self.fill_color.alpha(self.fill_color.a * 0.18 * intensity);
                        let end_c = self.fill_color.alpha(self.fill_color.a * 0.92 * intensity);
                        window.paint_quad(fill(
                            Bounds::new(bounds.origin, size(px(fill_w), total_h)),
                            linear_gradient(
                                90.0,
                                linear_color_stop(start_c, 0.0),
                                linear_color_stop(end_c, 1.0),
                            ),
                        ));
                    }

                    // Directional +/- delta highlight relative to initial value
                    if self.modified
                        && let Some(init_n) = self.initial_norm.filter(|n| n.is_finite())
                    {
                        let origin_x = total_w * (init_n.clamp(0.0, 1.0) as f32);
                        let delta = fill_x - origin_x;
                        if delta > 1.5 {
                            // Positive increase: vivid ascending brand_primary glow
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(bounds.left() + px(origin_x), bounds.top()),
                                    size(px(delta), total_h),
                                ),
                                linear_gradient(
                                    90.0,
                                    linear_color_stop(self.fill_color.alpha(0.32 * intensity), 0.0),
                                    linear_color_stop(self.thumb_tip.alpha(0.98 * intensity), 1.0),
                                ),
                            ));
                        } else if delta < -1.5 {
                            // Negative decrease: cool reversed brand_secondary taper
                            let span = -delta;
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(bounds.left() + px(fill_x), bounds.top()),
                                    size(px(span), total_h),
                                ),
                                linear_gradient(
                                    90.0,
                                    linear_color_stop(
                                        self.decrease_color.alpha(0.92 * intensity),
                                        0.0,
                                    ),
                                    linear_color_stop(
                                        self.decrease_color.alpha(0.22 * intensity),
                                        1.0,
                                    ),
                                ),
                            ));
                        }
                    }

                    // Glowing thumb tip at current value
                    if clamped_norm > 1e-5 {
                        let fill_w = fill_x.max(2.0).min(total_w);
                        let tip_w = 2.5_f32.min(fill_w);
                        window.paint_quad(fill(
                            Bounds::new(
                                point(bounds.left() + px(fill_w - tip_w), bounds.top()),
                                size(px(tip_w), total_h),
                            ),
                            self.thumb_tip.alpha(self.thumb_tip.a * intensity),
                        ));
                    }
                }
            }

            // ROTO-Control motorized haptic centre-indent notch (50%)
            if matches!(
                self.hardware_cue,
                CreoSliderHardwareCue::Motorized {
                    centre_indent: true
                }
            ) {
                let cx = (total_w * 0.5 - 0.75).max(0.0);
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.left() + px(cx), bounds.top()),
                        size(px(1.5), total_h),
                    ),
                    self.origin_marker.alpha(0.55),
                ));
            }

            // nanoKONTROL2 soft-takeover pickup ghost needle + guiding bridge gradient
            if let CreoSliderHardwareCue::Pickup {
                armed: false,
                physical_norm: Some(phys),
            } = self.hardware_cue
                && phys.is_finite()
            {
                let phys_x =
                    (total_w * (phys.clamp(0.0, 1.0) as f32)).clamp(0.0, (total_w - 2.0).max(0.0));
                let left_x = phys_x.min(fill_x);
                let span = (phys_x - fill_x).abs();
                if span > 2.0 {
                    let (c_left, c_right) = if phys_x < fill_x {
                        (self.pickup_color.alpha(0.42), self.pickup_color.alpha(0.10))
                    } else {
                        (self.pickup_color.alpha(0.10), self.pickup_color.alpha(0.42))
                    };
                    window.paint_quad(fill(
                        Bounds::new(
                            point(bounds.left() + px(left_x), bounds.top()),
                            size(px(span), total_h),
                        ),
                        linear_gradient(
                            90.0,
                            linear_color_stop(c_left, 0.0),
                            linear_color_stop(c_right, 1.0),
                        ),
                    ));
                }
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.left() + px(phys_x), bounds.top()),
                        size(px(2.0), total_h),
                    ),
                    self.pickup_color,
                ));
            }

            // Initial baseline origin tick when modified
            if self.modified
                && let Some(init_n) = self.initial_norm.filter(|n| n.is_finite())
            {
                let origin_x = (total_w * (init_n.clamp(0.0, 1.0) as f32))
                    .clamp(0.0, (total_w - 1.5).max(0.0));
                window.paint_quad(fill(
                    Bounds::new(
                        point(bounds.left() + px(origin_x), bounds.top()),
                        size(px(1.5), total_h),
                    ),
                    self.origin_marker,
                ));
            }
        });
    }
}

/// Visual badge associating a field with physical knob slot `1..=8` (ROTO / nanoKONTROL2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreoKnobBadge {
    pub slot: u8,
    /// `true` when physical knob is armed/motor-synced; `false` when waiting for soft-takeover Pickup.
    pub armed: bool,
}

impl CreoKnobBadge {
    #[must_use]
    pub const fn new(slot: u8, armed: bool) -> Option<Self> {
        if slot >= 1 && slot <= 8 {
            Some(Self { slot, armed })
        } else {
            None
        }
    }

    pub fn render_badge(self, theme: &CreoTheme) -> Div {
        let (bg, fg, border) = if self.armed {
            (
                to_rgba(theme.brand_primary),
                on_solid_fill(theme.brand_primary),
                to_rgba(theme.brand_primary),
            )
        } else {
            (
                to_rgba(theme.surface_bg_subtle),
                to_rgba(theme.text_tertiary),
                to_rgba(theme.surface_border),
            )
        };
        div()
            .flex()
            .items_center()
            .justify_center()
            .min_w(logical_px(18.0))
            .h(logical_px(18.0))
            .px(logical_px(4.0))
            .rounded(logical_px(tokens::RADIUS_XS))
            .bg(bg)
            .text_color(fg)
            .border_1()
            .border_color(border)
            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
            .font_weight(gpui::FontWeight::BOLD)
            .child(SharedString::from(self.slot.to_string()))
    }
}

pub(crate) fn decimals_of(step: f64) -> usize {
    if !step.is_finite() || step <= 0.0 {
        return 0;
    }
    let text = format!("{step}");
    if let Some((mantissa, exp)) = text.split_once("e-")
        && let Ok(e) = exp.parse::<usize>()
    {
        let frac = mantissa.split_once('.').map_or(0, |(_, f)| f.len());
        return e.saturating_add(frac).min(12);
    }
    text.split_once('.').map_or(0, |(_, f)| f.len()).min(12)
}

pub(crate) fn round_to_decimals(value: f64, decimals: usize) -> f64 {
    if !value.is_finite() {
        return 0.0;
    }
    let capped = decimals.min(12);
    if capped == 0 {
        return value.round();
    }
    let factor = 10_f64.powi(capped as i32);
    let rounded = (value * factor).round() / factor;
    if rounded.is_finite() { rounded } else { value }
}

/// Pure numeric range and quantization contract for [`CreoSlider`].
#[derive(Debug, Clone, PartialEq)]
pub struct SliderSpec {
    pub min: f64,
    pub max: f64,
    pub step: Option<f64>,
    pub unit: Option<SharedString>,
}

impl SliderSpec {
    #[must_use]
    pub fn new(min: f64, max: f64) -> Self {
        Self {
            min,
            max,
            step: None,
            unit: None,
        }
    }

    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0.0 {
            self.step = Some(step);
        }
        self
    }

    #[must_use]
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        let s: SharedString = unit.into();
        if !s.is_empty() {
            self.unit = Some(s);
        }
        self
    }

    fn effective_step(&self) -> f64 {
        if let Some(step) = self.step
            && step.is_finite()
            && step > 0.0
        {
            return step;
        }
        let span = (self.max - self.min).abs();
        if span <= 0.0 {
            1.0
        } else if span <= 2.0 {
            0.01
        } else if span <= 20.0 {
            0.1
        } else {
            1.0
        }
    }

    #[must_use]
    pub fn normalize(&self, value: f64) -> f64 {
        let span = self.max - self.min;
        if !span.is_finite() || span <= 0.0 || !value.is_finite() {
            return 0.0;
        }
        ((value - self.min) / span).clamp(0.0, 1.0)
    }

    #[must_use]
    pub fn snap(&self, value: f64) -> f64 {
        let safe_min = if self.min.is_finite() { self.min } else { 0.0 };
        if !self.min.is_finite()
            || !self.max.is_finite()
            || !value.is_finite()
            || self.max <= self.min
        {
            return safe_min;
        }
        let clamped = value.clamp(self.min, self.max);
        let Some(step) = self.step else {
            return round_to_decimals(clamped, 4);
        };
        if !step.is_finite() || step <= 0.0 {
            return clamped;
        }
        let snapped = self.min + ((clamped - self.min) / step).round() * step;
        round_to_decimals(snapped.clamp(self.min, self.max), decimals_of(step))
    }

    #[must_use]
    pub fn denormalize_and_snap(&self, norm: f64) -> f64 {
        let safe_min = if self.min.is_finite() { self.min } else { 0.0 };
        if !self.min.is_finite()
            || !self.max.is_finite()
            || !norm.is_finite()
            || self.max <= self.min
        {
            return safe_min;
        }
        let n = norm.clamp(0.0, 1.0);
        if n <= 1e-9 {
            return self.min;
        }
        if n >= 1.0 - 1e-9 {
            return self.max;
        }
        self.snap(self.min + n * (self.max - self.min))
    }

    #[must_use]
    pub fn step_by(&self, current: f64, steps: i32) -> f64 {
        if !self.min.is_finite() || !self.max.is_finite() || self.max <= self.min || steps == 0 {
            return self.snap(current);
        }
        let step = self.effective_step();
        let next = (current + f64::from(steps) * step).clamp(self.min, self.max);
        let decimals = self.step.map_or(4, decimals_of);
        round_to_decimals(self.snap(next), decimals)
    }

    #[must_use]
    pub fn format_value(&self, value: f64) -> String {
        let decimals = self.step.map_or(2, decimals_of);
        let rounded = round_to_decimals(value, decimals);
        let mut num = if decimals == 0 {
            format!("{rounded:.0}")
        } else {
            let s = format!("{rounded:.decimals$}");
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        };
        if num == "-0" {
            num = "0".to_string();
        }
        if let Some(unit) = &self.unit {
            num.push_str(unit.as_ref());
        }
        num
    }
}

type SliderChangeHandler = Rc<dyn Fn(&f64, &mut Window, &mut App) + 'static>;
type SliderResetHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct CreoSlider {
    id: ElementId,
    label: SharedString,
    value: f64,
    initial_value: Option<f64>,
    spec: SliderSpec,
    knob_badge: Option<CreoKnobBadge>,
    ground_key: Option<SharedString>,
    ground_accent: Option<Rgba>,
    modified: bool,
    compact_strip: bool,
    disabled: bool,
    track_gradient: CreoSliderTrackGradient,
    hardware_cue: CreoSliderHardwareCue,
    on_change: Option<SliderChangeHandler>,
    on_reset: Option<SliderResetHandler>,
}

impl CreoSlider {
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: f64,
        spec: SliderSpec,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            initial_value: None,
            spec,
            knob_badge: None,
            ground_key: None,
            ground_accent: None,
            modified: false,
            compact_strip: false,
            disabled: false,
            track_gradient: CreoSliderTrackGradient::Taper,
            hardware_cue: CreoSliderHardwareCue::None,
            on_change: None,
            on_reset: None,
        }
    }

    /// Reference baseline value used to render a subtle origin marker when `compact_strip(true)` and `modified(true)`.
    #[must_use]
    pub fn initial_value(mut self, initial: Option<f64>) -> Self {
        self.initial_value = initial.filter(|v| v.is_finite());
        self
    }

    /// Enable high-density Figure/Ground continuous strip mode (omits `[-]`/`[+]` button boxes, renders a smooth track).
    #[must_use]
    pub const fn compact_strip(mut self, compact: bool) -> Self {
        self.compact_strip = compact;
        self
    }

    #[must_use]
    pub fn knob_badge(mut self, badge: Option<CreoKnobBadge>) -> Self {
        self.knob_badge = badge;
        self
    }

    /// Optional `1..=12` printable-ASCII hardware key rendered quietly on the Ground (`地`) layer (`10px` monospace).
    #[must_use]
    pub fn ground_key(mut self, key: impl Into<SharedString>) -> Self {
        let s: SharedString = key.into();
        if !s.is_empty() {
            self.ground_key = Some(s);
        }
        self
    }

    /// Optional group accent color dot paired with [`CreoSlider::ground_key`].
    #[must_use]
    pub const fn ground_accent(mut self, accent: Option<Rgba>) -> Self {
        self.ground_accent = accent;
        self
    }

    /// Configure the strip gradient mode (`Taper` vs full-track `OklchSpectrum`).
    #[must_use]
    pub fn track_gradient(mut self, gradient: CreoSliderTrackGradient) -> Self {
        self.track_gradient = gradient;
        self
    }

    /// Attach a hardware-aware visual cue (ROTO motorized detent vs nK2 pickup ghost needle).
    #[must_use]
    pub const fn hardware_cue(mut self, cue: CreoSliderHardwareCue) -> Self {
        self.hardware_cue = cue;
        self
    }

    #[must_use]
    pub fn modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_reset(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CreoSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let norm = self.spec.normalize(self.value);
        let value_label = SharedString::from(self.spec.format_value(self.value));

        if self.compact_strip {
            let initial_norm = self.initial_value.map(|v| self.spec.normalize(v));

            // Figure (modified) stands out in brand color & primary text; Ground (unmodified) recedes quietly.
            let label_fg = if self.modified {
                to_rgba(theme.text_primary)
            } else {
                to_rgba(theme.text_secondary)
            };
            let value_fg = if self.modified {
                readable_brand_text(&theme, theme.surface_bg_base)
            } else {
                to_rgba(theme.text_secondary)
            };
            let focus_ring = to_rgba(theme.focus_ring_color);

            let mut left_header = div().flex().items_center().gap(logical_px(6.0)).min_w_0();
            if let Some(badge) = self.knob_badge {
                if badge.armed {
                    left_header = left_header.child(badge.render_badge(&theme));
                } else {
                    left_header = left_header.child(
                        div()
                            .min_w(logical_px(14.0))
                            .text_size(logical_px(11.0))
                            .font(cx.resolve_creo_mono_font())
                            .text_color(to_rgba(theme.text_tertiary))
                            .child(SharedString::from(badge.slot.to_string())),
                    );
                }
            }
            left_header = left_header.child(
                div()
                    .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                    .text_color(label_fg)
                    .font_weight(if self.modified {
                        gpui::FontWeight::SEMIBOLD
                    } else {
                        gpui::FontWeight::NORMAL
                    })
                    .truncate()
                    .child(self.label.clone()),
            );
            if let Some(gkey) = self.ground_key.clone() {
                let mut ground_tag = div()
                    .flex()
                    .items_center()
                    .gap(logical_px(4.0))
                    .flex_shrink_0();
                if let Some(acc) = self.ground_accent {
                    ground_tag = ground_tag.child(
                        div()
                            .w(logical_px(5.0))
                            .h(logical_px(5.0))
                            .rounded(logical_px(tokens::RADIUS_FULL))
                            .bg(acc.alpha(0.8)),
                    );
                }
                ground_tag = ground_tag.child(
                    div()
                        .font(cx.resolve_creo_mono_font())
                        .text_size(logical_px(10.0))
                        .text_color(to_rgba(theme.text_tertiary))
                        .child(gkey),
                );
                left_header = left_header.child(ground_tag);
            }

            let mut right_header = div()
                .flex()
                .items_center()
                .gap(logical_px(tokens::SPACING_XS))
                .flex_shrink_0()
                .child(
                    div()
                        .font(cx.resolve_creo_mono_font())
                        .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                        .font_weight(if self.modified {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(value_fg)
                        .child(value_label),
                );

            if self.modified
                && !self.disabled
                && let Some(reset_cb) = self.on_reset.clone()
            {
                let hover_bg = to_rgba(theme.surface_bg_emphasis);
                right_header = right_header.child(
                    div()
                        .id((self.id.clone(), "reset"))
                        .role(Role::Button)
                        .aria_label("初期値に戻す")
                        .cursor_pointer()
                        .w(logical_px(18.0))
                        .h(logical_px(18.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(logical_px(tokens::RADIUS_XS))
                        .text_size(logical_px(11.0))
                        .text_color(value_fg)
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(move |_ev, window, cx| {
                            reset_cb(window, cx);
                        })
                        .child("↺"),
                );
            }

            let spec_for_strip = self.spec.clone();
            let on_change = self.on_change.clone();
            let disabled = self.disabled;
            let track_unfilled = to_rgba(theme.surface_bg_emphasis).alpha(0.55);
            let is_motorized = matches!(self.hardware_cue, CreoSliderHardwareCue::Motorized { .. });
            let fill_color = if self.modified || is_motorized {
                to_rgba(theme.brand_primary)
            } else {
                to_rgba(theme.text_tertiary).alpha(0.65)
            };
            let decrease_color = to_rgba(theme.brand_secondary);
            let thumb_tip = if self.modified || is_motorized {
                to_rgba(theme.brand_primary_hover)
            } else {
                to_rgba(theme.text_secondary)
            };
            let origin_marker = to_rgba(theme.text_primary).alpha(0.78);
            let pickup_color = to_rgba(theme.semantic_warning);
            let strip_bounds = Rc::new(Cell::new(None::<Bounds<Pixels>>));

            let mut strip_track = div()
                .id((self.id.clone(), SharedString::from("strip")))
                .w_full()
                .h(logical_px(8.0))
                .rounded(logical_px(tokens::RADIUS_FULL))
                .overflow_hidden()
                .bg(track_unfilled)
                .child(ContinuousStripPaintElement {
                    bounds_out: Rc::clone(&strip_bounds),
                    norm,
                    initial_norm,
                    modified: self.modified,
                    fill_color,
                    decrease_color,
                    thumb_tip,
                    origin_marker,
                    pickup_color,
                    track_gradient: self.track_gradient,
                    hardware_cue: self.hardware_cue,
                });

            if !disabled && let Some(cb) = on_change {
                let bounds_down = Rc::clone(&strip_bounds);
                let bounds_move = Rc::clone(&strip_bounds);
                let spec_down = spec_for_strip.clone();
                let spec_move = spec_for_strip;
                let cb_move = cb.clone();
                strip_track = strip_track
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        if let Some(b) = bounds_down.get() {
                            let ratio = ratio_from_mouse_x(
                                f32::from(ev.position.x),
                                f32::from(b.left()),
                                f32::from(b.size.width),
                            );
                            let next = spec_down.denormalize_and_snap(ratio);
                            cb(&next, window, cx);
                        }
                    })
                    .on_mouse_move(move |ev, window, cx| {
                        if ev.dragging()
                            && let Some(b) = bounds_move.get()
                        {
                            let ratio = ratio_from_mouse_x(
                                f32::from(ev.position.x),
                                f32::from(b.left()),
                                f32::from(b.size.width),
                            );
                            let next = spec_move.denormalize_and_snap(ratio);
                            cb_move(&next, window, cx);
                        }
                    });
            }

            let current = self.value;
            let key_spec = self.spec;
            let key_change = self.on_change;

            let mut root = apply_creo_ui_font(
                div()
                    .id(self.id)
                    .role(Role::Slider)
                    .aria_label(self.label)
                    .flex()
                    .flex_col()
                    .gap(logical_px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(logical_px(tokens::SPACING_S))
                            .child(left_header)
                            .child(right_header),
                    )
                    .child(strip_track),
                window,
                cx,
            );

            if self.disabled {
                root = root.opacity(0.5).cursor(CursorStyle::Arrow);
            } else {
                root = root
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_1().border_color(focus_ring));
                if let Some(cb) = key_change {
                    root = root.on_key_down(move |ev, window, cx| {
                        let mult = if ev.keystroke.modifiers.shift { 10 } else { 1 };
                        let next = match ev.keystroke.key.as_str() {
                            "left" | "down" => key_spec.step_by(current, -mult),
                            "right" | "up" => key_spec.step_by(current, mult),
                            "home" => key_spec.min,
                            "end" => key_spec.max,
                            _ => return,
                        };
                        cb(&next, window, cx);
                    });
                }
            }

            return root;
        }

        let filled_ticks = ((norm * (TRACK_SEGMENTS as f64)).round() as usize).min(TRACK_SEGMENTS);

        let label_fg = if self.modified {
            readable_brand_text(&theme, theme.surface_surface)
        } else {
            to_rgba(theme.text_primary)
        };
        let value_fg = if self.modified {
            readable_brand_text(&theme, theme.surface_surface)
        } else {
            to_rgba(theme.text_secondary)
        };
        let focus_ring = to_rgba(theme.focus_ring_color);

        let mut left_header = div()
            .flex()
            .items_center()
            .gap(logical_px(tokens::SPACING_XS));
        if let Some(badge) = self.knob_badge {
            left_header = left_header.child(badge.render_badge(&theme));
        }
        left_header = left_header.child(
            div()
                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                .text_color(label_fg)
                .font_weight(if self.modified {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .child(self.label.clone()),
        );
        if let Some(gkey) = self.ground_key {
            let mut ground_tag = div()
                .flex()
                .items_center()
                .gap(logical_px(4.0))
                .flex_shrink_0();
            if let Some(acc) = self.ground_accent {
                ground_tag = ground_tag.child(
                    div()
                        .w(logical_px(5.0))
                        .h(logical_px(5.0))
                        .rounded(logical_px(tokens::RADIUS_FULL))
                        .bg(acc.alpha(0.8)),
                );
            }
            ground_tag = ground_tag.child(
                div()
                    .font(cx.resolve_creo_mono_font())
                    .text_size(logical_px(10.0))
                    .text_color(to_rgba(theme.text_tertiary))
                    .child(gkey),
            );
            left_header = left_header.child(ground_tag);
        }

        let mut right_header = div()
            .flex()
            .items_center()
            .gap(logical_px(tokens::SPACING_XS))
            .child(
                div()
                    .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                    .text_color(value_fg)
                    .child(value_label),
            );

        if self.modified
            && !self.disabled
            && let Some(reset_cb) = self.on_reset
        {
            let hover_bg = to_rgba(theme.surface_bg_emphasis);
            right_header = right_header.child(
                div()
                    .id((self.id.clone(), SharedString::from("reset")))
                    .role(Role::Button)
                    .aria_label("既定値に戻す")
                    .px(logical_px(4.0))
                    .py(logical_px(1.0))
                    .rounded(logical_px(tokens::RADIUS_XS))
                    .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                    .text_color(to_rgba(theme.text_tertiary))
                    .border_1()
                    .border_color(to_rgba(theme.surface_border))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_ev, window, cx| {
                        reset_cb(window, cx);
                    })
                    .child("↺"),
            );
        }

        let base_id = self.id.clone();
        let disabled = self.disabled;
        let on_change = self.on_change.clone();
        let spec_for_ticks = self.spec.clone();

        let track = div()
            .flex_1()
            .flex()
            .items_center()
            .h(logical_px(18.0))
            .gap(logical_px(1.0))
            .px(logical_px(2.0))
            .rounded(logical_px(tokens::RADIUS_XS))
            .bg(to_rgba(theme.surface_bg_subtle))
            .border_1()
            .border_color(to_rgba(theme.surface_border))
            .children((0..TRACK_SEGMENTS).map(|idx| {
                let is_filled = idx < filled_ticks || (idx == 0 && norm > 0.0);
                let fill = if is_filled {
                    to_rgba(theme.brand_primary)
                } else {
                    to_rgba(theme.surface_bg_emphasis)
                };
                let ratio = if TRACK_SEGMENTS <= 1 {
                    0.0
                } else {
                    (idx as f64) / ((TRACK_SEGMENTS - 1) as f64)
                };
                let target_val = spec_for_ticks.denormalize_and_snap(ratio);
                let mut tick = div()
                    .id((base_id.clone(), SharedString::from(format!("tick-{idx}"))))
                    .flex_1()
                    .h(logical_px(10.0))
                    .rounded(logical_px(2.0))
                    .bg(fill);
                if !disabled && let Some(cb) = on_change.clone() {
                    let cb_drag = cb.clone();
                    tick = tick
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, move |_ev, window, cx| {
                            cb(&target_val, window, cx);
                        })
                        .on_mouse_move(move |ev, window, cx| {
                            if ev.dragging() {
                                cb_drag(&target_val, window, cx);
                            }
                        });
                }
                tick
            }));

        let make_step_btn = |suffix: &'static str, glyph: &'static str, delta: i32| {
            let next_val = self.spec.step_by(self.value, delta);
            let hover_bg = to_rgba(theme.surface_bg_emphasis);
            let mut btn = div()
                .id((self.id.clone(), SharedString::from(suffix)))
                .role(Role::Button)
                .flex()
                .items_center()
                .justify_center()
                .w(logical_px(22.0))
                .h(logical_px(22.0))
                .rounded(logical_px(tokens::RADIUS_XS))
                .bg(to_rgba(theme.surface_bg_subtle))
                .border_1()
                .border_color(to_rgba(theme.surface_border))
                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                .text_color(to_rgba(theme.text_secondary))
                .child(glyph);
            if !self.disabled
                && let Some(cb) = self.on_change.clone()
            {
                btn = btn
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_ev, window, cx| {
                        cb(&next_val, window, cx);
                    });
            }
            btn
        };

        let minus_btn = make_step_btn("dec", "−", -1);
        let plus_btn = make_step_btn("inc", "+", 1);

        let current = self.value;
        let key_spec = self.spec;
        let key_change = self.on_change;

        let mut root = apply_creo_ui_font(
            div()
                .id(self.id)
                .role(Role::Slider)
                .aria_label(self.label)
                .flex()
                .flex_col()
                .gap(logical_px(tokens::SPACING_XS))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(left_header)
                        .child(right_header),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(logical_px(tokens::SPACING_XS))
                        .child(minus_btn)
                        .child(track)
                        .child(plus_btn),
                ),
            window,
            cx,
        );

        if self.disabled {
            root = root.opacity(0.5).cursor(CursorStyle::Arrow);
        } else {
            root = root
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_1().border_color(focus_ring));
            if let Some(cb) = key_change {
                root = root.on_key_down(move |ev, window, cx| {
                    let mult = if ev.keystroke.modifiers.shift { 10 } else { 1 };
                    let next = match ev.keystroke.key.as_str() {
                        "left" | "down" => key_spec.step_by(current, -mult),
                        "right" | "up" => key_spec.step_by(current, mult),
                        "home" => key_spec.min,
                        "end" => key_spec.max,
                        _ => return,
                    };
                    cb(&next, window, cx);
                });
            }
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knob_badge_accepts_only_slots_1_through_8() {
        assert_eq!(CreoKnobBadge::new(0, true), None);
        assert_eq!(CreoKnobBadge::new(9, false), None);
        assert_eq!(
            CreoKnobBadge::new(1, false),
            Some(CreoKnobBadge {
                slot: 1,
                armed: false
            })
        );
        assert_eq!(
            CreoKnobBadge::new(8, true),
            Some(CreoKnobBadge {
                slot: 8,
                armed: true
            })
        );
    }

    #[test]
    fn slider_spec_normalizes_and_handles_degenerate_ranges_safely() {
        let spec = SliderSpec::new(10.0, 30.0);
        assert!((spec.normalize(10.0) - 0.0).abs() < 1e-9);
        assert!((spec.normalize(20.0) - 0.5).abs() < 1e-9);
        assert!((spec.normalize(30.0) - 1.0).abs() < 1e-9);
        assert!((spec.normalize(99.0) - 1.0).abs() < 1e-9);

        let degenerate = SliderSpec::new(5.0, 5.0);
        assert_eq!(degenerate.normalize(5.0), 0.0);
        assert_eq!(degenerate.denormalize_and_snap(0.7), 5.0);
    }

    #[test]
    fn slider_spec_snaps_without_float_drift_and_reaches_exact_bounds() {
        let spec = SliderSpec::new(0.8, 1.2).step(0.05);
        assert_eq!(spec.denormalize_and_snap(0.0), 0.8);
        assert_eq!(spec.denormalize_and_snap(1.0), 1.2);
        assert_eq!(spec.denormalize_and_snap(0.374), 0.95);
        assert_eq!(spec.step_by(0.8, 3), 0.95);
        assert_eq!(spec.step_by(1.15, 5), 1.2);
        assert_eq!(spec.step_by(0.85, -5), 0.8);
    }

    #[test]
    fn slider_spec_formats_precision_and_unit_cleanly() {
        let px_spec = SliderSpec::new(8.0, 32.0).step(0.5).unit("px");
        assert_eq!(px_spec.format_value(18.0), "18px");
        assert_eq!(px_spec.format_value(18.5), "18.5px");

        let scale_spec = SliderSpec::new(0.8, 1.2).step(0.01);
        assert_eq!(scale_spec.format_value(1.05), "1.05");
        assert_eq!(scale_spec.format_value(1.0), "1");
    }

    #[test]
    fn continuous_strip_mouse_ratio_maps_subpixel_coordinates_cleanly() {
        assert!((ratio_from_mouse_x(150.0, 100.0, 200.0) - 0.25).abs() < 1e-6);
        assert!((ratio_from_mouse_x(100.0, 100.0, 200.0) - 0.0).abs() < 1e-6);
        assert!((ratio_from_mouse_x(300.0, 100.0, 200.0) - 1.0).abs() < 1e-6);
        assert!((ratio_from_mouse_x(50.0, 100.0, 200.0) - 0.0).abs() < 1e-6);
        assert!((ratio_from_mouse_x(450.0, 100.0, 200.0) - 1.0).abs() < 1e-6);
        assert_eq!(ratio_from_mouse_x(150.0, 100.0, 0.0), 0.0);
        assert_eq!(ratio_from_mouse_x(f32::NAN, 100.0, 200.0), 0.0);

        // Verify full 640-step (`step = 0.01`) fine angle resolution over a 400px continuous strip!
        let yaw_spec = SliderSpec::new(-3.20, 3.20).step(0.01);
        let r_a = ratio_from_mouse_x(200.0, 0.0, 400.0);
        let r_b = ratio_from_mouse_x(200.63, 0.0, 400.0); // < 1px shift -> 0.01 step!
        assert_eq!(yaw_spec.denormalize_and_snap(r_a), 0.0);
        assert_eq!(yaw_spec.denormalize_and_snap(r_b), 0.01);
    }
}
