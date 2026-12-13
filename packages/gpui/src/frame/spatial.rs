//! 2.5D Depth-Deck & Edge Peek spatial transitions with automatic `reduced_motion` bypass.
//!
//! Designed so text remains subpixel-crisp (no 3D perspective blur or scale raster jitter):
//! - **Depth-Deck (`with_deck_enter` / `animate_deck_enter`)**: combines `opacity` (`0.25 -> 1.0`) with
//!   a non-reflowing `position: relative` vertical offset (`+10px -> 0px` for [`DeckDirection::Down`],
//!   `-10px -> 0px` for [`DeckDirection::Up`]) driven by [`CubicBezier::CREO_SPATIAL`] (`220ms`) or
//!   [`SpringConfig::SNAPPY`].
//! - **Edge Peek (`with_panel_reveal` / `with_panel_extent`)**: expands or slides sidebars, drawers,
//!   and inspector strips along [`PeekAxis::Horizontal`] or [`PeekAxis::Vertical`] using
//!   [`SpringConfig::CRITICALLY_DAMPED`] (zero layout overshoot).
//! - **Accessibility (`reduced_motion: true`)**: completely bypasses `with_animation` and returns the
//!   final-state element immediately without scheduling animation frames.
// Action: mem_1ChuBaQK4WtBBNT1epetgL

use std::time::Duration;

use gpui::{Animation, AnimationExt, AnyElement, ElementId, IntoElement, Styled};

use crate::{
    frame::{
        easing::CubicBezier,
        spring::{SpringConfig, lerp, lerp_clamped01},
    },
    theme::logical_px,
};

/// 5-step Creo DTCG motion durations & spatial offset constants synchronized with `creo_ui::tokens`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreoMotionTokens;

impl CreoMotionTokens {
    /// `tokens::MOTION_DURATION_INSTANT` (`80ms`).
    pub const DURATION_INSTANT_MS: u64 = 80;
    /// `tokens::MOTION_DURATION_FAST` (`160ms`).
    pub const DURATION_FAST_MS: u64 = 160;
    /// `tokens::MOTION_DURATION_NORMAL` (`220ms` — 5-step center, default Depth-Deck transition).
    pub const DURATION_NORMAL_MS: u64 = 220;
    /// `tokens::MOTION_DURATION_SLOW` (`320ms` — Frame morph / modal entry).
    pub const DURATION_SLOW_MS: u64 = 320;
    /// `tokens::MOTION_DURATION_LAZY` (`480ms` — deliberate large layout reveal).
    pub const DURATION_LAZY_MS: u64 = 480;

    pub const INSTANT: Duration = Duration::from_millis(Self::DURATION_INSTANT_MS);
    pub const FAST: Duration = Duration::from_millis(Self::DURATION_FAST_MS);
    pub const NORMAL: Duration = Duration::from_millis(Self::DURATION_NORMAL_MS);
    pub const SLOW: Duration = Duration::from_millis(Self::DURATION_SLOW_MS);
    pub const LAZY: Duration = Duration::from_millis(Self::DURATION_LAZY_MS);

    /// Starting opacity (`0.25`) for Depth-Deck content transitions.
    pub const DECK_ENTER_OPACITY_FROM: f32 = 0.25;
    /// Vertical travel (`10.0px`) for Depth-Deck content transitions.
    pub const DECK_OFFSET_Y_PX: f32 = 10.0;
    /// Starting opacity (`0.0`) for Edge Peek reveals.
    pub const PEEK_OPACITY_FROM: f32 = 0.0;
    /// Subtle translation (`8.0px`) for non-reflowing Edge Peek reveals.
    pub const PEEK_SLIDE_OFFSET_PX: f32 = 8.0;
}

/// Vertical travel direction when switching ordered Lrail / workspace decks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeckDirection {
    /// Navigating to an earlier / upper item (`next_order < prev_order`): enters from `-10px -> 0px`.
    Up,
    /// Navigating to a later / lower item (`next_order > prev_order`): enters from `+10px -> 0px`.
    Down,
}

impl DeckDirection {
    /// Initial vertical offset in logical pixels (`+10.0` for `Down`, `-10.0` for `Up`).
    #[inline]
    #[must_use]
    pub const fn initial_offset_y_px(self) -> f32 {
        match self {
            Self::Down => CreoMotionTokens::DECK_OFFSET_Y_PX,
            Self::Up => -CreoMotionTokens::DECK_OFFSET_Y_PX,
        }
    }
}

