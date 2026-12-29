//! `CreoRack` — Peek-mountable equipment rack primitives (`1U Faceplate`, `InspectRack` [ROTO / LPD8], and `ChannelRack` / `LaneRack` / `TrackRack` [nanoKONTROL2]).
//!
//! Action: `mem_1Ci6sZzM7RkmacKCTiUMgM` / Conception: `mem_1Ci6sRf7Vx9ZK1wmCiFmwk`

use std::cell::Cell;
use std::rc::Rc;

use creo_ui::{
    CreoTheme,
    tokens::{self, Rgb},
};
use gpui::{
    AnyElement, App, Bounds, ContentMask, CursorStyle, DispatchPhase, Div, Element, ElementId,
    FontWeight, GlobalElementId, InteractiveElement, IntoElement, LayoutId, MouseButton,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, RenderOnce, Rgba, Role, SharedString,
    StatefulInteractiveElement, Style, Styled, Window, div, fill, point, prelude::FluentBuilder,
    px, relative, size,
};

use crate::{
    controls::normalize_short_ascii_12,
    primitives::{
        icon::{CreoIcon, CreoIconName, CreoIconSize},
        slider::CreoSliderHardwareCue,
    },
    theme::{
        CreoAppThemeExt, apply_creo_ui_font, logical_px, on_solid_fill, readable_brand_text,
        to_rgba,
    },
};

/// Standard 1U equipment faceplate height in logical pixels.
pub const CREO_RACK_1U_HEIGHT_PX: f32 = 28.0;
/// Canonical slot / channel count per hardware bank (`1..=8`).
pub const CREO_RACK_SLOT_COUNT: usize = 8;

/// Mounting axis of a [`CreoRack`] container inside a Peek.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RackOrientation {
    /// 1-Bay vertical stack (for left/right vertical Peeks such as R-Peek `~328px`).
    #[default]
    Vertical,
    /// Multi-Bay side-by-side layout (for wide or bottom horizontal Peeks).
    Horizontal,
}

/// Hardware link state displayed on every rack unit's [`RackFaceplate`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum RackLinkState {
    /// Physical LNX controller is actively leased and bidirectionally synced (motors / LEDs / pads).
    Linked { detail: Option<SharedString> },
    /// Physical controller is detected on LNX, currently idle or leased by another client.
    Standby { detail: Option<SharedString> },
    /// USB unplugged — operates as a 100% mouse/trackpad-interactive virtual controller.
    #[default]
    Virtual,
}

impl RackLinkState {
    #[must_use]
    pub fn linked() -> Self {
        Self::Linked { detail: None }
    }

    #[must_use]
    pub fn linked_with(detail: impl Into<SharedString>) -> Self {
        let s: SharedString = detail.into();
        Self::Linked {
            detail: (!s.is_empty()).then_some(s),
        }
    }

    #[must_use]
    pub fn standby_with(detail: impl Into<SharedString>) -> Self {
        let s: SharedString = detail.into();
        Self::Standby {
            detail: (!s.is_empty()).then_some(s),
        }
    }

    #[must_use]
    pub const fn is_linked(&self) -> bool {
        matches!(self, Self::Linked { .. })
    }

    #[must_use]
    pub fn badge_text(&self) -> SharedString {
        match self {
            Self::Linked { detail: Some(d) } => SharedString::from(format!("LINKED · {d}")),
            Self::Linked { detail: None } => SharedString::from("LINKED"),
            Self::Standby { detail: Some(d) } => SharedString::from(format!("STANDBY · {d}")),
            Self::Standby { detail: None } => SharedString::from("STANDBY"),
            Self::Virtual => SharedString::from("VIRTUAL"),
        }
    }
}

/// Pure vertical mouse-to-normalized-value (`0.0..=1.0`, bottom = `0.0`, top = `1.0`) mapping
/// with optional center-detent magnetic snap (`0.5`) and discrete step quantization.
#[must_use]
pub fn rack_norm_from_mouse_y(
    mouse_y: f32,
    box_top: f32,
    box_height: f32,
    pad_px: f32,
    center_detent: bool,
    steps: Option<u8>,
) -> f64 {
    if !mouse_y.is_finite() || !box_top.is_finite() || !box_height.is_finite() || box_height <= 0.0
    {
        return 0.0;
    }
    let usable_pad = pad_px.max(0.0).min(box_height * 0.35);
    let usable_h = (box_height - usable_pad * 2.0).max(1.0);
    let rel_from_top = ((mouse_y - (box_top + usable_pad)) / usable_h).clamp(0.0, 1.0);
    let mut norm = f64::from(1.0 - rel_from_top).clamp(0.0, 1.0);

    if let Some(step_count) = steps.filter(|&s| s >= 2) {
        let denom = f64::from(step_count - 1);
        norm = ((norm * denom).round() / denom).clamp(0.0, 1.0);
    } else if center_detent && (norm - 0.5).abs() <= 0.04 {
        norm = 0.5;
    }
    norm
}

type FoldToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type BankStepHandler = Rc<dyn Fn(&i32, &mut Window, &mut App) + 'static>;
type VariantSwitchHandler = Rc<dyn Fn(&InspectRackVariant, &mut Window, &mut App) + 'static>;

