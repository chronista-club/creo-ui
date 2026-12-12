//! Numeric slider primitive + `1`..=`8` physical MIDI knob badge (`CreoKnobBadge`) for Inspector UIs.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::rc::Rc;

use creo_ui::{CreoTheme, tokens};
use gpui::{
    App, CursorStyle, Div, ElementId, InteractiveElement, IntoElement, MouseButton, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
};

use crate::theme::{
    CreoAppThemeExt, apply_creo_ui_font, logical_px, on_solid_fill, readable_brand_text, to_rgba,
};

const TRACK_SEGMENTS: usize = 24;
const COMPACT_STRIP_SEGMENTS: usize = 64;

#[must_use]
pub(crate) fn compute_strip_indices(
    norm: f64,
    initial_norm: Option<f64>,
    segments: usize,
) -> (usize, Option<usize>) {
    let max_idx = segments.saturating_sub(1);
    let filled_idx = ((norm.clamp(0.0, 1.0) * (max_idx as f64)).round() as usize).min(max_idx);
    let origin_idx = initial_norm
        .filter(|n| n.is_finite())
        .map(|n| ((n.clamp(0.0, 1.0) * (max_idx as f64)).round() as usize).min(max_idx));
    (filled_idx, origin_idx)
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

    pub(crate) fn render_badge(self, theme: &CreoTheme) -> Div {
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
    let text = format!("{step}");
    if let Some((mantissa, exp)) = text.split_once("e-")
        && let Ok(e) = exp.parse::<usize>()
    {
        let frac = mantissa.split_once('.').map_or(0, |(_, f)| f.len());
        return e + frac;
    }
    text.split_once('.').map_or(0, |(_, f)| f.len()).min(6)
}

pub(crate) fn round_to_decimals(value: f64, decimals: usize) -> f64 {
    if decimals == 0 {
        return value.round();
    }
    let factor = 10_f64.powi(i32::try_from(decimals).unwrap_or(6));
    (value * factor).round() / factor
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
        if !value.is_finite() || self.max <= self.min {
            return self.min;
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
        if !norm.is_finite() || self.max <= self.min {
            return self.min;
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
        if self.max <= self.min || steps == 0 {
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
    modified: bool,
    compact_strip: bool,
    disabled: bool,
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
            modified: false,
            compact_strip: false,
            disabled: false,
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
        let theme = cx.creo_theme();
        let norm = self.spec.normalize(self.value);
        let value_label = SharedString::from(self.spec.format_value(self.value));

        if self.compact_strip {
            let initial_norm = self.initial_value.map(|v| self.spec.normalize(v));
            let (filled_idx, origin_idx) =
                compute_strip_indices(norm, initial_norm, COMPACT_STRIP_SEGMENTS);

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

            let base_id = self.id.clone();
            let spec_for_strip = self.spec.clone();
            let on_change = self.on_change.clone();
            let disabled = self.disabled;
            let track_unfilled = to_rgba(theme.surface_bg_emphasis).alpha(0.65);
            let fill_color = if self.modified {
                to_rgba(theme.brand_primary)
            } else {
                to_rgba(theme.text_tertiary).alpha(0.45)
            };
            let thumb_tip = if self.modified {
                to_rgba(theme.brand_primary_hover)
            } else {
                to_rgba(theme.text_secondary)
            };
            let origin_marker = to_rgba(theme.text_primary).alpha(0.75);
            let is_zero = norm <= 1e-6;

            let strip_track = div()
                .w_full()
                .h(logical_px(6.0))
                .rounded(logical_px(tokens::RADIUS_FULL))
                .overflow_hidden()
                .bg(track_unfilled)
                .flex()
                .items_center()
                .children((0..COMPACT_STRIP_SEGMENTS).map(move |idx| {
                    let seg_norm = (idx as f64) / ((COMPACT_STRIP_SEGMENTS - 1) as f64);
                    let target_val = spec_for_strip.denormalize_and_snap(seg_norm);
                    let bg = if self.modified && origin_idx == Some(idx) && idx != filled_idx {
                        origin_marker
                    } else if idx == filled_idx && !is_zero {
                        thumb_tip
                    } else if idx <= filled_idx && !is_zero {
                        fill_color
                    } else {
                        track_unfilled.alpha(0.0)
                    };

                    let mut cell = div()
                        .id((base_id.clone(), SharedString::from(format!("seg-{idx}"))))
                        .flex_1()
                        .h_full()
                        .bg(bg);
                    if !disabled && let Some(cb) = on_change.clone() {
                        let cb_drag = cb.clone();
                        cell = cell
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
                    cell
                }));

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
    fn compact_strip_indices_map_fill_and_origin_cleanly() {
        let (filled, origin) = compute_strip_indices(0.5, Some(0.25), 64);
        assert_eq!(filled, 32);
        assert_eq!(origin, Some(16));

        let (zero_fill, none_origin) = compute_strip_indices(-1.0, Some(f64::NAN), 64);
        assert_eq!(zero_fill, 0);
        assert_eq!(none_origin, None);

        let (max_fill, max_origin) = compute_strip_indices(1.5, Some(1.0), 64);
        assert_eq!(max_fill, 63);
        assert_eq!(max_origin, Some(63));
    }
}