/// Derive [`DeckDirection`] from previous and next 0-based navigation indices.
///
/// Returns `None` on initial mount (`prev_order == None`) or re-selection (`prev_order == Some(next_order)`).
#[inline]
#[must_use]
pub const fn deck_direction(prev_order: Option<usize>, next_order: usize) -> Option<DeckDirection> {
    match prev_order {
        None => None,
        Some(prev) if next_order > prev => Some(DeckDirection::Down),
        Some(prev) if next_order < prev => Some(DeckDirection::Up),
        Some(_) => None,
    }
}

/// Expansion axis for Edge Peek panels (sidebars, drawers, bottom status/terminal strips).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PeekAxis {
    /// Left/Right sidebar or drawer (`X` slide or animated `width`).
    Horizontal,
    /// Top/Bottom panel or drawer (`Y` slide or animated `height`).
    Vertical,
}

/// Sampled visual state of a Depth-Deck transition at eased progress `eased_t`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeckSample {
    pub opacity: f32,
    pub offset_y_px: f32,
}

/// Pure sampler behind [`CreoSpatialExt::with_deck_enter`] and [`CreoSpatialExt::with_deck_spring`].
#[inline]
#[must_use]
pub fn sample_deck_enter(
    direction: Option<DeckDirection>,
    eased_t: f32,
    reduced_motion: bool,
) -> DeckSample {
    let Some(dir) = direction else {
        return DeckSample {
            opacity: 1.0,
            offset_y_px: 0.0,
        };
    };
    if reduced_motion {
        return DeckSample {
            opacity: 1.0,
            offset_y_px: 0.0,
        };
    }

    DeckSample {
        opacity: lerp_clamped01(CreoMotionTokens::DECK_ENTER_OPACITY_FROM, 1.0, eased_t),
        offset_y_px: lerp(dir.initial_offset_y_px(), 0.0, eased_t),
    }
}

/// Sampled visual state of an Edge Peek panel reveal at eased progress `eased_t`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeekSample {
    pub opacity: f32,
    pub offset_x_px: f32,
    pub offset_y_px: f32,
    pub extent_px: f32,
}

/// Pure sampler behind [`CreoSpatialExt::with_panel_reveal`] and [`CreoSpatialExt::with_panel_extent`].
#[inline]
#[must_use]
pub fn sample_panel_reveal(
    axis: PeekAxis,
    target_extent_px: f32,
    eased_t: f32,
    reduced_motion: bool,
) -> PeekSample {
    let safe_target = if target_extent_px.is_finite() && target_extent_px > 0.0 {
        target_extent_px
    } else {
        0.0
    };
    if reduced_motion {
        return PeekSample {
            opacity: 1.0,
            offset_x_px: 0.0,
            offset_y_px: 0.0,
            extent_px: safe_target,
        };
    }

    let slide = lerp(-CreoMotionTokens::PEEK_SLIDE_OFFSET_PX, 0.0, eased_t);
    let (offset_x_px, offset_y_px) = match axis {
        PeekAxis::Horizontal => (slide, 0.0),
        PeekAxis::Vertical => (0.0, slide),
    };

    PeekSample {
        opacity: lerp_clamped01(CreoMotionTokens::PEEK_OPACITY_FROM, 1.0, eased_t),
        offset_x_px,
        offset_y_px,
        extent_px: lerp(0.0, safe_target, eased_t).max(0.0),
    }
}