/// Common `1U Faceplate` (~`28px`) mounted at the top edge of every equipment rack unit.
#[derive(IntoElement)]
pub struct RackFaceplate {
    id: ElementId,
    icon: CreoIconName,
    title: SharedString,
    role_label: Option<SharedString>,
    link_state: RackLinkState,
    bank_index: usize,
    bank_count: usize,
    folded: bool,
    settings_open: bool,
    activity_dots: Vec<Option<Rgb>>,
    switch_chip: Option<(SharedString, Rc<dyn Fn(&mut Window, &mut App) + 'static>)>,
    live_toggle: Option<(bool, FoldToggleHandler)>,
    on_step_bank: Option<BankStepHandler>,
    on_toggle_settings: Option<FoldToggleHandler>,
    on_toggle_fold: Option<FoldToggleHandler>,
}

impl RackFaceplate {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: CreoIconName::Sliders,
            title: title.into(),
            role_label: None,
            link_state: RackLinkState::Virtual,
            bank_index: 0,
            bank_count: 1,
            folded: false,
            settings_open: false,
            activity_dots: Vec::new(),
            switch_chip: None,
            live_toggle: None,
            on_step_bank: None,
            on_toggle_settings: None,
            on_toggle_fold: None,
        }
    }

    #[must_use]
    pub const fn icon(mut self, icon: CreoIconName) -> Self {
        self.icon = icon;
        self
    }

    #[must_use]
    pub fn role_label(mut self, role: Option<SharedString>) -> Self {
        self.role_label = role.filter(|s| !s.is_empty());
        self
    }

    #[must_use]
    pub fn link_state(mut self, state: RackLinkState) -> Self {
        self.link_state = state;
        self
    }

    #[must_use]
    pub fn bank(mut self, bank_index: usize, bank_count: usize) -> Self {
        self.bank_index = bank_index;
        self.bank_count = bank_count.max(1);
        self
    }

    #[must_use]
    pub const fn folded(mut self, folded: bool) -> Self {
        self.folded = folded;
        self
    }

    #[must_use]
    pub const fn settings_open(mut self, open: bool) -> Self {
        self.settings_open = open;
        self
    }

    /// Optional 8-slot activity LED colors rendered quietly when `folded == true` so a collapsed
    /// 1U unit keeps showing live slot/channel state in the rack.
    #[must_use]
    pub fn activity_dots(mut self, dots: Vec<Option<Rgb>>) -> Self {
        self.activity_dots = dots;
        self
    }

    #[must_use]
    pub fn switch_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.switch_chip = Some((label.into(), Rc::new(handler)));
        self
    }

    /// Replace the static telemetry pill with an interactive `[● Live / ○ Standby]` One-Tap Live Sync button.
    #[must_use]
    pub fn live_toggle(
        mut self,
        is_live: bool,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.live_toggle = Some((is_live, Rc::new(handler)));
        self
    }

    #[must_use]
    pub fn on_step_bank(mut self, handler: impl Fn(&i32, &mut Window, &mut App) + 'static) -> Self {
        self.on_step_bank = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_toggle_settings(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_settings = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_toggle_fold(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_fold = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RackFaceplate {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let mono = cx.resolve_creo_mono_font();
        let hover_bg = to_rgba(theme.surface_bg_emphasis);

        let (link_dot, link_fg, link_bg, link_border) = match &self.link_state {
            RackLinkState::Linked { .. } => (
                to_rgba(theme.brand_primary),
                readable_brand_text(&theme, theme.brand_primary_subtle),
                to_rgba(theme.brand_primary_subtle),
                to_rgba(theme.brand_primary).alpha(0.55),
            ),
            RackLinkState::Standby { .. } => (
                to_rgba(theme.semantic_warning),
                to_rgba(theme.text_secondary),
                to_rgba(theme.surface_bg_subtle),
                to_rgba(theme.surface_border),
            ),
            RackLinkState::Virtual => (
                to_rgba(theme.text_tertiary).alpha(0.55),
                to_rgba(theme.text_tertiary),
                to_rgba(theme.surface_bg_subtle).alpha(0.65),
                to_rgba(theme.surface_border_subtle),
            ),
        };

        let mut left = div()
            .flex()
            .items_center()
            .gap(logical_px(5.0))
            .min_w_0()
            .flex_1()
            .overflow_hidden()
            // Rack-ear screw cue
            .child(
                div()
                    .w(logical_px(4.5))
                    .h(logical_px(4.5))
                    .flex_shrink_0()
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .border_1()
                    .border_color(to_rgba(theme.surface_border))
                    .bg(to_rgba(theme.surface_bg_base)),
            )
            .child(
                CreoIcon::new(self.icon)
                    .size(CreoIconSize::Xs)
                    .color(to_rgba(theme.text_secondary)),
            )
            .child(
                div()
                    .text_size(logical_px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(to_rgba(theme.text_primary))
                    .truncate()
                    .child(self.title),
            );

        if let Some(role) = self.role_label
            && self.live_toggle.is_none()
            && self.on_toggle_settings.is_none()
        {
            left = left.child(
                div()
                    .flex_shrink_0()
                    .px(logical_px(4.5))
                    .py(logical_px(1.0))
                    .rounded(logical_px(3.0))
                    .bg(to_rgba(theme.surface_bg_emphasis).alpha(0.75))
                    .font(mono.clone())
                    .text_size(logical_px(9.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(to_rgba(theme.text_tertiary))
                    .child(role),
            );
        }

        if self.folded
            && !self.activity_dots.is_empty()
            && (self.live_toggle.is_none() || self.bank_count <= 1)
        {
            let mut leds = div()
                .flex()
                .items_center()
                .gap(logical_px(2.0))
                .px(logical_px(2.0))
                .flex_shrink_0();
            for maybe_rgb in self.activity_dots.into_iter().take(CREO_RACK_SLOT_COUNT) {
                let c = match maybe_rgb {
                    Some(rgb) => to_rgba(rgb),
                    None => to_rgba(theme.surface_border_subtle).alpha(0.55),
                };
                leds = leds.child(
                    div()
                        .w(logical_px(3.5))
                        .h(logical_px(3.5))
                        .rounded(logical_px(tokens::RADIUS_FULL))
                        .bg(c),
                );
            }
            left = left.child(leds);
        }

        let mut right = div()
            .flex()
            .items_center()
            .gap(logical_px(3.0))
            .flex_shrink_0();

        if let Some((chip_label, switch_cb)) = self.switch_chip {
            right = right.child(
                div()
                    .id((self.id.clone(), SharedString::from("switch-variant")))
                    .role(Role::Button)
                    .aria_label(chip_label.clone())
                    .cursor_pointer()
                    .px(logical_px(5.0))
                    .h(logical_px(18.0))
                    .rounded(logical_px(4.0))
                    .bg(to_rgba(theme.surface_surface))
                    .border_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .hover(move |s| s.bg(hover_bg))
                    .flex()
                    .items_center()
                    .font(mono.clone())
                    .text_size(logical_px(9.5))
                    .text_color(to_rgba(theme.text_secondary))
                    .on_click(move |_ev, win, cx| {
                        switch_cb(win, cx);
                    })
                    .child(chip_label),
            );
        }

        if self.bank_count > 1 {
            let active_bank = self.bank_index.min(self.bank_count - 1);
            let can_prev = active_bank > 0;
            let can_next = active_bank + 1 < self.bank_count;
            let step_cb_prev = self.on_step_bank.clone();
            let step_cb_next = self.on_step_bank;

            let mut prev_btn = div()
                .id((self.id.clone(), SharedString::from("bank-prev")))
                .role(Role::Button)
                .aria_label("前のバンク")
                .w(logical_px(14.0))
                .h(logical_px(18.0))
                .rounded(logical_px(3.0))
                .flex()
                .items_center()
                .justify_center();
            if can_prev && let Some(cb) = step_cb_prev {
                prev_btn = prev_btn
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_ev, win, cx| cb(&-1, win, cx));
            } else {
                prev_btn = prev_btn.opacity(0.35);
            }
            prev_btn = prev_btn.child(
                CreoIcon::new(CreoIconName::ChevronLeft)
                    .size(CreoIconSize::Xs)
                    .color(to_rgba(theme.text_tertiary)),
            );

            let mut next_btn = div()
                .id((self.id.clone(), SharedString::from("bank-next")))
                .role(Role::Button)
                .aria_label("次のバンク")
                .w(logical_px(14.0))
                .h(logical_px(18.0))
                .rounded(logical_px(3.0))
                .flex()
                .items_center()
                .justify_center();
            if can_next && let Some(cb) = step_cb_next {
                next_btn = next_btn
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_ev, win, cx| cb(&1, win, cx));
            } else {
                next_btn = next_btn.opacity(0.35);
            }
            next_btn = next_btn.child(
                CreoIcon::new(CreoIconName::ChevronRight)
                    .size(CreoIconSize::Xs)
                    .color(to_rgba(theme.text_tertiary)),
            );

            right = right
                .child(prev_btn)
                .child(
                    div()
                        .font(mono.clone())
                        .text_size(logical_px(9.5))
                        .text_color(to_rgba(theme.text_tertiary))
                        .child(SharedString::from(format!(
                            "B{}/{}",
                            active_bank + 1,
                            self.bank_count
                        ))),
                )
                .child(next_btn);
        }

        // Interactive `[● Live / ○ Standby]` toggle (when wired) or static `LINKED / STANDBY / VIRTUAL` badge
        if let Some((is_live, live_cb)) = self.live_toggle {
            let live_dot = if !is_live {
                to_rgba(theme.text_tertiary).alpha(0.45)
            } else {
                match &self.link_state {
                    RackLinkState::Linked { .. } => to_rgba(theme.brand_primary),
                    RackLinkState::Standby { .. } => to_rgba(theme.semantic_warning),
                    RackLinkState::Virtual => to_rgba(theme.brand_primary).alpha(0.8),
                }
            };
            let live_bg = if is_live {
                to_rgba(theme.brand_primary_subtle)
            } else {
                to_rgba(theme.surface_surface)
            };
            let live_fg = if is_live {
                readable_brand_text(&theme, theme.brand_primary_subtle)
            } else {
                to_rgba(theme.text_tertiary)
            };
            let live_border = if is_live {
                to_rgba(theme.brand_primary).alpha(0.55)
            } else {
                to_rgba(theme.surface_border_subtle)
            };
            let link_desc = self.link_state.badge_text();
            let aria = if is_live {
                format!("Live 稼働中 ({link_desc}) — クリックで待機・LNX解放")
            } else {
                format!("Standby 待機中 ({link_desc}) — クリックでLive起動・LNX自動接続")
            };
            right = right.child(
                div()
                    .id((self.id.clone(), SharedString::from("live-toggle")))
                    .role(Role::Button)
                    .aria_label(SharedString::from(aria))
                    .cursor_pointer()
                    .h(logical_px(18.0))
                    .px(logical_px(6.0))
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .bg(live_bg)
                    .border_1()
                    .border_color(live_border)
                    .hover(move |s| s.bg(hover_bg))
                    .flex()
                    .items_center()
                    .gap(logical_px(4.0))
                    .child(
                        div()
                            .w(logical_px(5.0))
                            .h(logical_px(5.0))
                            .rounded(logical_px(tokens::RADIUS_FULL))
                            .bg(live_dot),
                    )
                    .child(
                        div()
                            .font(mono)
                            .text_size(logical_px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(live_fg)
                            .child(if is_live { "Live" } else { "Idle" }),
                    )
                    .on_click(move |_ev, win, cx| {
                        let next = !is_live;
                        live_cb(&next, win, cx);
                    }),
            );
        } else {
            right = right.child(
                div()
                    .h(logical_px(18.0))
                    .px(logical_px(5.5))
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .bg(link_bg)
                    .border_1()
                    .border_color(link_border)
                    .flex()
                    .items_center()
                    .gap(logical_px(4.0))
                    .child(
                        div()
                            .w(logical_px(5.0))
                            .h(logical_px(5.0))
                            .rounded(logical_px(tokens::RADIUS_FULL))
                            .bg(link_dot),
                    )
                    .child(
                        div()
                            .max_w(logical_px(84.0))
                            .truncate()
                            .font(mono)
                            .text_size(logical_px(9.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(link_fg)
                            .child(self.link_state.badge_text()),
                    ),
            );
        }

        if let Some(settings_cb) = self.on_toggle_settings {
            let is_open = self.settings_open;
            right = right.child(
                div()
                    .id((self.id.clone(), SharedString::from("rack-settings")))
                    .role(Role::Button)
                    .aria_label(if is_open {
                        "ラック設定を閉じる"
                    } else {
                        "ラック設定を開く（LNX / Deck 構成）"
                    })
                    .cursor_pointer()
                    .w(logical_px(18.0))
                    .h(logical_px(18.0))
                    .rounded(logical_px(4.0))
                    .when(is_open, |d| d.bg(to_rgba(theme.brand_primary_subtle)))
                    .hover(move |s| s.bg(hover_bg))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        CreoIcon::new(CreoIconName::Gear)
                            .size(CreoIconSize::Xs)
                            .color(if is_open {
                                readable_brand_text(&theme, theme.brand_primary_subtle)
                            } else {
                                to_rgba(theme.text_tertiary)
                            }),
                    )
                    .on_click(move |_ev, win, cx| {
                        let next = !is_open;
                        settings_cb(&next, win, cx);
                    }),
            );
        }

        let is_folded = self.folded;
        if let Some(fold_cb) = self.on_toggle_fold {
            let fold_btn = div()
                .id((self.id.clone(), SharedString::from("fold-1u")))
                .role(Role::Button)
                .aria_label(if is_folded {
                    "ラックユニットを展開"
                } else {
                    "1U に折りたたむ"
                })
                .w(logical_px(18.0))
                .h(logical_px(18.0))
                .rounded(logical_px(4.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_click(move |_ev, win, cx| {
                    let next = !is_folded;
                    fold_cb(&next, win, cx);
                })
                .child(
                    CreoIcon::new(if is_folded {
                        CreoIconName::ChevronDown
                    } else {
                        CreoIconName::ChevronUp
                    })
                    .size(CreoIconSize::Xs)
                    .color(to_rgba(theme.text_tertiary)),
                );
            right = right.child(fold_btn);
        }

        let inner_radius = concentric_inner_radius_px(tokens::RADIUS_S, 1.0);
        let faceplate_box = if is_folded && !self.settings_open {
            div().rounded(logical_px(inner_radius))
        } else {
            div().rounded_t(logical_px(inner_radius))
        };

        apply_creo_ui_font(
            faceplate_box
                .id(self.id)
                .w_full()
                .h(logical_px(CREO_RACK_1U_HEIGHT_PX))
                .px(logical_px(8.0))
                .bg(to_rgba(theme.surface_bg_subtle))
                .when(!is_folded || self.settings_open, |d| {
                    d.border_b_1()
                        .border_color(to_rgba(theme.surface_border_subtle))
                })
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(6.0))
                .child(left)
                .child(right),
            window,
            cx,
        )
    }
}

/// Multi-unit equipment rack bay mountable vertically (`1-Bay`) or horizontally (`Multi-Bay`) inside any Peek.
#[derive(IntoElement)]
pub struct CreoRack {
    id: ElementId,
    orientation: RackOrientation,
    units: Vec<AnyElement>,
}

impl CreoRack {
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: RackOrientation::Vertical,
            units: Vec::new(),
        }
    }

    #[must_use]
    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self::new(id).orientation(RackOrientation::Vertical)
    }

    #[must_use]
    pub fn horizontal(id: impl Into<ElementId>) -> Self {
        Self::new(id).orientation(RackOrientation::Horizontal)
    }

    #[must_use]
    pub const fn orientation(mut self, orientation: RackOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    #[must_use]
    pub fn unit(mut self, unit: impl IntoElement) -> Self {
        self.units.push(unit.into_any_element());
        self
    }

    #[must_use]
    pub fn units(mut self, units: impl IntoIterator<Item = AnyElement>) -> Self {
        self.units.extend(units);
        self
    }
}

impl RenderOnce for CreoRack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut bay = apply_creo_ui_font(
            div()
                .id(self.id)
                .w_full()
                .min_w_0()
                .flex()
                .gap(logical_px(6.0)),
            window,
            cx,
        );
        bay = match self.orientation {
            RackOrientation::Vertical => bay.flex_col(),
            RackOrientation::Horizontal => bay.flex_row().items_start(),
        };
        for unit in self.units {
            bay = match self.orientation {
                RackOrientation::Vertical => bay.child(unit),
                RackOrientation::Horizontal => bay.child(div().flex_1().min_w_0().child(unit)),
            };
        }
        bay
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// Rotary Dial & Vertical Fader Custom Paint Elements (`#![forbid(unsafe_code)]`)
// ──────────────────────────────────────────────────────────────────────────────

struct RotaryDialPaintElement {
    bounds_out: Rc<Cell<Option<Bounds<Pixels>>>>,
    occupied: bool,
    norm: f64,
    center_detent: bool,
    accent: Rgba,
    cap_bg: Rgba,
    cap_border: Rgba,
    unlit_led: Rgba,
    pointer_fg: Rgba,
    pickup_color: Rgba,
    hardware_cue: CreoSliderHardwareCue,
}

impl Element for RotaryDialPaintElement {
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
        let w = f32::from(bounds.size.width);
        let h = f32::from(bounds.size.height);
        if !w.is_finite() || !h.is_finite() || w <= 4.0 || h <= 4.0 {
            return;
        }
        let cx = f32::from(bounds.left()) + w * 0.5;
        let cy = f32::from(bounds.top()) + h * 0.5;
        let radius = w.min(h) * 0.5;
        let ring_r = (radius - 2.5).max(4.0);
        let cap_r = (radius - 6.0).max(3.0);

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            // 13-LED perimeter arc (`-135°` to `+135°`, 12 o'clock = `0°`)
            const LED_COUNT: usize = 13;
            let norm = (self.norm.clamp(0.0, 1.0)) as f32;
            let pickup_waiting = matches!(
                self.hardware_cue,
                CreoSliderHardwareCue::Pickup { armed: false, .. }
            );
            let intensity = if pickup_waiting { 0.52 } else { 1.0 };

            for i in 0..LED_COUNT {
                let t = (i as f32) / ((LED_COUNT - 1) as f32);
                let angle_deg = -135.0 + t * 270.0;
                let rad = angle_deg.to_radians();
                let lx = cx + ring_r * rad.sin();
                let ly = cy - ring_r * rad.cos();

                let lit = if !self.occupied {
                    false
                } else if self.center_detent {
                    let lo = norm.min(0.5);
                    let hi = norm.max(0.5);
                    (t >= lo - 0.02 && t <= hi + 0.02) || (i == LED_COUNT / 2)
                } else {
                    t <= norm + 0.02 && (norm > 0.005 || i == 0)
                };

                let dot_sz = if i == LED_COUNT / 2 && self.center_detent {
                    3.0
                } else {
                    2.4
                };
                let color = if lit {
                    self.accent.alpha(self.accent.a * intensity)
                } else {
                    self.unlit_led
                };
                let mut quad = fill(
                    Bounds::new(
                        point(px(lx - dot_sz * 0.5), px(ly - dot_sz * 0.5)),
                        size(px(dot_sz), px(dot_sz)),
                    ),
                    color,
                );
                quad.corner_radii = gpui::Corners::all(px(dot_sz * 0.5));
                window.paint_quad(quad);
            }

            // Soft-takeover Pickup physical ghost dot on perimeter ring
            if self.occupied
                && let CreoSliderHardwareCue::Pickup {
                    armed: false,
                    physical_norm: Some(phys),
                } = self.hardware_cue
                && phys.is_finite()
            {
                let pt = (phys.clamp(0.0, 1.0)) as f32;
                let rad = (-135.0 + pt * 270.0).to_radians();
                let gx = cx + ring_r * rad.sin();
                let gy = cy - ring_r * rad.cos();
                let mut ghost = fill(
                    Bounds::new(point(px(gx - 2.0), px(gy - 2.0)), size(px(4.0), px(4.0))),
                    self.pickup_color,
                );
                ghost.corner_radii = gpui::Corners::all(px(2.0));
                window.paint_quad(ghost);
            }

            // Circular rotary encoder cap
            let cap_d = cap_r * 2.0;
            let mut rim_quad = fill(
                Bounds::new(
                    point(px(cx - cap_r), px(cy - cap_r)),
                    size(px(cap_d), px(cap_d)),
                ),
                self.cap_border,
            );
            rim_quad.corner_radii = gpui::Corners::all(px(cap_r));
            window.paint_quad(rim_quad);

            let inner_r = (cap_r - 1.2).max(2.0);
            let inner_d = inner_r * 2.0;
            let mut body_quad = fill(
                Bounds::new(
                    point(px(cx - inner_r), px(cy - inner_r)),
                    size(px(inner_d), px(inner_d)),
                ),
                self.cap_bg,
            );
            body_quad.corner_radii = gpui::Corners::all(px(inner_r));
            window.paint_quad(body_quad);

            // Pointer indicator dots along radial needle from center toward rim
            if self.occupied {
                let rad = (-135.0 + norm * 270.0).to_radians();
                for step in [0.38_f32, 0.58_f32, 0.78_f32] {
                    let pr = inner_r * step;
                    let px_x = cx + pr * rad.sin();
                    let px_y = cy - pr * rad.cos();
                    let d = if step > 0.7 { 2.6 } else { 2.1 };
                    let mut tip = fill(
                        Bounds::new(
                            point(px(px_x - d * 0.5), px(px_y - d * 0.5)),
                            size(px(d), px(d)),
                        ),
                        self.pointer_fg,
                    );
                    tip.corner_radii = gpui::Corners::all(px(d * 0.5));
                    window.paint_quad(tip);
                }
            }
        });
    }
}

struct VerticalFaderPaintElement {
    bounds_out: Rc<Cell<Option<Bounds<Pixels>>>>,
    occupied: bool,
    norm: f64,
    track_bg: Rgba,
    fill_color: Rgba,
    cap_bg: Rgba,
    cap_line: Rgba,
}

impl Element for VerticalFaderPaintElement {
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
        let w = f32::from(bounds.size.width);
        let h = f32::from(bounds.size.height);
        if !w.is_finite() || !h.is_finite() || w <= 2.0 || h <= 8.0 {
            return;
        }
        let cx = f32::from(bounds.left()) + w * 0.5;
        let top = f32::from(bounds.top());
        let pad = 5.0_f32.min(h * 0.2);
        let travel = (h - pad * 2.0).max(2.0);
        let slot_w = 4.0_f32.min(w);

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            // Center fader groove
            let mut groove = fill(
                Bounds::new(
                    point(px(cx - slot_w * 0.5), px(top + pad)),
                    size(px(slot_w), px(travel)),
                ),
                self.track_bg,
            );
            groove.corner_radii = gpui::Corners::all(px(slot_w * 0.5));
            window.paint_quad(groove);

            if !self.occupied {
                return;
            }

            let norm = (self.norm.clamp(0.0, 1.0)) as f32;
            let fill_h = (travel * norm).max(0.0);
            let thumb_y = top + pad + (travel - fill_h);

            if fill_h > 0.5 {
                let mut lit = fill(
                    Bounds::new(
                        point(px(cx - slot_w * 0.5), px(thumb_y)),
                        size(px(slot_w), px(fill_h)),
                    ),
                    self.fill_color,
                );
                lit.corner_radii = gpui::Corners::all(px(slot_w * 0.5));
                window.paint_quad(lit);
            }

            // Hardware fader cap
            let cap_w = (w - 4.0).clamp(10.0, 22.0);
            let cap_h = 8.0_f32;
            let mut cap = fill(
                Bounds::new(
                    point(px(cx - cap_w * 0.5), px(thumb_y - cap_h * 0.5)),
                    size(px(cap_w), px(cap_h)),
                ),
                self.cap_bg,
            );
            cap.corner_radii = gpui::Corners::all(px(2.0));
            window.paint_quad(cap);

            window.paint_quad(fill(
                Bounds::new(
                    point(px(cx - (cap_w - 4.0) * 0.5), px(thumb_y - 0.75)),
                    size(px((cap_w - 4.0).max(2.0)), px(1.5)),
                ),
                self.cap_line,
            ));
        });
    }
}

struct PadPressurePaintElement {
    id: ElementId,
    slot: u8,
    bounds_out: Rc<Cell<Option<Bounds<Pixels>>>>,
    mouse_pressed_out: Rc<Cell<Option<Rc<Cell<bool>>>>>,
    occupied: bool,
    touch: f32,
    fill_color: Rgba,
    crest_color: Rgba,
    on_touch: Option<InspectKnobHandler>,
}

impl Element for PadPressurePaintElement {
    type RequestLayoutState = ();
    type PrepaintState = Rc<Cell<bool>>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        self.bounds_out.set(Some(bounds));
        let mouse_pressed = if let Some(gid) = id {
            window.with_element_state::<Rc<Cell<bool>>, _>(gid, |prev, _win| {
                let cell = prev.unwrap_or_else(|| Rc::new(Cell::new(false)));
                (Rc::clone(&cell), cell)
            })
        } else {
            Rc::new(Cell::new(false))
        };
        self.mouse_pressed_out.set(Some(Rc::clone(&mouse_pressed)));
        mouse_pressed
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let w = f32::from(bounds.size.width);
        let h = f32::from(bounds.size.height);
        let touch = if self.touch.is_finite() {
            self.touch.clamp(0.0, 1.0)
        } else {
            0.0
        };

        if self.occupied && touch > 0.005 && w.is_finite() && h.is_finite() && w > 2.0 && h > 2.0 {
            let fill_h = (h * touch).clamp(1.5, h);
            let fill_top = f32::from(bounds.top()) + (h - fill_h);
            let left = f32::from(bounds.left());
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                window.paint_quad(fill(
                    Bounds::new(point(px(left), px(fill_top)), size(px(w), px(fill_h))),
                    self.fill_color,
                ));
                let crest_h = 1.5_f32.min(fill_h);
                window.paint_quad(fill(
                    Bounds::new(point(px(left), px(fill_top)), size(px(w), px(crest_h))),
                    self.crest_color,
                ));
            });
        }

        if self.occupied
            && let Some(cb) = self.on_touch.clone()
        {
            let slot = self.slot;
            let pressed_move = Rc::clone(prepaint);
            let pressed_up = Rc::clone(prepaint);
            let cb_move = Rc::clone(&cb);
            let b_top = f32::from(bounds.top());
            let b_h = f32::from(bounds.size.height);
            window.on_mouse_event(move |ev: &MouseMoveEvent, phase, win, cx| {
                if phase == DispatchPhase::Bubble && pressed_move.get() {
                    if ev.pressed_button == Some(MouseButton::Left) {
                        let next_touch = rack_norm_from_mouse_y(
                            f32::from(ev.position.y),
                            b_top,
                            b_h,
                            2.0,
                            false,
                            None,
                        )
                        .max(0.05);
                        cb_move(&(slot, next_touch), win, cx);
                    } else if !ev.dragging() {
                        pressed_move.set(false);
                        cb_move(&(slot, 0.0), win, cx);
                    }
                }
            });
            window.on_mouse_event(move |ev: &MouseUpEvent, phase, win, cx| {
                if phase == DispatchPhase::Bubble
                    && ev.button == MouseButton::Left
                    && pressed_up.replace(false)
                {
                    cb(&(slot, 0.0), win, cx);
                }
            });
        }
    }
}

