//! Cross-rail gliding pill button group (`CreoPillGroup`) matching Web `.creo-pill-group` (`CUPillGroup`)
//! and Swift `CUPillGroup`.
//!
//! Key behaviors:
//! - Single floating indicator capsule glides smoothly across one or multiple capsule rails
//!   (`280ms` Synchro Glide `1 - (1 - t)^3.4` + `42%` mid-flight ink flip).
//! - Active-only label expansion (`CreoPillLabelDisplay::ActiveOnly`) or always-visible labels (`Always`).
//! - Optional deselection to `None` (`allow_deselect(true)`).
//! - Zero-dependency 3-beat temporary keyboard focus cursor ring driven directly by
//!   `creo_ui::tokens::RHYTHM_TEMPO_BPM` (`3 * 60 / 82.7 ≈ 2.18s`), fading cleanly away so arrow-key
//!   or `Tab` navigation never leaves a permanently stuck focus border.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

use creo_ui::tokens;
use gpui::{
    App, BorderStyle, Bounds, ClickEvent, Corners, CursorStyle, Edges, Element, ElementId,
    FocusHandle, FontWeight, Global, GlobalElementId, InteractiveElement, IntoElement, LayoutId,
    ParentElement, Pixels, RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement, Style,
    Styled, Toggled, Window, WindowId, div, fill, point, prelude::FluentBuilder as _, px, quad,
    size,
};

use crate::primitives::icon::{CreoIcon, CreoIconName, CreoIconSize};
use crate::theme::{
    CreoAppThemeExt, apply_creo_ui_font, logical_px, on_solid_fill, readable_brand_text, to_rgba,
};