/// GPUI element extension trait providing 2.5D Depth-Deck and Edge Peek spatial transitions.
pub trait CreoSpatialExt: IntoElement + Styled + Sized + 'static {
    /// Animate a Depth-Deck stage transition (`220ms`, [`CubicBezier::CREO_SPATIAL`]).
    ///
    /// Skips animation completely and returns the static final element when `reduced_motion` is `true`
    /// or `direction` is `None`.
    #[must_use]
    fn with_deck_enter(
        self,
        id: impl Into<ElementId>,
        direction: Option<DeckDirection>,
        reduced_motion: bool,
    ) -> AnyElement {
        if reduced_motion || direction.is_none() {
            return self.into_any_element();
        }
        let anim = Animation::new(CreoMotionTokens::NORMAL)
            .with_easing(CubicBezier::CREO_SPATIAL.into_easing_fn());
        self.with_animation(id, anim, move |el, eased_t| {
            let sample = sample_deck_enter(direction, eased_t, false);
            el.relative()
                .top(logical_px(sample.offset_y_px))
                .opacity(sample.opacity)
        })
        .into_any_element()
    }

    /// Animate a Depth-Deck stage transition driven by a physical [`SpringConfig`] (e.g. [`SpringConfig::SNAPPY`]).
    #[must_use]
    fn with_deck_spring(
        self,
        id: impl Into<ElementId>,
        direction: Option<DeckDirection>,
        spring: SpringConfig,
        reduced_motion: bool,
    ) -> AnyElement {
        if reduced_motion || direction.is_none() {
            return self.into_any_element();
        }
        self.with_animation(id, spring.to_animation(), move |el, spring_t| {
            let sample = sample_deck_enter(direction, spring_t, false);
            el.relative()
                .top(logical_px(sample.offset_y_px))
                .opacity(sample.opacity)
        })
        .into_any_element()
    }

    /// Reveal an Edge Peek panel with a non-reflowing slide (`-8px -> 0px`) + fade (`0.0 -> 1.0`)
    /// driven by [`SpringConfig::CRITICALLY_DAMPED`].
    #[must_use]
    fn with_panel_reveal(
        self,
        id: impl Into<ElementId>,
        axis: PeekAxis,
        reduced_motion: bool,
    ) -> AnyElement {
        if reduced_motion {
            return self.into_any_element();
        }
        self.with_animation(
            id,
            SpringConfig::CRITICALLY_DAMPED.to_animation(),
            move |el, spring_t| {
                let sample = sample_panel_reveal(axis, 0.0, spring_t, false);
                match axis {
                    PeekAxis::Horizontal => el
                        .relative()
                        .left(logical_px(sample.offset_x_px))
                        .opacity(sample.opacity),
                    PeekAxis::Vertical => el
                        .relative()
                        .top(logical_px(sample.offset_y_px))
                        .opacity(sample.opacity),
                }
            },
        )
        .into_any_element()
    }

    /// Expand an Edge Peek panel's logical width (`PeekAxis::Horizontal`) or height (`PeekAxis::Vertical`)
    /// from `0px` to `target_extent_px` using [`SpringConfig::CRITICALLY_DAMPED`].
    #[must_use]
    fn with_panel_extent(
        self,
        id: impl Into<ElementId>,
        axis: PeekAxis,
        target_extent_px: f32,
        reduced_motion: bool,
    ) -> AnyElement {
        let final_extent = if target_extent_px.is_finite() && target_extent_px > 0.0 {
            target_extent_px
        } else {
            0.0
        };
        if reduced_motion {
            let static_el = match axis {
                PeekAxis::Horizontal => self.w(logical_px(final_extent)).overflow_hidden(),
                PeekAxis::Vertical => self.h(logical_px(final_extent)).overflow_hidden(),
            };
            return static_el.into_any_element();
        }

        self.with_animation(
            id,
            SpringConfig::CRITICALLY_DAMPED.to_animation(),
            move |el, spring_t| {
                let sample = sample_panel_reveal(axis, final_extent, spring_t, false);
                match axis {
                    PeekAxis::Horizontal => el
                        .w(logical_px(sample.extent_px))
                        .overflow_hidden()
                        .opacity(sample.opacity),
                    PeekAxis::Vertical => el
                        .h(logical_px(sample.extent_px))
                        .overflow_hidden()
                        .opacity(sample.opacity),
                }
            },
        )
        .into_any_element()
    }
}

impl<E: IntoElement + Styled + Sized + 'static> CreoSpatialExt for E {}

/// Alias trait for [`CreoSpatialExt`] matching the `CreoMotionExt` naming convention.
pub trait CreoMotionExt: CreoSpatialExt {}
impl<T: CreoSpatialExt> CreoMotionExt for T {}

/// Functional helper equivalent to [`CreoSpatialExt::with_deck_enter`].
#[inline]
#[must_use]
pub fn animate_deck_enter<E: CreoSpatialExt>(
    element: E,
    id: impl Into<ElementId>,
    direction: Option<DeckDirection>,
    reduced_motion: bool,
) -> AnyElement {
    element.with_deck_enter(id, direction, reduced_motion)
}

/// Functional helper equivalent to [`CreoSpatialExt::with_panel_reveal`].
#[inline]
#[must_use]
pub fn animate_panel_reveal<E: CreoSpatialExt>(
    element: E,
    id: impl Into<ElementId>,
    axis: PeekAxis,
    reduced_motion: bool,
) -> AnyElement {
    element.with_panel_reveal(id, axis, reduced_motion)
}