/// Pure geometry for a ROTO capsule's top `2.5px` accent value bar (`(start_px, width_px)` relative to `0..width_px`).
///
/// - `center_detent == false`: unipolar `0.0 -> width_px * norm`.
/// - `center_detent == true`: bipolar expanding left/right from center `width_px * 0.5`.
#[must_use]
pub(crate) fn value_bar_span_px(width_px: f32, norm: f64, center_detent: bool) -> (f32, f32) {
    if !width_px.is_finite() || width_px <= 0.0 || !norm.is_finite() {
        return (0.0, 0.0);
    }
    let t = norm.clamp(0.0, 1.0) as f32;
    if center_detent {
        let mid = width_px * 0.5;
        let pos = width_px * t;
        if (t - 0.5).abs() <= 0.005 {
            return (mid, 0.0);
        }
        if pos < mid {
            let span = (mid - pos).max(1.5).min(mid);
            (mid - span, span)
        } else {
            let span = (pos - mid).max(1.5).min(width_px - mid);
            (mid, span)
        }
    } else {
        let fill_w = (width_px * t).clamp(0.0, width_px);
        (0.0, if fill_w > 0.5 { fill_w } else { 0.0 })
    }
}

struct ValueBarPaintElement {
    occupied: bool,
    value_bar_linked: bool,
    center_detent: bool,
    norm: f64,
    accent: Rgba,
    track_bg: Rgba,
}

impl Element for ValueBarPaintElement {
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
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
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
        let w = f32::from(bounds.size.width);
        let h = f32::from(bounds.size.height);
        if !w.is_finite() || !h.is_finite() || w <= 1.0 || h <= 0.5 {
            return;
        }
        let left = f32::from(bounds.left());
        let top = f32::from(bounds.top());

        let pill_radii = gpui::Corners::all(px(h * 0.5));
        let paint_pill = |window: &mut Window, rect: Bounds<Pixels>, color: Rgba| {
            let mut quad = fill(rect, color);
            quad.corner_radii = pill_radii;
            window.paint_quad(quad);
        };

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if !self.occupied {
                paint_pill(window, bounds, self.track_bg);
                return;
            }
            if !self.value_bar_linked {
                paint_pill(window, bounds, self.accent);
                return;
            }

            // Track background (tinted subtly with the slot's accent)
            paint_pill(window, bounds, self.track_bg);
            paint_pill(window, bounds, self.accent.alpha(0.18));

            if self.center_detent {
                // Subtle center 50% reference tick
                let cx = left + w * 0.5 - 0.5;
                window.paint_quad(fill(
                    Bounds::new(point(px(cx), px(top)), size(px(1.0), px(h))),
                    self.accent.alpha(0.5),
                ));
            }

            let (start_x, span_w) = value_bar_span_px(w, self.norm, self.center_detent);
            if span_w > 0.0 {
                paint_pill(
                    window,
                    Bounds::new(point(px(left + start_x), px(top)), size(px(span_w), px(h))),
                    self.accent,
                );
            }
        });
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// Purpose ①: `InspectRack` (`TuneRack`) — ROTO Rack ⇄ LPD8 Rack Isomorphic 8-Slot Deck
// ──────────────────────────────────────────────────────────────────────────────

/// Physical hardware skin of an [`InspectRack`] sharing the exact same 8-slot Deck data model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectRackVariant {
    /// Melbourne Instruments ROTO-CONTROL: 8 capsules of `[Mini LCD + Motorized Knob + RGB Push-Button]`.
    #[default]
    Roto,
    /// AKAI LPD8 mk2: `[Left: 2×4 RGB Pads] + [Right: 2×4 Q-Link Knobs + External LCD HUD]`.
    Lpd8,
}

impl InspectRackVariant {
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Roto => Self::Lpd8,
            Self::Lpd8 => Self::Roto,
        }
    }

    #[must_use]
    pub const fn default_title(self) -> &'static str {
        match self {
            Self::Roto => "ROTO-CONTROL",
            Self::Lpd8 => "AKAI LPD8",
        }
    }
}

/// Container width below which [`InspectRackColumns::Auto`] switches to [`InspectRackColumns::Grid4x2`].
pub const INSPECT_RACK_AUTO_NARROW_MAX_PX: f32 = 268.0;

/// Container width at or above which [`InspectRackColumns::Auto`] switches to [`InspectRackColumns::Row1x8`]
/// (fits widened VP R-Peek drawers `520..=560px` as well as wide / bottom Peeks).
pub const INSPECT_RACK_AUTO_WIDE_MIN_PX: f32 = 520.0;

/// Concentric inner corner radius (`>= 0`) for a child flush inside an `outer_radius_px` box with `border_px` stroke.
/// Prevents `~1.9px` rectangular corner protrusion because GPUI `overflow_hidden()` clips only to axis-aligned bounds.
#[must_use]
pub(crate) const fn concentric_inner_radius_px(outer_radius_px: f32, border_px: f32) -> f32 {
    let r = outer_radius_px - border_px;
    if r > 0.0 { r } else { 0.0 }
}

/// Column geometry for [`InspectRackVariant::Roto`] and [`RotoKnobDeck`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectRackColumns {
    /// Automatically adapts to the actual container width:
    /// `< 268px` → [`Self::Grid4x2`], `268..520px` → [`Self::Grid2x4`], `>= 520px` → [`Self::Row1x8`].
    #[default]
    Auto,
    /// `4 rows × 2 columns` (extra-large touchable knobs for ultra-narrow vertical panels `< 268px`).
    Grid4x2,
    /// `2 rows × 4 columns` (compact fit for `320..519px` vertical R-Peek).
    Grid2x4,
    /// `1 row × 8 columns` (matches physical ROTO-CONTROL 1:1 in `>= 520px` wide R-Peeks / bottom Peeks and aligns 1:1 above [`RotoPadStrip`]).
    Row1x8,
}

impl InspectRackColumns {
    /// Resolve [`Self::Auto`] into a concrete `Grid4x2`, `Grid2x4`, or `Row1x8` bucket for `width_px`.
    #[must_use]
    pub fn resolve_for_width(self, width_px: f32) -> Self {
        match self {
            Self::Auto => {
                if !width_px.is_finite() || width_px <= 0.0 {
                    Self::Grid2x4
                } else if width_px < INSPECT_RACK_AUTO_NARROW_MAX_PX {
                    Self::Grid4x2
                } else if width_px < INSPECT_RACK_AUTO_WIDE_MIN_PX {
                    Self::Grid2x4
                } else {
                    Self::Row1x8
                }
            }
            concrete => concrete,
        }
    }
}

/// Illumination state of a lower [`RotoPadStrip`] RGB state button (`mem_1CiPvesGWoxA8a36wbaYPp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PadLedState {
    #[default]
    Off,
    /// Occupied inactive page / tab (subtle accent LED bar & readable ground label).
    Dim,
    /// Currently active page / tab (full accent LED bar & figure-emphasized surface).
    Lit,
    /// Inactive page / tab containing modified values or attention state.
    Alert,
}

/// Single slot (`1..=8`) in [`RotoPadStrip`] (LOWER 1-row state button + tab strip).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RotoPadSlotSpec {
    pub slot: u8,
    pub occupied: bool,
    /// UI display label (supports full UTF-8 / Japanese or English Title Case, e.g. `"Lane"`).
    pub label: SharedString,
    /// 12-char ASCII hardware LCD label (e.g. `"LANE"`).
    pub lcd_label: SharedString,
    pub accent: Rgb,
    pub led_state: PadLedState,
    pub active: bool,
}

impl RotoPadSlotSpec {
    #[must_use]
    pub fn empty(slot: u8) -> Self {
        Self {
            slot: slot.clamp(1, 8),
            occupied: false,
            label: SharedString::from(""),
            lcd_label: SharedString::from(""),
            accent: tokens::COLOR_TEXT_TERTIARY,
            led_state: PadLedState::Off,
            active: false,
        }
    }

    #[must_use]
    pub fn occupied(
        slot: u8,
        label: impl Into<SharedString>,
        lcd_label: impl AsRef<str>,
        accent: Rgb,
        led_state: PadLedState,
        active: bool,
    ) -> Self {
        let short = normalize_short_ascii_12(lcd_label.as_ref())
            .unwrap_or_else(|| format!("PAD {}", slot.clamp(1, 8)));
        Self {
            slot: slot.clamp(1, 8),
            occupied: true,
            label: label.into(),
            lcd_label: SharedString::from(short),
            accent,
            led_state,
            active,
        }
    }
}

#[derive(Default)]
struct RackAutoColumnsCache(std::collections::HashMap<ElementId, InspectRackColumns>);
impl gpui::Global for RackAutoColumnsCache {}

/// Zero-visual-footprint width probe storing the container's measured logical width bucket in a GPUI
/// global cache and triggering a single `window.refresh()` only when [`InspectRackColumns::Auto`] crosses a bucket.
struct RackAutoColumnsProbeElement {
    id: ElementId,
    chosen_bucket: InspectRackColumns,
}

impl Element for RackAutoColumnsProbeElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        style.size.height = px(0.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let measured_w = f32::from(bounds.size.width);
        if measured_w.is_finite() && measured_w > 1.0 {
            let next_bucket = InspectRackColumns::Auto.resolve_for_width(measured_w);
            if next_bucket != self.chosen_bucket {
                cx.default_global::<RackAutoColumnsCache>()
                    .0
                    .insert(self.id.clone(), next_bucket);
                window.refresh();
            }
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }
}

fn resolve_responsive_columns(
    id: &ElementId,
    requested: InspectRackColumns,
    cx: &App,
) -> (InspectRackColumns, Option<RackAutoColumnsProbeElement>) {
    if requested != InspectRackColumns::Auto {
        return (requested, None);
    }
    let probe_id: ElementId = (id.clone(), SharedString::from("auto-cols-probe")).into();
    let current = cx
        .try_global::<RackAutoColumnsCache>()
        .and_then(|c| c.0.get(&probe_id).copied())
        .unwrap_or(InspectRackColumns::Grid2x4);
    let probe = RackAutoColumnsProbeElement {
        id: probe_id,
        chosen_bucket: current,
    };
    (current, Some(probe))
}

/// Pad numbering order for [`InspectRackVariant::Lpd8`]'s `2×4` RGB pad bank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lpd8PadOrder {
    /// Top row `#1..#4`, bottom row `#5..#8` (VP sidebar pin reading order).
    #[default]
    LogicalTop1To4,
    /// Top row `PAD 5..8`, bottom row `PAD 1..4` (physical AKAI LPD8 mk2 silk-screen order).
    HardwareTop5To8,
}

/// Return 0-based slot indices (`0..8`) for top and bottom rows of the LPD8 `2×4` RGB pad bank.
#[must_use]
pub const fn lpd8_pad_grid_indices(order: Lpd8PadOrder) -> [[usize; 4]; 2] {
    match order {
        Lpd8PadOrder::LogicalTop1To4 => [[0, 1, 2, 3], [4, 5, 6, 7]],
        Lpd8PadOrder::HardwareTop5To8 => [[4, 5, 6, 7], [0, 1, 2, 3]],
    }
}

/// Single slot (`1..=8`) shared isomorphically between `ROTO Rack` and `LPD8 Rack`.
#[derive(Debug, Clone, PartialEq)]
pub struct InspectSlotSpec {
    pub slot: u8,
    pub occupied: bool,
    pub lcd_label: SharedString,
    pub lcd_value: SharedString,
    pub norm: f64,
    pub initial_norm: Option<f64>,
    pub center_detent: bool,
    pub steps: Option<u8>,
    pub accent: Rgb,
    pub modified: bool,
    pub button_active: bool,
    pub button_label: Option<SharedString>,
    /// Continuous pad touch / aftertouch pressure (`0.0..=1.0`, `0.0` when released).
    pub pad_touch: f32,
    /// `true` while a finger or mouse is actively pressing the pad (even at low pressure).
    pub touch_active: bool,
    /// When `true`, links the ROTO Mini OLED top accent bar width to `norm` (`0.0..=1.0`, bipolar when `center_detent == true`).
    pub value_bar_linked: bool,
    /// Causal highlight ring when this slot (or its corresponding control strip below) is hovered or actively operated.
    pub highlighted: bool,
    pub hardware_cue: CreoSliderHardwareCue,
}

impl InspectSlotSpec {
    #[must_use]
    pub fn empty(slot: u8) -> Self {
        Self {
            slot: slot.clamp(1, 8),
            occupied: false,
            lcd_label: SharedString::from(""),
            lcd_value: SharedString::from(""),
            norm: 0.0,
            initial_norm: None,
            center_detent: false,
            steps: None,
            accent: tokens::COLOR_TEXT_TERTIARY,
            modified: false,
            button_active: false,
            button_label: None,
            pad_touch: 0.0,
            touch_active: false,
            value_bar_linked: false,
            highlighted: false,
            hardware_cue: CreoSliderHardwareCue::None,
        }
    }

    #[must_use]
    pub fn occupied(
        slot: u8,
        lcd_label: impl AsRef<str>,
        lcd_value: impl Into<SharedString>,
        norm: f64,
    ) -> Self {
        let short = normalize_short_ascii_12(lcd_label.as_ref())
            .unwrap_or_else(|| format!("SLOT {}", slot.clamp(1, 8)));
        Self {
            slot: slot.clamp(1, 8),
            occupied: true,
            lcd_label: SharedString::from(short),
            lcd_value: lcd_value.into(),
            norm: if norm.is_finite() {
                norm.clamp(0.0, 1.0)
            } else {
                0.0
            },
            initial_norm: None,
            center_detent: false,
            steps: None,
            accent: tokens::COLOR_BRAND_PRIMARY,
            modified: false,
            button_active: false,
            button_label: None,
            pad_touch: 0.0,
            touch_active: false,
            value_bar_linked: false,
            highlighted: false,
            hardware_cue: CreoSliderHardwareCue::None,
        }
    }

    #[must_use]
    pub const fn accent(mut self, accent: Rgb) -> Self {
        self.accent = accent;
        self
    }

    #[must_use]
    pub fn initial_norm(mut self, initial: Option<f64>) -> Self {
        self.initial_norm = initial.filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0));
        self
    }

    #[must_use]
    pub const fn center_detent(mut self, center_detent: bool) -> Self {
        self.center_detent = center_detent;
        self
    }

    #[must_use]
    pub const fn steps(mut self, steps: Option<u8>) -> Self {
        self.steps = steps;
        self
    }

    #[must_use]
    pub const fn modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }

    #[must_use]
    pub const fn button_active(mut self, active: bool) -> Self {
        self.button_active = active;
        self
    }

    #[must_use]
    pub fn button_label(mut self, label: impl Into<SharedString>) -> Self {
        let s: SharedString = label.into();
        self.button_label = (!s.is_empty()).then_some(s);
        self
    }

    /// Set continuous touch / pressure (`0.0..=1.0`, non-finite values sanitize to `0.0`).
    #[must_use]
    pub fn pad_touch(mut self, touch: f32) -> Self {
        self.pad_touch = if touch.is_finite() {
            touch.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }

    /// Mark whether a finger or mouse is currently pressing the pad.
    #[must_use]
    pub const fn touch_active(mut self, active: bool) -> Self {
        self.touch_active = active;
        self
    }

    /// Link the ROTO capsule top accent bar width to `norm` (`0.0..=1.0`, bipolar on `center_detent`).
    #[must_use]
    pub const fn value_bar_linked(mut self, linked: bool) -> Self {
        self.value_bar_linked = linked;
        self
    }

    /// Highlight this slot when hovered or actively driven by physical/virtual controls.
    #[must_use]
    pub const fn highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
        self
    }

    #[must_use]
    pub const fn hardware_cue(mut self, cue: CreoSliderHardwareCue) -> Self {
        self.hardware_cue = cue;
        self
    }
}

type InspectKnobHandler = Rc<dyn Fn(&(u8, f64), &mut Window, &mut App) + 'static>;
type InspectButtonHandler = Rc<dyn Fn(&u8, &mut Window, &mut App) + 'static>;
type InspectHoverHandler = Rc<dyn Fn(&(u8, bool), &mut Window, &mut App) + 'static>;

