//! creo-ui-gpui — GPUI (Apache-2.0) native component layer for Creo Design System.
//!
//! Connects DTCG SSOT tokens (`creo-ui` crate: 8 themes + logical px dimensions)
//! directly to GPUI without handwritten color constants or GPL/AGPL dependencies.

#![forbid(unsafe_code)]

pub mod primitives;
pub mod theme;

pub use creo_ui::{CreoTheme, CreoThemeFamily, CreoThemeId, tokens};
pub use primitives::{
    avatar::{CreoAvatar, CreoAvatarShape, CreoAvatarSize},
    button::{CreoButton, CreoButtonSize, CreoButtonVariant},
    input::{CreoInput, InputBuffer, bind_creo_input_keys},
    pill::{CreoPill, CreoPillShape, CreoPillSize, CreoPillVariant},
    presence_dot::{PresenceDot, PresenceState},
    scroll_list::{CreoListGap, CreoScrollList},
    segmented::{CreoSegmentOption, CreoSegmented, CreoSegmentedSize},
    surface::{CreoSurface, SurfaceElevation, SurfacePadding},
};
pub use theme::{
    CreoAppThemeExt, CreoThemeGlobal, logical_px, on_solid_fill, readable_brand_text,
    system_prefers_reduced_motion, to_hsla, to_rgba,
};
