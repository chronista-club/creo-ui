//! creo-ui-gpui — GPUI (Apache-2.0) native component layer for Creo Design System.
//!
//! Connects DTCG SSOT tokens (`creo-ui` crate: 8 themes + logical px dimensions)
//! directly to GPUI without handwritten color constants or GPL/AGPL dependencies.

#![forbid(unsafe_code)]

pub mod primitives;
pub mod theme;

pub use creo_ui::{CreoTheme, CreoThemeFamily, CreoThemeId, tokens};
pub use primitives::{
    button::{CreoButton, CreoButtonSize, CreoButtonVariant},
    input::{CreoInput, InputBuffer, bind_creo_input_keys},
    pill::{CreoPill, CreoPillShape, CreoPillSize, CreoPillVariant},
    presence_dot::{PresenceDot, PresenceState},
    surface::{CreoSurface, SurfaceElevation, SurfacePadding},
};
pub use theme::{CreoAppThemeExt, CreoThemeGlobal, logical_px, to_hsla, to_rgba};