/// 8-slot immediate micro-tuning rack (`ROTO Rack` ⇄ `LPD8 Rack`), sharing 100% isomorphic
/// `[Knob + RGB Button/Pad + 12-char Mini LCD + Accent Color]` slots.
///
/// Exported as [`InspectRack`] (VP canonical term) and aliased as [`TuneRack`] for music/DAW hosts.
#[derive(IntoElement)]
pub struct InspectRack {
    id: ElementId,
    variant: InspectRackVariant,
    columns: InspectRackColumns,
    pad_order: Lpd8PadOrder,
    title: Option<SharedString>,
    role_label: Option<SharedString>,
    link_state: RackLinkState,
    bank_index: usize,
    bank_count: usize,
    folded: bool,
    settings_open: bool,
    settings_panel: Option<AnyElement>,
    live_toggle: Option<(bool, FoldToggleHandler)>,
    slots: [InspectSlotSpec; CREO_RACK_SLOT_COUNT],
    on_knob_change: Option<InspectKnobHandler>,
    on_slot_button: Option<InspectButtonHandler>,
    on_slot_touch: Option<InspectKnobHandler>,
    on_slot_hover: Option<InspectHoverHandler>,
    on_step_bank: Option<BankStepHandler>,
    on_toggle_settings: Option<FoldToggleHandler>,
    on_toggle_fold: Option<FoldToggleHandler>,
    on_switch_variant: Option<VariantSwitchHandler>,
}

/// Domain alias for music/audio hosts (`TuneRack === InspectRack`).
pub type TuneRack = InspectRack;
/// Domain alias for [`InspectRackVariant`].
pub type TuneRackVariant = InspectRackVariant;
/// Domain alias for [`InspectSlotSpec`].
pub type TuneSlotSpec = InspectSlotSpec;

