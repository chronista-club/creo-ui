//! Spatial motion, easing curves, and Hooke's-law spring physics for GPUI (`easing`, `spring`, `spatial`).
// Action: mem_1ChuBaQK4WtBBNT1epetgL

pub mod easing;
pub mod spatial;
pub mod spring;

pub use easing::{
    CubicBezier, clamp_unit, ease_in_out_cubic, ease_in_out_quad, ease_linear, ease_out_cubic,
    ease_out_expo, ease_out_quad, ease_out_quart,
};
pub use spatial::{
    CreoMotionExt, CreoMotionTokens, CreoSpatialExt, DeckDirection, DeckSample, PeekAxis,
    PeekSample, animate_deck_enter, animate_panel_extent, animate_panel_reveal, deck_direction,
    sample_deck_enter, sample_panel_reveal,
};
pub use spring::{
    CreoSpringConfig, CreoSpringState, SpringConfig, SpringState, lerp, lerp_clamped01,
};
