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

pub use bank::{
    FieldHardwareColors, InspectorAction, InspectorTab, InspectorVerb, MotorMode,
    quantize_field_hardware_colors,
};
pub use deck::{
    DeckControlSpec, DeckDefaultValue, DeckManager, DeckPageSpec, DeckSourceInfo, DeckSourceKind,
    DeckSpec, ProjectedSurface, candidate_deck_stems, default_decks_dir, derive_default_deck_kdl,
    derive_default_deck_spec, resolve_deck_accent_hex, sanitize_deck_stem,
};
pub use ui::{
    ExternalLaneBinder, ExternalTargetCandidate, ExternalTargetKind, ExternalTargetSelectCallback,
    HardwareToggleCallback, InspectorPane, InspectorPaneConfig, InspectorView,
    can_open_target_picker,
};