impl InspectRack {
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        variant: InspectRackVariant,
        slots: impl IntoIterator<Item = InspectSlotSpec>,
    ) -> Self {
        let mut arr = std::array::from_fn(|i| InspectSlotSpec::empty((i + 1) as u8));
        for (idx, mut spec) in slots.into_iter().take(CREO_RACK_SLOT_COUNT).enumerate() {
            spec.slot = (idx + 1) as u8;
            arr[idx] = spec;
        }
        Self {
            id: id.into(),
            variant,
            columns: InspectRackColumns::Grid2x4,
            pad_order: Lpd8PadOrder::LogicalTop1To4,
            title: None,
            role_label: Some(SharedString::from("INSPECT")),
            link_state: RackLinkState::Virtual,
            bank_index: 0,
            bank_count: 1,
            folded: false,
            settings_open: false,
            settings_panel: None,
            live_toggle: None,
            slots: arr,
            on_knob_change: None,
            on_slot_button: None,
            on_slot_touch: None,
            on_slot_hover: None,
            on_step_bank: None,
            on_toggle_settings: None,
            on_toggle_fold: None,
            on_switch_variant: None,
        }
    }

    #[must_use]
    pub fn roto(
        id: impl Into<ElementId>,
        slots: impl IntoIterator<Item = InspectSlotSpec>,
    ) -> Self {
        Self::new(id, InspectRackVariant::Roto, slots)
    }

    #[must_use]
    pub fn lpd8(
        id: impl Into<ElementId>,
        slots: impl IntoIterator<Item = InspectSlotSpec>,
    ) -> Self {
        Self::new(id, InspectRackVariant::Lpd8, slots)
    }

    #[must_use]
    pub const fn columns(mut self, columns: InspectRackColumns) -> Self {
        self.columns = columns;
        self
    }

    #[must_use]
    pub const fn pad_order(mut self, order: Lpd8PadOrder) -> Self {
        self.pad_order = order;
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        let s: SharedString = title.into();
        if !s.is_empty() {
            self.title = Some(s);
        }
        self
    }

    /// Set the domain role tag on the `1U Faceplate` (defaults to `"INSPECT"`; pass `""` to hide).
    #[must_use]
    pub fn role_label(mut self, role: impl Into<SharedString>) -> Self {
        let s: SharedString = role.into();
        self.role_label = (!s.is_empty()).then_some(s);
        self
    }

    #[must_use]
    pub fn link_state(mut self, state: RackLinkState) -> Self {
        self.link_state = state;
        self
    }

    #[must_use]
    pub fn bank(mut self, bank_index: usize, bank_count: usize) -> Self {
        self.bank_index = bank_index;
        self.bank_count = bank_count.max(1);
        self
    }

    #[must_use]
    pub const fn folded(mut self, folded: bool) -> Self {
        self.folded = folded;
        self
    }

    /// Control whether the rack's inline settings panel (`⚙`: LNX / Deck config) is expanded.
    #[must_use]
    pub const fn settings_open(mut self, open: bool) -> Self {
        self.settings_open = open;
        self
    }

    /// Optional inline settings panel rendered inside the rack frame when [`InspectRack::settings_open`] is `true`.
    #[must_use]
    pub fn settings_panel(mut self, panel: impl IntoElement) -> Self {
        self.settings_panel = Some(panel.into_any_element());
        self
    }

    /// Mount an interactive `[● Live / ○ Standby]` One-Tap Live Sync toggle on the rack's `1U Faceplate`.
    #[must_use]
    pub fn live_toggle(
        mut self,
        is_live: bool,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.live_toggle = Some((is_live, Rc::new(handler)));
        self
    }

    #[must_use]
    pub fn on_knob_change(
        mut self,
        handler: impl Fn(&(u8, f64), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_knob_change = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_slot_button(
        mut self,
        handler: impl Fn(&u8, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_slot_button = Some(Rc::new(handler));
        self
    }

    /// Receive continuous pad touch / vertical pressure gestures (`&(slot, touch_norm)` in `0.0..=1.0`;
    /// `0.0` notifies pad release on mouse-up / mouse-up-out). Coexists cleanly with [`InspectRack::on_slot_button`].
    #[must_use]
    pub fn on_slot_touch(
        mut self,
        handler: impl Fn(&(u8, f64), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_slot_touch = Some(Rc::new(handler));
        self
    }

    /// Receive hover enter/leave notifications for occupied slots (`&(slot, hovered)`) to drive
    /// bidirectional causal highlighting between the rack and control strips below.
    #[must_use]
    pub fn on_slot_hover(
        mut self,
        handler: impl Fn(&(u8, bool), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_slot_hover = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_step_bank(mut self, handler: impl Fn(&i32, &mut Window, &mut App) + 'static) -> Self {
        self.on_step_bank = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_toggle_settings(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_settings = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_toggle_fold(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_fold = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_switch_variant(
        mut self,
        handler: impl Fn(&InspectRackVariant, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_switch_variant = Some(Rc::new(handler));
        self
    }
}

fn render_interactive_rotary_knob(
    id: ElementId,
    aria_label: SharedString,
    diameter_px: f32,
    occupied: bool,
    norm: f64,
    center_detent: bool,
    steps: Option<u8>,
    accent: Rgb,
    hardware_cue: CreoSliderHardwareCue,
    theme: &CreoTheme,
    on_change: Option<Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>>,
) -> impl IntoElement {
    let dial_bounds = Rc::new(Cell::new(None::<Bounds<Pixels>>));
    let mut box_el = div()
        .id(id)
        .role(Role::Slider)
        .aria_label(aria_label)
        .w(logical_px(diameter_px))
        .h(logical_px(diameter_px))
        .flex_shrink_0()
        .child(RotaryDialPaintElement {
            bounds_out: Rc::clone(&dial_bounds),
            occupied,
            norm,
            center_detent,
            accent: to_rgba(accent),
            cap_bg: to_rgba(theme.surface_bg_base),
            cap_border: to_rgba(theme.surface_border),
            unlit_led: to_rgba(theme.surface_border_subtle).alpha(0.55),
            pointer_fg: to_rgba(theme.text_primary),
            pickup_color: to_rgba(theme.semantic_warning),
            hardware_cue,
        });

    if occupied && let Some(cb) = on_change {
        let b_down = Rc::clone(&dial_bounds);
        let b_move = Rc::clone(&dial_bounds);
        let cb_move = Rc::clone(&cb);
        box_el = box_el
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |ev, win, cx| {
                cx.stop_propagation();
                if let Some(b) = b_down.get() {
                    let next = rack_norm_from_mouse_y(
                        f32::from(ev.position.y),
                        f32::from(b.top()),
                        f32::from(b.size.height),
                        3.0,
                        center_detent,
                        steps,
                    );
                    cb(next, win, cx);
                }
            })
            .on_mouse_move(move |ev, win, cx| {
                if ev.dragging()
                    && let Some(b) = b_move.get()
                {
                    let next = rack_norm_from_mouse_y(
                        f32::from(ev.position.y),
                        f32::from(b.top()),
                        f32::from(b.size.height),
                        3.0,
                        center_detent,
                        steps,
                    );
                    cb_move(next, win, cx);
                }
            });
    } else {
        box_el = box_el.cursor(CursorStyle::Arrow);
    }

    box_el
}

fn render_roto_slot_capsule(
    base_id: &ElementId,
    spec: &InspectSlotSpec,
    include_inline_button: bool,
    knob_diameter_px: f32,
    theme: &CreoTheme,
    mono: gpui::Font,
    on_knob: Option<InspectKnobHandler>,
    on_btn: Option<InspectButtonHandler>,
    on_hover: Option<InspectHoverHandler>,
) -> impl IntoElement {
    let slot = spec.slot;
    let accent_rgba = to_rgba(spec.accent);
    let hover_bg = to_rgba(theme.surface_bg_emphasis);
    let capsule_border = if spec.occupied && spec.highlighted {
        accent_rgba
    } else if spec.occupied && (spec.modified || spec.button_active) {
        accent_rgba.alpha(0.62)
    } else {
        to_rgba(theme.surface_border_subtle)
    };
    let capsule_bg = if spec.occupied && spec.highlighted {
        to_rgba(theme.surface_bg_emphasis).alpha(0.55)
    } else {
        to_rgba(theme.surface_surface)
    };

    // 1. Top: Mini OLED LCD (continuous value-linked accent top bar + 12-char ASCII label + value)
    let oled_bg = to_rgba(theme.surface_bg_subtle);
    let oled_label_fg =
        to_rgba(theme.text_secondary).alpha(if spec.occupied { 0.92 } else { 0.36 });
    let oled_val_fg = to_rgba(theme.text_primary).alpha(if spec.occupied { 1.0 } else { 0.28 });
    let lcd = div()
        .w_full()
        .rounded_t(logical_px(5.0))
        .overflow_hidden()
        .bg(oled_bg)
        .border_b_1()
        .border_color(to_rgba(theme.surface_border_subtle).alpha(0.5))
        .px(logical_px(4.5))
        .pt(logical_px(3.5))
        .pb(logical_px(2.5))
        .flex()
        .flex_col()
        .gap(logical_px(1.5))
        .child(
            div()
                .w_full()
                .h(logical_px(2.5))
                .rounded(logical_px(tokens::RADIUS_FULL))
                .overflow_hidden()
                .child(ValueBarPaintElement {
                    occupied: spec.occupied,
                    value_bar_linked: spec.value_bar_linked,
                    center_detent: spec.center_detent,
                    norm: spec.norm,
                    accent: accent_rgba,
                    track_bg: to_rgba(theme.surface_border_subtle),
                }),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(logical_px(1.0))
                .child(
                    div()
                        .font(mono.clone())
                        .text_size(logical_px(8.5))
                        .text_color(oled_label_fg)
                        .truncate()
                        .child(if spec.occupied {
                            spec.lcd_label.clone()
                        } else {
                            SharedString::from(format!("K{slot}"))
                        }),
                )
                .child(
                    div()
                        .font(mono.clone())
                        .text_size(logical_px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(oled_val_fg)
                        .truncate()
                        .child(if spec.occupied {
                            spec.lcd_value.clone()
                        } else {
                            SharedString::from("—")
                        }),
                ),
        );

    // 2. Middle: Motorized Rotary Knob
    let knob_cb: Option<Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>> =
        on_knob.map(|cb| -> Rc<dyn Fn(f64, &mut Window, &mut App) + 'static> {
            Rc::new(move |next_norm, win, cx| {
                cb(&(slot, next_norm), win, cx);
            })
        });
    let knob_el = render_interactive_rotary_knob(
        (
            base_id.clone(),
            SharedString::from(format!("roto-knob-{slot}")),
        )
            .into(),
        SharedString::from(format!("ROTO Knob {slot}: {}", spec.lcd_label)),
        knob_diameter_px,
        spec.occupied,
        spec.norm,
        spec.center_detent,
        spec.steps,
        spec.accent,
        spec.hardware_cue,
        theme,
        knob_cb,
    );

    let mut controls_col = div()
        .w_full()
        .px(logical_px(4.0))
        .py(logical_px(if include_inline_button { 4.0 } else { 6.0 }))
        .flex()
        .flex_col()
        .items_center()
        .gap(logical_px(4.0))
        .child(knob_el);

    if include_inline_button {
        // 3. Optional inline RGB Push-Button (used by legacy single-card `InspectRack`;
        //    2-Card `RotoKnobDeck` separates buttons/tabs into LOWER `RotoPadStrip`).
        let btn_bg = if !spec.occupied {
            to_rgba(theme.surface_bg_subtle).alpha(0.35)
        } else if spec.button_active {
            accent_rgba.alpha(0.88)
        } else {
            accent_rgba.alpha(0.16)
        };
        let btn_fg = if !spec.occupied {
            to_rgba(theme.text_tertiary).alpha(0.35)
        } else if spec.button_active {
            on_solid_fill(spec.accent)
        } else {
            to_rgba(theme.text_secondary)
        };
        let btn_border = if !spec.occupied {
            to_rgba(theme.surface_border_subtle).alpha(0.4)
        } else if spec.button_active {
            accent_rgba
        } else {
            accent_rgba.alpha(0.42)
        };
        let btn_caption = spec.button_label.clone().unwrap_or_else(|| {
            if !spec.occupied {
                SharedString::from("")
            } else {
                SharedString::from(format!("B{slot}"))
            }
        });

        let mut rgb_btn = div()
            .id((
                base_id.clone(),
                SharedString::from(format!("roto-btn-{slot}")),
            ))
            .role(Role::Button)
            .aria_label(SharedString::from(format!(
                "ROTO Button {slot}: {}",
                spec.lcd_label
            )))
            .w_full()
            .h(logical_px(17.0))
            .rounded(logical_px(3.5))
            .bg(btn_bg)
            .border_1()
            .border_color(btn_border)
            .flex()
            .items_center()
            .justify_center()
            .font(mono)
            .text_size(logical_px(8.5))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(btn_fg)
            .child(btn_caption);

        if spec.occupied
            && let Some(bcb) = on_btn
        {
            rgb_btn = rgb_btn
                .cursor_pointer()
                .when(!spec.button_active, move |d| {
                    d.hover(move |s| s.bg(hover_bg))
                })
                .on_click(move |_ev, win, cx| {
                    bcb(&slot, win, cx);
                });
        }
        controls_col = controls_col.child(rgb_btn);
    }

    let mut capsule = div()
        .id((
            base_id.clone(),
            SharedString::from(format!("roto-slot-{slot}")),
        ))
        .flex_1()
        .min_w_0()
        .rounded(logical_px(6.0))
        .bg(capsule_bg)
        .border_1()
        .border_color(capsule_border)
        .flex()
        .flex_col()
        .items_center()
        .child(lcd)
        .child(controls_col);

    if spec.occupied
        && let Some(hcb) = on_hover
    {
        capsule = capsule.on_hover(move |hovered, win, cx| {
            hcb(&(slot, *hovered), win, cx);
        });
    }

    capsule
}

fn render_lpd8_body(
    base_id: &ElementId,
    slots: &[InspectSlotSpec; CREO_RACK_SLOT_COUNT],
    pad_order: Lpd8PadOrder,
    theme: &CreoTheme,
    mono: gpui::Font,
    on_knob: Option<InspectKnobHandler>,
    on_btn: Option<InspectButtonHandler>,
    on_touch: Option<InspectKnobHandler>,
    on_hover: Option<InspectHoverHandler>,
) -> Div {
    let rows = lpd8_pad_grid_indices(pad_order);

    // Left: 2×4 Full-RGB Touch-Sensitive Backlit Pads
    let mut pad_grid = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(logical_px(4.0));
    for row_indices in rows {
        let mut pad_row = div().w_full().flex().items_center().gap(logical_px(4.0));
        for idx in row_indices {
            let spec = &slots[idx];
            let slot = spec.slot;
            let acc = to_rgba(spec.accent);
            let touch = if spec.pad_touch.is_finite() {
                spec.pad_touch.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let touch_on = spec.occupied && (spec.touch_active || touch > 0.005);

            let pad_bg = if !spec.occupied {
                to_rgba(theme.surface_bg_subtle).alpha(0.35)
            } else if spec.button_active {
                acc.alpha((0.78 + 0.16 * touch).clamp(0.0, 1.0))
            } else {
                acc.alpha((0.16 + 0.18 * touch).clamp(0.0, 1.0))
            };
            let pad_border = if !spec.occupied {
                to_rgba(theme.surface_border_subtle).alpha(0.45)
            } else if spec.button_active || spec.highlighted {
                acc
            } else if touch_on {
                acc.alpha((0.68 + 0.32 * touch).clamp(0.0, 1.0))
            } else {
                acc.alpha(0.52)
            };
            let pad_fg = if !spec.occupied {
                to_rgba(theme.text_tertiary).alpha(0.4)
            } else if spec.button_active {
                on_solid_fill(spec.accent)
            } else {
                to_rgba(theme.text_primary)
            };
            let gauge_fill = if spec.button_active {
                on_solid_fill(spec.accent).alpha(0.20)
            } else {
                acc.alpha((0.28 + 0.34 * touch).clamp(0.0, 1.0))
            };
            let gauge_crest = if spec.button_active {
                on_solid_fill(spec.accent).alpha(0.75)
            } else {
                acc.alpha(0.92)
            };

            let pad_bounds = Rc::new(Cell::new(None::<Bounds<Pixels>>));
            let mouse_pressed_cell = Rc::new(Cell::new(None::<Rc<Cell<bool>>>));
            let mut top_bar = div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(2.0))
                .child(
                    div()
                        .flex_shrink_0()
                        .font(mono.clone())
                        .text_size(logical_px(7.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(pad_fg.alpha(0.82))
                        .child(SharedString::from(format!("P{slot}"))),
                );
            if touch_on {
                let pct = (touch * 100.0).round() as u8;
                top_bar = top_bar.child(
                    div()
                        .font(mono.clone())
                        .text_size(logical_px(7.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pad_fg.alpha(0.95))
                        .truncate()
                        .child(SharedString::from(format!("{pct}%"))),
                );
            } else if spec.occupied
                && let Some(action_lbl) = &spec.button_label
            {
                top_bar = top_bar.child(
                    div()
                        .font(mono.clone())
                        .text_size(logical_px(7.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(pad_fg.alpha(if spec.button_active { 0.95 } else { 0.72 }))
                        .truncate()
                        .child(action_lbl.clone()),
                );
            }

            let mut pad = div()
                .id((
                    base_id.clone(),
                    SharedString::from(format!("lpd8-pad-{slot}")),
                ))
                .role(Role::Button)
                .aria_label(SharedString::from(format!(
                    "LPD8 Pad {slot}: {}",
                    spec.lcd_label
                )))
                .relative()
                .overflow_hidden()
                .flex_1()
                .min_w_0()
                .h(logical_px(44.0))
                .px(logical_px(2.5))
                .py(logical_px(3.0))
                .rounded(logical_px(5.0))
                .bg(pad_bg)
                .border_1()
                .border_color(pad_border)
                .flex()
                .flex_col()
                .justify_between()
                .child(
                    div()
                        .absolute()
                        .top(logical_px(0.0))
                        .left(logical_px(0.0))
                        .right(logical_px(0.0))
                        .bottom(logical_px(0.0))
                        .child(PadPressurePaintElement {
                            id: (
                                base_id.clone(),
                                SharedString::from(format!("lpd8-pad-gauge-{slot}")),
                            )
                                .into(),
                            slot,
                            bounds_out: Rc::clone(&pad_bounds),
                            mouse_pressed_out: Rc::clone(&mouse_pressed_cell),
                            occupied: spec.occupied,
                            touch,
                            fill_color: gauge_fill,
                            crest_color: gauge_crest,
                            on_touch: on_touch.clone(),
                        }),
                )
                .child(top_bar)
                .child(
                    div()
                        .font(mono.clone())
                        .text_size(logical_px(8.0))
                        .text_color(pad_fg)
                        .truncate()
                        .child(if spec.occupied {
                            spec.lcd_label.clone()
                        } else {
                            SharedString::from("—")
                        }),
                );

            if spec.occupied {
                let hover_pad = acc.alpha(if spec.button_active {
                    0.94
                } else {
                    (0.30 + 0.18 * touch).clamp(0.0, 1.0)
                });
                if on_btn.is_some() || on_touch.is_some() {
                    pad = pad.cursor_pointer().hover(move |s| s.bg(hover_pad));
                }
                if let Some(bcb) = on_btn.clone() {
                    pad = pad.on_click(move |_ev, win, cx| {
                        bcb(&slot, win, cx);
                    });
                }
                if let Some(tcb) = on_touch.clone() {
                    let b_down = Rc::clone(&pad_bounds);
                    let pressed_down = Rc::clone(&mouse_pressed_cell);
                    pad = pad.on_mouse_down(MouseButton::Left, move |ev, win, cx| {
                        if let Some(cell) = pressed_down.take() {
                            cell.set(true);
                            pressed_down.set(Some(cell));
                        }
                        let init_touch = if let Some(b) = b_down.get() {
                            rack_norm_from_mouse_y(
                                f32::from(ev.position.y),
                                f32::from(b.top()),
                                f32::from(b.size.height),
                                2.0,
                                false,
                                None,
                            )
                            .max(0.05)
                        } else {
                            0.5
                        };
                        tcb(&(slot, init_touch), win, cx);
                    });
                }
                if let Some(hcb) = on_hover.clone() {
                    pad = pad.on_hover(move |hovered, win, cx| {
                        hcb(&(slot, *hovered), win, cx);
                    });
                }
            }

            pad_row = pad_row.child(pad);
        }
        pad_grid = pad_grid.child(pad_row);
    }

    // Right: 2×4 Q-Link Knobs + External LCD HUD (`K1..K4` top, `K5..K8` bottom)
    let mut qlink_grid = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(logical_px(4.0));
    for row_indices in [[0_usize, 1, 2, 3], [4, 5, 6, 7]] {
        let mut q_row = div().w_full().flex().items_center().gap(logical_px(4.0));
        for idx in row_indices {
            let spec = &slots[idx];
            let slot = spec.slot;
            let knob_cb: Option<Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>> = on_knob
                .clone()
                .map(|cb| -> Rc<dyn Fn(f64, &mut Window, &mut App) + 'static> {
                    Rc::new(move |next_norm, win, cx| {
                        cb(&(slot, next_norm), win, cx);
                    })
                });
            let knob_el = render_interactive_rotary_knob(
                (
                    base_id.clone(),
                    SharedString::from(format!("lpd8-qlink-{slot}")),
                )
                    .into(),
                SharedString::from(format!("LPD8 Q-Link {slot}: {}", spec.lcd_label)),
                24.0,
                spec.occupied,
                spec.norm,
                spec.center_detent,
                spec.steps,
                spec.accent,
                spec.hardware_cue,
                theme,
                knob_cb,
            );

            let mut cell = div()
                .id((
                    base_id.clone(),
                    SharedString::from(format!("lpd8-qlink-cell-{slot}")),
                ))
                .flex_1()
                .min_w_0()
                .h(logical_px(46.0))
                .rounded(logical_px(5.0))
                .overflow_hidden()
                .bg(if spec.occupied && spec.highlighted {
                    to_rgba(theme.surface_bg_emphasis).alpha(0.55)
                } else {
                    to_rgba(theme.surface_surface)
                })
                .border_1()
                .border_color(if spec.occupied && spec.highlighted {
                    to_rgba(spec.accent)
                } else {
                    to_rgba(theme.surface_border_subtle).alpha(0.65)
                })
                .px(logical_px(3.5))
                .pt(logical_px(3.0))
                .pb(logical_px(2.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .w_full()
                        .h(logical_px(2.0))
                        .rounded(logical_px(tokens::RADIUS_FULL))
                        .overflow_hidden()
                        .child(ValueBarPaintElement {
                            occupied: spec.occupied,
                            value_bar_linked: spec.value_bar_linked,
                            center_detent: spec.center_detent,
                            norm: spec.norm,
                            accent: to_rgba(spec.accent),
                            track_bg: to_rgba(theme.surface_border_subtle),
                        }),
                )
                .child(knob_el)
                .child(
                    div()
                        .w_full()
                        .font(mono.clone())
                        .text_size(logical_px(8.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if spec.occupied {
                            to_rgba(theme.text_primary)
                        } else {
                            to_rgba(theme.text_tertiary).alpha(0.4)
                        })
                        .text_center()
                        .truncate()
                        .child(if spec.occupied {
                            if pad_order == Lpd8PadOrder::HardwareTop5To8 {
                                SharedString::from(format!("K{slot} {}", spec.lcd_value))
                            } else {
                                spec.lcd_value.clone()
                            }
                        } else {
                            SharedString::from(format!("K{slot}"))
                        }),
                );

            if spec.occupied
                && let Some(hcb) = on_hover.clone()
            {
                cell = cell.on_hover(move |hovered, win, cx| {
                    hcb(&(slot, *hovered), win, cx);
                });
            }

            q_row = q_row.child(cell);
        }
        qlink_grid = qlink_grid.child(q_row);
    }

    div()
        .w_full()
        .p(logical_px(6.0))
        .flex()
        .items_center()
        .gap(logical_px(6.0))
        .child(pad_grid)
        .child(qlink_grid)
}

impl RenderOnce for InspectRack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let mono = cx.resolve_creo_mono_font();

        let title = self
            .title
            .unwrap_or_else(|| SharedString::from(self.variant.default_title()));
        let activity_dots: Vec<Option<Rgb>> = if self.slots.iter().any(|s| s.occupied) {
            self.slots
                .iter()
                .map(|s| {
                    if s.occupied
                        && (s.modified || s.button_active || s.touch_active || s.pad_touch > 0.005)
                    {
                        Some(s.accent)
                    } else if s.occupied {
                        Some(Rgb::with_alpha(s.accent.r, s.accent.g, s.accent.b, 96))
                    } else {
                        None
                    }
                })
                .collect()
        } else {
            Vec::new()
        };

        let mut faceplate =
            RackFaceplate::new((self.id.clone(), SharedString::from("faceplate")), title)
                .icon(match self.variant {
                    InspectRackVariant::Roto => CreoIconName::Sliders,
                    InspectRackVariant::Lpd8 => CreoIconName::Devices,
                })
                .role_label(self.role_label)
                .link_state(self.link_state)
                .bank(self.bank_index, self.bank_count)
                .folded(self.folded)
                .settings_open(self.settings_open)
                .activity_dots(activity_dots);

        if let Some(step_cb) = self.on_step_bank {
            faceplate = faceplate.on_step_bank(move |d, win, cx| step_cb(d, win, cx));
        }
        if let Some((is_live, live_cb)) = self.live_toggle {
            faceplate = faceplate.live_toggle(is_live, move |next, win, cx| live_cb(next, win, cx));
        }
        if let Some(settings_cb) = self.on_toggle_settings {
            faceplate =
                faceplate.on_toggle_settings(move |open, win, cx| settings_cb(open, win, cx));
        }
        if let Some(fold_cb) = self.on_toggle_fold {
            faceplate = faceplate.on_toggle_fold(move |f, win, cx| fold_cb(f, win, cx));
        }
        if let Some(sw_cb) = self.on_switch_variant {
            let next_variant = self.variant.toggled();
            let switch_label = match self.variant {
                InspectRackVariant::Roto => "⇄ LPD8",
                InspectRackVariant::Lpd8 => "⇄ ROTO",
            };
            faceplate = faceplate.switch_action(switch_label, move |win, cx| {
                sw_cb(&next_variant, win, cx);
            });
        }

        let mut unit = apply_creo_ui_font(
            div()
                .id(self.id.clone())
                .w_full()
                .min_w_0()
                .rounded(logical_px(tokens::RADIUS_S))
                .overflow_hidden()
                .bg(to_rgba(theme.surface_bg_base))
                .border_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .flex()
                .flex_col()
                .child(faceplate),
            window,
            cx,
        );

        if self.settings_open
            && let Some(panel) = self.settings_panel
        {
            let inner_r = concentric_inner_radius_px(tokens::RADIUS_S, 1.0);
            unit = unit.child(
                div()
                    .w_full()
                    .bg(to_rgba(theme.surface_bg_subtle).alpha(0.65))
                    .when(self.folded, |d| d.rounded_b(logical_px(inner_r)))
                    .when(!self.folded, |d| {
                        d.border_b_1()
                            .border_color(to_rgba(theme.surface_border_subtle))
                    })
                    .child(panel),
            );
        }

        if self.folded {
            return unit;
        }

        let (resolved_cols, auto_probe) = resolve_responsive_columns(&self.id, self.columns, cx);
        if let Some(probe) = auto_probe {
            unit = unit.child(probe);
        }

        let body = match self.variant {
            InspectRackVariant::Roto => render_roto_slots_grid(
                &self.id,
                &self.slots,
                resolved_cols,
                true,
                &theme,
                mono,
                self.on_knob_change,
                self.on_slot_button,
                self.on_slot_hover,
            ),
            InspectRackVariant::Lpd8 => render_lpd8_body(
                &self.id,
                &self.slots,
                self.pad_order,
                &theme,
                mono,
                self.on_knob_change,
                self.on_slot_button,
                self.on_slot_touch,
                self.on_slot_hover,
            ),
        };

        unit = unit.child(body);
        unit
    }
}

#[allow(clippy::too_many_arguments)]
fn render_roto_slots_grid(
    base_id: &ElementId,
    slots: &[InspectSlotSpec; CREO_RACK_SLOT_COUNT],
    columns: InspectRackColumns,
    include_inline_button: bool,
    theme: &CreoTheme,
    mono: gpui::Font,
    on_knob: Option<InspectKnobHandler>,
    on_btn: Option<InspectButtonHandler>,
    on_hover: Option<InspectHoverHandler>,
) -> Div {
    match columns.resolve_for_width(328.0) {
        InspectRackColumns::Row1x8 => {
            let mut row = div()
                .w_full()
                .p(logical_px(6.0))
                .flex()
                .items_stretch()
                .gap(logical_px(5.0));
            for spec in slots {
                row = row.child(render_roto_slot_capsule(
                    base_id,
                    spec,
                    include_inline_button,
                    34.0,
                    theme,
                    mono.clone(),
                    on_knob.clone(),
                    on_btn.clone(),
                    on_hover.clone(),
                ));
            }
            row
        }
        InspectRackColumns::Grid4x2 => {
            let mut grid = div()
                .w_full()
                .p(logical_px(6.0))
                .flex()
                .flex_col()
                .gap(logical_px(5.0));
            for chunk in [&slots[0..2], &slots[2..4], &slots[4..6], &slots[6..8]] {
                let mut row = div().w_full().flex().items_stretch().gap(logical_px(5.0));
                for spec in chunk {
                    row = row.child(render_roto_slot_capsule(
                        base_id,
                        spec,
                        include_inline_button,
                        38.0,
                        theme,
                        mono.clone(),
                        on_knob.clone(),
                        on_btn.clone(),
                        on_hover.clone(),
                    ));
                }
                grid = grid.child(row);
            }
            grid
        }
        InspectRackColumns::Grid2x4 | InspectRackColumns::Auto => {
            let mut grid = div()
                .w_full()
                .p(logical_px(6.0))
                .flex()
                .flex_col()
                .gap(logical_px(5.0));
            for chunk in [&slots[0..4], &slots[4..8]] {
                let mut row = div().w_full().flex().items_stretch().gap(logical_px(5.0));
                for spec in chunk {
                    row = row.child(render_roto_slot_capsule(
                        base_id,
                        spec,
                        include_inline_button,
                        36.0,
                        theme,
                        mono.clone(),
                        on_knob.clone(),
                        on_btn.clone(),
                        on_hover.clone(),
                    ));
                }
                grid = grid.child(row);
            }
            grid
        }
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// GUI 2-Card Separation (`mem_1CiPvesGWoxA8a36wbaYPp` / `mem_1CiPynmu8UM5Tt1V8K589D`):
//   UPPER Card: `RotoKnobDeck` (1U Faceplate + responsive `4×2` / `2×4` / `1×8` Knob & Upper-LCD grid)
//   LOWER Card: `RotoPadStrip` (Always 1-row horizontal 8-slot state button / page tab strip + `◀/▶`)
// ──────────────────────────────────────────────────────────────────────────────

type PadPressEdgeHandler = Rc<dyn Fn(&(u8, bool), &mut Window, &mut App) + 'static>;

/// UPPER Card of the 2-Card ROTO Virtual Control Machine (`mem_1CiPynmu8UM5Tt1V8K589D`):
/// renders the `1U` [`RackFaceplate`] (`[● Live]` / `[⚙]` / `1U` fold) and 8 `[Upper LCD + Motorized Knob]`
/// capsules in a container-width-adaptive grid (`Auto`: `4×2` / `2×4` / `1×8`).
#[derive(IntoElement)]
pub struct RotoKnobDeck {
    id: ElementId,
    columns: InspectRackColumns,
    title: Option<SharedString>,
    role_label: Option<SharedString>,
    link_state: RackLinkState,
    bank_index: usize,
    bank_count: usize,
    folded: bool,
    settings_open: bool,
    settings_panel: Option<AnyElement>,
    live_toggle: Option<(bool, FoldToggleHandler)>,
    slots: [InspectSlotSpec; CREO_RACK_SLOT_COUNT],
    on_knob_change: Option<InspectKnobHandler>,
    on_slot_hover: Option<InspectHoverHandler>,
    on_step_bank: Option<BankStepHandler>,
    on_toggle_settings: Option<FoldToggleHandler>,
    on_toggle_fold: Option<FoldToggleHandler>,
    on_switch_variant: Option<VariantSwitchHandler>,
}

impl RotoKnobDeck {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, slots: impl IntoIterator<Item = InspectSlotSpec>) -> Self {
        let mut arr = std::array::from_fn(|i| InspectSlotSpec::empty((i + 1) as u8));
        for (idx, mut spec) in slots.into_iter().take(CREO_RACK_SLOT_COUNT).enumerate() {
            spec.slot = (idx + 1) as u8;
            arr[idx] = spec;
        }
        Self {
            id: id.into(),
            columns: InspectRackColumns::Auto,
            title: None,
            role_label: Some(SharedString::from("INSPECT")),
            link_state: RackLinkState::Virtual,
            bank_index: 0,
            bank_count: 1,
            folded: false,
            settings_open: false,
            settings_panel: None,
            live_toggle: None,
            slots: arr,
            on_knob_change: None,
            on_slot_hover: None,
            on_step_bank: None,
            on_toggle_settings: None,
            on_toggle_fold: None,
            on_switch_variant: None,
        }
    }

    #[must_use]
    pub const fn columns(mut self, columns: InspectRackColumns) -> Self {
        self.columns = columns;
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        let s: SharedString = title.into();
        if !s.is_empty() {
            self.title = Some(s);
        }
        self
    }

    #[must_use]
    pub fn role_label(mut self, role: impl Into<SharedString>) -> Self {
        let s: SharedString = role.into();
        self.role_label = (!s.is_empty()).then_some(s);
        self
    }

    #[must_use]
    pub fn link_state(mut self, state: RackLinkState) -> Self {
        self.link_state = state;
        self
    }

    #[must_use]
    pub fn bank(mut self, bank_index: usize, bank_count: usize) -> Self {
        self.bank_index = bank_index;
        self.bank_count = bank_count.max(1);
        self
    }

    #[must_use]
    pub const fn folded(mut self, folded: bool) -> Self {
        self.folded = folded;
        self
    }

    #[must_use]
    pub const fn settings_open(mut self, open: bool) -> Self {
        self.settings_open = open;
        self
    }

    #[must_use]
    pub fn settings_panel(mut self, panel: impl IntoElement) -> Self {
        self.settings_panel = Some(panel.into_any_element());
        self
    }

    #[must_use]
    pub fn live_toggle(
        mut self,
        is_live: bool,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.live_toggle = Some((is_live, Rc::new(handler)));
        self
    }

    #[must_use]
    pub fn on_knob_change(
        mut self,
        handler: impl Fn(&(u8, f64), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_knob_change = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_slot_hover(
        mut self,
        handler: impl Fn(&(u8, bool), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_slot_hover = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_step_bank(mut self, handler: impl Fn(&i32, &mut Window, &mut App) + 'static) -> Self {
        self.on_step_bank = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_toggle_settings(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_settings = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_toggle_fold(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_fold = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_switch_variant(
        mut self,
        handler: impl Fn(&InspectRackVariant, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_switch_variant = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RotoKnobDeck {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let mono = cx.resolve_creo_mono_font();
        let title = self
            .title
            .unwrap_or_else(|| SharedString::from("ROTO-CONTROL"));

        let activity_dots: Vec<Option<Rgb>> = if self.slots.iter().any(|s| s.occupied) {
            self.slots
                .iter()
                .map(|s| {
                    if s.occupied && (s.modified || s.button_active || s.touch_active) {
                        Some(s.accent)
                    } else if s.occupied {
                        Some(Rgb::with_alpha(s.accent.r, s.accent.g, s.accent.b, 96))
                    } else {
                        None
                    }
                })
                .collect()
        } else {
            Vec::new()
        };

        let mut faceplate =
            RackFaceplate::new((self.id.clone(), SharedString::from("faceplate")), title)
                .icon(CreoIconName::Sliders)
                .role_label(self.role_label)
                .link_state(self.link_state)
                .bank(self.bank_index, self.bank_count)
                .folded(self.folded)
                .settings_open(self.settings_open)
                .activity_dots(activity_dots);

        if let Some(step_cb) = self.on_step_bank {
            faceplate = faceplate.on_step_bank(move |d, win, cx| step_cb(d, win, cx));
        }
        if let Some((is_live, live_cb)) = self.live_toggle {
            faceplate = faceplate.live_toggle(is_live, move |next, win, cx| live_cb(next, win, cx));
        }
        if let Some(settings_cb) = self.on_toggle_settings {
            faceplate =
                faceplate.on_toggle_settings(move |open, win, cx| settings_cb(open, win, cx));
        }
        if let Some(fold_cb) = self.on_toggle_fold {
            faceplate = faceplate.on_toggle_fold(move |f, win, cx| fold_cb(f, win, cx));
        }
        if let Some(sw_cb) = self.on_switch_variant {
            faceplate = faceplate.switch_action("⇄ LPD8", move |win, cx| {
                sw_cb(&InspectRackVariant::Lpd8, win, cx);
            });
        }

        let mut unit = apply_creo_ui_font(
            div()
                .id(self.id.clone())
                .w_full()
                .min_w_0()
                .rounded(logical_px(tokens::RADIUS_S))
                .overflow_hidden()
                .bg(to_rgba(theme.surface_bg_base))
                .border_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .flex()
                .flex_col()
                .child(faceplate),
            window,
            cx,
        );

        if self.settings_open
            && let Some(panel) = self.settings_panel
        {
            let inner_r = concentric_inner_radius_px(tokens::RADIUS_S, 1.0);
            unit = unit.child(
                div()
                    .w_full()
                    .bg(to_rgba(theme.surface_bg_subtle).alpha(0.65))
                    .when(self.folded, |d| d.rounded_b(logical_px(inner_r)))
                    .when(!self.folded, |d| {
                        d.border_b_1()
                            .border_color(to_rgba(theme.surface_border_subtle))
                    })
                    .child(panel),
            );
        }

        if self.folded {
            return unit;
        }

        let (resolved_cols, auto_probe) = resolve_responsive_columns(&self.id, self.columns, cx);
        if let Some(probe) = auto_probe {
            unit = unit.child(probe);
        }

        unit.child(render_roto_slots_grid(
            &self.id,
            &self.slots,
            resolved_cols,
            false,
            &theme,
            mono,
            self.on_knob_change,
            None,
            self.on_slot_hover,
        ))
    }
}

/// LOWER Card of the 2-Card ROTO Virtual Control Machine (`mem_1CiPynmu8UM5Tt1V8K589D`):
/// **always renders a 1-row horizontal 8-slot state button / tab strip** (`◀` + 8 slots + `▶`).
/// When `RotoKnobDeck` is in `Row1x8` wide layout (and `window_count == 1`), its 8 columns align
/// pixel-for-pixel directly below the 8 upper knob columns.
#[derive(IntoElement)]
pub struct RotoPadStrip {
    id: ElementId,
    slots: [RotoPadSlotSpec; CREO_RACK_SLOT_COUNT],
    window_index: usize,
    window_count: usize,
    focused: bool,
    on_pad_click: Option<InspectButtonHandler>,
    on_pad_button: Option<PadPressEdgeHandler>,
    on_step_window: Option<BankStepHandler>,
}

impl RotoPadStrip {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, slots: impl IntoIterator<Item = RotoPadSlotSpec>) -> Self {
        let mut arr = std::array::from_fn(|i| RotoPadSlotSpec::empty((i + 1) as u8));
        for (idx, mut spec) in slots.into_iter().take(CREO_RACK_SLOT_COUNT).enumerate() {
            spec.slot = (idx + 1) as u8;
            arr[idx] = spec;
        }
        Self {
            id: id.into(),
            slots: arr,
            window_index: 0,
            window_count: 1,
            focused: false,
            on_pad_click: None,
            on_pad_button: None,
            on_step_window: None,
        }
    }

    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    #[must_use]
    pub fn window(mut self, window_index: usize, window_count: usize) -> Self {
        self.window_index = window_index;
        self.window_count = window_count.max(1);
        self
    }

    #[must_use]
    pub fn on_pad_click(mut self, handler: impl Fn(&u8, &mut Window, &mut App) + 'static) -> Self {
        self.on_pad_click = Some(Rc::new(handler));
        self
    }

    /// Receive raw `Press` (`true`) and `Release` (`false`) edges for `Tap / DoubleTap / Hold` gesture tracking.
    #[must_use]
    pub fn on_pad_button(
        mut self,
        handler: impl Fn(&(u8, bool), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pad_button = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_step_window(
        mut self,
        handler: impl Fn(&i32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_step_window = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RotoPadStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let mono = cx.resolve_creo_mono_font();
        let hover_bg = to_rgba(theme.surface_bg_emphasis);

        let occupied_count = self.slots.iter().filter(|s| s.occupied).count();
        // When `window_count == 1` and all 8 columns are rendered, keep all 8 equal-width columns so Wide `Row1x8`
        // aligns 1:1 with `RotoKnobDeck` above; if fewer than 8 tabs exist (e.g. 5 pages: Layout..Lane), still
        // render all 8 physical slots (unoccupied slots appear as quiet hardware blank caps) so the 8-column
        // hardware geometry never shifts!
        let _ = occupied_count;

        let mut row = div()
            .w_full()
            .min_w_0()
            .flex()
            .items_stretch()
            .gap(logical_px(5.0));

        if self.window_count > 1 {
            let can_prev = self.window_index > 0;
            let step_prev = self.on_step_window.clone();
            let mut prev_btn = div()
                .id((self.id.clone(), SharedString::from("pad-win-prev")))
                .role(Role::Button)
                .aria_label("前のページバンク (◀)")
                .w(logical_px(20.0))
                .flex_shrink_0()
                .rounded(logical_px(4.5))
                .bg(to_rgba(theme.surface_surface))
                .border_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    CreoIcon::new(CreoIconName::ChevronLeft)
                        .size(CreoIconSize::Xs)
                        .color(to_rgba(theme.text_secondary)),
                );
            if can_prev && let Some(cb) = step_prev {
                prev_btn = prev_btn
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_ev, win, cx| cb(&-1, win, cx));
            } else {
                prev_btn = prev_btn.opacity(0.35);
            }
            row = row.child(prev_btn);
        }

        for spec in &self.slots {
            let slot = spec.slot;
            let acc = to_rgba(spec.accent);

            let (led_bar_color, cell_bg, cell_border, label_fg, label_weight) = if !spec.occupied {
                (
                    to_rgba(theme.surface_border_subtle).alpha(0.30),
                    to_rgba(theme.surface_bg_subtle).alpha(0.28),
                    to_rgba(theme.surface_border_subtle).alpha(0.38),
                    to_rgba(theme.text_tertiary).alpha(0.35),
                    FontWeight::NORMAL,
                )
            } else {
                match spec.led_state {
                    PadLedState::Lit => (
                        acc,
                        acc.alpha(0.18),
                        acc.alpha(0.85),
                        to_rgba(theme.text_primary),
                        FontWeight::SEMIBOLD,
                    ),
                    PadLedState::Alert => (
                        acc.alpha(0.92),
                        to_rgba(theme.surface_surface),
                        acc.alpha(0.55),
                        to_rgba(theme.text_primary),
                        FontWeight::MEDIUM,
                    ),
                    PadLedState::Dim => (
                        acc.alpha(0.38),
                        to_rgba(theme.surface_surface),
                        to_rgba(theme.surface_border_subtle),
                        to_rgba(theme.text_secondary),
                        FontWeight::MEDIUM,
                    ),
                    PadLedState::Off => (
                        to_rgba(theme.surface_border_subtle).alpha(0.45),
                        to_rgba(theme.surface_surface),
                        to_rgba(theme.surface_border_subtle),
                        to_rgba(theme.text_tertiary),
                        FontWeight::NORMAL,
                    ),
                }
            };

            let display_text = if !spec.occupied {
                SharedString::from("·")
            } else if !spec.label.is_empty() {
                spec.label.clone()
            } else {
                spec.lcd_label.clone()
            };

            let is_cursor_cell = self.focused && spec.occupied && spec.active;
            let mut cell = div()
                .id((
                    self.id.clone(),
                    SharedString::from(format!("roto-pad-{slot}")),
                ))
                .role(Role::Tab)
                .aria_label(if spec.occupied {
                    SharedString::from(format!("Pad {slot}: {}", display_text))
                } else {
                    SharedString::from(format!("Pad {slot}: 空き"))
                })
                .flex_1()
                .min_w_0()
                .h(logical_px(30.0))
                .rounded(logical_px(5.0))
                .overflow_hidden()
                .bg(if is_cursor_cell {
                    acc.alpha(0.26)
                } else {
                    cell_bg
                })
                .when(is_cursor_cell, |d| d.border_2().border_color(acc))
                .when(!is_cursor_cell, |d| d.border_1().border_color(cell_border))
                .px(logical_px(3.5))
                .pt(logical_px(3.0))
                .pb(logical_px(3.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_between()
                .gap(logical_px(2.0))
                .child(
                    div()
                        .w_full()
                        .h(logical_px(2.5))
                        .rounded(logical_px(tokens::RADIUS_FULL))
                        .bg(led_bar_color),
                )
                .child(
                    div()
                        .w_full()
                        .text_center()
                        .truncate()
                        .when(!spec.occupied, |d| d.font(mono.clone()))
                        .text_size(logical_px(10.0))
                        .font_weight(label_weight)
                        .text_color(label_fg)
                        .child(display_text),
                );

            if spec.occupied {
                if self.on_pad_click.is_some() || self.on_pad_button.is_some() {
                    cell = cell
                        .cursor_pointer()
                        .when(!spec.active, move |d| d.hover(move |s| s.bg(hover_bg)));
                }
                if let Some(edge_cb) = self.on_pad_button.clone() {
                    let edge_up = Rc::clone(&edge_cb);
                    cell = cell
                        .on_mouse_down(MouseButton::Left, move |_ev, win, cx| {
                            edge_cb(&(slot, true), win, cx);
                        })
                        .on_mouse_up(MouseButton::Left, move |_ev, win, cx| {
                            edge_up(&(slot, false), win, cx);
                        });
                }
                if let Some(click_cb) = self.on_pad_click.clone() {
                    cell = cell.on_click(move |_ev, win, cx| {
                        click_cb(&slot, win, cx);
                    });
                }
            }

            row = row.child(cell);
        }

        if self.window_count > 1 {
            let can_next = self.window_index + 1 < self.window_count;
            let step_next = self.on_step_window;
            let mut next_btn = div()
                .id((self.id.clone(), SharedString::from("pad-win-next")))
                .role(Role::Button)
                .aria_label("次のページバンク (▶)")
                .w(logical_px(20.0))
                .flex_shrink_0()
                .rounded(logical_px(4.5))
                .bg(to_rgba(theme.surface_surface))
                .border_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    CreoIcon::new(CreoIconName::ChevronRight)
                        .size(CreoIconSize::Xs)
                        .color(to_rgba(theme.text_secondary)),
                );
            if can_next && let Some(cb) = step_next {
                next_btn = next_btn
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |_ev, win, cx| cb(&1, win, cx));
            } else {
                next_btn = next_btn.opacity(0.35);
            }
            row = row
                .child(
                    div()
                        .flex_shrink_0()
                        .px(logical_px(2.0))
                        .flex()
                        .items_center()
                        .font(mono)
                        .text_size(logical_px(9.0))
                        .text_color(to_rgba(theme.text_tertiary))
                        .child(SharedString::from(format!(
                            "{}/{}",
                            self.window_index + 1,
                            self.window_count
                        ))),
                )
                .child(next_btn);
        }

        let strip_focused = self.focused;
        apply_creo_ui_font(
            div()
                .id(self.id)
                .w_full()
                .min_w_0()
                .p(logical_px(6.0))
                .rounded(logical_px(tokens::RADIUS_S))
                .bg(if strip_focused {
                    to_rgba(theme.brand_primary_subtle).alpha(0.16)
                } else {
                    to_rgba(theme.surface_bg_base)
                })
                .border_1()
                .border_color(if strip_focused {
                    to_rgba(theme.brand_primary).alpha(0.88)
                } else {
                    to_rgba(theme.surface_border_subtle)
                })
                .child(row),
            window,
            cx,
        )
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// Purpose ②: `ChannelRack` (`LaneRack` / `TrackRack` — KORG nanoKONTROL2)
// ──────────────────────────────────────────────────────────────────────────────

/// Host-injectable domain labels for [`ChannelRack`] (`Lane` in Vantage Point vs `Track` in audio apps).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelRackLabels {
    pub role_label: Option<SharedString>,
    pub primary_nav_label: SharedString,
    pub secondary_nav_label: SharedString,
}

impl Default for ChannelRackLabels {
    fn default() -> Self {
        Self::vp_lane()
    }
}

impl ChannelRackLabels {
    /// Vantage Point canonical vocabulary (`role = "LANE"`, `LANE ◀ ▶` + `SESSION ◀ ▶`).
    #[must_use]
    pub fn vp_lane() -> Self {
        Self {
            role_label: Some(SharedString::from("LANE")),
            primary_nav_label: SharedString::from("LANE"),
            secondary_nav_label: SharedString::from("SESSION"),
        }
    }

    /// Music / DAW canonical vocabulary (`role = "TRACK"`, `TRACK ◀ ▶` + `MARKER ◀ ▶`).
    #[must_use]
    pub fn audio_track() -> Self {
        Self {
            role_label: Some(SharedString::from("TRACK")),
            primary_nav_label: SharedString::from("TRACK"),
            secondary_nav_label: SharedString::from("MARKER"),
        }
    }
}

/// Transport cluster LED state on [`ChannelRack`] (KORG nanoKONTROL2 left deck).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChannelTransportState {
    pub cycle_active: bool,
    pub stopped: bool,
    pub playing: bool,
    pub recording: bool,
}

/// Transport button actions emitted by [`ChannelRack`]'s left transport cluster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelTransportAction {
    /// `LANE ◀ / ▶` (VP) or `TRACK ◀ / ▶` (audio): `-1` or `+1`.
    StepPrimary(i8),
    /// `CYCLE` toggle button.
    ToggleCycle,
    /// `SET` marker/session pin button.
    SetMarker,
    /// `SESSION ◀ / ▶` (VP) or `MARKER ◀ / ▶` (audio): `-1` or `+1`.
    StepSecondary(i8),
    /// `◀◀` Rewind.
    Rewind,
    /// `▶▶` Fast-forward.
    FastForward,
    /// `■` Stop.
    Stop,
    /// `▶` Play / Run.
    Play,
    /// `●` Record / Commit.
    Record,
}

/// Per-channel `S / M / R` illuminated button roles on [`ChannelRack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelButtonRole {
    /// `S` — Solo (audio) / Select `#1..#8` pinned Lane (VP).
    Solo,
    /// `M` — Mute (audio) / Pause or quiet Lane (VP).
    Mute,
    /// `R` — Record Arm (audio) / Review or attention flag (VP).
    Record,
}

/// Layout mode for [`ChannelRack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChannelRackLayout {
    /// Compact stacked header + 8 vertical strips (fits narrow `~328px` vertical Peeks cleanly).
    #[default]
    CompactStacked,
    /// Physical nanoKONTROL2 side-by-side `[Left: Transport Cluster] + [Right: 8ch Strips]` for wide/bottom Peeks.
    WideSideBySide,
}

/// Single channel strip (`#1..=#8`) on [`ChannelRack`] (`LaneRack` / `TrackRack`).
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelStripSpec {
    pub channel: u8,
    pub occupied: bool,
    pub title: SharedString,
    pub accent: Option<Rgb>,
    pub selected: bool,
    pub knob_norm: f64,
    pub fader_norm: f64,
    pub solo: bool,
    pub mute: bool,
    pub record: bool,
}

impl ChannelStripSpec {
    #[must_use]
    pub fn empty(channel: u8) -> Self {
        let ch = channel.clamp(1, 8);
        Self {
            channel: ch,
            occupied: false,
            title: SharedString::from(format!("#{ch}")),
            accent: None,
            selected: false,
            knob_norm: 0.5,
            fader_norm: 0.0,
            solo: false,
            mute: false,
            record: false,
        }
    }

    #[must_use]
    pub fn occupied(
        channel: u8,
        title: impl Into<SharedString>,
        knob_norm: f64,
        fader_norm: f64,
    ) -> Self {
        let ch = channel.clamp(1, 8);
        Self {
            channel: ch,
            occupied: true,
            title: title.into(),
            accent: None,
            selected: false,
            knob_norm: if knob_norm.is_finite() {
                knob_norm.clamp(0.0, 1.0)
            } else {
                0.5
            },
            fader_norm: if fader_norm.is_finite() {
                fader_norm.clamp(0.0, 1.0)
            } else {
                0.0
            },
            solo: false,
            mute: false,
            record: false,
        }
    }

    #[must_use]
    pub const fn accent(mut self, accent: Option<Rgb>) -> Self {
        self.accent = accent;
        self
    }

    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    #[must_use]
    pub const fn smr(mut self, solo: bool, mute: bool, record: bool) -> Self {
        self.solo = solo;
        self.mute = mute;
        self.record = record;
        self
    }
}

type ChannelScalarHandler = Rc<dyn Fn(&(u8, f64), &mut Window, &mut App) + 'static>;
type ChannelButtonHandler = Rc<dyn Fn(&(u8, ChannelButtonRole), &mut Window, &mut App) + 'static>;
type TransportHandler = Rc<dyn Fn(&ChannelTransportAction, &mut Window, &mut App) + 'static>;

/// KORG nanoKONTROL2 8-channel control surface rack (`[Transport Cluster] + [8ch Strips]`).
///
/// Exported with domain-friendly aliases [`LaneRack`] (VP `#1..#8` Lane & Session Control) and
/// [`TrackRack`] (8ch Audio/MIDI Track Control).
#[derive(IntoElement)]
pub struct ChannelRack {
    id: ElementId,
    title: SharedString,
    labels: ChannelRackLabels,
    layout: ChannelRackLayout,
    link_state: RackLinkState,
    bank_index: usize,
    bank_count: usize,
    folded: bool,
    transport: ChannelTransportState,
    channels: [ChannelStripSpec; CREO_RACK_SLOT_COUNT],
    on_channel_knob: Option<ChannelScalarHandler>,
    on_channel_fader: Option<ChannelScalarHandler>,
    on_channel_button: Option<ChannelButtonHandler>,
    on_transport: Option<TransportHandler>,
    on_step_bank: Option<BankStepHandler>,
    on_toggle_fold: Option<FoldToggleHandler>,
}

/// Vantage Point canonical alias (`#1..#8` Lane & Session Control).
pub type LaneRack = ChannelRack;
/// Music / DAW canonical alias (`#1..#8` Audio/MIDI Track Control).
pub type TrackRack = ChannelRack;
/// Alias for [`ChannelStripSpec`].
pub type TrackChannelSpec = ChannelStripSpec;
/// Alias for [`ChannelStripSpec`].
pub type LaneChannelSpec = ChannelStripSpec;
/// Alias for [`ChannelTransportState`].
pub type TrackTransportState = ChannelTransportState;
/// Alias for [`ChannelTransportAction`].
pub type TrackTransportAction = ChannelTransportAction;
/// Alias for [`ChannelButtonRole`].
pub type TrackButtonRole = ChannelButtonRole;

impl ChannelRack {
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        channels: impl IntoIterator<Item = ChannelStripSpec>,
    ) -> Self {
        let mut arr = std::array::from_fn(|i| ChannelStripSpec::empty((i + 1) as u8));
        for (idx, mut ch) in channels.into_iter().take(CREO_RACK_SLOT_COUNT).enumerate() {
            ch.channel = (idx + 1) as u8;
            arr[idx] = ch;
        }
        Self {
            id: id.into(),
            title: SharedString::from("nanoKONTROL2"),
            labels: ChannelRackLabels::vp_lane(),
            layout: ChannelRackLayout::CompactStacked,
            link_state: RackLinkState::Virtual,
            bank_index: 0,
            bank_count: 1,
            folded: false,
            transport: ChannelTransportState::default(),
            channels: arr,
            on_channel_knob: None,
            on_channel_fader: None,
            on_channel_button: None,
            on_transport: None,
            on_step_bank: None,
            on_toggle_fold: None,
        }
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        let s: SharedString = title.into();
        if !s.is_empty() {
            self.title = s;
        }
        self
    }

    #[must_use]
    pub fn labels(mut self, labels: ChannelRackLabels) -> Self {
        self.labels = labels;
        self
    }

    #[must_use]
    pub fn role_label(mut self, role: impl Into<SharedString>) -> Self {
        let s: SharedString = role.into();
        self.labels.role_label = (!s.is_empty()).then_some(s);
        self
    }

    #[must_use]
    pub const fn layout(mut self, layout: ChannelRackLayout) -> Self {
        self.layout = layout;
        self
    }

    #[must_use]
    pub fn link_state(mut self, state: RackLinkState) -> Self {
        self.link_state = state;
        self
    }

    #[must_use]
    pub fn bank(mut self, bank_index: usize, bank_count: usize) -> Self {
        self.bank_index = bank_index;
        self.bank_count = bank_count.max(1);
        self
    }

    #[must_use]
    pub const fn folded(mut self, folded: bool) -> Self {
        self.folded = folded;
        self
    }

    #[must_use]
    pub const fn transport(mut self, transport: ChannelTransportState) -> Self {
        self.transport = transport;
        self
    }

    #[must_use]
    pub fn on_channel_knob(
        mut self,
        handler: impl Fn(&(u8, f64), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_channel_knob = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_channel_fader(
        mut self,
        handler: impl Fn(&(u8, f64), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_channel_fader = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_channel_button(
        mut self,
        handler: impl Fn(&(u8, ChannelButtonRole), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_channel_button = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_transport(
        mut self,
        handler: impl Fn(&ChannelTransportAction, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_transport = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_step_bank(mut self, handler: impl Fn(&i32, &mut Window, &mut App) + 'static) -> Self {
        self.on_step_bank = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_toggle_fold(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_fold = Some(Rc::new(handler));
        self
    }
}

fn render_transport_btn(
    base_id: &ElementId,
    suffix: &'static str,
    glyph: &'static str,
    active: bool,
    active_rgb: Rgb,
    action: ChannelTransportAction,
    theme: &CreoTheme,
    mono: gpui::Font,
    on_transport: Option<TransportHandler>,
) -> impl IntoElement {
    let hover_bg = to_rgba(theme.surface_bg_emphasis);
    let (bg, fg, border) = if active {
        (
            to_rgba(active_rgb).alpha(0.88),
            on_solid_fill(active_rgb),
            to_rgba(active_rgb),
        )
    } else {
        (
            to_rgba(theme.surface_surface),
            to_rgba(theme.text_secondary),
            to_rgba(theme.surface_border_subtle),
        )
    };
    let mut btn = div()
        .id((base_id.clone(), SharedString::from(suffix)))
        .role(Role::Button)
        .aria_label(SharedString::from(suffix))
        .px(logical_px(5.0))
        .h(logical_px(18.0))
        .rounded(logical_px(3.5))
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_center()
        .font(mono)
        .text_size(logical_px(8.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .child(glyph);

    if let Some(cb) = on_transport {
        btn = btn
            .cursor_pointer()
            .when(!active, move |d| d.hover(move |s| s.bg(hover_bg)))
            .on_click(move |_ev, win, cx| {
                cb(&action, win, cx);
            });
    }
    btn
}

fn render_nk2_transport_cluster(
    base_id: &ElementId,
    labels: &ChannelRackLabels,
    transport: ChannelTransportState,
    wide: bool,
    theme: &CreoTheme,
    mono: gpui::Font,
    on_transport: Option<TransportHandler>,
) -> Div {
    let primary_group = div()
        .flex()
        .items_center()
        .gap(logical_px(3.0))
        .child(
            div()
                .font(mono.clone())
                .text_size(logical_px(8.0))
                .text_color(to_rgba(theme.text_tertiary))
                .child(labels.primary_nav_label.clone()),
        )
        .child(render_transport_btn(
            base_id,
            "tr-primary-prev",
            "◀",
            false,
            theme.brand_primary,
            ChannelTransportAction::StepPrimary(-1),
            theme,
            mono.clone(),
            on_transport.clone(),
        ))
        .child(render_transport_btn(
            base_id,
            "tr-primary-next",
            "▶",
            false,
            theme.brand_primary,
            ChannelTransportAction::StepPrimary(1),
            theme,
            mono.clone(),
            on_transport.clone(),
        ));

    let secondary_group = div()
        .flex()
        .items_center()
        .gap(logical_px(3.0))
        .child(
            div()
                .font(mono.clone())
                .text_size(logical_px(8.0))
                .text_color(to_rgba(theme.text_tertiary))
                .child(labels.secondary_nav_label.clone()),
        )
        .child(render_transport_btn(
            base_id,
            "tr-cycle",
            "CYC",
            transport.cycle_active,
            theme.brand_primary,
            ChannelTransportAction::ToggleCycle,
            theme,
            mono.clone(),
            on_transport.clone(),
        ))
        .child(render_transport_btn(
            base_id,
            "tr-set",
            "SET",
            false,
            theme.brand_primary,
            ChannelTransportAction::SetMarker,
            theme,
            mono.clone(),
            on_transport.clone(),
        ))
        .child(render_transport_btn(
            base_id,
            "tr-sec-prev",
            "◀",
            false,
            theme.brand_primary,
            ChannelTransportAction::StepSecondary(-1),
            theme,
            mono.clone(),
            on_transport.clone(),
        ))
        .child(render_transport_btn(
            base_id,
            "tr-sec-next",
            "▶",
            false,
            theme.brand_primary,
            ChannelTransportAction::StepSecondary(1),
            theme,
            mono.clone(),
            on_transport.clone(),
        ));

    let main_transport = div()
        .flex()
        .items_center()
        .gap(logical_px(3.0))
        .child(render_transport_btn(
            base_id,
            "tr-rew",
            "◀◀",
            false,
            theme.brand_primary,
            ChannelTransportAction::Rewind,
            theme,
            mono.clone(),
            on_transport.clone(),
        ))
        .child(render_transport_btn(
            base_id,
            "tr-ff",
            "▶▶",
            false,
            theme.brand_primary,
            ChannelTransportAction::FastForward,
            theme,
            mono.clone(),
            on_transport.clone(),
        ))
        .child(render_transport_btn(
            base_id,
            "tr-stop",
            "■",
            transport.stopped,
            theme.text_secondary,
            ChannelTransportAction::Stop,
            theme,
            mono.clone(),
            on_transport.clone(),
        ))
        .child(render_transport_btn(
            base_id,
            "tr-play",
            "▶",
            transport.playing,
            theme.semantic_success,
            ChannelTransportAction::Play,
            theme,
            mono.clone(),
            on_transport.clone(),
        ))
        .child(render_transport_btn(
            base_id,
            "tr-rec",
            "●",
            transport.recording,
            theme.semantic_error,
            ChannelTransportAction::Record,
            theme,
            mono,
            on_transport,
        ));

    if wide {
        div()
            .w(logical_px(138.0))
            .flex_shrink_0()
            .p(logical_px(6.0))
            .rounded(logical_px(5.0))
            .bg(to_rgba(theme.surface_bg_subtle).alpha(0.55))
            .border_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .flex_col()
            .justify_between()
            .gap(logical_px(6.0))
            .child(primary_group)
            .child(secondary_group)
            .child(main_transport)
    } else {
        div()
            .w_full()
            .px(logical_px(6.0))
            .py(logical_px(4.5))
            .bg(to_rgba(theme.surface_bg_subtle).alpha(0.45))
            .border_b_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(logical_px(4.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(logical_px(6.0))
                    .child(primary_group)
                    .child(secondary_group),
            )
            .child(main_transport)
    }
}

fn render_nk2_channel_strip(
    base_id: &ElementId,
    spec: &ChannelStripSpec,
    theme: &CreoTheme,
    mono: gpui::Font,
    on_knob: Option<ChannelScalarHandler>,
    on_fader: Option<ChannelScalarHandler>,
    on_btn: Option<ChannelButtonHandler>,
) -> Div {
    let ch = spec.channel;
    let strip_accent = spec.accent.unwrap_or(theme.brand_primary);
    let accent_rgba = to_rgba(strip_accent);
    let hover_bg = to_rgba(theme.surface_bg_emphasis);

    let knob_cb: Option<Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>> =
        on_knob.map(|cb| -> Rc<dyn Fn(f64, &mut Window, &mut App) + 'static> {
            Rc::new(move |next_norm, win, cx| {
                cb(&(ch, next_norm), win, cx);
            })
        });
    let knob_el = render_interactive_rotary_knob(
        (
            base_id.clone(),
            SharedString::from(format!("nk2-knob-{ch}")),
        )
            .into(),
        SharedString::from(format!("CH {ch} Knob: {}", spec.title)),
        22.0,
        spec.occupied,
        spec.knob_norm,
        true,
        None,
        strip_accent,
        CreoSliderHardwareCue::None,
        theme,
        knob_cb,
    );

    // S / M / R LED buttons
    let make_smr = |role: ChannelButtonRole, glyph: &'static str, lit: bool, led_rgb: Rgb| {
        let (bg, fg, border) = if spec.occupied && lit {
            (
                to_rgba(led_rgb).alpha(0.9),
                on_solid_fill(led_rgb),
                to_rgba(led_rgb),
            )
        } else {
            (
                to_rgba(theme.surface_bg_subtle).alpha(if spec.occupied { 0.7 } else { 0.3 }),
                to_rgba(theme.text_tertiary).alpha(if spec.occupied { 0.9 } else { 0.35 }),
                to_rgba(theme.surface_border_subtle).alpha(0.55),
            )
        };
        let mut b = div()
            .id((
                base_id.clone(),
                SharedString::from(format!("nk2-{glyph}-{ch}")),
            ))
            .role(Role::Button)
            .aria_label(SharedString::from(format!("CH {ch} {glyph}")))
            .w(logical_px(14.0))
            .h(logical_px(13.0))
            .rounded(logical_px(2.5))
            .bg(bg)
            .border_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_center()
            .font(mono.clone())
            .text_size(logical_px(7.5))
            .font_weight(FontWeight::BOLD)
            .text_color(fg)
            .child(glyph);

        if spec.occupied
            && let Some(cb) = on_btn.clone()
        {
            b = b
                .cursor_pointer()
                .when(!lit, move |d| d.hover(move |s| s.bg(hover_bg)))
                .on_click(move |_ev, win, cx| {
                    cb(&(ch, role), win, cx);
                });
        }
        b
    };

    let smr_col = div()
        .flex()
        .flex_col()
        .gap(logical_px(2.5))
        .child(make_smr(
            ChannelButtonRole::Solo,
            "S",
            spec.solo,
            strip_accent,
        ))
        .child(make_smr(
            ChannelButtonRole::Mute,
            "M",
            spec.mute,
            theme.semantic_warning,
        ))
        .child(make_smr(
            ChannelButtonRole::Record,
            "R",
            spec.record,
            theme.semantic_error,
        ));

    // Vertical Fader
    let fader_bounds = Rc::new(Cell::new(None::<Bounds<Pixels>>));
    let mut fader_el = div()
        .id((
            base_id.clone(),
            SharedString::from(format!("nk2-fader-{ch}")),
        ))
        .role(Role::Slider)
        .aria_label(SharedString::from(format!("CH {ch} Fader: {}", spec.title)))
        .flex_1()
        .min_w(logical_px(14.0))
        .h(logical_px(54.0))
        .child(VerticalFaderPaintElement {
            bounds_out: Rc::clone(&fader_bounds),
            occupied: spec.occupied,
            norm: spec.fader_norm,
            track_bg: to_rgba(theme.surface_bg_emphasis).alpha(0.65),
            fill_color: accent_rgba.alpha(0.88),
            cap_bg: to_rgba(theme.surface_surface),
            cap_line: to_rgba(theme.text_primary),
        });

    if spec.occupied
        && let Some(fcb) = on_fader
    {
        let fb_down = Rc::clone(&fader_bounds);
        let fb_move = Rc::clone(&fader_bounds);
        let fcb_move = Rc::clone(&fcb);
        fader_el = fader_el
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, move |ev, win, cx| {
                cx.stop_propagation();
                if let Some(b) = fb_down.get() {
                    let next = rack_norm_from_mouse_y(
                        f32::from(ev.position.y),
                        f32::from(b.top()),
                        f32::from(b.size.height),
                        5.0,
                        false,
                        None,
                    );
                    fcb(&(ch, next), win, cx);
                }
            })
            .on_mouse_move(move |ev, win, cx| {
                if ev.dragging()
                    && let Some(b) = fb_move.get()
                {
                    let next = rack_norm_from_mouse_y(
                        f32::from(ev.position.y),
                        f32::from(b.top()),
                        f32::from(b.size.height),
                        5.0,
                        false,
                        None,
                    );
                    fcb_move(&(ch, next), win, cx);
                }
            });
    }

    let strip_border = if spec.selected {
        accent_rgba.alpha(0.75)
    } else {
        to_rgba(theme.surface_border_subtle).alpha(0.65)
    };

    div()
        .flex_1()
        .min_w_0()
        .rounded(logical_px(5.0))
        .bg(to_rgba(theme.surface_surface))
        .border_1()
        .border_color(strip_border)
        .overflow_hidden()
        .flex()
        .flex_col()
        .items_center()
        // Top channel color bar + `#1..#8` header
        .child(div().w_full().h(logical_px(2.0)).bg(if spec.occupied {
            accent_rgba
        } else {
            accent_rgba.alpha(0.15)
        }))
        .child(
            div()
                .w_full()
                .px(logical_px(2.0))
                .py(logical_px(1.5))
                .font(mono)
                .text_size(logical_px(8.0))
                .font_weight(if spec.selected {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if spec.occupied {
                    to_rgba(theme.text_primary)
                } else {
                    to_rgba(theme.text_tertiary).alpha(0.45)
                })
                .text_center()
                .truncate()
                .child(spec.title.clone()),
        )
        .child(knob_el)
        .child(
            div()
                .w_full()
                .px(logical_px(2.0))
                .py(logical_px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .gap(logical_px(2.0))
                .child(smr_col)
                .child(fader_el),
        )
}

impl RenderOnce for ChannelRack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let mono = cx.resolve_creo_mono_font();

        let activity_dots: Vec<Option<Rgb>> = self
            .channels
            .iter()
            .map(|c| {
                if !c.occupied {
                    None
                } else if c.record {
                    Some(theme.semantic_error)
                } else if c.solo || c.selected {
                    Some(c.accent.unwrap_or(theme.brand_primary))
                } else if c.mute {
                    Some(theme.semantic_warning)
                } else {
                    Some(Rgb::with_alpha(
                        theme.text_tertiary.r,
                        theme.text_tertiary.g,
                        theme.text_tertiary.b,
                        96,
                    ))
                }
            })
            .collect();

        let mut faceplate = RackFaceplate::new(
            (self.id.clone(), SharedString::from("faceplate")),
            self.title,
        )
        .icon(CreoIconName::Faders)
        .role_label(self.labels.role_label.clone())
        .link_state(self.link_state)
        .bank(self.bank_index, self.bank_count)
        .folded(self.folded)
        .activity_dots(activity_dots);

        if let Some(step_cb) = self.on_step_bank {
            faceplate = faceplate.on_step_bank(move |d, win, cx| step_cb(d, win, cx));
        }
        if let Some(fold_cb) = self.on_toggle_fold {
            faceplate = faceplate.on_toggle_fold(move |f, win, cx| fold_cb(f, win, cx));
        }

        let mut unit = apply_creo_ui_font(
            div()
                .id(self.id.clone())
                .w_full()
                .min_w_0()
                .rounded(logical_px(tokens::RADIUS_S))
                .overflow_hidden()
                .bg(to_rgba(theme.surface_bg_base))
                .border_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .flex()
                .flex_col()
                .child(faceplate),
            window,
            cx,
        );

        if self.folded {
            return unit;
        }

        let mut strips_row = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_stretch()
            .gap(logical_px(3.0));
        for ch_spec in &self.channels {
            strips_row = strips_row.child(render_nk2_channel_strip(
                &self.id,
                ch_spec,
                &theme,
                mono.clone(),
                self.on_channel_knob.clone(),
                self.on_channel_fader.clone(),
                self.on_channel_button.clone(),
            ));
        }

        match self.layout {
            ChannelRackLayout::WideSideBySide => {
                let transport_el = render_nk2_transport_cluster(
                    &self.id,
                    &self.labels,
                    self.transport,
                    true,
                    &theme,
                    mono,
                    self.on_transport,
                );
                unit = unit.child(
                    div()
                        .w_full()
                        .p(logical_px(6.0))
                        .flex()
                        .items_stretch()
                        .gap(logical_px(6.0))
                        .child(transport_el)
                        .child(strips_row),
                );
            }
            ChannelRackLayout::CompactStacked => {
                let transport_el = render_nk2_transport_cluster(
                    &self.id,
                    &self.labels,
                    self.transport,
                    false,
                    &theme,
                    mono,
                    self.on_transport,
                );
                unit = unit
                    .child(transport_el)
                    .child(div().w_full().p(logical_px(5.0)).child(strips_row));
            }
        }

        unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rack_norm_from_mouse_y_clamps_snaps_center_detent_and_quantizes_steps() {
        // Bottom = 0.0, Top = 1.0 (box top=10, height=110, pad=5 -> usable [15..115], travel=100)
        assert_eq!(
            rack_norm_from_mouse_y(115.0, 10.0, 110.0, 5.0, false, None),
            0.0
        );
        assert_eq!(
            rack_norm_from_mouse_y(15.0, 10.0, 110.0, 5.0, false, None),
            1.0
        );
        // Bipolar center detent snaps within ±0.04 around midpoint (mouse_y=67 -> raw 0.48 -> 0.5)
        assert_eq!(
            rack_norm_from_mouse_y(67.0, 10.0, 110.0, 5.0, true, None),
            0.5
        );
        // 5-step discrete rotary quantizes to {0.0, 0.25, 0.5, 0.75, 1.0}
        assert_eq!(
            rack_norm_from_mouse_y(92.0, 10.0, 110.0, 5.0, false, Some(5)),
            0.25
        );
        // Non-finite inputs safely yield 0.0
        assert_eq!(
            rack_norm_from_mouse_y(f32::NAN, 10.0, 110.0, 5.0, false, None),
            0.0
        );
    }

    #[test]
    fn inspect_slot_and_lpd8_grid_preserve_isomorphic_8_slot_contract() {
        let slot = InspectSlotSpec::occupied(1, "terminalFontSize", "14px", 0.42)
            .accent(Rgb::new(59, 130, 246))
            .button_active(true)
            .pad_touch(0.78)
            .touch_active(true);
        assert!(slot.occupied);
        assert!(slot.lcd_label.len() <= 12);
        assert_eq!(slot.lcd_value.as_ref(), "14px");
        assert!(slot.button_active);
        assert!((slot.pad_touch - 0.78).abs() < 1e-6);
        assert!(slot.touch_active);

        let sanitized = InspectSlotSpec::occupied(2, "opacity", "100%", 1.0)
            .pad_touch(1.8)
            .touch_active(false);
        assert_eq!(sanitized.pad_touch, 1.0);
        assert!(!sanitized.touch_active);
        assert_eq!(
            InspectSlotSpec::occupied(3, "nan", "0", 0.0)
                .pad_touch(f32::NAN)
                .pad_touch,
            0.0
        );

        // Top value bar geometry: unipolar `0..width` and bipolar `center_detent` from 50%
        assert_eq!(value_bar_span_px(100.0, 0.0, false), (0.0, 0.0));
        assert_eq!(value_bar_span_px(100.0, 0.75, false), (0.0, 75.0));
        assert_eq!(value_bar_span_px(100.0, 0.5, true), (50.0, 0.0));
        assert_eq!(value_bar_span_px(100.0, 0.8, true), (50.0, 30.0));
        assert_eq!(value_bar_span_px(100.0, 0.25, true), (25.0, 25.0));
        // Tiny negative/positive offsets stay strictly on their respective side of 50%
        let (neg_start, neg_span) = value_bar_span_px(100.0, 0.49, true);
        assert_eq!((neg_start, neg_span), (48.5, 1.5));
        assert!(neg_start + neg_span <= 50.0);
        let (pos_start, pos_span) = value_bar_span_px(100.0, 0.51, true);
        assert_eq!((pos_start, pos_span), (50.0, 1.5));
        assert!(pos_start >= 50.0);
        assert_eq!(value_bar_span_px(100.0, f64::NAN, false), (0.0, 0.0));

        assert_eq!(
            lpd8_pad_grid_indices(Lpd8PadOrder::LogicalTop1To4),
            [[0, 1, 2, 3], [4, 5, 6, 7]]
        );
        assert_eq!(
            lpd8_pad_grid_indices(Lpd8PadOrder::HardwareTop5To8),
            [[4, 5, 6, 7], [0, 1, 2, 3]]
        );
        assert_eq!(InspectRackVariant::Roto.toggled(), InspectRackVariant::Lpd8);
        assert_eq!(InspectRackVariant::Lpd8.toggled(), InspectRackVariant::Roto);
    }

    #[test]
    fn channel_rack_labels_support_both_vp_lane_and_audio_track_vocabularies() {
        let vp = ChannelRackLabels::vp_lane();
        assert_eq!(vp.role_label.as_deref(), Some("LANE"));
        assert_eq!(vp.primary_nav_label.as_ref(), "LANE");
        assert_eq!(vp.secondary_nav_label.as_ref(), "SESSION");

        let audio = ChannelRackLabels::audio_track();
        assert_eq!(audio.role_label.as_deref(), Some("TRACK"));
        assert_eq!(audio.primary_nav_label.as_ref(), "TRACK");
        assert_eq!(audio.secondary_nav_label.as_ref(), "MARKER");

        assert_eq!(RackLinkState::Virtual.badge_text().as_ref(), "VIRTUAL");
        assert_eq!(
            RackLinkState::linked_with("SETUP 10").badge_text().as_ref(),
            "LINKED · SETUP 10"
        );
    }

    #[test]
    fn auto_columns_and_roto_pad_slot_spec_adapt_across_peek_widths() {
        assert_eq!(
            InspectRackColumns::Auto.resolve_for_width(220.0),
            InspectRackColumns::Grid4x2
        );
        assert_eq!(
            InspectRackColumns::Auto.resolve_for_width(328.0),
            InspectRackColumns::Grid2x4
        );
        assert_eq!(
            InspectRackColumns::Auto.resolve_for_width(519.0),
            InspectRackColumns::Grid2x4
        );
        // Widened VP R-Peek drawer (`520..=560px`) reaches `Row1x8` cleanly.
        assert_eq!(
            InspectRackColumns::Auto.resolve_for_width(520.0),
            InspectRackColumns::Row1x8
        );
        assert_eq!(
            InspectRackColumns::Auto.resolve_for_width(560.0),
            InspectRackColumns::Row1x8
        );
        assert_eq!(
            InspectRackColumns::Auto.resolve_for_width(680.0),
            InspectRackColumns::Row1x8
        );
        assert_eq!(
            InspectRackColumns::Grid2x4.resolve_for_width(900.0),
            InspectRackColumns::Grid2x4
        );

        // Concentric inner corner radius eliminates `7*sqrt(2) - 8 = 1.90px` rectangular protrusion.
        let inner_r = concentric_inner_radius_px(tokens::RADIUS_S, 1.0);
        assert!((inner_r - 7.0).abs() < 1e-5);
        assert!(inner_r <= tokens::RADIUS_S);

        let pad = RotoPadSlotSpec::occupied(
            5,
            "Lane",
            "LANE",
            Rgb::new(90, 178, 255),
            PadLedState::Lit,
            true,
        );
        assert_eq!(pad.slot, 5);
        assert!(pad.occupied);
        assert_eq!(pad.label.as_ref(), "Lane");
        assert_eq!(pad.lcd_label.as_ref(), "LANE");
        assert_eq!(pad.led_state, PadLedState::Lit);
        assert!(pad.active);
    }
}
