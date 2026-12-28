//! GPUI (Apache-2.0) native component layer backed by `creo-ui` DTCG tokens and 8 themes.

#![forbid(unsafe_code)]

pub mod controls;
pub mod editor_host;
pub mod frame;
pub mod primitives;
pub mod rack;
pub mod shells;
pub mod theme;

pub use controls::{
    ButtonControlMode, ControlColor, ControlDef, ControlKind, ControlSemanticColor, ControlShape,
    ControlSpec, ControlValue, CreoControlReaderExt, CreoInspectableExt, MiniLcd,
    QuantizedHardwareColor, XTOUCH_STRIP_PALETTE, derive_mini_lcd_label, format_mini_lcd_value,
    normalize_short_ascii_12, quantize_rgb_to_monochrome_led, quantize_rgb_to_xtouch8,
};
pub use creo_ui::{CreoTheme, CreoThemeFamily, CreoThemeId, tokens};
pub use editor_host::{
    CreoAppEditorExt, CreoEditorHost, CreoEditorHostGlobal, DEFAULT_EDITOR_LINK_PORT,
    DEFAULT_EDITOR_LINK_URL, EDITOR_LINK_VERSION, EditorDeckPayload, EditorFieldConstraints,
    EditorFieldSpec, EditorHostCore, EditorLinkClient, EditorLinkConfig, EditorLinkEvent,
    EditorMode, EditorSelection, EditorTreeNode, InboundOutcome, LoopbackWsTarget, SurfaceInbound,
    SurfaceOutbound, apply_editor_outline, apply_editor_outline_styled, parse_loopback_ws_url,
};
pub use frame::{
    CreoMotionExt, CreoMotionTokens, CreoSpatialExt, CreoSpringConfig, CreoSpringState,
    CubicBezier, DeckDirection, DeckSample, PeekAxis, PeekSample, SpringConfig, SpringState,
    animate_deck_enter, animate_panel_extent, animate_panel_reveal, clamp_unit, deck_direction,
    ease_in_out_cubic, ease_in_out_quad, ease_linear, ease_out_cubic, ease_out_expo, ease_out_quad,
    ease_out_quart, lerp, lerp_clamped01, sample_deck_enter, sample_panel_reveal,
};
pub use primitives::{
    avatar::{CreoAvatar, CreoAvatarShape, CreoAvatarSize},
    button::{CreoButton, CreoButtonSize, CreoButtonVariant},
    color_swatch::{CreoColorSwatch, parse_css_color_preview},
    icon::{CreoIcon, CreoIconName, CreoIconSize},
    input::{CreoInput, InputBuffer, bind_creo_input_keys},
    pill::{CreoPill, CreoPillShape, CreoPillSize, CreoPillVariant},
    pill_group::{
        CREO_PILL_CURSOR_BEATS, CREO_PILL_GLIDE_MS, CREO_PILL_INK_FLIP_RATIO, CreoPillGroup,
        CreoPillGroupMetrics, CreoPillGroupSize, CreoPillGroupTone, CreoPillItem,
        CreoPillLabelDisplay, CreoPillRail, boundary_enabled_pill_id, ease_out_pill_glide,
        next_enabled_pill_id, pill_cursor_decay_ms, pill_cursor_ring_opacity, pill_group_metrics,
        resolve_roving_pill_id,
    },
    presence_dot::{PresenceDot, PresenceState},
    scroll_list::{CreoListGap, CreoScrollList},
    segmented::{CreoSegmentOption, CreoSegmented, CreoSegmentedSize},
    select::CreoSelect,
    selectable_text::{CreoSelectableText, SelectableBuffer, bind_creo_selectable_text_keys},
    slider::{
        CreoKnobBadge, CreoSlider, CreoSliderHardwareCue, CreoSliderTrackGradient, SliderSpec,
    },
    surface::{CreoSurface, SurfaceElevation, SurfacePadding},
    switch::{CreoSwitch, CreoSwitchSize},
    textarea::{CreoTextarea, TextareaBuffer, TextareaSubmitMode, bind_creo_textarea_keys},
};
pub use rack::{
    CREO_RACK_1U_HEIGHT_PX, CREO_RACK_SLOT_COUNT, ChannelButtonRole, ChannelRack,
    ChannelRackLabels, ChannelRackLayout, ChannelStripSpec, ChannelTransportAction,
    ChannelTransportState, CreoRack, InspectRack, InspectRackColumns, InspectRackVariant,
    InspectSlotSpec, LaneChannelSpec, LaneRack, Lpd8PadOrder, PadLedState, RackFaceplate,
    RackLinkState, RackOrientation, RotoKnobDeck, RotoPadSlotSpec, RotoPadStrip, TrackButtonRole,
    TrackChannelSpec, TrackRack, TrackTransportAction, TrackTransportState, TuneRack,
    TuneRackVariant, TuneSlotSpec, lpd8_pad_grid_indices, rack_norm_from_mouse_y,
};
pub use shells::{
    CREO_MACOS_TRAFFIC_LIGHT_BUTTON_HEIGHT_PX, CREO_MACOS_TRAFFIC_LIGHT_INSET_PX,
    CREO_MACOS_TRAFFIC_LIGHT_X_PX, CREO_PANE_DEFAULT_MIN_COLUMN_WIDTH_PX,
    CREO_PANE_DEFAULT_MIN_ROW_HEIGHT_PX, CREO_PANE_DEFAULT_SPLITTER_THICKNESS_PX,
    CREO_TITLEBAR_BUTTON_RADIUS_PX, CREO_TITLEBAR_BUTTON_SIZE_PX, CREO_TITLEBAR_DEFAULT_INSET_PX,
    CREO_TITLEBAR_HEIGHT_PX, CornerRegion, CreoEdgeShell, CreoPane, CreoPaneContainer,
    CreoTitlebar, CreoTitlebarButton, EdgeRegion, PaneColumn, PaneLayout, PaneNotationError,
    PaneSplitter, PaneStructure, Region, ResolvedPaneColumn, ResolvedPaneRow, WindowFloatRestore,
    WindowRect, compute_top_right_window_rect, creo_titlebar_options, creo_titlebar_options_for_os,
    creo_titlebar_options_with_height, enter_window_mini_float, exit_window_mini_float,
    macos_traffic_light_y_px, set_window_always_on_top, supports_window_always_on_top,
    supports_window_mini_float, titlebar_left_inset_px,
};
pub use theme::{
    CreoAppThemeExt, CreoThemeGlobal, CreoWindowThemeExt, FontPlatform,
    GPUI_SYSTEM_UI_FONT_SENTINEL, WindowThemeOverride, apply_creo_ui_font,
    apply_font_families_to_global, build_mono_font_for_platform, logical_px, normalize_font_family,
    on_solid_fill, readable_brand_text, resolve_ui_font_with_style, system_prefers_reduced_motion,
    to_hsla, to_rgba,
};
