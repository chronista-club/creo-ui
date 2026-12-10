//! GPUI (Apache-2.0) native component layer backed by `creo-ui` DTCG tokens and 8 themes.

#![forbid(unsafe_code)]

pub mod editor_host;
pub mod primitives;
pub mod theme;

pub use creo_ui::{CreoTheme, CreoThemeFamily, CreoThemeId, tokens};
pub use editor_host::{
    CreoAppEditorExt, CreoEditorHost, CreoEditorHostGlobal, DEFAULT_EDITOR_LINK_PORT,
    DEFAULT_EDITOR_LINK_URL, EDITOR_LINK_VERSION, EditorFieldConstraints, EditorFieldSpec,
    EditorHostCore, EditorLinkClient, EditorLinkConfig, EditorLinkEvent, EditorMode,
    EditorSelection, EditorTreeNode, InboundOutcome, LoopbackWsTarget, SurfaceInbound,
    SurfaceOutbound, apply_editor_outline, parse_loopback_ws_url,
};
pub use primitives::{
    avatar::{CreoAvatar, CreoAvatarShape, CreoAvatarSize},
    button::{CreoButton, CreoButtonSize, CreoButtonVariant},
    color_swatch::{CreoColorSwatch, parse_css_color_preview},
    icon::{CreoIcon, CreoIconName, CreoIconSize},
    input::{CreoInput, InputBuffer, bind_creo_input_keys},
    pill::{CreoPill, CreoPillShape, CreoPillSize, CreoPillVariant},
    presence_dot::{PresenceDot, PresenceState},
    scroll_list::{CreoListGap, CreoScrollList},
    segmented::{CreoSegmentOption, CreoSegmented, CreoSegmentedSize},
    select::CreoSelect,
    selectable_text::{CreoSelectableText, SelectableBuffer, bind_creo_selectable_text_keys},
    slider::{CreoKnobBadge, CreoSlider, SliderSpec},
    surface::{CreoSurface, SurfaceElevation, SurfacePadding},
    switch::{CreoSwitch, CreoSwitchSize},
    textarea::{CreoTextarea, TextareaBuffer, TextareaSubmitMode, bind_creo_textarea_keys},
};
pub use theme::{
    CreoAppThemeExt, CreoThemeGlobal, logical_px, on_solid_fill, readable_brand_text,
    system_prefers_reduced_motion, to_hsla, to_rgba,
};