/// Functional helper equivalent to [`CreoSpatialExt::with_panel_extent`].
#[inline]
#[must_use]
pub fn animate_panel_extent<E: CreoSpatialExt>(
    element: E,
    id: impl Into<ElementId>,
    axis: PeekAxis,
    target_extent_px: f32,
    reduced_motion: bool,
) -> AnyElement {
    element.with_panel_extent(id, axis, target_extent_px, reduced_motion)
}

#[cfg(test)]
mod tests {
    use creo_ui::tokens;
    use gpui::div;

    use super::*;

    fn parse_ms_token(raw: &str) -> u64 {
        raw.strip_suffix("ms")
            .expect("ms suffix")
            .parse::<u64>()
            .expect("integer ms")
    }

    #[test]
    fn motion_tokens_match_creo_dtcg_five_tier_durations() {
        assert_eq!(
            CreoMotionTokens::DURATION_INSTANT_MS,
            parse_ms_token(tokens::MOTION_DURATION_INSTANT)
        );
        assert_eq!(
            CreoMotionTokens::DURATION_FAST_MS,
            parse_ms_token(tokens::MOTION_DURATION_FAST)
        );
        assert_eq!(
            CreoMotionTokens::DURATION_NORMAL_MS,
            parse_ms_token(tokens::MOTION_DURATION_NORMAL)
        );
        assert_eq!(
            CreoMotionTokens::DURATION_SLOW_MS,
            parse_ms_token(tokens::MOTION_DURATION_SLOW)
        );
        assert_eq!(
            CreoMotionTokens::DURATION_LAZY_MS,
            parse_ms_token(tokens::MOTION_DURATION_LAZY)
        );
    }

    #[test]
    fn deck_direction_derives_up_down_and_none_correctly() {
        assert_eq!(deck_direction(None, 0), None);
        assert_eq!(deck_direction(Some(2), 2), None);
        assert_eq!(deck_direction(Some(0), 3), Some(DeckDirection::Down));
        assert_eq!(deck_direction(Some(3), 1), Some(DeckDirection::Up));
        assert_eq!(DeckDirection::Down.initial_offset_y_px(), 10.0);
        assert_eq!(DeckDirection::Up.initial_offset_y_px(), -10.0);
    }

    #[test]
    fn reduced_motion_bypasses_deck_and_peek_interpolation_to_final_state() {
        let start_down = sample_deck_enter(Some(DeckDirection::Down), 0.0, false);
        assert_eq!(start_down.opacity, 0.25);
        assert_eq!(start_down.offset_y_px, 10.0);

        let end_down = sample_deck_enter(Some(DeckDirection::Down), 1.0, false);
        assert_eq!(end_down.opacity, 1.0);
        assert_eq!(end_down.offset_y_px, 0.0);

        let start_up = sample_deck_enter(Some(DeckDirection::Up), 0.0, false);
        assert_eq!(start_up.opacity, 0.25);
        assert_eq!(start_up.offset_y_px, -10.0);

        // reduced_motion == true jumps straight to final resting state even at t = 0.0!
        let bypassed_deck = sample_deck_enter(Some(DeckDirection::Down), 0.0, true);
        assert_eq!(bypassed_deck.opacity, 1.0);
        assert_eq!(bypassed_deck.offset_y_px, 0.0);

        let bypassed_peek = sample_panel_reveal(PeekAxis::Horizontal, 260.0, 0.0, true);
        assert_eq!(bypassed_peek.opacity, 1.0);
        assert_eq!(bypassed_peek.offset_x_px, 0.0);
        assert_eq!(bypassed_peek.extent_px, 260.0);

        let start_peek = sample_panel_reveal(PeekAxis::Horizontal, 260.0, 0.0, false);
        assert_eq!(start_peek.opacity, 0.0);
        assert_eq!(start_peek.offset_x_px, -8.0);
        assert_eq!(start_peek.extent_px, 0.0);

        // Verify trait & helper ergonomics compile cleanly on both `Div` and `Stateful<Div>`.
        let _a = div().with_deck_enter("deck-a", Some(DeckDirection::Down), false);
        let _b = div().with_deck_enter("deck-b", Some(DeckDirection::Up), true);
        let _c = animate_panel_reveal(div(), "peek-c", PeekAxis::Horizontal, false);
        let _d = animate_panel_extent(div(), "peek-d", PeekAxis::Vertical, 180.0, true);
    }
}
