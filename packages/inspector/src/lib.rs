//! Standalone GPUI native Editor Mode Inspector (`creo-inspector`).
// Action: mem_1ChsNosTLfPnoePjUn4KnC

#![forbid(unsafe_code)]

pub mod bank;
pub mod deck;
#[cfg(feature = "midi-io")]
pub mod gear_bridge;
pub mod hub;
pub mod luau;
pub mod protocol;
pub mod singleton;
pub mod theme_designer;
pub mod ui;
pub mod vcm;
pub mod window_state;

pub use bank::{
    FieldHardwareColors, GroupedReviewTargets, InspectorAction, InspectorTab, InspectorVerb,
    LnxGearSelectEntry, LnxGearSelectModel, MotorMode, OptimisticNodeSelectionQueue,
    ResolvedReviewTarget, ReviewTargetCandidate, SlotButtonOutcome, active_deck_page_index,
    build_inspect_rack_slots, build_inspect_rack_slots_with_touch, build_lnx_gear_select_model,
    build_parallel_scope_tabs_for_deck, detect_inspect_rack_variant, find_peer_held_inspect_gear,
    group_review_targets, quantize_field_hardware_colors, resolve_auto_inspect_rack_variant,
    resolve_inspect_slot_button_action, resolve_review_target, selection_matches_pending_node,
    synthesize_optimistic_node_selection,
};
pub use deck::{
    DeckControlSpec, DeckDefaultValue, DeckManager, DeckPageSpec, DeckSourceInfo, DeckSourceKind,
    DeckSpec, ProjectedDeckPage, ProjectedSurface, candidate_deck_stems, default_decks_dir,
    derive_default_deck_kdl, derive_default_deck_spec, resolve_deck_accent_hex, sanitize_deck_stem,
};
pub use ui::{
    ExternalLaneBinder, ExternalLeaseAction, ExternalLeaseFollow, ExternalTargetCandidate,
    ExternalTargetKind, ExternalTargetSelectCallback, HardwareToggleCallback, InspectorPane,
    InspectorPaneConfig, InspectorView, can_open_target_picker,
};
pub use vcm::{
    LowerPadSlot, LowerPadTarget, PadGesture, PadGestureTracker, RotoHardwareFace,
    RotoMixColumnSpec, RotoMixInputEvent, RotoMixProjector, RotoSurfaceSnapshot, UpperKnobSlot,
    VcmLevel, VirtualControlMachine, encode_roto_mix_track_batch,
    encode_roto_mix_track_batch_windowed, encode_roto_name13,
};
pub use window_state::{
    DEFAULT_INSPECTOR_HEIGHT_PX, DEFAULT_INSPECTOR_WIDTH_PX, DisplaySnapshot,
    MIN_INSPECTOR_HEIGHT_PX, MIN_INSPECTOR_WIDTH_PX, PersistedWindowState, ResolvedWindowPlacement,
    SavedRect, WINDOW_STATE_SCHEMA_VERSION, WindowStatePersistence, capture_window_state,
    collect_display_snapshots, default_window_state_path, load_window_state,
    resolve_gpui_startup_bounds, resolve_startup_window_placement, save_window_state_atomic,
};