pub const CREO_PILL_GLIDE_MS: f32 = 280.0;
pub const CREO_PILL_INK_FLIP_RATIO: f32 = 0.42;
pub const CREO_PILL_CURSOR_BEATS: f32 = 3.0;
const STALE_CACHE_TTL: Duration = Duration::from_secs(60);
const MAX_CACHE_ENTRIES_BEFORE_GC: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoPillGroupTone {
    #[default]
    Brand,
    Surface,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoPillGroupSize {
    S,
    #[default]
    M,
    L,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoPillLabelDisplay {
    /// Expand text label only on the active item (inactive items with icons collapse to icon-only).
    #[default]
    ActiveOnly,
    /// Always display text labels on every item.
    Always,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreoPillItem {
    pub id: SharedString,
    pub label: SharedString,
    pub aria_label: Option<SharedString>,
    pub icon: Option<CreoIconName>,
    pub badge: Option<SharedString>,
    pub disabled: bool,
}

impl CreoPillItem {
    #[must_use]
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            aria_label: None,
            icon: None,
            badge: None,
            disabled: false,
        }
    }

    #[must_use]
    pub const fn icon(mut self, icon: CreoIconName) -> Self {
        self.icon = Some(icon);
        self
    }

    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn resolved_aria_label(&self) -> SharedString {
        self.aria_label
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.label.clone())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CreoPillRail {
    pub id: SharedString,
    pub aria_label: Option<SharedString>,
    pub subtle: bool,
    pub items: Vec<CreoPillItem>,
}

impl CreoPillRail {
    #[must_use]
    pub fn new(id: impl Into<SharedString>, items: impl IntoIterator<Item = CreoPillItem>) -> Self {
        Self {
            id: id.into(),
            aria_label: None,
            subtle: false,
            items: items.into_iter().collect(),
        }
    }

    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn subtle(mut self, subtle: bool) -> Self {
        self.subtle = subtle;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CreoPillGroupMetrics {
    pub rail_height_px: f32,
    pub item_height_px: f32,
    pub rail_pad_px: f32,
    pub expanded_pad_x_px: f32,
    pub icon_only_pad_x_px: f32,
    pub font_px: f32,
    pub icon_size: CreoIconSize,
}

#[must_use]
pub const fn pill_group_metrics(size: CreoPillGroupSize) -> CreoPillGroupMetrics {
    match size {
        CreoPillGroupSize::S => CreoPillGroupMetrics {
            rail_height_px: 28.0,
            item_height_px: 20.0,
            rail_pad_px: 3.0,
            expanded_pad_x_px: 9.0,
            icon_only_pad_x_px: 6.5,
            font_px: 11.0,
            icon_size: CreoIconSize::Xs,
        },
        CreoPillGroupSize::M => CreoPillGroupMetrics {
            rail_height_px: 32.0,
            item_height_px: 24.0,
            rail_pad_px: 3.0,
            expanded_pad_x_px: 11.0,
            icon_only_pad_x_px: 8.0,
            font_px: tokens::TYPOGRAPHY_SIZE_XS,
            icon_size: CreoIconSize::Xs,
        },
        CreoPillGroupSize::L => CreoPillGroupMetrics {
            rail_height_px: 38.0,
            item_height_px: 30.0,
            rail_pad_px: 3.0,
            expanded_pad_x_px: 14.0,
            icon_only_pad_x_px: 10.0,
            font_px: tokens::TYPOGRAPHY_SIZE_S,
            icon_size: CreoIconSize::S,
        },
    }
}

/// Synchro Glide easing (`1 - (1 - t)^3.4`).
#[must_use]
pub fn ease_out_pill_glide(t: f32) -> f32 {
    if !t.is_finite() {
        return 1.0;
    }
    let clamped = t.clamp(0.0, 1.0);
    1.0 - (1.0 - clamped).powf(3.4)
}

/// Duration in milliseconds of the 3-beat temporary keyboard cursor decay from DTCG `RHYTHM_TEMPO_BPM`.
#[must_use]
pub fn pill_cursor_decay_ms(bpm: f32, beats: f32) -> f32 {
    let safe_bpm = if bpm.is_finite() && bpm > 0.0 {
        bpm
    } else {
        tokens::RHYTHM_TEMPO_BPM
    };
    let safe_beats = if beats.is_finite() && beats > 0.0 {
        beats
    } else {
        CREO_PILL_CURSOR_BEATS
    };
    (safe_beats * 60_000.0) / safe_bpm
}

/// Opacity (`0.0..=1.0`) of the temporary keyboard focus cursor ring at `elapsed_ms`.
/// Holds full brightness for the first 28% of the 3-beat window, then decays smoothly to `0.0`.
#[must_use]
pub fn pill_cursor_ring_opacity(elapsed_ms: f32, total_ms: f32) -> f32 {
    if !elapsed_ms.is_finite() || elapsed_ms < 0.0 || !total_ms.is_finite() || total_ms <= 0.0 {
        return 0.0;
    }
    if elapsed_ms >= total_ms {
        return 0.0;
    }
    let hold_ms = total_ms * 0.28;
    if elapsed_ms <= hold_ms {
        return 1.0;
    }
    let fade_t = ((elapsed_ms - hold_ms) / (total_ms - hold_ms).max(1.0)).clamp(0.0, 1.0);
    let inv = 1.0 - fade_t;
    inv * inv
}

/// Resolve the first or last enabled pill ID across rails (`first == true` -> Home, `false` -> End).
#[must_use]
pub fn boundary_enabled_pill_id(rails: &[CreoPillRail], first: bool) -> Option<SharedString> {
    let mut iter = rails
        .iter()
        .flat_map(|r| r.items.iter())
        .filter(|i| !i.disabled)
        .map(|i| &i.id);
    if first {
        iter.next().cloned()
    } else {
        iter.next_back().cloned()
    }
}

/// Resolve the single roving tab-stop ID (active enabled item, or first enabled item if `selected` is `None`/disabled/missing).
#[must_use]
pub fn resolve_roving_pill_id(
    rails: &[CreoPillRail],
    selected: Option<&str>,
) -> Option<SharedString> {
    if let Some(sel) = selected {
        let valid = rails
            .iter()
            .flat_map(|r| r.items.iter())
            .any(|i| !i.disabled && i.id.as_ref() == sel);
        if valid {
            return Some(SharedString::from(sel.to_owned()));
        }
    }
    boundary_enabled_pill_id(rails, true)
}

/// Navigate across rails, skipping disabled items and wrapping cleanly at the ends.
#[must_use]
pub fn next_enabled_pill_id(
    rails: &[CreoPillRail],
    current: Option<&str>,
    delta: isize,
) -> Option<SharedString> {
    if delta == 0 {
        return current.map(|s| SharedString::from(s.to_owned()));
    }
    let enabled: Vec<&SharedString> = rails
        .iter()
        .flat_map(|r| r.items.iter())
        .filter(|i| !i.disabled)
        .map(|i| &i.id)
        .collect();
    if enabled.is_empty() {
        return None;
    }
    let Some(cur) = current else {
        return Some(if delta > 0 {
            (*enabled[0]).clone()
        } else {
            (*enabled[enabled.len() - 1]).clone()
        });
    };
    let Some(idx) = enabled.iter().position(|id| id.as_ref() == cur) else {
        return Some((*enabled[0]).clone());
    };
    let len = enabled.len();
    let step = if delta > 0 { 1 } else { len - 1 };
    Some((*enabled[(idx + step) % len]).clone())
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct LocalRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl LocalRect {
    fn lerp(self, to: Self, e: f32) -> Self {
        Self {
            x: self.x + (to.x - self.x) * e,
            y: self.y + (to.y - self.y) * e,
            w: self.w + (to.w - self.w) * e,
            h: self.h + (to.h - self.h) * e,
        }
    }
}

type PillGroupKey = (WindowId, ElementId);

struct PillGroupAnimState {
    last_seen_at: Instant,
    cluster_origin: Option<(f32, f32)>,
    rail_rects: Vec<(LocalRect, bool)>,
    item_rects: HashMap<SharedString, LocalRect>,
    focus_handles: HashMap<SharedString, FocusHandle>,
    was_focused: HashMap<SharedString, bool>,
    last_selected: Option<SharedString>,
    glide_from: Option<LocalRect>,
    glide_started_at: Option<Instant>,
    current_indicator: Option<LocalRect>,
    cursor_target: Option<SharedString>,
    cursor_armed_at: Option<Instant>,
}

impl Default for PillGroupAnimState {
    fn default() -> Self {
        Self {
            last_seen_at: Instant::now(),
            cluster_origin: None,
            rail_rects: Vec::new(),
            item_rects: HashMap::new(),
            focus_handles: HashMap::new(),
            was_focused: HashMap::new(),
            last_selected: None,
            glide_from: None,
            glide_started_at: None,
            current_indicator: None,
            cursor_target: None,
            cursor_armed_at: None,
        }
    }
}

/// Pure helper determining whether the active pill's foreground ink should render in inverted/active
/// contrast (`true`) or wait until the 42% mid-flight point of an active glide (`false`).
///
/// When transitioning from `None` or from an unmounted/deleted selection (`had_visible_indicator == false`),
/// there is no origin pill to glide from, so active ink engages immediately on frame 0.
fn is_pill_ink_ready(
    reduced_motion: bool,
    has_live_selected: bool,
    selection_changed: bool,
    had_visible_indicator: bool,
    glide_elapsed_ms: Option<f32>,
) -> bool {
    if reduced_motion || !has_live_selected {
        return true;
    }
    if selection_changed {
        return !had_visible_indicator;
    }
    if let Some(elapsed_ms) = glide_elapsed_ms {
        return elapsed_ms >= CREO_PILL_GLIDE_MS * CREO_PILL_INK_FLIP_RATIO;
    }
    true
}

#[derive(Default)]
struct PillGroupAnimCache(HashMap<PillGroupKey, PillGroupAnimState>);
impl Global for PillGroupAnimCache {}

struct RailBoundsProbe {
    key: PillGroupKey,
    subtle: bool,
}

impl Element for RailBoundsProbe {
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
        style.position = gpui::Position::Absolute;
        style.inset = gpui::Edges::all(px(0.0).into());
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let cache = cx.default_global::<PillGroupAnimCache>();
        let st = cache.0.entry(self.key.clone()).or_default();
        let (ox, oy) = st.cluster_origin.unwrap_or((0.0, 0.0));
        let rect = LocalRect {
            x: f32::from(bounds.left()) - ox,
            y: f32::from(bounds.top()) - oy,
            w: f32::from(bounds.size.width),
            h: f32::from(bounds.size.height),
        };
        st.rail_rects.push((rect, self.subtle));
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

struct ItemBoundsProbe {
    key: PillGroupKey,
    item_id: SharedString,
}

impl Element for ItemBoundsProbe {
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
        style.position = gpui::Position::Absolute;
        style.inset = gpui::Edges::all(px(0.0).into());
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let cache = cx.default_global::<PillGroupAnimCache>();
        let st = cache.0.entry(self.key.clone()).or_default();
        let (ox, oy) = st.cluster_origin.unwrap_or((0.0, 0.0));
        let rect = LocalRect {
            x: f32::from(bounds.left()) - ox,
            y: f32::from(bounds.top()) - oy,
            w: f32::from(bounds.size.width),
            h: f32::from(bounds.size.height),
        };
        st.item_rects.insert(self.item_id.clone(), rect);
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

fn paint_bordered_capsule(
    window: &mut Window,
    origin: (f32, f32),
    rect: LocalRect,
    fill_color: Rgba,
    border_color: Option<Rgba>,
    border_px: f32,
) {
    if rect.w <= 0.5 || rect.h <= 0.5 {
        return;
    }
    let has_fill = fill_color.a > 0.002;
    let active_border = border_color.filter(|bc| border_px > 0.0 && bc.a > 0.002);
    if !has_fill && active_border.is_none() {
        return;
    }

    let bounds = Bounds::new(
        point(px(origin.0 + rect.x), px(origin.1 + rect.y)),
        size(px(rect.w), px(rect.h)),
    );
    let radii = Corners::all(px(rect.h * 0.5));
    let bg = if has_fill {
        fill_color
    } else {
        Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        }
    };

    if let Some(bc) = active_border {
        window.paint_quad(quad(
            bounds,
            radii,
            bg,
            Edges::all(px(border_px)),
            bc,
            BorderStyle::Solid,
        ));
    } else {
        let mut body = fill(bounds, bg);
        body.corner_radii = radii;
        window.paint_quad(body);
    }
}

struct PillGroupUnderlayElement {
    key: PillGroupKey,
    selected: Option<SharedString>,
    reduced_motion: bool,
    tempo_bpm: f32,
    rail_bg: Rgba,
    rail_subtle_bg: Rgba,
    rail_border: Rgba,
    indicator_fill: Rgba,
    indicator_border: Option<Rgba>,
    cursor_ring_color: Rgba,
}

impl Element for PillGroupUnderlayElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some((self.key.1.clone(), SharedString::from("underlay")).into())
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
        style.position = gpui::Position::Absolute;
        style.inset = gpui::Edges::all(px(0.0).into());
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let now = Instant::now();
        let cache = cx.default_global::<PillGroupAnimCache>();
        if cache.0.len() > MAX_CACHE_ENTRIES_BEFORE_GC {
            cache.0.retain(|k, v| {
                *k == self.key || now.saturating_duration_since(v.last_seen_at) < STALE_CACHE_TTL
            });
        }
        let st = cache.0.entry(self.key.clone()).or_default();
        st.last_seen_at = now;
        st.cluster_origin = Some((f32::from(bounds.left()), f32::from(bounds.top())));
        // Clear per-frame measured geometry before child RailBoundsProbe / ItemBoundsProbe prepaint runs
        // so dynamically removed rails or items never leave stale ghost rects or leak memory.
        st.rail_rects.clear();
        st.item_rects.clear();
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = (f32::from(bounds.left()), f32::from(bounds.top()));
        let now = Instant::now();
        let mut needs_next_frame = false;

        let (rails_snapshot, indicator_rect, cursor_ring_rect_and_alpha) = {
            let cache = cx.default_global::<PillGroupAnimCache>();
            let st = cache.0.entry(self.key.clone()).or_default();

            if st.last_selected != self.selected {
                let prev_indicator = st.current_indicator;
                st.last_selected = self.selected.clone();
                if self.selected.is_some() && prev_indicator.is_some() && !self.reduced_motion {
                    st.glide_from = prev_indicator;
                    st.glide_started_at = Some(now);
                } else {
                    st.glide_from = None;
                    st.glide_started_at = None;
                }
            }

            let target_rect = self
                .selected
                .as_ref()
                .and_then(|id| st.item_rects.get(id).copied());

            let computed_ind = match (target_rect, st.glide_from, st.glide_started_at) {
                (Some(target), Some(from), Some(started)) if !self.reduced_motion => {
                    let elapsed_ms = now.saturating_duration_since(started).as_secs_f32() * 1000.0;
                    if elapsed_ms < CREO_PILL_GLIDE_MS + 40.0 {
                        needs_next_frame = true;
                        let e =
                            ease_out_pill_glide((elapsed_ms / CREO_PILL_GLIDE_MS).clamp(0.0, 1.0));
                        Some(from.lerp(target, e))
                    } else {
                        st.glide_from = None;
                        st.glide_started_at = None;
                        Some(target)
                    }
                }
                (Some(target), _, _) => {
                    st.glide_from = None;
                    st.glide_started_at = None;
                    Some(target)
                }
                (None, _, _) => {
                    st.glide_from = None;
                    st.glide_started_at = None;
                    None
                }
            };
            st.current_indicator = computed_ind;

            let total_cursor_ms = pill_cursor_decay_ms(self.tempo_bpm, CREO_PILL_CURSOR_BEATS);
            let cursor_draw = if let (Some(cid), Some(armed_at)) =
                (st.cursor_target.clone(), st.cursor_armed_at)
            {
                if let Some(target_r) = st.item_rects.get(&cid).copied() {
                    let elapsed_ms = now.saturating_duration_since(armed_at).as_secs_f32() * 1000.0;
                    let alpha = pill_cursor_ring_opacity(elapsed_ms, total_cursor_ms);
                    if alpha > 0.005 {
                        needs_next_frame = true;
                        Some((target_r, alpha))
                    } else {
                        st.cursor_target = None;
                        st.cursor_armed_at = None;
                        None
                    }
                } else {
                    st.cursor_target = None;
                    st.cursor_armed_at = None;
                    None
                }
            } else {
                None
            };

            (st.rail_rects.clone(), computed_ind, cursor_draw)
        };

        // 1. Paint capsule rails
        for (rail_rect, subtle) in rails_snapshot {
            paint_bordered_capsule(
                window,
                origin,
                rail_rect,
                if subtle {
                    self.rail_subtle_bg
                } else {
                    self.rail_bg
                },
                Some(self.rail_border),
                1.0,
            );
        }

        // 2. Paint gliding background pill indicator (above rails, below foreground text/icons)
        if let Some(ind_rect) = indicator_rect {
            paint_bordered_capsule(
                window,
                origin,
                ind_rect,
                self.indicator_fill,
                self.indicator_border,
                if self.indicator_border.is_some() {
                    1.0
                } else {
                    0.0
                },
            );
        }

        // 3. Paint 3-beat temporary keyboard focus cursor ring (fades smoothly to 0 on beat 3)
        if let Some((crect, alpha)) = cursor_ring_rect_and_alpha {
            let expanded = LocalRect {
                x: crect.x - 2.5,
                y: crect.y - 2.5,
                w: crect.w + 5.0,
                h: crect.h + 5.0,
            };
            paint_bordered_capsule(
                window,
                origin,
                expanded,
                Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                },
                Some(
                    self.cursor_ring_color
                        .alpha(self.cursor_ring_color.a * alpha),
                ),
                2.0,
            );
        }

        if needs_next_frame {
            window.request_animation_frame();
        }
    }
}

type PillSelectHandler = Rc<dyn Fn(&Option<SharedString>, &mut Window, &mut App) + 'static>;

/// Cross-rail gliding pill button group with Rhythm 3-beat temporary focus cursor ring.
///
/// Each mounted `CreoPillGroup` instance within the same `Window` must be given a distinct `id`
/// (`ElementId`), since cross-frame glide geometry, `FocusHandle`s, and 3-beat cursor decay state
/// are keyed by `(WindowId, ElementId)`.
#[derive(IntoElement)]
pub struct CreoPillGroup {
    id: ElementId,
    rails: Vec<CreoPillRail>,
    selected: Option<SharedString>,
    tone: CreoPillGroupTone,
    size: CreoPillGroupSize,
    label_display: CreoPillLabelDisplay,
    allow_deselect: bool,
    tempo_bpm: f32,
    aria_label: Option<SharedString>,
    on_select: Option<PillSelectHandler>,
}

impl CreoPillGroup {
    /// Construct a single-rail `CreoPillGroup` (`id` must be unique per `Window`).
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = CreoPillItem>,
        selected: Option<impl Into<SharedString>>,
    ) -> Self {
        Self::from_rails(
            id,
            [CreoPillRail::new("primary", items)],
            selected.map(Into::into),
        )
    }

    /// Construct a multi-rail `CreoPillGroup` whose active background pill glides across rails
    /// (`id` must be unique per `Window`).
    #[must_use]
    pub fn from_rails(
        id: impl Into<ElementId>,
        rails: impl IntoIterator<Item = CreoPillRail>,
        selected: Option<impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            rails: rails.into_iter().collect(),
            selected: selected.map(Into::into),
            tone: CreoPillGroupTone::Brand,
            size: CreoPillGroupSize::M,
            label_display: CreoPillLabelDisplay::ActiveOnly,
            allow_deselect: false,
            tempo_bpm: tokens::RHYTHM_TEMPO_BPM,
            aria_label: None,
            on_select: None,
        }
    }

    #[must_use]
    pub const fn tone(mut self, tone: CreoPillGroupTone) -> Self {
        self.tone = tone;
        self
    }

    #[must_use]
    pub const fn size(mut self, size: CreoPillGroupSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn label_display(mut self, display: CreoPillLabelDisplay) -> Self {
        self.label_display = display;
        self
    }

    #[must_use]
    pub const fn allow_deselect(mut self, allow: bool) -> Self {
        self.allow_deselect = allow;
        self
    }

    #[must_use]
    pub const fn tempo_bpm(mut self, bpm: f32) -> Self {
        self.tempo_bpm = bpm;
        self
    }

    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(&Option<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CreoPillGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let reduced_motion = cx.creo_reduced_motion();
        let metrics = pill_group_metrics(self.size);
        let win_id = window.window_handle().window_id();
        let group_key: PillGroupKey = (win_id, self.id.clone());

        let live_item_ids: HashSet<SharedString> = self
            .rails
            .iter()
            .flat_map(|r| r.items.iter().map(|i| i.id.clone()))
            .collect();
        let enabled_item_ids: HashSet<SharedString> = self
            .rails
            .iter()
            .flat_map(|r| r.items.iter().filter(|i| !i.disabled).map(|i| i.id.clone()))
            .collect();

        // Provision / prune FocusHandles, detect keyboard `Tab` focus-in / focus-out, and check 42% ink flip
        let (focus_handles_map, focused_enabled_id, ink_ready) = {
            let mut handles_out = HashMap::with_capacity(live_item_ids.len());
            for id in &live_item_ids {
                let existing = cx
                    .default_global::<PillGroupAnimCache>()
                    .0
                    .get(&group_key)
                    .and_then(|st| st.focus_handles.get(id).cloned());
                let handle = existing.unwrap_or_else(|| cx.focus_handle());
                handles_out.insert(id.clone(), handle);
            }

            let cache = cx.default_global::<PillGroupAnimCache>();
            let st = cache.0.entry(group_key.clone()).or_default();
            st.focus_handles = handles_out.clone();
            st.was_focused.retain(|k, _| live_item_ids.contains(k));

            let keyboard_modality = window.last_input_was_keyboard();
            let mut focused_enabled: Option<SharedString> = None;
            let mut any_now_focused = false;
            let mut any_blurred = false;
            let mut visited = HashSet::with_capacity(live_item_ids.len());

            for rail in &self.rails {
                for item in &rail.items {
                    if !visited.insert(item.id.clone()) {
                        continue;
                    }
                    let Some(handle) = handles_out.get(&item.id) else {
                        continue;
                    };
                    let now_focused = handle.is_focused(window);
                    let prev_focused = st
                        .was_focused
                        .insert(item.id.clone(), now_focused)
                        .unwrap_or(false);
                    if now_focused {
                        any_now_focused = true;
                        if !item.disabled && focused_enabled.is_none() {
                            focused_enabled = Some(item.id.clone());
                        }
                    } else if prev_focused {
                        any_blurred = true;
                    }
                    if now_focused && !prev_focused && !item.disabled {
                        if keyboard_modality {
                            if st.cursor_target.as_ref() != Some(&item.id)
                                || st.cursor_armed_at.is_none()
                            {
                                st.cursor_target = Some(item.id.clone());
                                st.cursor_armed_at = Some(Instant::now());
                            }
                        } else {
                            st.cursor_target = None;
                            st.cursor_armed_at = None;
                        }
                    }
                }
            }

            if (any_blurred && !any_now_focused)
                || st
                    .cursor_target
                    .as_ref()
                    .is_some_and(|cid| !enabled_item_ids.contains(cid))
            {
                st.cursor_target = None;
                st.cursor_armed_at = None;
            }

            let has_live_selected = self
                .selected
                .as_ref()
                .is_some_and(|id| live_item_ids.contains(id));
            let glide_elapsed_ms = st.glide_started_at.map(|started| {
                Instant::now()
                    .saturating_duration_since(started)
                    .as_secs_f32()
                    * 1000.0
            });
            let ready = is_pill_ink_ready(
                reduced_motion,
                has_live_selected,
                st.last_selected != self.selected,
                st.current_indicator.is_some(),
                glide_elapsed_ms,
            );
            (handles_out, focused_enabled, ready)
        };

        let roving_target_id = resolve_roving_pill_id(
            &self.rails,
            focused_enabled_id.as_deref().or(self.selected.as_deref()),
        );

        let (indicator_fill, indicator_border, active_fg) = match self.tone {
            CreoPillGroupTone::Brand => (
                to_rgba(theme.brand_primary),
                None,
                on_solid_fill(theme.brand_primary),
            ),
            CreoPillGroupTone::Surface => (
                to_rgba(theme.surface_surface),
                Some(to_rgba(theme.surface_border_subtle)),
                readable_brand_text(&theme, theme.surface_surface),
            ),
        };

        let mut root = apply_creo_ui_font(
            div()
                .id(self.id.clone())
                .relative()
                .flex()
                .items_center()
                .gap(logical_px(tokens::SPACING_S))
                .child(PillGroupUnderlayElement {
                    key: group_key.clone(),
                    selected: self.selected.clone(),
                    reduced_motion,
                    tempo_bpm: self.tempo_bpm,
                    rail_bg: to_rgba(theme.surface_bg_subtle).alpha(0.86),
                    rail_subtle_bg: to_rgba(theme.surface_bg_subtle).alpha(0.64),
                    rail_border: to_rgba(theme.surface_border).alpha(0.75),
                    indicator_fill,
                    indicator_border,
                    cursor_ring_color: to_rgba(theme.focus_ring_color),
                }),
            window,
            cx,
        );

        if let Some(label) = self.aria_label {
            root = root.aria_label(label);
        }

        let shared_rails: Rc<[CreoPillRail]> = self.rails.clone().into();
        let selected_id = self.selected.clone();
        let allow_deselect = self.allow_deselect;
        let label_display = self.label_display;
        let on_select = self.on_select;
        let group_id = self.id;

        for (rail_idx, rail) in self.rails.into_iter().enumerate() {
            let mut rail_el = div()
                .id((
                    group_id.clone(),
                    SharedString::from(format!("rail-{rail_idx}")),
                ))
                .relative()
                .role(Role::Group)
                .flex()
                .items_center()
                .gap(logical_px(2.0))
                .h(logical_px(metrics.rail_height_px))
                .p(logical_px(metrics.rail_pad_px))
                .rounded(logical_px(tokens::RADIUS_FULL))
                .child(RailBoundsProbe {
                    key: group_key.clone(),
                    subtle: rail.subtle,
                });

            if let Some(rl) = rail.aria_label {
                rail_el = rail_el.aria_label(rl);
            }

            for item in rail.items {
                let item_id = item.id.clone();
                let is_active = selected_id.as_ref() == Some(&item_id);
                let has_active_ink = is_active && ink_ready;
                let has_icon = item.icon.is_some();
                let show_label =
                    !has_icon || label_display == CreoPillLabelDisplay::Always || is_active;
                let pad_x = if show_label {
                    metrics.expanded_pad_x_px
                } else {
                    metrics.icon_only_pad_x_px
                };
                let fg = if has_active_ink {
                    active_fg
                } else {
                    to_rgba(theme.text_secondary)
                };
                let hover_fg = to_rgba(theme.text_primary);
                let hover_bg = to_rgba(theme.surface_surface).alpha(0.62);

                let mut btn = div()
                    .id((
                        group_id.clone(),
                        SharedString::from(format!("pill-{}", item_id)),
                    ))
                    .relative()
                    .role(Role::Button)
                    .aria_label(item.resolved_aria_label())
                    .aria_toggled(if is_active {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(logical_px(if show_label && has_icon { 5.0 } else { 0.0 }))
                    .h(logical_px(metrics.item_height_px))
                    .px(logical_px(pad_x))
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .text_color(fg)
                    .text_size(logical_px(metrics.font_px))
                    .font_weight(if is_active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .child(ItemBoundsProbe {
                        key: group_key.clone(),
                        item_id: item_id.clone(),
                    });

                if let Some(icon_name) = item.icon {
                    btn = btn.child(CreoIcon::new(icon_name).size(metrics.icon_size).color(fg));
                }
                if show_label {
                    btn = btn.child(item.label.clone());
                }
                if let Some(badge) = item.badge.filter(|b| !b.is_empty()) {
                    btn = btn.child(
                        div()
                            .pl(logical_px(3.0))
                            .text_size(logical_px((metrics.font_px - 1.0).max(10.0)))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(badge),
                    );
                }

                if item.disabled {
                    if let Some(handle) = focus_handles_map.get(&item_id) {
                        let _ = handle.clone().tab_stop(false);
                    }
                    btn = btn.opacity(0.45).cursor(CursorStyle::Arrow);
                } else {
                    let is_roving_stop = roving_target_id.as_ref() == Some(&item_id);
                    if let Some(handle) = focus_handles_map.get(&item_id) {
                        let configured = handle.clone().tab_stop(is_roving_stop);
                        btn = btn.track_focus(&configured);
                    }
                    btn = btn.cursor_pointer().when(!is_active, move |s| {
                        s.hover(move |h| h.text_color(hover_fg).bg(hover_bg))
                    });

                    let click_handler = on_select.clone();
                    let click_id = item_id.clone();
                    let click_cur = selected_id.clone();
                    let click_gkey = group_key.clone();
                    let key_handler = on_select.clone();
                    let key_rails = shared_rails.clone();
                    let key_id = item_id.clone();
                    let key_cur = selected_id.clone();
                    let key_gkey = group_key.clone();

                    btn = btn
                        .on_click(move |ev, win, cx| {
                            let is_kb_click = matches!(ev, ClickEvent::Keyboard(_));
                            {
                                let st = cx
                                    .default_global::<PillGroupAnimCache>()
                                    .0
                                    .entry(click_gkey.clone())
                                    .or_default();
                                if is_kb_click {
                                    st.cursor_target = Some(click_id.clone());
                                    st.cursor_armed_at = Some(Instant::now());
                                } else {
                                    st.cursor_target = None;
                                    st.cursor_armed_at = None;
                                }
                            }
                            let Some(cb) = click_handler.as_ref() else {
                                if is_kb_click {
                                    win.refresh();
                                }
                                return;
                            };
                            let next = if click_cur.as_ref() == Some(&click_id) {
                                if allow_deselect {
                                    None
                                } else {
                                    if is_kb_click {
                                        win.refresh();
                                    }
                                    return;
                                }
                            } else {
                                Some(click_id.clone())
                            };
                            cb(&next, win, cx);
                            win.refresh();
                        })
                        .on_key_down(move |ev, win, cx| {
                            let key_str = ev.keystroke.key.as_str();
                            let target_id = match key_str {
                                "left" | "up" => {
                                    next_enabled_pill_id(&key_rails, Some(key_id.as_ref()), -1)
                                }
                                "right" | "down" => {
                                    next_enabled_pill_id(&key_rails, Some(key_id.as_ref()), 1)
                                }
                                "home" => boundary_enabled_pill_id(&key_rails, true),
                                "end" => boundary_enabled_pill_id(&key_rails, false),
                                _ => return,
                            };

                            if let Some(next_id) = target_id {
                                let next_handle = {
                                    let st = cx
                                        .default_global::<PillGroupAnimCache>()
                                        .0
                                        .entry(key_gkey.clone())
                                        .or_default();
                                    st.cursor_target = Some(next_id.clone());
                                    st.cursor_armed_at = Some(Instant::now());
                                    st.was_focused.insert(next_id.clone(), true);
                                    st.focus_handles.get(&next_id).cloned()
                                };
                                if let Some(handle) = next_handle {
                                    win.focus(&handle, cx);
                                }
                                if let Some(cb) = key_handler.as_ref()
                                    && key_cur.as_ref() != Some(&next_id)
                                {
                                    cb(&Some(next_id), win, cx);
                                }
                                win.refresh();
                            }
                        });
                }

                rail_el = rail_el.child(btn);
            }

            root = root.child(rail_el);
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synchro_glide_easing_and_three_beat_cursor_decay_match_web_and_swift() {
        assert!((ease_out_pill_glide(0.0) - 0.0).abs() < 1e-6);
        assert!((ease_out_pill_glide(1.0) - 1.0).abs() < 1e-6);
        assert!(ease_out_pill_glide(0.5) > 0.85);

        let default_ms = pill_cursor_decay_ms(tokens::RHYTHM_TEMPO_BPM, 3.0);
        assert!((default_ms - 2176.5417).abs() < 0.1);
        assert!((pill_cursor_decay_ms(120.0, 3.0) - 1500.0).abs() < 0.01);

        // Ring holds 1.0 in early beats and fades to 0.0 by beat 3
        assert_eq!(pill_cursor_ring_opacity(100.0, default_ms), 1.0);
        let mid_alpha = pill_cursor_ring_opacity(default_ms * 0.65, default_ms);
        assert!(mid_alpha > 0.0 && mid_alpha < 1.0);
        assert_eq!(pill_cursor_ring_opacity(default_ms, default_ms), 0.0);
        assert_eq!(pill_cursor_ring_opacity(default_ms + 50.0, default_ms), 0.0);
    }

    #[test]
    fn cross_rail_navigation_home_end_and_roving_stop_skip_disabled() {
        let rails = vec![
            CreoPillRail::new(
                "flow",
                [
                    CreoPillItem::new("atlas", "Atlas"),
                    CreoPillItem::new("locked", "Locked").disabled(true),
                    CreoPillItem::new("memory", "Memory"),
                ],
            ),
            CreoPillRail::new(
                "views",
                [
                    CreoPillItem::new("actions", "Actions"),
                    CreoPillItem::new("orbit", "Orbit").aria_label("Orbit View"),
                ],
            )
            .subtle(true),
        ];

        assert_eq!(
            next_enabled_pill_id(&rails, Some("atlas"), 1).as_deref(),
            Some("memory")
        );
        assert_eq!(
            next_enabled_pill_id(&rails, Some("memory"), 1).as_deref(),
            Some("actions")
        );
        assert_eq!(
            next_enabled_pill_id(&rails, Some("orbit"), 1).as_deref(),
            Some("atlas")
        );
        assert_eq!(
            next_enabled_pill_id(&rails, Some("atlas"), -1).as_deref(),
            Some("orbit")
        );
        assert_eq!(
            boundary_enabled_pill_id(&rails, true).as_deref(),
            Some("atlas")
        );
        assert_eq!(
            boundary_enabled_pill_id(&rails, false).as_deref(),
            Some("orbit")
        );
        // Roving tab-stop falls back cleanly when selected is None, disabled, or deleted
        assert_eq!(
            resolve_roving_pill_id(&rails, Some("memory")).as_deref(),
            Some("memory")
        );
        assert_eq!(
            resolve_roving_pill_id(&rails, None).as_deref(),
            Some("atlas")
        );
        assert_eq!(
            resolve_roving_pill_id(&rails, Some("locked")).as_deref(),
            Some("atlas")
        );
        assert_eq!(
            resolve_roving_pill_id(&rails, Some("deleted-id")).as_deref(),
            Some("atlas")
        );
        // Focused item takes precedence over `selected: None` after `allow_deselect` toggle
        let focused_enabled_id = Some("orbit");
        let selected_after_deselect: Option<&str> = None;
        assert_eq!(
            resolve_roving_pill_id(&rails, focused_enabled_id.or(selected_after_deselect))
                .as_deref(),
            Some("orbit")
        );
        assert_eq!(
            rails[1].items[1].resolved_aria_label().as_ref(),
            "Orbit View"
        );

        // Ink flip state machine: immediate when appearing from None or deleted/unmounted selection,
        // delayed until 42% (117.6ms) only when gliding from an already-visible indicator pill.
        assert!(is_pill_ink_ready(false, true, true, false, None));
        assert!(!is_pill_ink_ready(false, true, true, true, None));
        assert!(!is_pill_ink_ready(false, true, false, true, Some(50.0)));
        assert!(is_pill_ink_ready(false, true, false, true, Some(125.0)));
        assert!(is_pill_ink_ready(true, true, true, true, Some(0.0)));
    }
}
