//! GPUI native 1-Window Inspector (`InspectorView`) organized by Figure / Ground / Latent cognitive layers.
//!
//! ## Perceptual Architecture ("図と地")
//! - **Root (`最上部固定`)**: `CreoRack` (`InspectRack`: ROTO-CONTROL / AKAI LPD8) sits permanently at the
//!   top of `InspectorPane`, integrating `[● Live / ○ Idle]`, Bank switching, `1U` folding, and the monochrome
//!   `⚙` inline settings panel (VP Hub / LNX status, 1-liner LNX dropdown, Deck KDL × Luau & Eject).
//! - **Ground (`地`)**: 1-row Category Tabs (`Global | Theme | Components...`) with `[◎ Pick]` / `[🔍 Search]`
//!   right below the Rack, and flat borderless parameter strips (8 items / 1 hardware bank visible).
//!   Healthy infrastructure (`VP Hub :32000`, `LNX`) stays quiet inside the Rack `⚙` panel, and Inspector
//!   always follows the host Window's `CreoTheme`.
//! - **Figure (`図`)**: Modified parameters (`brand_primary` continuous bar + origin marker + emphasized value),
//!   currently active category & picked component, error/disconnect alerts, and the bottom Send Dock
//!   (`down_edge`) which surfaces **only** when unsent changes (`change_count >= 1`) or status feedback exist.
// Action: mem_1ChsNosTLfPnoePjUn4KnC / mem_1ChwNCrP8fQJnFizoBuLa1

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
#[cfg(feature = "midi-io")]
use std::task::Poll;
use std::time::{Duration, Instant};

use creo_ui::designer::{ThemeRole, ThemeSlot, ThemeSlotCategory, WcagLevel};
use creo_ui_gpui::{
    CreoAppThemeExt, CreoButton, CreoButtonSize, CreoButtonVariant, CreoColorSwatch, CreoEdgeShell,
    CreoIcon, CreoIconName, CreoIconSize, CreoInput, CreoKnobBadge, CreoListGap, CreoPill,
    CreoPillSize, CreoPillVariant, CreoRack, CreoScrollList, CreoSelect, CreoSlider,
    CreoSliderHardwareCue, CreoSliderTrackGradient, CreoSpatialExt, CreoSwitch, CreoSwitchSize,
    CreoThemeGlobal, CreoTitlebar, CreoTitlebarButton, DeckDirection, InspectRack,
    InspectRackColumns, InspectRackVariant, InspectSlotSpec, PeekAxis, PresenceDot, PresenceState,
    RackLinkState, RackOrientation, RotoKnobDeck, RotoPadStrip, SliderSpec, SurfacePadding,
    WindowFloatRestore, WindowThemeOverride, deck_direction, enter_window_mini_float,
    exit_window_mini_float, logical_px, readable_brand_text, set_window_always_on_top,
    supports_window_always_on_top, supports_window_mini_float, to_rgba, tokens,
};
use gpui::{
    AnyElement, App, AppContext, ClipboardItem, Context, Entity, Focusable, FontWeight,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Render, Rgba, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Task, Window,
    WindowControlArea, WindowId, div, prelude::FluentBuilder,
};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::{
    bank::{
        BANK_SIZE, InspectorAction, InspectorTab, MotorMode, OptimisticNodeSelectionQueue,
        ParallelScopeTabTarget, ResolvedReviewTarget, ReviewTargetCandidate, SlotButtonOutcome,
        SurfaceTabDescriptor, SurfaceTabStore, SurfaceTabVisualTier, active_deck_page_index,
        build_ground_key_map_from_slots, build_inspect_rack_slots_with_touch,
        build_parallel_scope_tabs, build_parallel_scope_tabs_for_deck,
        build_surface_tab_descriptors, can_submit_review, collect_review_changes,
        field_is_modified, field_number_value, group_review_targets, parse_hex_rgb,
        resolve_inspect_slot_button_action, resolve_review_target, slider_spec_for,
        synthesize_optimistic_node_selection,
    },
    deck::{DeckManager, DeckSourceInfo, DeckSourceKind, ProjectedSurface},
    hub::{HubConnectionMode, HubHandle, HubStateSnapshot},
    protocol::{
        ControllerInbound, EditorMode, LinkField, LinkTreeNode, SurfaceInbound, SurfaceSnapshot,
        format_review_markdown,
    },
    singleton::ActivateCommand,
    theme_designer::{
        ThemeDesignerState, ThemeStudioStep, compact_oklch_label, repo_root_for_protocol_dir,
    },
    vcm::{
        LowerPadSlot, LowerPadTarget, PadGesture, RotoMixColumnSpec, RotoSurfaceSnapshot, VcmLevel,
        VirtualControlMachine,
    },
    window_state::{WindowStatePersistence, capture_window_state},
};

const MINI_FLOAT_WIDTH_PX: f64 = 320.0;
const MINI_FLOAT_HEIGHT_PX: f64 = 118.0;
const MINI_FLOAT_MARGIN_PX: f64 = 14.0;
const WINDOW_STATE_SAVE_DEBOUNCE: Duration = Duration::from_millis(250);
const BANNER_EXPIRE_TIMER_DURATION: Duration = Duration::from_millis(5_100);
const CAUSAL_SLOT_PULSE_DURATION: Duration = Duration::from_millis(1_200);
const PENDING_LIVE_MODE_TTL: Duration = Duration::from_secs(2);
const PENDING_NODE_SELECTION_TTL: Duration = Duration::from_millis(600);
const EXTERNAL_LANE_BIND_TTL: Duration = Duration::from_secs(60);

#[cfg(feature = "midi-io")]
use crate::{
    bank::{
        LnxGearSelectEntry, build_lnx_gear_select_model, detect_inspect_rack_variant,
        find_peer_held_inspect_gear, resolve_auto_inspect_rack_variant,
    },
    gear_bridge::{GearBridgeHandle, GearBridgeSnapshot, GearHardwareEvent, GearUiCommand},
    luau::{ScriptAction, ScriptEditorState},
    vcm::RotoMixInputEvent,
};

/// Category of a host-injected inspection target candidate (e.g. running VP lane Local URLs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExternalTargetKind {
    /// Running lane's local HTTP/HTTPS dev URL (click launches browser & binds review lane).
    LocalUrl,
    /// Active lane target without a local URL yet.
    Lane,
    /// Custom host-provided target candidate.
    Custom,
}

/// Unconnected target candidate injected into `[● Target ▾]` by an embedding host (such as VP).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalTargetCandidate {
    /// Stable unique identifier (e.g. `"lane:creo-ui/my-lane:5173"`).
    pub id: String,
    /// Primary display label in the dropdown.
    pub label: String,
    /// Optional secondary detail (e.g. `"http://127.0.0.1:5173"`).
    pub detail: Option<String>,
    /// Optional VP wire lane address (`"agent@repo/lane"`) auto-bound for Review commits.
    pub lane_wire_address: Option<String>,
    /// Optional surface or app hint so a newly connected matching surface auto-focuses.
    pub surface_hint: Option<String>,
    pub kind: ExternalTargetKind,
}

impl ExternalTargetCandidate {
    #[must_use]
    pub fn local_url(
        id: impl Into<String>,
        label: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: Some(url.into()),
            lane_wire_address: None,
            surface_hint: None,
            kind: ExternalTargetKind::LocalUrl,
        }
    }

    #[must_use]
    pub fn lane_wire_address(mut self, lane: impl Into<String>) -> Self {
        self.lane_wire_address = Some(lane.into());
        self
    }

    #[must_use]
    pub fn surface_hint(mut self, hint: impl Into<String>) -> Self {
        self.surface_hint = Some(hint.into());
        self
    }
}

/// Configuration for creating a titlebar-free embeddable [`InspectorPane`].
#[derive(Debug, Clone)]
pub struct InspectorPaneConfig {
    /// Optional initial surface ID or app name to focus once connected.
    pub initial_focus_surface: Option<String>,
    /// Optional default VP wire lane address for Review submission.
    pub default_review_lane: Option<String>,
    /// Render the compact 30px embedded Target Picker bar at the top (`true` for embedded panes,
    /// `false` when wrapped inside standalone [`InspectorView`] which owns `CreoTitlebar`).
    pub show_embedded_header: bool,
    /// Optional custom directory for `~/.config/creo/decks/<app>.{kdl,luau}` hot-reload & Eject.
    pub decks_dir: Option<std::path::PathBuf>,
}

impl Default for InspectorPaneConfig {
    fn default() -> Self {
        Self {
            initial_focus_surface: None,
            default_review_lane: None,
            show_embedded_header: true,
            decks_dir: None,
        }
    }
}

/// Callback invoked when the user clicks a host-injected [`ExternalTargetCandidate`].
pub type ExternalTargetSelectCallback =
    Arc<dyn Fn(&ExternalTargetCandidate, &mut Window, &mut App) + 'static>;

/// Callback invoked when the user toggles opt-in physical hardware in embedded mode.
pub type HardwareToggleCallback = Arc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Returns `true` when the `[● Target ▾]` dropdown has multiple targets or at least one external candidate.
#[inline]
#[must_use]
pub const fn can_open_target_picker(connected_count: usize, external_count: usize) -> bool {
    connected_count > 1 || external_count > 0
}

/// Resolve `bun` executable and augmented `PATH` when `Creo Inspector.app` is launched from
/// Spotlight / Alfred / Finder (where LaunchServices provides only `/usr/bin:/bin:/usr/sbin:/sbin`).
fn resolve_bun_for_gui_launch() -> (std::path::PathBuf, Option<String>) {
    let mut candidates = vec![
        std::path::PathBuf::from("/opt/homebrew/bin/bun"),
        std::path::PathBuf::from("/usr/local/bin/bun"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(std::path::PathBuf::from(&home).join(".bun/bin/bun"));
    }
    let resolved = candidates
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or_else(|| std::path::PathBuf::from("bun"));

    let existing_path = std::env::var("PATH").unwrap_or_default();
    let mut path_parts: Vec<String> = vec!["/opt/homebrew/bin".into(), "/usr/local/bin".into()];
    if let Ok(home) = std::env::var("HOME") {
        path_parts.push(format!("{home}/.bun/bin"));
        path_parts.push(format!("{home}/.cargo/bin"));
    }
    if !existing_path.is_empty() {
        path_parts.push(existing_path);
    }
    (resolved, Some(path_parts.join(":")))
}

/// Pure binder pairing a clicked [`ExternalTargetCandidate`]'s `lane_wire_address` with the next
/// newly connected `/link` surface so Review commits route straight to that lane.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExternalLaneBinder {
    pending_hint: Option<String>,
    pending_lane: Option<String>,
    armed_at: Option<Instant>,
}

impl ExternalLaneBinder {
    pub fn clear(&mut self) {
        self.pending_hint = None;
        self.pending_lane = None;
        self.armed_at = None;
    }

    pub fn arm(&mut self, surface_hint: Option<String>, lane_wire_address: Option<String>) {
        self.arm_at(surface_hint, lane_wire_address, Instant::now());
    }

    pub fn arm_at(
        &mut self,
        surface_hint: Option<String>,
        lane_wire_address: Option<String>,
        now: Instant,
    ) {
        if let Some(lane) = lane_wire_address.filter(|l| !l.trim().is_empty()) {
            self.pending_hint = surface_hint.filter(|h| !h.trim().is_empty());
            self.pending_lane = Some(lane);
            self.armed_at = Some(now);
        } else {
            self.clear();
        }
    }

    /// Consume the pending lane binding if `surface` / `app` matches the optional `surface_hint`
    /// and the binding has not expired.
    pub fn take_for_new_surface(&mut self, surface: &str, app: &str) -> Option<String> {
        self.take_for_new_surface_at(surface, app, Instant::now())
    }

    pub fn take_for_new_surface_at(
        &mut self,
        surface: &str,
        app: &str,
        now: Instant,
    ) -> Option<String> {
        if self
            .armed_at
            .is_some_and(|t| now.saturating_duration_since(t) > EXTERNAL_LANE_BIND_TTL)
        {
            self.clear();
            return None;
        }
        let lane = self.pending_lane.as_ref()?.clone();
        let matches = match self.pending_hint.as_deref() {
            Some(hint) => surface == hint || app == hint,
            None => true,
        };
        if matches {
            self.clear();
            Some(lane)
        } else {
            None
        }
    }
}

/// Action emitted by [`ExternalLeaseFollow`] when external LNX (`LnxCreare` / `lnx` CLI/MCP / peer `Quiesce`)
/// grants or revokes an Inspect-dedicated controller lease (`ROTO` / `LPD8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalLeaseAction {
    None,
    /// External LNX granted an Inspect gear lease while Inspector was idle/standby → turn `[● Live]` ON and unfold `InspectRack`.
    FollowLiveOn,
    /// External LNX revoked our Inspect gear lease while Inspector was Live → turn `[● Live]` OFF and fold `InspectRack`.
    FollowLiveOff,
}

/// Loop-free bidirectional state tracker synchronizing external LNX Inspect-gear leases (`ROTO` / `LPD8`)
/// with `InspectorPane`'s `[● Live]` state and `InspectRack` fold/unfold state (`mem_1CiN6wLMnKxQidWk7YWDSB`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExternalLeaseFollow {
    was_inspect_gear_held: bool,
    lease_driven_live: bool,
    suppress_local_release: bool,
}

impl ExternalLeaseFollow {
    #[must_use]
    pub const fn is_lease_driven_live(&self) -> bool {
        self.lease_driven_live
    }

    /// Record an explicit UI `[● Live]` toggle (`true` or `false`).
    /// Turning `[● Live]` OFF from UI clears `lease_driven_live` and suppresses the resulting
    /// `SetLiveSync { active: false }` LNX release echo from re-triggering [`ExternalLeaseAction::FollowLiveOff`].
    pub fn note_ui_live_change(&mut self, live: bool) {
        if !live {
            self.lease_driven_live = false;
            if self.was_inspect_gear_held {
                self.suppress_local_release = true;
            }
        }
    }

    /// Suppress [`ExternalLeaseAction::FollowLiveOff`] for the next `held -> !held` transition when the user
    /// explicitly disconnects hardware inside Inspector's own `⚙` panel to stay in Virtual Rack mode.
    pub fn suppress_next_release(&mut self) {
        if self.was_inspect_gear_held {
            self.suppress_local_release = true;
        }
    }

    /// Reconcile a new LNX snapshot against current UI Live state:
    /// - `now_held`: `true` if any Inspect-dedicated gear (`ROTO` / `LPD8`) has `held_by_us == true`.
    /// - `pending_for_us`: `true` if any present Inspect-dedicated gear is `assigned_to_us && !peer_occupied`
    ///   (e.g. mid-handover between `ROTO` and `LPD8`).
    /// - `ui_otherwise_live`: `true` if any connected surface is in `EditorMode::On`, `standby_live` is active,
    ///   or Theme Studio Live Preview is active.
    pub fn reconcile(
        &mut self,
        now_held: bool,
        pending_for_us: bool,
        ui_otherwise_live: bool,
    ) -> ExternalLeaseAction {
        if now_held {
            let became_held = !self.was_inspect_gear_held;
            self.was_inspect_gear_held = true;
            self.suppress_local_release = false;
            if became_held && !ui_otherwise_live && !self.lease_driven_live {
                self.lease_driven_live = true;
                return ExternalLeaseAction::FollowLiveOn;
            }
            return ExternalLeaseAction::None;
        }

        if self.was_inspect_gear_held {
            if pending_for_us {
                return ExternalLeaseAction::None;
            }
            self.was_inspect_gear_held = false;
            if self.suppress_local_release {
                self.suppress_local_release = false;
                return ExternalLeaseAction::None;
            }
            let was_live = ui_otherwise_live || self.lease_driven_live;
            self.lease_driven_live = false;
            if was_live {
                return ExternalLeaseAction::FollowLiveOff;
            }
        }
        ExternalLeaseAction::None
    }
}

/// Per-process tab GPUI entities (independent scroll offset, unsent review note draft, search input).
struct SurfaceUiHandles {
    scroll: ScrollHandle,
    review_note_input: Entity<CreoInput>,
    search_input: Entity<CreoInput>,
}

/// Titlebar-free, 0-idle-CPU embeddable Inspector pane shared by standalone `creo-inspector`
/// and Vantage Point R-Peek Inspector (`mem_1Ci5qip7DjFcXFq2uomTGr` §5).
pub struct InspectorPane {
    hub: HubHandle,
    hub_snap: HubStateSnapshot,
    _hub_task: Option<Task<()>>,
    banner_task: Option<Task<()>>,
    #[cfg(feature = "midi-io")]
    gear: Option<GearBridgeHandle>,
    #[cfg(feature = "midi-io")]
    gear_snap: GearBridgeSnapshot,
    #[cfg(feature = "midi-io")]
    gear_state_task: Option<Task<()>>,
    #[cfg(feature = "midi-io")]
    gear_event_task: Option<Task<()>>,
    host_window_id: WindowId,
    pre_live_window_theme: Option<Option<WindowThemeOverride>>,
    show_embedded_header: bool,
    decks: DeckManager,
    active_deck_error: Option<String>,
    tabs_core: SurfaceTabStore,
    tabs_ui: HashMap<String, SurfaceUiHandles>,
    known_surfaces: HashSet<String>,
    field_inputs: HashMap<String, Entity<CreoInput>>,
    consumed_hub_review_status: Option<String>,
    last_review_surface_id: Option<String>,
    default_review_lane: Option<String>,
    review_targets: Vec<ReviewTargetCandidate>,
    review_target_picker_open: bool,
    review_target_idle_expanded: bool,
    external_targets: Vec<ExternalTargetCandidate>,
    on_select_external_target: Option<ExternalTargetSelectCallback>,
    on_toggle_hardware: Option<HardwareToggleCallback>,
    #[cfg(feature = "midi-io")]
    pending_auto_hardware_enable: bool,
    lane_binder: ExternalLaneBinder,
    latent_drawer_open: bool,
    surface_picker_open: bool,
    #[cfg(feature = "midi-io")]
    lnx_gear_select_open: bool,
    #[cfg(feature = "midi-io")]
    selected_gear_id: Option<String>,
    show_inspect_rack: bool,
    inspect_rack_folded: bool,
    pre_theme_rack_folded: Option<bool>,
    inspect_rack_variant: InspectRackVariant,
    #[cfg_attr(not(feature = "midi-io"), allow(dead_code))]
    inspect_rack_variant_manual: bool,
    inspect_rack_columns: InspectRackColumns,
    inspect_rack_role_label: SharedString,
    vcm: VirtualControlMachine,
    pad_hold_task: Option<Task<()>>,
    standby_live: bool,
    external_lease_follow: ExternalLeaseFollow,
    last_live_sync_active: Option<bool>,
    pending_live_modes: HashMap<String, (EditorMode, Instant)>,
    pending_node_selections: HashMap<String, OptimisticNodeSelectionQueue>,
    last_raw_remote_selections: HashMap<String, Option<crate::protocol::LinkSelection>>,
    hovered_rack_slot: Option<usize>,
    hovered_strip_slot: Option<usize>,
    causal_pulse_seq: u64,
    active_hardware_slot: Option<(usize, u64)>,
    active_slot_task: Option<Task<()>>,
    prev_surface_order: Option<usize>,
    last_deck_dir: Option<DeckDirection>,
    deck_anim_seq: u64,
    theme_designer: ThemeDesignerState,
    theme_id_input: Entity<CreoInput>,
    theme_scroll: ScrollHandle,
    last_live_readout: Option<(String, String)>,
    theme_build_in_flight: bool,
}

impl InspectorPane {
    /// Create a titlebar-free embeddable [`InspectorPane`] with default embedded configuration.
    pub fn embedded(hub: HubHandle, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(hub, InspectorPaneConfig::default(), window, cx)
    }

    /// Create an [`InspectorPane`] driven purely by event-driven `watch` / `mpsc` tasks (0 idle CPU).
    pub fn new(
        hub: HubHandle,
        config: InspectorPaneConfig,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let host_window_id = window.window_handle().window_id();
        let mut hub_state_rx = hub.state_rx.clone();
        let hub_snap = hub_state_rx.borrow_and_update().clone();
        let known_surfaces: HashSet<String> = hub_snap
            .surfaces
            .iter()
            .map(|s| s.surface.clone())
            .collect();

        let consumed_hub_review_status = hub_snap.last_review_status.clone();
        let mut tabs_core = SurfaceTabStore::default();
        if let Some(init_surf) = config.initial_focus_surface {
            let _ = hub.cmd_tx.send(ControllerInbound::Focus {
                surface: init_surf.clone(),
            });
            tabs_core.request_focus_surface(init_surf);
        }

        // Pure event-driven LinkHub state subscription (0 idle CPU — wakes only on `watch::changed`).
        let hub_task = Some(cx.spawn(async move |this, cx| {
            while hub_state_rx.changed().await.is_ok() {
                let snap = hub_state_rx.borrow_and_update().clone();
                let keep_going = this
                    .update(cx, |pane, cx| {
                        pane.on_hub_snapshot(snap, cx);
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        }));

        let initial_slug = ThemeDesignerState::default().family_base_slug();
        let theme_id_input = cx.new(|cx| {
            let mut input = CreoInput::new("テーマ名（例: amber）", cx);
            input.set_text(initial_slug, window, cx);
            input
        });
        cx.observe(&theme_id_input, |this, input, cx| {
            this.theme_designer
                .set_theme_id(input.read(cx).text().to_owned());
            cx.notify();
        })
        .detach();

        cx.on_release(|pane, cx| {
            let had_live_preview = pane.pre_live_window_theme.is_some();
            pane.restore_pre_live_window_theme_on_app(cx);
            if had_live_preview {
                pane.clear_all_surfaces_theme();
            }
        })
        .detach();

        let initial_any_live = hub_snap.surfaces.iter().any(|s| s.mode == EditorMode::On);
        Self {
            hub,
            hub_snap,
            _hub_task: hub_task,
            banner_task: None,
            #[cfg(feature = "midi-io")]
            gear: None,
            #[cfg(feature = "midi-io")]
            gear_snap: GearBridgeSnapshot::default(),
            #[cfg(feature = "midi-io")]
            gear_state_task: None,
            #[cfg(feature = "midi-io")]
            gear_event_task: None,
            host_window_id,
            pre_live_window_theme: None,
            show_embedded_header: config.show_embedded_header,
            decks: match config.decks_dir {
                Some(dir) => DeckManager::new(dir),
                None => DeckManager::default(),
            },
            active_deck_error: None,
            tabs_core,
            tabs_ui: HashMap::new(),
            known_surfaces,
            field_inputs: HashMap::new(),
            consumed_hub_review_status,
            last_review_surface_id: None,
            default_review_lane: config.default_review_lane,
            review_targets: Vec::new(),
            review_target_picker_open: false,
            review_target_idle_expanded: false,
            external_targets: Vec::new(),
            on_select_external_target: None,
            on_toggle_hardware: None,
            #[cfg(feature = "midi-io")]
            pending_auto_hardware_enable: initial_any_live,
            lane_binder: ExternalLaneBinder::default(),
            latent_drawer_open: false,
            surface_picker_open: false,
            #[cfg(feature = "midi-io")]
            lnx_gear_select_open: false,
            #[cfg(feature = "midi-io")]
            selected_gear_id: None,
            show_inspect_rack: true,
            inspect_rack_folded: !initial_any_live,
            pre_theme_rack_folded: None,
            inspect_rack_variant: InspectRackVariant::Roto,
            inspect_rack_variant_manual: false,
            inspect_rack_columns: InspectRackColumns::Auto,
            inspect_rack_role_label: SharedString::from("INSPECT"),
            vcm: VirtualControlMachine::default(),
            pad_hold_task: None,
            standby_live: false,
            external_lease_follow: ExternalLeaseFollow::default(),
            last_live_sync_active: Some(initial_any_live),
            pending_live_modes: HashMap::new(),
            pending_node_selections: HashMap::new(),
            last_raw_remote_selections: HashMap::new(),
            hovered_rack_slot: None,
            hovered_strip_slot: None,
            causal_pulse_seq: 0,
            active_hardware_slot: None,
            active_slot_task: None,
            prev_surface_order: None,
            last_deck_dir: None,
            deck_anim_seq: 0,
            theme_designer: ThemeDesignerState::default(),
            theme_id_input,
            theme_scroll: ScrollHandle::new(),
            last_live_readout: None,
            theme_build_in_flight: false,
        }
    }

    /// Inject or replace host-supplied external target candidates (e.g. active VP lane Local URLs).
    pub fn set_external_targets(
        &mut self,
        targets: Vec<ExternalTargetCandidate>,
        cx: &mut Context<Self>,
    ) {
        if self.external_targets != targets {
            self.external_targets = targets;
            cx.notify();
        }
    }

    /// Register a callback invoked (via `window.defer`) when an unconnected [`ExternalTargetCandidate`]
    /// is clicked in `[● Target ▾]`. If an already-connected surface matches `surface_hint`, Inspector
    /// focuses it directly and binds its review lane without invoking this launch callback.
    pub fn set_external_target_handler(
        &mut self,
        cb: impl Fn(&ExternalTargetCandidate, &mut Window, &mut App) + 'static,
    ) {
        self.on_select_external_target = Some(Arc::new(cb));
    }

    /// Alias for [`InspectorPane::set_external_target_handler`].
    pub fn on_select_external_target(
        &mut self,
        cb: impl Fn(&ExternalTargetCandidate, &mut Window, &mut App) + 'static,
    ) {
        self.set_external_target_handler(cb);
    }

    /// Register a callback for toggling opt-in physical hardware (LNX / ROTO / nK2) from the Rack settings panel.
    pub fn set_hardware_toggle_handler(
        &mut self,
        cb: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) {
        self.on_toggle_hardware = Some(Arc::new(cb));
        #[cfg(feature = "midi-io")]
        if self.gear.is_none() && self.is_live_sync_active() {
            self.pending_auto_hardware_enable = true;
        }
    }

    /// Synchronize the default VP wire lane address used for Review commits.
    pub fn set_default_review_lane(&mut self, lane_wire: Option<String>, cx: &mut Context<Self>) {
        if self.default_review_lane != lane_wire {
            self.default_review_lane = lane_wire;
            cx.notify();
        }
    }

    /// Inject structured Review destination candidates (e.g. VP's running sessions & standby repos)
    /// for the Review Dock 2-tier grouped picker. When empty, the Dock preserves legacy
    /// `default_review_lane` / hub lanes behavior.
    pub fn set_review_targets(
        &mut self,
        targets: Vec<ReviewTargetCandidate>,
        cx: &mut Context<Self>,
    ) {
        if self.review_targets != targets {
            self.review_targets = targets;
            if self.review_targets.is_empty() {
                self.review_target_picker_open = false;
                self.review_target_idle_expanded = false;
            }
            cx.notify();
        }
    }

    /// Register or replace a host-provided bundled KDL Deck (+ optional Luau binding script) for `app_or_stem`.
    /// User edits under `~/.config/creo/decks/<stem>.kdl` automatically take precedence and hot-reload.
    pub fn set_bundled_deck(
        &mut self,
        app_or_stem: impl AsRef<str>,
        kdl: impl Into<String>,
        luau: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.decks
            .set_host_bundled_deck(app_or_stem.as_ref(), kdl, luau);
        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
        cx.notify();
    }

    /// Eject the active surface's KDL Deck (either App-bundled or auto-derived from `.controls()`)
    /// into `~/.config/creo/decks/<stem>.kdl` for live hot-reload editing.
    pub fn eject_active_deck(
        &mut self,
        overwrite: bool,
        cx: &mut Context<Self>,
    ) -> Result<std::path::PathBuf, String> {
        let Some(raw) = self.current_surface() else {
            return Err("接続中の対象プロセスがありません".into());
        };
        let path = self.decks.eject_for_surface(&raw, overwrite)?;
        self.tabs_core.state_mut(&raw.surface).set_banner(
            format!("✓ Deck KDL を {} へ書き出しました", path.display()),
            Instant::now(),
        );
        self.schedule_banner_expiry(cx);
        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
        cx.notify();
        Ok(path)
    }

    /// Return the active surface's Deck provenance (`UserFile` / `AppBundled` / `AutoDerived`).
    pub fn active_deck_source(&mut self) -> Option<DeckSourceInfo> {
        let raw = self.current_surface()?;
        Some(self.decks.project_surface(&raw).source)
    }

    /// Request focusing a specific connected surface ID or app name.
    pub fn focus_surface(&mut self, surface_or_app: impl Into<String>, cx: &mut Context<Self>) {
        let target = surface_or_app.into();
        self.tabs_core.request_focus_surface(target.clone());
        let _ = self
            .hub
            .cmd_tx
            .send(ControllerInbound::Focus { surface: target });
        cx.notify();
    }

    /// Toggle the inline rack settings panel (`⚙`: VP Hub / LNX controller selector + KDL×Luau Deck config).
    pub fn toggle_latent_drawer(&mut self, cx: &mut Context<Self>) {
        let next = !self.latent_drawer_open;
        self.set_rack_settings_open(next, cx);
    }

    /// Open or close the inline rack settings panel (`⚙`: VP Hub / LNX controller selector + KDL×Luau Deck config).
    pub fn set_rack_settings_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.latent_drawer_open != open {
            self.latent_drawer_open = open;
            if open {
                self.surface_picker_open = false;
            } else {
                #[cfg(feature = "midi-io")]
                {
                    self.lnx_gear_select_open = false;
                }
            }
            cx.notify();
        }
    }

    #[must_use]
    pub const fn rack_settings_open(&self) -> bool {
        self.latent_drawer_open
    }

    /// Toggle the `[● Target ▾]` picker dropdown.
    pub fn toggle_surface_picker(&mut self, cx: &mut Context<Self>) {
        if !can_open_target_picker(self.hub_snap.surfaces.len(), self.external_targets.len()) {
            self.surface_picker_open = false;
            return;
        }
        self.surface_picker_open = !self.surface_picker_open;
        if self.surface_picker_open {
            self.latent_drawer_open = false;
            #[cfg(feature = "midi-io")]
            {
                self.lnx_gear_select_open = false;
            }
        }
        cx.notify();
    }

    /// Close transient header popovers (used e.g. when entering Mini Float HUD).
    pub fn close_overlays(&mut self, cx: &mut Context<Self>) {
        self.latent_drawer_open = false;
        self.surface_picker_open = false;
        #[cfg(feature = "midi-io")]
        {
            self.lnx_gear_select_open = false;
        }
        cx.notify();
    }

    /// Show or hide the embedded [`InspectRack`] (`ROTO` ⇄ `LPD8`) bay inside this pane.
    pub fn set_show_inspect_rack(&mut self, show: bool, cx: &mut Context<Self>) {
        if self.show_inspect_rack != show {
            self.show_inspect_rack = show;
            cx.notify();
        }
    }

    #[must_use]
    pub const fn show_inspect_rack(&self) -> bool {
        self.show_inspect_rack
    }

    /// Fold or unfold the embedded [`InspectRack`] to its `28px` `1U Faceplate`.
    pub fn set_inspect_rack_folded(&mut self, folded: bool, cx: &mut Context<Self>) {
        self.pre_theme_rack_folded = None;
        if self.inspect_rack_folded != folded {
            self.inspect_rack_folded = folded;
            if folded {
                self.hovered_rack_slot = None;
            }
            cx.notify();
        }
    }

    #[must_use]
    pub const fn inspect_rack_folded(&self) -> bool {
        self.inspect_rack_folded
    }

    /// Switch the [`InspectRack`] skin (`ROTO Rack` ⇄ `LPD8 Rack`, sharing the exact same 8-slot KDL Deck).
    pub fn set_inspect_rack_variant(
        &mut self,
        variant: InspectRackVariant,
        cx: &mut Context<Self>,
    ) {
        self.inspect_rack_variant_manual = true;
        if self.inspect_rack_variant != variant {
            self.inspect_rack_variant = variant;
            self.hovered_rack_slot = None;
            cx.notify();
        }
    }

    #[must_use]
    pub const fn inspect_rack_variant(&self) -> InspectRackVariant {
        self.inspect_rack_variant
    }

    /// Configure `2×4` (narrow vertical Peek) vs `1×8` (wide horizontal Peek) column geometry for `ROTO Rack`.
    pub fn set_inspect_rack_columns(
        &mut self,
        columns: InspectRackColumns,
        cx: &mut Context<Self>,
    ) {
        if self.inspect_rack_columns != columns {
            self.inspect_rack_columns = columns;
            cx.notify();
        }
    }

    /// Override the `1U Faceplate` domain role tag (defaults to `"INSPECT"`).
    pub fn set_inspect_rack_role_label(
        &mut self,
        role: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let next: SharedString = role.into();
        if self.inspect_rack_role_label != next {
            self.inspect_rack_role_label = next;
            cx.notify();
        }
    }

    /// Apply an on-screen virtual knob drag on [`InspectRack`] without corrupting Soft-Takeover
    /// Pickup state (`last_knob_norm` / `armed`) of any leased non-motorized controller (LPD8 / nK2).
    pub fn apply_virtual_inspect_knob(
        &mut self,
        slot_idx: usize,
        norm: f64,
        cx: &mut Context<Self>,
    ) {
        if slot_idx >= BANK_SIZE {
            return;
        }
        if self.theme_designer.active {
            if let Some(readout) = self.theme_designer.apply_hardware_knob_norm(slot_idx, norm) {
                self.pulse_causal_slot(slot_idx, cx);
                self.last_live_readout = Some(readout);
                self.sync_theme_live_preview(cx);
                #[cfg(feature = "midi-io")]
                self.push_hardware_projection();
                cx.notify();
            }
            return;
        }
        let Some(raw) = self.current_surface() else {
            return;
        };
        let proj = self.decks.project_surface(&raw);
        self.active_deck_error = proj.source.error;
        let next_cmd = {
            let st = self.tabs_core.state_mut(&raw.surface);
            let slots = st.knob_slots(
                &proj.snapshot,
                proj.global_bank_slots.as_deref(),
                &proj.node_bank_slots,
            );
            let slice = st.bank.active_bank_slots(&slots);
            slice.get(slot_idx).copied().flatten().and_then(|field| {
                st.bank
                    .apply_virtual_rack_knob(slot_idx, norm, field)
                    .map(|v| (field.clone(), v))
            })
        };
        if let Some((field, next_val)) = next_cmd {
            self.pulse_causal_slot(slot_idx, cx);
            let val_str = next_val
                .as_f64()
                .map(|n| slider_spec_for(&field).format_value(n))
                .unwrap_or_else(|| next_val.to_string());
            self.last_live_readout = Some((field.label.clone(), val_str));
            self.dispatch_deck_set(&raw.surface, &field.id, next_val, cx);
        }
    }

    /// Trigger the paired RGB push-button / pad action on slot `0..8` of the active bank.
    pub fn press_inspect_slot_button(&mut self, slot_idx: usize, cx: &mut Context<Self>) {
        if slot_idx >= BANK_SIZE || self.theme_designer.active {
            return;
        }
        let Some(raw) = self.current_surface() else {
            return;
        };
        let proj = self.decks.project_surface(&raw);
        self.active_deck_error = proj.source.error;
        let outcome = {
            let st = self.tabs_core.state_mut(&raw.surface);
            let slots = st.knob_slots(
                &proj.snapshot,
                proj.global_bank_slots.as_deref(),
                &proj.node_bank_slots,
            );
            let slice = st.bank.active_bank_slots(&slots);
            slice.get(slot_idx).copied().flatten().and_then(|field| {
                let cur = proj.snapshot.values.get(&field.id);
                resolve_inspect_slot_button_action(field, cur)
            })
        };
        if outcome.is_some() {
            self.pulse_causal_slot(slot_idx, cx);
        }
        match outcome {
            Some(SlotButtonOutcome::SetValue { field_id, value }) => {
                self.dispatch_deck_set(&raw.surface, &field_id, value, cx);
            }
            Some(SlotButtonOutcome::ResetField { field_id }) => {
                self.dispatch_deck_reset(&raw.surface, Some(&field_id), cx);
            }
            None => {}
        }
    }

    /// Update continuous touch / pressure (`0.0..=1.0`) on slot `0..8` of the active [`InspectRack`] bank.
    /// Synchronizes both on-screen `LPD8 Rack` pressure gauges and connected physical LPD8 RGB pad brightness.
    pub fn set_inspect_slot_touch(
        &mut self,
        slot_idx: usize,
        norm: f64,
        active: bool,
        cx: &mut Context<Self>,
    ) {
        if slot_idx >= BANK_SIZE || self.theme_designer.active {
            return;
        }
        let Some(raw) = self.current_surface() else {
            return;
        };
        let changed = self
            .tabs_core
            .state_mut(&raw.surface)
            .bank
            .set_slot_touch(slot_idx, norm, active);
        if active {
            self.pulse_causal_slot(slot_idx, cx);
        }
        if changed {
            #[cfg(feature = "midi-io")]
            self.push_hardware_projection();
            cx.notify();
        }
    }

    fn is_ui_otherwise_live(&self) -> bool {
        self.standby_live
            || self.is_any_surface_live()
            || (self.theme_designer.active && self.theme_designer.live_preview)
    }

    fn is_live_sync_active(&self) -> bool {
        self.is_ui_otherwise_live() || self.external_lease_follow.is_lease_driven_live()
    }

    #[cfg(feature = "midi-io")]
    fn sync_roto_hardware_page(&self, _bank_index: usize) {
        // ROTO DAW/MIX (`02 0A 07`) projects unlimited pages directly from `RotoSurfaceSnapshot`
        // via `push_hardware_projection` without a 4-page MIDI setup ceiling.
    }

    fn sync_live_gear_state(&mut self, live: bool) {
        self.last_live_sync_active = Some(live);
        #[cfg(feature = "midi-io")]
        {
            if let Some(gear) = &self.gear {
                let _ = gear
                    .cmd_tx
                    .send(GearUiCommand::SetLiveSync { active: live });
            }
            self.push_hardware_projection();
        }
    }

    fn sync_live_edge_from_state(&mut self) {
        let live = self.is_live_sync_active();
        if self.last_live_sync_active != Some(live) {
            self.inspect_rack_folded = !live;
            if self.inspect_rack_folded {
                self.hovered_rack_slot = None;
            }
            #[cfg(feature = "midi-io")]
            if live && self.gear.is_none() && self.on_toggle_hardware.is_some() {
                self.pending_auto_hardware_enable = true;
            } else if !live {
                self.pending_auto_hardware_enable = false;
            }
            self.sync_live_gear_state(live);
        }
    }

    fn set_theme_designer_active(&mut self, active: bool) {
        if self.theme_designer.active != active {
            self.theme_designer.active = active;
            if !active && let Some(prev_folded) = self.pre_theme_rack_folded.take() {
                self.inspect_rack_folded = prev_folded;
            }
            self.sync_live_edge_from_state();
        }
    }

    fn enter_theme_designer(&mut self, fold_rack: bool, cx: &mut Context<Self>) {
        if fold_rack && !self.theme_designer.active && self.pre_theme_rack_folded.is_none() {
            self.pre_theme_rack_folded = Some(self.inspect_rack_folded);
        }
        if let Some(sid) = self.active_surface_id() {
            self.tabs_core.state_mut(&sid).awaiting_pick_selection = false;
        }
        self.theme_designer.active = true;
        self.sync_theme_live_preview(cx);
        if fold_rack {
            self.inspect_rack_folded = true;
        }
    }

    fn suspend_optimistic_node_selection(&mut self, surf_id: &str) {
        if let Some(queue) = self.pending_node_selections.get_mut(surf_id) {
            queue.suspend_override();
        }
    }

    /// Apply an immediate local [`LinkSelection`] for `node_id` so `Center` and `UPPER` update on
    /// Frame 0 while `SurfaceInbound::SelectNode` is in flight, guarding against stale echoes.
    fn apply_optimistic_node_selection(&mut self, surf_id: &str, node_id: &str) {
        let mut was_picking = false;
        if let Some(s) = self
            .hub_snap
            .surfaces
            .iter_mut()
            .find(|s| s.surface == surf_id)
        {
            was_picking = s.picking;
            let optimistic = synthesize_optimistic_node_selection(s, node_id);
            let raw_baseline = self
                .last_raw_remote_selections
                .get(surf_id)
                .and_then(Option::as_ref)
                .or(s.selection.as_ref());
            let expires_at = Instant::now() + PENDING_NODE_SELECTION_TTL;
            match self.pending_node_selections.get_mut(surf_id) {
                Some(queue) => queue.push_request(raw_baseline, optimistic.clone(), expires_at),
                None => {
                    let queue = OptimisticNodeSelectionQueue::new(
                        raw_baseline,
                        optimistic.clone(),
                        expires_at,
                    );
                    self.pending_node_selections
                        .insert(surf_id.to_owned(), queue);
                }
            }
            s.selection = Some(optimistic);
        }
        let st = self.tabs_core.state_mut(surf_id);
        if was_picking {
            st.pick_cancelled_locally = true;
        }
        st.awaiting_pick_selection = false;
        st.bank.bank_index = 0;
        st.bank.reset_pickup();
    }

    /// Toggle `RotoPadStrip` (`A`) focus (`◀ + ▶` simultaneous press):
    /// focuses `A` when in `Controls`, or unfocuses back to `Controls` when `A` is focused.
    pub fn toggle_strip_focus(&mut self, cx: &mut Context<Self>) -> VcmLevel {
        let Some(raw) = self.current_surface() else {
            self.vcm.set_level(VcmLevel::Controls);
            #[cfg(feature = "midi-io")]
            self.push_hardware_projection();
            cx.notify();
            return VcmLevel::Controls;
        };
        let has_distinct_pages = self.decks.project_surface(&raw).global_pages.len() > 1;
        let next = self.vcm.toggle_strip_focus(has_distinct_pages);
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
        cx.notify();
        next
    }

    /// Move the cursor across `RotoPadStrip` (`A`) by `delta` (`-1` or `+1`) while `A` is focused,
    /// flipping the 8-slot page at boundaries and immediately updating `Center`.
    pub fn step_focused_strip_cursor(&mut self, delta: i32, cx: &mut Context<Self>) -> bool {
        if !self.vcm.is_strip_focused() {
            return false;
        }
        let snap = self.compute_vcm_snapshot_for_active();
        let Some(next_idx) =
            self.vcm
                .step_focused_cursor(delta, snap.active_strip_index, snap.strip_targets.len())
        else {
            return false;
        };
        let Some(target) = snap.strip_targets.get(next_idx).cloned() else {
            return false;
        };
        if let Some(surf_id) = self.active_surface_id() {
            self.activate_lower_pad_target_with_mode(&surf_id, target, false, cx);
            true
        } else {
            false
        }
    }

    /// One-Tap Live Sync:
    /// - `live == true`: sets `EditorMode::On`, auto-expands `InspectRack`, attaches/leases Inspect-dedicated
    ///   LNX gear (`ROTO` > `LPD8`) when idle, and syncs all physical motors, mini LCDs, and RGB buttons.
    /// - `live == false`: sets `EditorMode::Off`, cleanly releases Inspect-dedicated LNX leases, and folds
    ///   `InspectRack` to `1U`.
    pub fn set_surface_live_mode(
        &mut self,
        surface_id: &str,
        live: bool,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        if !live {
            self.standby_live = false;
        }
        self.external_lease_follow.note_ui_live_change(live);
        let mode = if live {
            EditorMode::On
        } else {
            EditorMode::Off
        };
        self.send_surface_cmd(surface_id, SurfaceInbound::Mode { mode });
        // Optimistically reflect the requested mode in `hub_snap` + `pending_live_modes` so an
        // in-flight `on_hub_snapshot` or deferred `attach_gear_bridge` never oscillates `SetLiveSync`.
        self.pending_live_modes.insert(
            surface_id.to_owned(),
            (mode, Instant::now() + PENDING_LIVE_MODE_TTL),
        );
        if let Some(s) = self
            .hub_snap
            .surfaces
            .iter_mut()
            .find(|s| s.surface == surface_id)
        {
            s.mode = mode;
        }
        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        if live && self.gear.is_none() {
            if let (Some(cb), Some(win)) = (self.on_toggle_hardware.clone(), window) {
                self.pending_auto_hardware_enable = false;
                win.defer(cx, move |w, cx| {
                    cb(true, w, cx);
                });
            } else if self.on_toggle_hardware.is_some() {
                self.pending_auto_hardware_enable = true;
            }
        } else if !live {
            self.pending_auto_hardware_enable = false;
        }
        #[cfg(not(feature = "midi-io"))]
        let _ = window;
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
        cx.notify();
    }

    /// Toggle `[● Live]` when 0 target surfaces are currently connected (`waiting_rack`).
    /// If a target surface connects while standby Live (or external LNX lease Live) is active,
    /// that surface is automatically promoted to `EditorMode::On`.
    pub fn set_standby_live_mode(
        &mut self,
        live: bool,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.standby_live = live;
        self.external_lease_follow.note_ui_live_change(live);
        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        if live && self.gear.is_none() {
            if let (Some(cb), Some(win)) = (self.on_toggle_hardware.clone(), window) {
                self.pending_auto_hardware_enable = false;
                win.defer(cx, move |w, cx| {
                    cb(true, w, cx);
                });
            } else if self.on_toggle_hardware.is_some() {
                self.pending_auto_hardware_enable = true;
            }
        } else if !live {
            self.pending_auto_hardware_enable = false;
        }
        #[cfg(not(feature = "midi-io"))]
        let _ = window;
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
        cx.notify();
    }

    /// Bidirectional LNX Patchbay auto-follow (`mem_1CiN6wLMnKxQidWk7YWDSB`):
    /// - External LNX Inspect-gear lease granted (`ROTO` / `LPD8`, `held_by_us`) → `[● Live]` ON & Rack unfold.
    /// - External LNX Inspect-gear lease revoked / yielded → `[● Live]` OFF & Rack `1U` fold.
    #[cfg(feature = "midi-io")]
    fn reconcile_external_lease_follow(&mut self, cx: &mut Context<Self>) {
        let now_held = self.gear_snap.gears.iter().any(|g| {
            g.held_by_us && detect_inspect_rack_variant(&g.gear_id, &g.profile_id).is_some()
        });
        let pending_for_us = self.gear_snap.gears.iter().any(|g| {
            g.present
                && g.assigned_to_us
                && !g.peer_occupied
                && detect_inspect_rack_variant(&g.gear_id, &g.profile_id).is_some()
        });
        match self.external_lease_follow.reconcile(
            now_held,
            pending_for_us,
            self.is_ui_otherwise_live(),
        ) {
            ExternalLeaseAction::None => {}
            ExternalLeaseAction::FollowLiveOn => {
                if let Some(sid) = self.active_surface_id() {
                    self.set_surface_live_mode(&sid, true, None, cx);
                } else {
                    self.sync_live_edge_from_state();
                    self.push_hardware_projection();
                }
            }
            ExternalLeaseAction::FollowLiveOff => {
                self.standby_live = false;
                if self.theme_designer.active && self.theme_designer.live_preview {
                    self.clear_theme_live_preview(cx);
                }
                let live_sids: Vec<String> = self
                    .hub_snap
                    .surfaces
                    .iter()
                    .filter(|s| s.mode == EditorMode::On)
                    .map(|s| s.surface.clone())
                    .collect();
                for sid in live_sids {
                    self.set_surface_live_mode(&sid, false, None, cx);
                }
                self.sync_live_edge_from_state();
            }
        }
    }

    fn clear_causal_highlights(&mut self) {
        self.hovered_rack_slot = None;
        self.hovered_strip_slot = None;
        self.active_hardware_slot = None;
        self.active_slot_task = None;
    }

    fn pulse_causal_slot(&mut self, slot_idx: usize, cx: &mut Context<Self>) {
        if slot_idx >= BANK_SIZE {
            return;
        }
        self.causal_pulse_seq = self.causal_pulse_seq.wrapping_add(1);
        let seq = self.causal_pulse_seq;
        self.active_hardware_slot = Some((slot_idx, seq));
        self.active_slot_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(CAUSAL_SLOT_PULSE_DURATION)
                .await;
            let _ = this.update(cx, |pane, cx| {
                if pane.active_hardware_slot == Some((slot_idx, seq)) {
                    pane.active_hardware_slot = None;
                    pane.active_slot_task = None;
                    cx.notify();
                }
            });
        }));
    }

    fn active_causal_slot(&self, pad_touch_active: &[bool; BANK_SIZE]) -> Option<usize> {
        if let Some(s) = self.hovered_rack_slot {
            return Some(s);
        }
        if let Some(s) = self.hovered_strip_slot {
            return Some(s);
        }
        if let Some(s) = pad_touch_active.iter().position(|&a| a) {
            return Some(s);
        }
        self.active_hardware_slot.map(|(s, _)| s)
    }

    #[must_use]
    pub fn latent_drawer_open(&self) -> bool {
        self.latent_drawer_open
    }

    #[must_use]
    pub fn surface_picker_open(&self) -> bool {
        self.surface_picker_open
    }

    #[must_use]
    pub fn hub_mode(&self) -> &HubConnectionMode {
        &self.hub_snap.mode
    }

    #[must_use]
    pub fn external_targets(&self) -> &[ExternalTargetCandidate] {
        &self.external_targets
    }

    /// Total unsent review change count across all connected `/link` surfaces (useful for R-Rail badges).
    #[must_use]
    pub fn total_change_count(&self) -> usize {
        self.hub_snap
            .surfaces
            .iter()
            .map(|s| collect_review_changes(s).len())
            .sum()
    }

    /// Returns `true` if any connected `/link` surface is currently in `EditorMode::On`.
    #[must_use]
    pub fn is_any_surface_live(&self) -> bool {
        self.hub_snap
            .surfaces
            .iter()
            .any(|s| s.mode == EditorMode::On)
    }

    #[must_use]
    pub fn is_hardware_attached(&self) -> bool {
        #[cfg(feature = "midi-io")]
        {
            self.gear.is_some()
        }
        #[cfg(not(feature = "midi-io"))]
        {
            false
        }
    }

    /// Attach a [`GearBridgeHandle`] with pure event-driven subscriptions (0 idle CPU).
    #[cfg(feature = "midi-io")]
    pub fn attach_gear_bridge(&mut self, gear: GearBridgeHandle, cx: &mut Context<Self>) {
        self.detach_gear_bridge_inner();
        let mut gear_state_rx = gear.state_rx.clone();
        self.gear_snap = gear_state_rx.borrow_and_update().clone();
        let gear_event_rx = Arc::clone(&gear.event_rx);

        self.gear_state_task = Some(cx.spawn(async move |this, cx| {
            while gear_state_rx.changed().await.is_ok() {
                let snap = gear_state_rx.borrow_and_update().clone();
                let keep = this
                    .update(cx, |pane, cx| {
                        pane.gear_snap = snap;
                        pane.sync_rack_variant_from_gear();
                        pane.reconcile_external_lease_follow(cx);
                        pane.push_hardware_projection();
                        cx.notify();
                    })
                    .is_ok();
                if !keep {
                    break;
                }
            }
        }));

        self.gear_event_task = Some(cx.spawn(async move |this, cx| {
            loop {
                let next_ev = std::future::poll_fn(|wcx| {
                    let Ok(mut rx) = gear_event_rx.lock() else {
                        return Poll::Ready(None);
                    };
                    rx.poll_recv(wcx)
                })
                .await;
                let Some(first) = next_ev else {
                    break;
                };
                let mut batch = vec![first];
                if let Ok(mut rx) = gear_event_rx.lock() {
                    while let Ok(more) = rx.try_recv() {
                        batch.push(more);
                    }
                }
                let keep = this
                    .update(cx, |pane, cx| {
                        for ev in batch {
                            pane.handle_hardware_event(ev, cx);
                        }
                        pane.push_hardware_projection();
                        cx.notify();
                    })
                    .is_ok();
                if !keep {
                    break;
                }
            }
        }));

        self.gear = Some(gear);
        self.pending_auto_hardware_enable = false;
        self.sync_rack_variant_from_gear();
        self.reconcile_external_lease_follow(cx);
        self.sync_live_gear_state(self.is_live_sync_active());
        cx.notify();
    }

    /// Detach any attached [`GearBridgeHandle`] and return it to the caller (e.g. for synchronous shutdown).
    #[cfg(feature = "midi-io")]
    pub fn detach_gear_bridge(&mut self, cx: &mut Context<Self>) -> Option<GearBridgeHandle> {
        let prev = self.detach_gear_bridge_inner();
        cx.notify();
        prev
    }

    #[cfg(feature = "midi-io")]
    fn detach_gear_bridge_inner(&mut self) -> Option<GearBridgeHandle> {
        self.gear_state_task = None;
        self.gear_event_task = None;
        self.gear_snap = GearBridgeSnapshot::default();
        self.external_lease_follow = ExternalLeaseFollow::default();
        self.gear.take()
    }

    /// Dispatch one of the 5 canonical Inspector verbs (`Target`, `Mode`, `PickScope`, `BankControls`, `ResetCommit`).
    pub fn dispatch_action(&mut self, action: InspectorAction, cx: &mut Context<Self>) {
        match action {
            InspectorAction::StepTarget(delta) => {
                if let Some(next_id) = self.tabs_core.step_surface(
                    &self.hub_snap.surfaces,
                    self.hub_snap.active_surface.as_deref(),
                    delta,
                ) {
                    self.switch_to_surface(next_id, cx);
                }
            }
            InspectorAction::SelectTarget(surface_id) => {
                self.switch_to_surface(surface_id, cx);
            }
            InspectorAction::ToggleMode => {
                if let Some(s) = self.current_surface() {
                    let next_live = s.mode != EditorMode::On;
                    self.set_surface_live_mode(&s.surface, next_live, None, cx);
                } else {
                    let next_live = !self.is_live_sync_active();
                    self.set_standby_live_mode(next_live, None, cx);
                }
            }
            InspectorAction::SetMode(mode) => {
                if let Some(s) = self.current_surface() {
                    self.set_surface_live_mode(&s.surface, mode == EditorMode::On, None, cx);
                } else {
                    self.set_standby_live_mode(mode == EditorMode::On, None, cx);
                }
            }
            InspectorAction::TogglePick => {
                if let Some(s) = self.current_surface() {
                    self.vcm.clear_pending_cursor();
                    self.pending_node_selections.remove(&s.surface);
                    self.set_theme_designer_active(false);
                    let st = self.tabs_core.state_mut(&s.surface);
                    st.pick_cancelled_locally = s.picking;
                    if !s.picking {
                        st.set_tab(InspectorTab::Component);
                    }
                    self.send_surface_cmd(&s.surface, SurfaceInbound::Pick { active: !s.picking });
                    #[cfg(feature = "midi-io")]
                    self.push_hardware_projection();
                    cx.notify();
                }
            }
            InspectorAction::StepScope(delta) => {
                self.set_theme_designer_active(false);
                if let Some(id) = self.active_surface_id() {
                    self.suspend_optimistic_node_selection(&id);
                    let prev_idx = self.tabs_core.state_mut(&id).bank.tab.index();
                    self.tabs_core.state_mut(&id).step_tab(delta);
                    let next_idx = self.tabs_core.state_mut(&id).bank.tab.index();
                    if prev_idx != next_idx {
                        self.clear_causal_highlights();
                        self.last_deck_dir = deck_direction(Some(prev_idx), next_idx);
                        self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
                    }
                    #[cfg(feature = "midi-io")]
                    self.push_hardware_projection();
                    cx.notify();
                }
            }
            InspectorAction::SelectNode(node_id) => {
                if let Some(id) = self.active_surface_id() {
                    self.set_theme_designer_active(false);
                    self.clear_causal_highlights();
                    let st = self.tabs_core.state_mut(&id);
                    st.set_tab(InspectorTab::Component);
                    st.browsing_tree = false;
                    self.apply_optimistic_node_selection(&id, &node_id);
                    self.send_surface_cmd(&id, SurfaceInbound::SelectNode { id: node_id });
                    #[cfg(feature = "midi-io")]
                    self.push_hardware_projection();
                    cx.notify();
                }
            }
            InspectorAction::StepBank(delta) => {
                if self.theme_designer.active {
                    let next_step = match self.theme_designer.step {
                        ThemeStudioStep::Palette if delta > 0 => {
                            Some(ThemeStudioStep::RolesAndTune)
                        }
                        ThemeStudioStep::RolesAndTune if delta < 0 => {
                            Some(ThemeStudioStep::Palette)
                        }
                        _ => None,
                    };
                    if let Some(step) = next_step {
                        self.vcm.gestures.reset();
                        self.theme_designer.set_step(step);
                        self.sync_theme_live_preview(cx);
                        #[cfg(feature = "midi-io")]
                        self.push_hardware_projection();
                        cx.notify();
                    }
                    return;
                }
                if let Some(raw) = self.current_surface() {
                    let proj = self.decks.project_surface(&raw);
                    self.active_deck_error = proj.source.error;
                    let (prev_bank, next_bank) = {
                        let st = self.tabs_core.state_mut(&raw.surface);
                        let len = st
                            .knob_slots(
                                &proj.snapshot,
                                proj.global_bank_slots.as_deref(),
                                &proj.node_bank_slots,
                            )
                            .len();
                        let prev = st.bank.bank_index;
                        st.bank.step_bank(delta, len);
                        (prev, st.bank.bank_index)
                    };
                    if next_bank != prev_bank {
                        self.clear_causal_highlights();
                        self.last_deck_dir = deck_direction(Some(prev_bank), next_bank);
                        self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
                    }
                    #[cfg(feature = "midi-io")]
                    {
                        self.push_hardware_projection();
                        self.sync_roto_hardware_page(next_bank);
                    }
                    cx.notify();
                }
            }
            InspectorAction::ControlInput {
                slot,
                norm,
                motor_mode,
            } => {
                if self.theme_designer.active {
                    if slot < BANK_SIZE
                        && let Some(readout) =
                            self.theme_designer.apply_hardware_knob_norm(slot, norm)
                    {
                        self.pulse_causal_slot(slot, cx);
                        self.last_live_readout = Some(readout);
                        self.sync_theme_live_preview(cx);
                        #[cfg(feature = "midi-io")]
                        self.push_hardware_projection();
                        cx.notify();
                    }
                    return;
                }
                if let Some(raw) = self.current_surface() {
                    let proj = self.decks.project_surface(&raw);
                    self.active_deck_error = proj.source.error;
                    let next_cmd = {
                        let st = self.tabs_core.state_mut(&raw.surface);
                        let slots = st.knob_slots(
                            &proj.snapshot,
                            proj.global_bank_slots.as_deref(),
                            &proj.node_bank_slots,
                        );
                        let slice = st.bank.active_bank_slots(&slots);
                        slice.get(slot).copied().flatten().and_then(|field| {
                            let cur = proj.snapshot.values.get(&field.id);
                            st.bank
                                .apply_control_input(slot, norm, field, cur, motor_mode)
                                .map(|v| (field.clone(), v))
                        })
                    };
                    if let Some((field, next_val)) = next_cmd {
                        self.pulse_causal_slot(slot, cx);
                        let val_str = next_val
                            .as_f64()
                            .map(|n| slider_spec_for(&field).format_value(n))
                            .unwrap_or_else(|| next_val.to_string());
                        self.last_live_readout = Some((field.label.clone(), val_str));
                        self.dispatch_deck_set(&raw.surface, &field.id, next_val, cx);
                    } else {
                        self.pulse_causal_slot(slot, cx);
                        // Repaint Soft-Takeover Pickup ghost dot during pre-crossing approach.
                        cx.notify();
                    }
                }
            }
            InspectorAction::ControlTouch { slot, pressed } => {
                if let Some(id) = self.active_surface_id() {
                    self.tabs_core
                        .state_mut(&id)
                        .bank
                        .set_roto_touch(slot, pressed);
                }
            }
            InspectorAction::ResetField(field_id) => {
                if let Some(id) = self.active_surface_id() {
                    self.dispatch_deck_reset(&id, Some(&field_id), cx);
                }
            }
            InspectorAction::ResetAll => {
                if let Some(s) = self.current_surface() {
                    self.reset_surface_all(&s.surface);
                    cx.notify();
                }
            }
            InspectorAction::CommitReview => {
                if let Some(id) = self.active_surface_id() {
                    let _ = self.dispatch_review_headless(&id, cx);
                    cx.notify();
                }
            }
        }
    }

    pub(crate) fn handle_window_activate(&mut self, cmd: ActivateCommand, cx: &mut Context<Self>) {
        if let Some(surf_id) = cmd.focus_surface {
            self.tabs_core.request_focus_surface(surf_id.clone());
            let _ = self
                .hub
                .cmd_tx
                .send(ControllerInbound::Focus { surface: surf_id });
        }
        #[cfg(feature = "midi-io")]
        if let Some(gear) = &self.gear {
            let _ = gear.cmd_tx.send(GearUiCommand::ReclaimAutoGears);
        }
        cx.notify();
    }

    fn schedule_banner_expiry(&mut self, cx: &mut Context<Self>) {
        self.banner_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(BANNER_EXPIRE_TIMER_DURATION)
                .await;
            let _ = this.update(cx, |pane, cx| {
                if pane.tabs_core.expire_banners(Instant::now()) {
                    cx.notify();
                }
                pane.banner_task = None;
            });
        }));
    }

    fn on_hub_snapshot(&mut self, mut snap: HubStateSnapshot, cx: &mut Context<Self>) {
        let now = Instant::now();
        // Preserve in-flight optimistic `set_surface_live_mode` transitions until the surface echoes
        // the requested `EditorMode` (or TTL expires) so intermediate snapshots never oscillate LNX lease.
        self.pending_live_modes.retain(|surf_id, (desired, until)| {
            if now >= *until {
                return false;
            }
            let Some(s) = snap.surfaces.iter_mut().find(|s| s.surface == *surf_id) else {
                return false;
            };
            if s.mode == *desired {
                false
            } else {
                s.mode = *desired;
                true
            }
        });
        // When a browser/app `Pick` completes (`picking: true -> false`) or its companion split-frame
        // `SurfaceOutbound::Selection` arrives immediately afterward (as well as external programmatic
        // selections when no local `SelectNode` queue is in flight), promote the surface tab to
        // `Component` scope and re-seed VCM `focused_cursor` onto the newly chosen component.
        let prev_active_surf = self.active_surface_id();
        for next_s in &snap.surfaces {
            let prev_raw_sel = self
                .last_raw_remote_selections
                .insert(next_s.surface.clone(), next_s.selection.clone())
                .flatten();
            let was_picking = self
                .hub_snap
                .surfaces
                .iter()
                .find(|p| p.surface == next_s.surface)
                .is_some_and(|p| p.picking);
            let has_in_flight = self.pending_node_selections.contains_key(&next_s.surface);
            let (promote_and_clear, reseed_cursor) = self
                .tabs_core
                .state_mut(&next_s.surface)
                .consume_external_pick_or_selection(
                    was_picking,
                    next_s.picking,
                    has_in_flight,
                    prev_raw_sel.as_ref(),
                    next_s.selection.as_ref(),
                    self.theme_designer.active,
                );
            if promote_and_clear {
                self.pending_node_selections.remove(&next_s.surface);
            }
            let is_active_surf = prev_active_surf.as_deref() == Some(next_s.surface.as_str())
                || snap.active_surface.as_deref() == Some(next_s.surface.as_str());
            if is_active_surf {
                if promote_and_clear && next_s.selection.is_some() {
                    self.set_theme_designer_active(false);
                }
                if reseed_cursor {
                    self.vcm.clear_pending_cursor();
                }
            }
        }
        // Preserve in-flight optimistic `SelectNode` FIFO queues so `Center` & `UPPER` never flash
        // an older or intermediate node (including `A -> B -> A`) while awaiting WebSocket echoes.
        self.pending_node_selections.retain(|surf_id, queue| {
            let Some(s) = snap.surfaces.iter_mut().find(|s| s.surface == *surf_id) else {
                return false;
            };
            queue.reconcile(&mut s.selection, now)
        });
        self.hub_snap = snap;

        let live_ids: HashSet<String> = self
            .hub_snap
            .surfaces
            .iter()
            .map(|s| s.surface.clone())
            .collect();

        // Prune disconnected surfaces' transient GPUI input entities to avoid unbounded memory growth.
        self.tabs_core.retain_surfaces(&live_ids);
        self.tabs_ui.retain(|k, _| live_ids.contains(k));
        self.pending_node_selections
            .retain(|k, _| live_ids.contains(k));
        self.last_raw_remote_selections
            .retain(|k, _| live_ids.contains(k));
        self.field_inputs.retain(|k, _| {
            k.split_once("::")
                .is_some_and(|(surf, _)| live_ids.contains(surf))
        });
        self.decks.retain_surfaces(&live_ids);

        // Bind any pending external target's review lane to newly connected surfaces.
        for s in &self.hub_snap.surfaces {
            if !self.known_surfaces.contains(&s.surface)
                && let Some(bound_lane) = self.lane_binder.take_for_new_surface(&s.surface, &s.app)
            {
                self.tabs_core.state_mut(&s.surface).selected_lane = Some(bound_lane);
            }
        }
        self.known_surfaces = live_ids;

        // If standby Live or an external LNX Inspect-gear lease is already active when the first
        // target surface connects, promote the active surface to `EditorMode::On` automatically.
        if (self.standby_live || self.external_lease_follow.is_lease_driven_live())
            && !self.is_any_surface_live()
            && let Some(sid) = self.active_surface_id()
        {
            self.standby_live = false;
            self.set_surface_live_mode(&sid, true, None, cx);
        }

        if self.hub_snap.last_review_status != self.consumed_hub_review_status {
            self.consumed_hub_review_status = self.hub_snap.last_review_status.clone();
            if let Some(ack_msg) = self.consumed_hub_review_status.clone()
                && let Some(target_surf) = self
                    .last_review_surface_id
                    .clone()
                    .or_else(|| self.active_surface_id())
            {
                self.tabs_core
                    .state_mut(&target_surf)
                    .set_banner(ack_msg, Instant::now());
                self.schedule_banner_expiry(cx);
            }
        }

        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
        cx.notify();
    }

    fn clear_all_surfaces_theme(&self) {
        for s in &self.hub_snap.surfaces {
            self.send_surface_cmd(&s.surface, SurfaceInbound::ClearTheme);
        }
    }

    fn restore_pre_live_window_theme_on_app(&mut self, cx: &mut App) {
        if let Some(saved_override) = self.pre_live_window_theme.take() {
            if !cx
                .windows()
                .iter()
                .any(|w| w.window_id() == self.host_window_id)
            {
                cx.clear_creo_window_theme(self.host_window_id);
                return;
            }
            match saved_override {
                Some(WindowThemeOverride {
                    theme_id: Some(id),
                    theme,
                }) if *id.theme() == theme => {
                    cx.set_creo_window_theme_id(self.host_window_id, id);
                }
                Some(WindowThemeOverride { theme, .. }) => {
                    cx.set_creo_window_custom_theme(self.host_window_id, theme);
                }
                None => {
                    cx.clear_creo_window_theme(self.host_window_id);
                }
            }
        }
    }

    fn restore_pre_live_window_theme(&mut self, cx: &mut Context<Self>) {
        self.restore_pre_live_window_theme_on_app(cx);
    }

    fn sync_theme_live_preview(&mut self, cx: &mut Context<Self>) {
        if self.theme_designer.live_preview {
            if self.pre_live_window_theme.is_none() {
                let existing = cx
                    .try_global::<CreoThemeGlobal>()
                    .and_then(|g| g.window_theme_override(self.host_window_id));
                self.pre_live_window_theme = Some(existing);
            }
            let derived = self.theme_designer.derive_current();
            cx.set_creo_window_custom_theme(self.host_window_id, derived.creo_theme);
            let active_id = self.active_surface_id();
            let vars = self.theme_designer.active_theme_vars();
            for s in &self.hub_snap.surfaces {
                if active_id.as_deref() == Some(s.surface.as_str()) {
                    self.send_surface_cmd(
                        &s.surface,
                        SurfaceInbound::ThemeVars { vars: vars.clone() },
                    );
                } else {
                    self.send_surface_cmd(&s.surface, SurfaceInbound::ClearTheme);
                }
            }
        } else {
            self.restore_pre_live_window_theme(cx);
            self.clear_all_surfaces_theme();
        }
        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
    }

    fn clear_theme_live_preview(&mut self, cx: &mut Context<Self>) {
        self.theme_designer.live_preview = false;
        self.restore_pre_live_window_theme(cx);
        self.clear_all_surfaces_theme();
        self.theme_designer.status_notice = Some((true, "ライブ適用をリセットしました".into()));
        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
    }

    fn save_protocol_kdl_and_build(&mut self, cx: &mut Context<Self>) {
        let dir = self.theme_designer.protocol_dir.clone();
        match self.theme_designer.save_protocol_kdl_to_dir(&dir) {
            Ok(kdl_path) => {
                let f_name = kdl_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("theme.kdl")
                    .to_string();
                if let Some(repo_root) = repo_root_for_protocol_dir(&dir) {
                    if self.theme_build_in_flight {
                        self.theme_designer.status_notice =
                            Some((true, format!("✓ {f_name} 保存（bun run build 実行中）")));
                    } else {
                        self.theme_build_in_flight = true;
                        self.theme_designer.status_notice =
                            Some((true, format!("✓ {f_name} 保存 — bun run build 実行中…")));
                        let f_done = f_name.clone();
                        cx.spawn(async move |this, cx| {
                            let build_res = cx
                                .background_executor()
                                .spawn(async move {
                                    let (bun_bin, augmented_path) = resolve_bun_for_gui_launch();
                                    let mut cmd = std::process::Command::new(bun_bin);
                                    cmd.args(["run", "build"]).current_dir(&repo_root);
                                    if let Some(p) = augmented_path {
                                        cmd.env("PATH", p);
                                    }
                                    cmd.output()
                                })
                                .await;
                            let _ = this.update(cx, |view, cx| {
                                view.theme_build_in_flight = false;
                                match build_res {
                                    Ok(out) if out.status.success() => {
                                        view.theme_designer.status_notice = Some((
                                            true,
                                            format!(
                                                "✓ {f_done} 保存 & DTCG/Web/Swift/Rust ビルド完了"
                                            ),
                                        ));
                                    }
                                    Ok(out) => {
                                        let stderr = String::from_utf8_lossy(&out.stderr);
                                        let first_line =
                                            stderr.lines().next().unwrap_or("exit non-zero");
                                        view.theme_designer.status_notice = Some((
                                            false,
                                            format!(
                                                "{f_done} 保存 / bun run build 失敗: {first_line}"
                                            ),
                                        ));
                                    }
                                    Err(err) => {
                                        view.theme_designer.status_notice = Some((
                                            false,
                                            format!("{f_done} 保存 / bun 起動失敗: {err}"),
                                        ));
                                    }
                                }
                                cx.notify();
                            });
                        })
                        .detach();
                    }
                } else {
                    self.theme_designer.status_notice =
                        Some((true, format!("✓ {f_name} を {} へ保存", dir.display())));
                }
            }
            Err(err) => {
                self.theme_designer.status_notice = Some((false, err));
            }
        }
        cx.notify();
    }

    pub(crate) fn active_surface_id(&mut self) -> Option<String> {
        self.tabs_core.resolve_active_surface_id(
            &self.hub_snap.surfaces,
            self.hub_snap.active_surface.as_deref(),
        )
    }

    pub fn active_surface_snapshot(&mut self) -> Option<SurfaceSnapshot> {
        self.current_surface()
    }

    pub(crate) fn current_surface(&mut self) -> Option<SurfaceSnapshot> {
        let active_id = self.active_surface_id()?;
        self.hub_snap
            .surfaces
            .iter()
            .find(|s| s.surface == active_id)
            .cloned()
    }

    pub(crate) fn surface_tab_descriptors(&mut self) -> Vec<SurfaceTabDescriptor> {
        let active_id = self.active_surface_id();
        build_surface_tab_descriptors(&self.hub_snap.surfaces, active_id.as_deref())
    }

    fn switch_to_surface(&mut self, surface_id: String, cx: &mut Context<Self>) {
        self.surface_picker_open = false;
        let next_order = self
            .hub_snap
            .surfaces
            .iter()
            .position(|s| s.surface == surface_id);
        if let Some(next_ord) = next_order {
            let dir = deck_direction(self.prev_surface_order, next_ord);
            if dir.is_some() {
                self.last_deck_dir = dir;
                self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
            }
            self.prev_surface_order = Some(next_ord);
        }
        self.clear_causal_highlights();
        self.tabs_core.select_surface(surface_id.clone());
        let _ = self.hub.cmd_tx.send(ControllerInbound::Focus {
            surface: surface_id,
        });
        if self.theme_designer.active && self.theme_designer.live_preview {
            self.sync_theme_live_preview(cx);
        } else {
            #[cfg(feature = "midi-io")]
            {
                if let Some(gear) = &self.gear {
                    let _ = gear.cmd_tx.send(GearUiCommand::ReclaimAutoGears);
                }
                self.push_hardware_projection();
            }
        }
        cx.notify();
    }

    fn select_external_target(
        &mut self,
        candidate: ExternalTargetCandidate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.surface_picker_open = false;
        let hint_opt = candidate
            .surface_hint
            .as_ref()
            .filter(|h| !h.trim().is_empty())
            .cloned();
        let lane_opt = candidate
            .lane_wire_address
            .as_ref()
            .filter(|l| !l.trim().is_empty())
            .cloned();

        if let Some(ref hint) = hint_opt {
            // If an already-connected surface matches `surface_hint`, focus it directly and disarm any stale binder.
            if let Some(existing) = self
                .hub_snap
                .surfaces
                .iter()
                .find(|s| s.surface == *hint || s.app == *hint)
                .map(|s| s.surface.clone())
            {
                self.lane_binder.clear();
                if let Some(lane) = lane_opt {
                    self.tabs_core.state_mut(&existing).selected_lane = Some(lane);
                }
                self.switch_to_surface(existing, cx);
                return;
            }
            self.tabs_core.request_focus_surface(hint.clone());
        }

        self.lane_binder.arm(hint_opt, lane_opt);

        if let Some(cb) = self.on_select_external_target.clone() {
            let cand_for_cb = candidate.clone();
            window.defer(cx, move |win, cx| {
                cb(&cand_for_cb, win, cx);
            });
        }
        cx.notify();
    }

    fn ensure_surface_ui(&mut self, surface_id: &str, cx: &mut Context<Self>) -> &SurfaceUiHandles {
        if !self.tabs_ui.contains_key(surface_id) {
            let surf_for_note = surface_id.to_owned();
            let weak_for_note = cx.weak_entity();
            let review_note_input = cx.new(|cx| {
                CreoInput::new("1 行メモを添えて送信（Enter で送信）…", cx).on_submit(
                    move |_text, window, cx| {
                        let target = surf_for_note.clone();
                        let weak = weak_for_note.clone();
                        // `CreoInput::submit` は `review_note_input` の排他 Entity リースを握ったまま
                        // 発火するため、`window.defer` でリース解放後に読み取り・空クリアを行う。
                        window.defer(cx, move |window, cx| {
                            let _ = weak.update(cx, |this, cx| {
                                this.submit_review_for(&target, window, cx);
                            });
                        });
                    },
                )
            });

            let surf_for_search = surface_id.to_owned();
            let search_input = cx.new(|cx| CreoInput::new("項目名・CSS変数で絞り込み…", cx));
            cx.observe(&search_input, move |this, input, cx| {
                let q = input.read(cx).text().to_owned();
                let state = this.tabs_core.state_mut(&surf_for_search);
                if state.search_query != q {
                    state.search_query = q;
                    cx.notify();
                }
            })
            .detach();

            self.tabs_ui.insert(
                surface_id.to_owned(),
                SurfaceUiHandles {
                    scroll: ScrollHandle::new(),
                    review_note_input,
                    search_input,
                },
            );
        }
        self.tabs_ui.get(surface_id).expect("inserted surface ui")
    }

    fn send_surface_cmd(&self, surface_id: &str, cmd: SurfaceInbound) {
        let _ = self.hub.cmd_tx.send(ControllerInbound::SurfaceCmd {
            surface: surface_id.to_string(),
            cmd,
        });
    }

    fn dispatch_deck_set(
        &mut self,
        surface_id: &str,
        control_id: &str,
        value: Value,
        cx: &mut Context<Self>,
    ) {
        let Some(raw) = self
            .hub_snap
            .surfaces
            .iter()
            .find(|s| s.surface == surface_id)
            .cloned()
        else {
            return;
        };
        let cmds = self.decks.route_set(&raw, control_id, value);
        self.active_deck_error = self.decks.last_error(&raw.surface);
        for cmd in cmds {
            self.send_surface_cmd(surface_id, cmd);
        }
        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
        cx.notify();
    }

    fn dispatch_deck_reset(
        &mut self,
        surface_id: &str,
        control_id: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let Some(cid) = control_id else {
            self.reset_surface_all(surface_id);
            cx.notify();
            return;
        };
        let Some(raw) = self
            .hub_snap
            .surfaces
            .iter()
            .find(|s| s.surface == surface_id)
            .cloned()
        else {
            return;
        };
        let prefix = format!("{surface_id}::{cid}");
        self.field_inputs.remove(&prefix);
        let cmds = self.decks.route_reset(&raw, Some(cid));
        self.active_deck_error = self.decks.last_error(&raw.surface);
        for cmd in cmds {
            self.send_surface_cmd(surface_id, cmd);
        }
        self.sync_live_edge_from_state();
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
        cx.notify();
    }

    fn active_motor_mode(&self) -> MotorMode {
        #[cfg(feature = "midi-io")]
        {
            let has_motorized = self.gear_snap.gears.iter().any(|g| {
                if !g.held_by_us {
                    return false;
                }
                let gid = g.gear_id.to_ascii_lowercase();
                let gname = g.name.to_ascii_lowercase();
                g.is_roto_native
                    || gid.contains("xtouch")
                    || gid.contains("x-touch")
                    || gname.contains("x-touch")
            });
            if has_motorized {
                MotorMode::Motorized
            } else {
                MotorMode::NonMotorized
            }
        }
        #[cfg(not(feature = "midi-io"))]
        {
            MotorMode::NonMotorized
        }
    }

    #[cfg(feature = "midi-io")]
    fn roto_is_held(&self) -> bool {
        self.gear_snap
            .gears
            .iter()
            .any(|g| g.held_by_us && g.is_roto_native)
    }

    fn any_gear_held(&self) -> bool {
        #[cfg(feature = "midi-io")]
        {
            self.gear_snap.gears.iter().any(|g| g.held_by_us)
        }
        #[cfg(not(feature = "midi-io"))]
        {
            false
        }
    }

    #[cfg(feature = "midi-io")]
    fn sync_rack_variant_from_gear(&mut self) {
        if self.inspect_rack_variant_manual {
            return;
        }
        let entries: Vec<LnxGearSelectEntry> = self
            .gear_snap
            .gears
            .iter()
            .map(|g| LnxGearSelectEntry {
                gear_id: g.gear_id.clone(),
                profile_id: g.profile_id.clone(),
                name: g.name.clone(),
                present: g.present,
                held_by_us: g.held_by_us,
                assigned_to_us: g.assigned_to_us,
                peer_occupied: g.peer_occupied,
                phase_label: g.phase_label.clone(),
            })
            .collect();
        if let Some(active_variant) = resolve_auto_inspect_rack_variant(&entries) {
            self.inspect_rack_variant = active_variant;
        }
    }

    fn inspect_rack_link_state(&self) -> RackLinkState {
        #[cfg(feature = "midi-io")]
        {
            let target = self.inspect_rack_variant;
            if let Some(held) = self.gear_snap.gears.iter().find(|g| {
                g.held_by_us
                    && detect_inspect_rack_variant(&g.gear_id, &g.profile_id) == Some(target)
            }) {
                return if held.is_roto_native {
                    RackLinkState::linked_with("MIX")
                } else {
                    RackLinkState::linked()
                };
            }
            if let Some(present) = self.gear_snap.gears.iter().find(|g| {
                g.present && detect_inspect_rack_variant(&g.gear_id, &g.profile_id) == Some(target)
            }) {
                return RackLinkState::standby_with(present.phase_label.clone());
            }
        }
        RackLinkState::Virtual
    }

    #[cfg(feature = "midi-io")]
    fn held_gear_short_summary(&self) -> Option<String> {
        let names: Vec<&str> = self
            .gear_snap
            .gears
            .iter()
            .filter(|g| g.held_by_us)
            .map(|g| {
                if g.is_roto_native {
                    "ROTO"
                } else if g.profile_id == "lpd8"
                    || g.gear_id.contains("lpd8")
                    || g.name.contains("LPD8")
                {
                    "LPD8"
                } else if g.gear_id.contains("nanokontrol") || g.name.contains("nanoKONTROL") {
                    "nK2"
                } else {
                    g.name.as_str()
                }
            })
            .collect();
        if names.is_empty() {
            None
        } else {
            Some(names.join(" + "))
        }
    }

    /// Returns `(label, is_active_figure)` for the titlebar hardware pill when primary gear is held or physically connected.
    pub(crate) fn titlebar_gear_pill(&self) -> Option<(String, bool)> {
        #[cfg(feature = "midi-io")]
        {
            if let Some(held) = self.held_gear_short_summary() {
                return Some((held, true));
            }
            let standby = self.gear_snap.gears.iter().find(|g| {
                g.present
                    && (g.is_roto_native
                        || g.profile_id == "lpd8"
                        || g.gear_id.contains("lpd8")
                        || g.gear_id.contains("nanokontrol")
                        || g.name.contains("nanoKONTROL"))
            })?;
            let short = if standby.is_roto_native {
                "ROTO"
            } else if standby.profile_id == "lpd8" || standby.gear_id.contains("lpd8") {
                "LPD8"
            } else {
                "nK2"
            };
            Some((format!("{short} · {}", standby.phase_label), false))
        }
        #[cfg(not(feature = "midi-io"))]
        {
            None
        }
    }
    pub(crate) fn any_luau_error(&self) -> Option<String> {
        if let Some(deck_err) = &self.active_deck_error {
            return Some(format!("Deck: {deck_err}"));
        }
        #[cfg(feature = "midi-io")]
        {
            self.gear_snap
                .gears
                .iter()
                .find_map(|g| g.luau_error.as_ref().map(|e| format!("{}: {e}", g.name)))
        }
        #[cfg(not(feature = "midi-io"))]
        {
            None
        }
    }

    #[cfg(feature = "midi-io")]
    fn handle_hardware_event(&mut self, ev: GearHardwareEvent, cx: &mut Context<Self>) {
        match ev {
            GearHardwareEvent::Script { action, motor_mode } => match action {
                ScriptAction::ToggleEditor => {
                    self.dispatch_action(InspectorAction::ToggleMode, cx);
                }
                ScriptAction::TogglePick => {
                    self.dispatch_action(InspectorAction::TogglePick, cx);
                }
                ScriptAction::StepEditorTab(delta) => {
                    self.set_theme_designer_active(false);
                    self.dispatch_action(InspectorAction::StepScope(delta), cx);
                }
                ScriptAction::StepEditorBank(delta) => {
                    self.dispatch_action(InspectorAction::StepBank(delta), cx);
                }
                ScriptAction::SetEditorKnob { slot, value } => {
                    let idx = (slot.saturating_sub(1)) as usize;
                    if self.theme_designer.active {
                        if let Some(readout) =
                            self.theme_designer.apply_hardware_knob_norm(idx, value)
                        {
                            self.last_live_readout = Some(readout);
                            self.sync_theme_live_preview(cx);
                            cx.notify();
                        }
                        return;
                    }
                    self.dispatch_action(
                        InspectorAction::ControlInput {
                            slot: idx,
                            norm: value,
                            motor_mode,
                        },
                        cx,
                    );
                }
                ScriptAction::PressEditorSlotButton { slot } => {
                    let idx = (slot.saturating_sub(1)) as usize;
                    if !self.theme_designer.active {
                        self.press_inspect_slot_button(idx, cx);
                    }
                }
                ScriptAction::SetEditorSlotTouch {
                    slot,
                    value,
                    active,
                } => {
                    let idx = (slot.saturating_sub(1)) as usize;
                    if !self.theme_designer.active {
                        self.set_inspect_slot_touch(idx, value, active, cx);
                    }
                }
                ScriptAction::SetRotoKnob { seat, value } => {
                    let seat_idx = (seat.saturating_sub(1)) as usize;
                    if self.theme_designer.active {
                        if let Some(readout) = self
                            .theme_designer
                            .apply_hardware_knob_norm(seat_idx, value)
                        {
                            self.last_live_readout = Some(readout);
                            self.sync_theme_live_preview(cx);
                            cx.notify();
                        }
                        return;
                    }
                    if let Some(raw) = self.current_surface() {
                        let proj = self.decks.project_surface(&raw);
                        self.active_deck_error = proj.source.error;
                        let (prev_bank, next_bank, next_cmd) = {
                            let state = self.tabs_core.state_mut(&raw.surface);
                            let slots = state.knob_slots(
                                &proj.snapshot,
                                proj.global_bank_slots.as_deref(),
                                &proj.node_bank_slots,
                            );
                            let prev = state.bank.bank_index;
                            let cmd = state
                                .bank
                                .apply_roto_seat_slots(seat_idx, value, &slots)
                                .map(|(fid, v)| {
                                    let field_opt = slots
                                        .iter()
                                        .copied()
                                        .flatten()
                                        .find(|f| f.id == fid)
                                        .cloned();
                                    (fid, field_opt, v)
                                });
                            (prev, state.bank.bank_index, cmd)
                        };
                        if next_bank != prev_bank {
                            self.clear_causal_highlights();
                            self.last_deck_dir = deck_direction(Some(prev_bank), next_bank);
                            self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
                            cx.notify();
                        }
                        if let Some((fid, field_opt, next_val)) = next_cmd {
                            self.pulse_causal_slot(seat_idx % BANK_SIZE, cx);
                            if let Some(field) = field_opt {
                                let val_str = next_val
                                    .as_f64()
                                    .map(|n| slider_spec_for(&field).format_value(n))
                                    .unwrap_or_else(|| next_val.to_string());
                                self.last_live_readout = Some((field.label, val_str));
                            }
                            self.dispatch_deck_set(&raw.surface, &fid, next_val, cx);
                        }
                    }
                }
                ScriptAction::SendEditorReview => {
                    self.dispatch_action(InspectorAction::CommitReview, cx);
                }
                ScriptAction::ResetAll => {
                    if self.theme_designer.active {
                        self.theme_designer.current_overrides_mut().clear_all();
                        self.sync_theme_live_preview(cx);
                        cx.notify();
                        return;
                    }
                    self.dispatch_action(InspectorAction::ResetAll, cx);
                }
                ScriptAction::StepSurface(delta) => {
                    self.dispatch_action(InspectorAction::StepTarget(delta), cx);
                }
                _ => {}
            },
            GearHardwareEvent::RotoMix(mix_ev) => match mix_ev {
                RotoMixInputEvent::ProtocolHandshake | RotoMixInputEvent::ModeReady => {}
                RotoMixInputEvent::FaceChanged(_) => {
                    cx.notify();
                }
                RotoMixInputEvent::CycleLevel => {
                    let _ = self.toggle_strip_focus(cx);
                }
                RotoMixInputEvent::KnobTurn { slot, norm } => {
                    if self.vcm.level() != VcmLevel::Controls {
                        return;
                    }
                    if self.theme_designer.active {
                        if let Some(readout) =
                            self.theme_designer.apply_hardware_knob_norm(slot, norm)
                        {
                            self.last_live_readout = Some(readout);
                            self.sync_theme_live_preview(cx);
                            cx.notify();
                        }
                        return;
                    }
                    self.dispatch_action(
                        InspectorAction::ControlInput {
                            slot,
                            norm,
                            motor_mode: MotorMode::Motorized,
                        },
                        cx,
                    );
                }
                RotoMixInputEvent::KnobTouch { slot, pressed } => {
                    if pressed {
                        self.pulse_causal_slot(slot, cx);
                    }
                    self.dispatch_action(InspectorAction::ControlTouch { slot, pressed }, cx);
                }
                RotoMixInputEvent::TrackButton { slot, pressed } => {
                    self.handle_pad_button_edge(slot, pressed, true, cx);
                }
                RotoMixInputEvent::TransportPress { index } => match index {
                    0 => {
                        if self.current_surface().is_some() {
                            self.vcm.toggle_level(VcmLevel::Pages);
                        } else {
                            self.vcm.set_level(VcmLevel::Controls);
                        }
                        self.push_hardware_projection();
                        cx.notify();
                    }
                    1 => {
                        if self.current_surface().is_some() {
                            self.vcm.toggle_level(VcmLevel::Scene);
                        } else {
                            self.vcm.set_level(VcmLevel::Controls);
                        }
                        self.push_hardware_projection();
                        cx.notify();
                    }
                    2 => self.dispatch_action(InspectorAction::TogglePick, cx),
                    3 => self.dispatch_action(InspectorAction::ToggleMode, cx),
                    4 => {
                        let next_theme = !self.theme_designer.active;
                        self.vcm.gestures.reset();
                        if next_theme {
                            self.vcm.set_level(VcmLevel::Controls);
                            self.enter_theme_designer(true, cx);
                        } else {
                            self.set_theme_designer_active(false);
                        }
                        self.push_hardware_projection();
                        cx.notify();
                    }
                    5 => {
                        if self.theme_designer.active {
                            self.theme_designer.current_overrides_mut().clear_all();
                            self.sync_theme_live_preview(cx);
                            self.push_hardware_projection();
                            cx.notify();
                        } else {
                            self.dispatch_action(InspectorAction::ResetAll, cx);
                        }
                    }
                    6 => {
                        if self.hub_snap.surfaces.len() > 1 {
                            self.vcm.toggle_level(VcmLevel::Apps);
                            self.push_hardware_projection();
                            cx.notify();
                        } else if self.current_surface().is_some() {
                            self.vcm.set_level(VcmLevel::Controls);
                            self.vcm.gestures.reset();
                            self.dispatch_action(InspectorAction::StepScope(1), cx);
                        }
                    }
                    7 => self.dispatch_action(InspectorAction::CommitReview, cx),
                    _ => {}
                },
                RotoMixInputEvent::StepArrow { delta } => match self.vcm.level() {
                    VcmLevel::Controls => {
                        if self.theme_designer.active {
                            let next_step = match self.theme_designer.step {
                                ThemeStudioStep::Palette if delta > 0 => {
                                    Some(ThemeStudioStep::RolesAndTune)
                                }
                                ThemeStudioStep::RolesAndTune if delta < 0 => {
                                    Some(ThemeStudioStep::Palette)
                                }
                                _ => None,
                            };
                            if let Some(step) = next_step {
                                self.vcm.gestures.reset();
                                self.theme_designer.set_step(step);
                                self.sync_theme_live_preview(cx);
                                self.push_hardware_projection();
                                cx.notify();
                            }
                        } else {
                            self.dispatch_action(InspectorAction::StepBank(delta), cx);
                        }
                    }
                    VcmLevel::Scene | VcmLevel::Pages | VcmLevel::Apps => {
                        let _ = self.step_focused_strip_cursor(delta, cx);
                    }
                },
            },
        }
    }

    fn reset_surface_all(&mut self, surface_id: &str) {
        let prefix = format!("{surface_id}::");
        self.field_inputs.retain(|k, _| !k.starts_with(&prefix));
        self.tabs_core.state_mut(surface_id).modified_only = false;
        if let Some(raw) = self
            .hub_snap
            .surfaces
            .iter()
            .find(|s| s.surface == surface_id)
            .cloned()
        {
            for cmd in self.decks.route_reset(&raw, None) {
                self.send_surface_cmd(surface_id, cmd);
            }
        } else {
            self.send_surface_cmd(surface_id, SurfaceInbound::Reset { id: None });
        }
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
    }

    fn overlay_theme_designer_controls(&self, snap: &mut RotoSurfaceSnapshot) {
        let seats = self.theme_designer.build_roto_seat_specs();
        let targets = self.theme_designer.build_roto_target_norms();
        let mut hw_cols: [RotoMixColumnSpec; BANK_SIZE] =
            std::array::from_fn(|_| RotoMixColumnSpec::empty());
        let mut upper_slots: [InspectSlotSpec; BANK_SIZE] =
            std::array::from_fn(|i| InspectSlotSpec::empty((i + 1) as u8));
        for seat in seats {
            let idx = seat.seat as usize;
            if idx < BANK_SIZE {
                let norm = targets[idx].unwrap_or(0.0);
                upper_slots[idx] = InspectSlotSpec::occupied(
                    (idx + 1) as u8,
                    &seat.name,
                    format!("{:.0}%", norm * 100.0),
                    norm,
                );
                hw_cols[idx] = RotoMixColumnSpec {
                    occupied: true,
                    lcd_ascii_12: seat.name,
                    color_index: seat.color.min(82),
                    motor_norm: Some(norm),
                    button_lit: false,
                };
            }
        }
        snap.theme_active = true;
        if snap.level == VcmLevel::Controls {
            snap.hardware_columns = hw_cols;
            snap.hardware_can_prev = self.theme_designer.step == ThemeStudioStep::RolesAndTune;
            snap.hardware_can_next = self.theme_designer.step == ThemeStudioStep::Palette;
        }
        for (i, s) in upper_slots.into_iter().enumerate() {
            snap.upper[i].inspect_slot = s;
        }
    }

    fn compute_vcm_snapshot_for_active(&mut self) -> RotoSurfaceSnapshot {
        let any_held = self.any_gear_held();
        let motorized = self.active_motor_mode() == MotorMode::Motorized;
        let live_active = self.is_live_sync_active();

        let Some(raw_surf) = self.current_surface() else {
            // No `/link` surface connected (Standby / Standby ThemeDesigner): keep VCM pinned to `Controls`
            // so hardware never projects an empty directory or drops Theme Designer knob turns.
            self.vcm.set_level(VcmLevel::Controls);
            let mut empty = RotoSurfaceSnapshot::empty();
            empty.live_active = live_active;
            if self.theme_designer.active {
                self.overlay_theme_designer_controls(&mut empty);
            }
            return empty;
        };
        let proj = self.decks.project_surface(&raw_surf);
        self.active_deck_error = proj.source.error;
        let surf = &proj.snapshot;
        let (b_idx, total_banks, browsing_tree, current_scope, rack_slots) = {
            let tab_state = self.tabs_core.state_mut(&surf.surface);
            let slots = tab_state.knob_slots(
                surf,
                proj.global_bank_slots.as_deref(),
                &proj.node_bank_slots,
            );
            let total_banks = slots.len().div_ceil(BANK_SIZE).max(1);
            let slice = tab_state.bank.active_bank_slots(&slots);
            tab_state.bank.sync_bank_option_slots(&slice, surf);
            let b_idx = tab_state.bank.clamped_bank_index(slots.len());
            let (rack_slots, _, _) = build_inspect_rack_slots_with_touch(
                &slice,
                surf,
                &tab_state.bank.pickup,
                &tab_state.bank.pad_touch,
                &tab_state.bank.pad_touch_active,
                any_held,
                motorized,
            );
            (
                b_idx,
                total_banks,
                tab_state.browsing_tree,
                tab_state.bank.tab,
                rack_slots,
            )
        };
        let theme_active = self.theme_designer.active;
        let fallback_tabs = build_parallel_scope_tabs_for_deck(
            surf,
            current_scope,
            browsing_tree,
            theme_active,
            &proj.global_pages,
            b_idx,
        );
        let scene_tabs =
            build_parallel_scope_tabs(surf, current_scope, browsing_tree, theme_active);
        let modified_ids: Vec<String> = surf
            .fields
            .iter()
            .filter(|f| field_is_modified(f, surf.values.get(&f.id)))
            .map(|f| f.id.clone())
            .collect();
        let has_changes = !collect_review_changes(&raw_surf).is_empty();
        let surfaces = self.hub_snap.surfaces.clone();
        let mut snap = self.vcm.project_snapshot_with_scene(
            &surfaces,
            Some(surf.surface.as_str()),
            &rack_slots,
            &proj.global_pages,
            &fallback_tabs,
            &scene_tabs,
            b_idx,
            total_banks,
            &modified_ids,
            live_active,
            surf.picking,
            theme_active,
            has_changes,
        );
        if theme_active {
            self.overlay_theme_designer_controls(&mut snap);
        }
        snap
    }

    fn handle_pad_button_edge(
        &mut self,
        slot: usize,
        pressed: bool,
        from_hardware: bool,
        cx: &mut Context<Self>,
    ) {
        if slot >= BANK_SIZE {
            return;
        }
        let now = Instant::now();
        if from_hardware {
            if let Some(gesture) = self.vcm.gestures.on_hardware_button(slot, pressed, now) {
                self.apply_pad_gesture(slot, gesture, true, cx);
            }
            return;
        }
        let gesture_opt = self.vcm.gestures.on_button(slot, pressed, now);
        if pressed {
            self.schedule_pad_hold_timer(false, cx);
        }
        if let Some(gesture) = gesture_opt {
            self.apply_pad_gesture(slot, gesture, false, cx);
        }
    }

    fn schedule_pad_hold_timer(&mut self, from_hardware: bool, cx: &mut Context<Self>) {
        let Some(deadline) = self.vcm.gestures.next_hold_deadline() else {
            return;
        };
        let wait = deadline.saturating_duration_since(Instant::now());
        self.pad_hold_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |pane, cx| {
                let fired = pane.vcm.gestures.poll_holds(Instant::now());
                for (slot_idx, gesture) in fired {
                    pane.apply_pad_gesture(slot_idx, gesture, from_hardware, cx);
                }
                if pane.vcm.gestures.next_hold_deadline().is_some() {
                    pane.schedule_pad_hold_timer(from_hardware, cx);
                } else {
                    pane.pad_hold_task = None;
                }
            });
        }));
    }

    fn apply_pad_gesture(
        &mut self,
        slot: usize,
        gesture: PadGesture,
        from_hardware: bool,
        cx: &mut Context<Self>,
    ) {
        if from_hardware {
            match self.vcm.level() {
                VcmLevel::Controls => {
                    match gesture {
                        PadGesture::Tap => {
                            if !self.theme_designer.active {
                                self.press_inspect_slot_button(slot, cx);
                            }
                        }
                        PadGesture::DoubleTap | PadGesture::Hold => {
                            if !self.theme_designer.active
                                && let Some(raw) = self.current_surface()
                            {
                                let proj = self.decks.project_surface(&raw);
                                let fid_opt = {
                                    let st = self.tabs_core.state_mut(&raw.surface);
                                    let slots = st.knob_slots(
                                        &proj.snapshot,
                                        proj.global_bank_slots.as_deref(),
                                        &proj.node_bank_slots,
                                    );
                                    let slice = st.bank.active_bank_slots(&slots);
                                    slice.get(slot).copied().flatten().map(|f| f.id.clone())
                                };
                                if let Some(fid) = fid_opt {
                                    self.pulse_causal_slot(slot, cx);
                                    self.dispatch_deck_reset(&raw.surface, Some(&fid), cx);
                                }
                            }
                        }
                    }
                    return;
                }
                VcmLevel::Scene | VcmLevel::Pages | VcmLevel::Apps => {}
            }
        }

        let snap = self.compute_vcm_snapshot_for_active();
        let pad = &snap.lower[slot];
        if !pad.occupied {
            return;
        }
        let target = pad.target.clone();
        let was_active = pad.active;
        let strip_focused = self.vcm.is_strip_focused();
        if strip_focused {
            let abs_idx = snap.lower_window_index * BANK_SIZE + slot;
            let _ = self
                .vcm
                .select_focused_cursor(abs_idx, snap.strip_targets.len());
        } else {
            self.vcm.clear_pending_cursor();
        }
        let Some(surf_id) = self.active_surface_id() else {
            return;
        };

        match (&target, gesture) {
            (LowerPadTarget::DeckPage { page_index, .. }, PadGesture::Hold) => {
                self.reset_deck_page_fields(&surf_id, *page_index, cx);
            }
            (LowerPadTarget::DeckPage { page_index, .. }, PadGesture::DoubleTap) if was_active => {
                self.reset_deck_page_fields(&surf_id, *page_index, cx);
            }
            _ => {
                self.activate_lower_pad_target_with_mode(&surf_id, target, !strip_focused, cx);
            }
        }
    }

    fn reset_deck_page_fields(&mut self, surf_id: &str, page_index: usize, cx: &mut Context<Self>) {
        let Some(raw) = self
            .hub_snap
            .surfaces
            .iter()
            .find(|s| s.surface == surf_id)
            .cloned()
        else {
            return;
        };
        let proj = self.decks.project_surface(&raw);
        if let Some(page) = proj.global_pages.get(page_index) {
            let fids = page.field_ids.clone();
            for fid in fids {
                self.dispatch_deck_reset(surf_id, Some(&fid), cx);
            }
        }
    }

    fn activate_lower_pad_target_with_mode(
        &mut self,
        surf_id: &str,
        target: LowerPadTarget,
        exit_focus: bool,
        cx: &mut Context<Self>,
    ) {
        let picking_now = self
            .hub_snap
            .surfaces
            .iter()
            .find(|s| s.surface == surf_id)
            .is_some_and(|s| s.picking);
        if exit_focus {
            self.vcm.set_level(VcmLevel::Controls);
        }
        match target {
            LowerPadTarget::Empty => {}
            LowerPadTarget::AppSurface { surface_id } => {
                self.switch_to_surface(surface_id, cx);
            }
            LowerPadTarget::ScopeTheme => {
                self.suspend_optimistic_node_selection(surf_id);
                self.enter_theme_designer(false, cx);
                #[cfg(feature = "midi-io")]
                self.push_hardware_projection();
                cx.notify();
            }
            LowerPadTarget::DeckPage {
                page_index,
                bank_start,
            } => {
                self.suspend_optimistic_node_selection(surf_id);
                self.set_theme_designer_active(false);
                self.clear_causal_highlights();
                let (prev_tab, prev_bank) = {
                    let st = self.tabs_core.state_mut(surf_id);
                    (st.bank.tab, st.bank.bank_index)
                };
                let (target_bank, slots_len) = if let Some(raw) = self.current_surface() {
                    let proj = self.decks.project_surface(&raw);
                    self.active_deck_error = proj.source.error;
                    let resolved_bank = proj
                        .global_pages
                        .get(page_index)
                        .map_or(bank_start, |p| p.bank_start);
                    let st = self.tabs_core.state_mut(surf_id);
                    st.set_tab(InspectorTab::Global);
                    let len = st
                        .knob_slots(
                            &proj.snapshot,
                            proj.global_bank_slots.as_deref(),
                            &proj.node_bank_slots,
                        )
                        .len();
                    (resolved_bank, len)
                } else {
                    let st = self.tabs_core.state_mut(surf_id);
                    st.set_tab(InspectorTab::Global);
                    (bank_start, 0)
                };
                let next_bank = {
                    let st = self.tabs_core.state_mut(surf_id);
                    st.bank.set_bank_index(target_bank, slots_len);
                    if picking_now {
                        st.pick_cancelled_locally = true;
                    }
                    st.bank.bank_index
                };
                if picking_now {
                    self.send_surface_cmd(surf_id, SurfaceInbound::Pick { active: false });
                }
                if prev_tab != InspectorTab::Global || next_bank != prev_bank {
                    self.last_deck_dir = deck_direction(Some(prev_bank), next_bank);
                    self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
                }
                #[cfg(feature = "midi-io")]
                self.push_hardware_projection();
                cx.notify();
            }
            LowerPadTarget::ScopeGlobal => {
                self.suspend_optimistic_node_selection(surf_id);
                self.set_theme_designer_active(false);
                self.clear_causal_highlights();
                let prev_idx = {
                    let st = self.tabs_core.state_mut(surf_id);
                    let prev = st.bank.tab.index();
                    st.set_tab(InspectorTab::Global);
                    if picking_now {
                        st.pick_cancelled_locally = true;
                    }
                    prev
                };
                if prev_idx != 0 {
                    self.last_deck_dir = deck_direction(Some(prev_idx), 0);
                    self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
                }
                if picking_now {
                    self.send_surface_cmd(surf_id, SurfaceInbound::Pick { active: false });
                }
                #[cfg(feature = "midi-io")]
                self.push_hardware_projection();
                cx.notify();
            }
            LowerPadTarget::AllComponents => {
                self.suspend_optimistic_node_selection(surf_id);
                self.set_theme_designer_active(false);
                self.clear_causal_highlights();
                let prev_idx = {
                    let st = self.tabs_core.state_mut(surf_id);
                    let prev = st.bank.tab.index();
                    st.set_tab(InspectorTab::Component);
                    st.browsing_tree = true;
                    prev
                };
                if prev_idx != 1 {
                    self.last_deck_dir = deck_direction(Some(prev_idx), 1);
                    self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
                }
                #[cfg(feature = "midi-io")]
                self.push_hardware_projection();
                cx.notify();
            }
            LowerPadTarget::ComponentNode { node_id } => {
                self.set_theme_designer_active(false);
                self.clear_causal_highlights();
                let st = self.tabs_core.state_mut(surf_id);
                let prev_idx = st.bank.tab.index();
                st.set_tab(InspectorTab::Component);
                st.browsing_tree = false;
                if prev_idx != 1 {
                    self.last_deck_dir = deck_direction(Some(prev_idx), 1);
                    self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
                }
                self.apply_optimistic_node_selection(surf_id, &node_id);
                self.send_surface_cmd(surf_id, SurfaceInbound::SelectNode { id: node_id });
                #[cfg(feature = "midi-io")]
                self.push_hardware_projection();
                cx.notify();
            }
        }
    }

    #[cfg(feature = "midi-io")]
    fn push_hardware_projection(&mut self) {
        let Some(gear_tx) = self.gear.as_ref().map(|g| g.cmd_tx.clone()) else {
            return;
        };
        let roto_snapshot = Box::new(self.compute_vcm_snapshot_for_active());
        if self.theme_designer.active {
            let editor_state = ScriptEditorState {
                open: true,
                picking: false,
                section: Some("Theme".into()),
                bank_index: 1,
                bank_count: 1,
                has_prev_bank: false,
                has_next_bank: false,
                change_count: self.theme_designer.current_overrides().len(),
                armed_slots: [true; 8],
                slot_rgbs: [[0; 3]; 8],
                slot_active: [false; 8],
                slot_touches: [0.0; 8],
                slot_touch_active: [false; 8],
            };
            let _ = gear_tx.send(GearUiCommand::SyncEditorState {
                editor: editor_state,
                roto_snapshot,
            });
            return;
        }
        let roto_held = self.roto_is_held();
        let any_held = self.any_gear_held();
        let motorized = self.active_motor_mode() == MotorMode::Motorized;
        let surface_opt = self.current_surface();
        let editor_state = if let Some(raw_surf) = &surface_opt {
            let proj = self.decks.project_surface(raw_surf);
            self.active_deck_error = proj.source.error;
            let surf = &proj.snapshot;
            let tab_state = self.tabs_core.state_mut(&surf.surface);
            let slots = tab_state.knob_slots(
                surf,
                proj.global_bank_slots.as_deref(),
                &proj.node_bank_slots,
            );
            let slice = tab_state.bank.active_bank_slots(&slots);
            tab_state.bank.sync_bank_option_slots(&slice, surf);
            let count = tab_state.bank.bank_count(slots.len());
            let idx = tab_state.bank.clamped_bank_index(slots.len());
            let changes = collect_review_changes(raw_surf);
            let mut armed_slots = [false; 8];
            for (i, slot) in tab_state.bank.pickup.iter().enumerate() {
                let field_opt = slice.get(i).copied().flatten();
                let needs_pickup = field_opt.is_some_and(|f| {
                    f.field_type == "number" && f.resolved_shape().needs_pickup_when_non_motorized()
                });
                armed_slots[i] =
                    field_opt.is_some() && (roto_held || motorized || !needs_pickup || slot.armed);
            }
            let slot_touches = tab_state.bank.pad_touch;
            let slot_touch_active = tab_state.bank.pad_touch_active;
            let (_, slot_rgbs, slot_active) = build_inspect_rack_slots_with_touch(
                &slice,
                surf,
                &tab_state.bank.pickup,
                &slot_touches,
                &slot_touch_active,
                any_held,
                motorized,
            );
            ScriptEditorState {
                open: surf.mode == EditorMode::On,
                picking: surf.picking,
                section: Some(tab_state.bank.tab.label().into()),
                bank_index: if count == 0 { 0 } else { idx + 1 },
                bank_count: count,
                has_prev_bank: idx > 0,
                has_next_bank: count > 0 && idx + 1 < count,
                change_count: changes.len(),
                armed_slots,
                slot_rgbs,
                slot_active,
                slot_touches,
                slot_touch_active,
            }
        } else {
            ScriptEditorState::default()
        };

        let _ = gear_tx.send(GearUiCommand::SyncEditorState {
            editor: editor_state,
            roto_snapshot,
        });
    }

    fn resolve_structured_review_target(&self, surface_id: &str) -> Option<ResolvedReviewTarget> {
        let manual_override = self
            .tabs_core
            .state(surface_id)
            .and_then(|s| s.selected_lane.as_deref());
        resolve_review_target(
            &self.review_targets,
            manual_override,
            self.default_review_lane.as_deref(),
        )
    }

    fn resolve_target_lane(&self, surface_id: &str) -> Option<String> {
        if let Some(resolved) = self.resolve_structured_review_target(surface_id) {
            return Some(resolved.wire_address);
        }
        let preferred = self
            .tabs_core
            .state(surface_id)
            .and_then(|s| s.selected_lane.as_deref());
        if let Some(pref) = preferred
            && (self.hub_snap.lanes.is_empty()
                || self.hub_snap.lanes.iter().any(|l| l == pref)
                || pref.contains('@')
                || pref.contains("/lane/"))
        {
            return Some(pref.to_owned());
        }
        if let Some(default_lane) = &self.default_review_lane
            && (self.hub_snap.lanes.is_empty()
                || self.hub_snap.lanes.contains(default_lane)
                || default_lane.contains('@')
                || default_lane.contains("/lane/"))
        {
            return Some(default_lane.clone());
        }
        self.hub_snap
            .active_lane
            .clone()
            .filter(|l| self.hub_snap.lanes.contains(l))
            .or_else(|| self.hub_snap.lanes.first().cloned())
    }

    fn dispatch_review_headless(&mut self, surface_id: &str, cx: &mut Context<Self>) -> bool {
        let Some(surf) = self
            .hub_snap
            .surfaces
            .iter()
            .find(|s| s.surface == surface_id)
            .cloned()
        else {
            return false;
        };
        let note = self
            .tabs_ui
            .get(surface_id)
            .map(|ui| ui.review_note_input.read(cx).text().to_string())
            .unwrap_or_default();
        let changes = collect_review_changes(&surf);
        if !can_submit_review(&changes, &note) {
            self.tabs_core.state_mut(surface_id).set_banner(
                "変更または 1 行メモを入力してから送信してください",
                Instant::now(),
            );
            self.schedule_banner_expiry(cx);
            return false;
        }
        let target_lane = self.resolve_target_lane(surface_id);
        let md = format_review_markdown(
            &surf.app,
            &surf.surface,
            &note,
            surf.selection.as_ref(),
            &changes,
        );
        cx.write_to_clipboard(ClipboardItem::new_string(md));
        self.last_review_surface_id = Some(surface_id.to_owned());

        if matches!(
            self.hub_snap.mode,
            HubConnectionMode::VpControllerPeer { .. }
        ) {
            let _ = self.hub.cmd_tx.send(ControllerInbound::Review {
                surface: surf.surface,
                app: surf.app,
                target_lane,
                note,
                selection: surf.selection,
                changes,
            });
            self.tabs_core.state_mut(surface_id).set_banner(
                "✓ VP wire へ送信（クリップボードにも控え済）",
                Instant::now(),
            );
            self.schedule_banner_expiry(cx);
        } else {
            self.tabs_core.state_mut(surface_id).set_banner(
                "✓ Review Markdown をクリップボードへコピーしました",
                Instant::now(),
            );
            self.schedule_banner_expiry(cx);
        }
        // After sending a Review, clear any manual destination override when structured targets
        // are active so subsequent reviews automatically return to the currently focused session.
        if !self.review_targets.is_empty() {
            self.tabs_core.state_mut(surface_id).selected_lane = None;
            self.review_target_picker_open = false;
            self.review_target_idle_expanded = false;
        }
        true
    }

    fn render_review_target_picker(
        &self,
        surf_id: &str,
        resolved: &ResolvedReviewTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let mono = cx.resolve_creo_mono_font();
        let hover_bg = to_rgba(theme.surface_bg_emphasis);
        let is_open = self.review_target_picker_open;

        let dot_color = if resolved.is_manual_override {
            to_rgba(theme.semantic_warning)
        } else if resolved.is_focused {
            to_rgba(theme.semantic_success)
        } else {
            to_rgba(theme.brand_primary)
        };

        let trigger = div()
            .id(SharedString::from(format!(
                "review-target-trigger-{surf_id}"
            )))
            .role(Role::Button)
            .aria_label("Review 送信先を選択")
            .cursor_pointer()
            .w_full()
            .h(logical_px(24.0))
            .px(logical_px(8.0))
            .rounded(logical_px(tokens::RADIUS_S))
            .bg(to_rgba(theme.surface_bg_subtle))
            .border_1()
            .border_color(if is_open || resolved.is_manual_override {
                to_rgba(theme.brand_primary).alpha(0.55)
            } else {
                to_rgba(theme.surface_border_subtle)
            })
            .hover(move |s| s.bg(hover_bg))
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(6.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(logical_px(6.0))
                    .child(
                        div()
                            .w(logical_px(6.0))
                            .h(logical_px(6.0))
                            .flex_shrink_0()
                            .rounded(logical_px(tokens::RADIUS_FULL))
                            .bg(dot_color),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font(mono.clone())
                            .text_size(logical_px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(to_rgba(theme.text_primary))
                            .child(SharedString::from(resolved.display_label.clone())),
                    ),
            )
            .child(
                CreoIcon::new(if is_open {
                    CreoIconName::ChevronDown
                } else {
                    CreoIconName::ChevronUp
                })
                .size(CreoIconSize::Xs)
                .color(to_rgba(theme.text_tertiary)),
            )
            .on_click(cx.listener(|this, _ev, _win, cx| {
                this.review_target_picker_open = !this.review_target_picker_open;
                cx.notify();
            }));

        let mut container = div().w_full().flex().flex_col().gap(logical_px(4.0));

        if is_open {
            let grouped = group_review_targets(&self.review_targets);
            let mut list = div()
                .id(SharedString::from(format!("review-target-list-{surf_id}")))
                .w_full()
                .max_h(logical_px(260.0))
                .overflow_y_scroll()
                .rounded(logical_px(tokens::RADIUS_S))
                .bg(to_rgba(theme.surface_surface))
                .border_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .py(logical_px(4.0))
                .flex()
                .flex_col()
                .gap(logical_px(2.0));

            for (g_idx, (group_name, items)) in grouped.running_groups.iter().enumerate() {
                if !group_name.is_empty() {
                    list = list.child(
                        div()
                            .w_full()
                            .px(logical_px(8.0))
                            .pt(logical_px(if g_idx == 0 { 2.0 } else { 6.0 }))
                            .pb(logical_px(2.0))
                            .text_size(logical_px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(to_rgba(theme.text_tertiary))
                            .truncate()
                            .child(SharedString::from((*group_name).to_owned())),
                    );
                }

                for (i_idx, cand) in items.iter().enumerate() {
                    let is_selected = cand.wire_address == resolved.wire_address;
                    let surf_for_pick = surf_id.to_owned();
                    let wire_for_pick = cand.wire_address.clone();
                    let cand_focused = cand.focused;
                    let row_hover = to_rgba(theme.surface_bg_subtle);

                    let mut row = div()
                        .id(SharedString::from(format!(
                            "review-target-run-{surf_id}-{g_idx}-{i_idx}"
                        )))
                        .role(Role::Button)
                        .cursor_pointer()
                        .w_full()
                        .px(logical_px(8.0))
                        .py(logical_px(4.0))
                        .bg(if is_selected {
                            to_rgba(theme.surface_bg_emphasis).alpha(0.7)
                        } else {
                            to_rgba(theme.surface_surface).alpha(0.0)
                        })
                        .hover(move |s| s.bg(row_hover))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(logical_px(6.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(logical_px(6.0))
                                .child(
                                    div()
                                        .w(logical_px(5.5))
                                        .h(logical_px(5.5))
                                        .flex_shrink_0()
                                        .rounded(logical_px(tokens::RADIUS_FULL))
                                        .bg(if cand.focused {
                                            to_rgba(theme.semantic_success)
                                        } else {
                                            to_rgba(theme.brand_primary).alpha(0.75)
                                        }),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .font(mono.clone())
                                        .text_size(logical_px(11.0))
                                        .font_weight(if is_selected {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::MEDIUM
                                        })
                                        .text_color(to_rgba(theme.text_primary))
                                        .child(SharedString::from(cand.row_label())),
                                )
                                .when_some(
                                    cand.detail.as_deref().filter(|d| !d.trim().is_empty()),
                                    |d, detail| {
                                        d.child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(logical_px(10.5))
                                                .text_color(to_rgba(theme.text_secondary))
                                                .child(SharedString::from(detail.to_owned())),
                                        )
                                    },
                                ),
                        );

                    if cand.focused {
                        row = row.child(
                            div()
                                .flex_shrink_0()
                                .px(logical_px(4.5))
                                .py(logical_px(1.0))
                                .rounded(logical_px(tokens::RADIUS_FULL))
                                .bg(to_rgba(theme.semantic_success).alpha(0.14))
                                .text_size(logical_px(9.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(to_rgba(theme.semantic_success))
                                .child("現在"),
                        );
                    }

                    list = list.child(row.on_click(cx.listener(move |this, _ev, _win, cx| {
                        this.tabs_core.state_mut(&surf_for_pick).selected_lane = if cand_focused {
                            None
                        } else {
                            Some(wire_for_pick.clone())
                        };
                        this.review_target_picker_open = false;
                        cx.notify();
                    })));
                }
            }

            if !grouped.idle_targets.is_empty() {
                let has_running = !grouped.running_groups.is_empty();
                let idle_count = grouped.idle_targets.len();
                let idle_expanded = !has_running || self.review_target_idle_expanded;
                if has_running {
                    let idle_hover = to_rgba(theme.surface_bg_subtle);
                    list = list.child(
                        div()
                            .id(SharedString::from(format!(
                                "review-target-idle-toggle-{surf_id}"
                            )))
                            .role(Role::Button)
                            .cursor_pointer()
                            .w_full()
                            .mt(logical_px(4.0))
                            .pt(logical_px(5.0))
                            .pb(logical_px(3.0))
                            .px(logical_px(8.0))
                            .border_t_1()
                            .border_color(to_rgba(theme.surface_border_subtle).alpha(0.6))
                            .hover(move |s| s.bg(idle_hover))
                            .flex()
                            .items_center()
                            .gap(logical_px(4.0))
                            .child(
                                CreoIcon::new(if idle_expanded {
                                    CreoIconName::ChevronDown
                                } else {
                                    CreoIconName::ChevronRight
                                })
                                .size(CreoIconSize::Xs)
                                .color(to_rgba(theme.text_tertiary)),
                            )
                            .child(
                                div()
                                    .text_size(logical_px(10.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(to_rgba(theme.text_tertiary))
                                    .child(SharedString::from(format!("待機中 ({idle_count})"))),
                            )
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.review_target_idle_expanded =
                                    !this.review_target_idle_expanded;
                                cx.notify();
                            })),
                    );
                } else {
                    list = list.child(
                        div()
                            .w_full()
                            .px(logical_px(8.0))
                            .pt(logical_px(2.0))
                            .pb(logical_px(2.0))
                            .text_size(logical_px(10.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(to_rgba(theme.text_tertiary))
                            .child(SharedString::from(format!("待機中 ({idle_count})"))),
                    );
                }

                if idle_expanded {
                    for (idx, cand) in grouped.idle_targets.iter().enumerate() {
                        let is_selected = cand.wire_address == resolved.wire_address;
                        let surf_for_pick = surf_id.to_owned();
                        let wire_for_pick = cand.wire_address.clone();
                        let cand_focused = cand.focused;
                        let row_hover = to_rgba(theme.surface_bg_subtle);
                        list = list.child(
                            div()
                                .id(SharedString::from(format!(
                                    "review-target-idle-{surf_id}-{idx}"
                                )))
                                .role(Role::Button)
                                .cursor_pointer()
                                .w_full()
                                .px(logical_px(10.0))
                                .py(logical_px(3.5))
                                .bg(if is_selected {
                                    to_rgba(theme.surface_bg_emphasis).alpha(0.6)
                                } else {
                                    to_rgba(theme.surface_surface).alpha(0.0)
                                })
                                .hover(move |s| s.bg(row_hover))
                                .flex()
                                .items_center()
                                .gap(logical_px(6.0))
                                .child(
                                    div()
                                        .w(logical_px(5.0))
                                        .h(logical_px(5.0))
                                        .flex_shrink_0()
                                        .rounded(logical_px(tokens::RADIUS_FULL))
                                        .border_1()
                                        .border_color(to_rgba(theme.text_tertiary).alpha(0.6)),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .truncate()
                                        .font(mono.clone())
                                        .text_size(logical_px(10.5))
                                        .text_color(to_rgba(theme.text_secondary))
                                        .child(SharedString::from(cand.display_label())),
                                )
                                .when_some(
                                    cand.detail.as_deref().filter(|d| !d.trim().is_empty()),
                                    |d, detail| {
                                        d.child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(logical_px(10.0))
                                                .text_color(to_rgba(theme.text_tertiary))
                                                .child(SharedString::from(detail.to_owned())),
                                        )
                                    },
                                )
                                .on_click(cx.listener(move |this, _ev, _win, cx| {
                                    this.tabs_core.state_mut(&surf_for_pick).selected_lane =
                                        if cand_focused {
                                            None
                                        } else {
                                            Some(wire_for_pick.clone())
                                        };
                                    this.review_target_picker_open = false;
                                    cx.notify();
                                })),
                        );
                    }
                }
            }

            container = container.child(list);
        }

        container.child(trigger).into_any_element()
    }

    fn submit_review_for(&mut self, surface_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.dispatch_review_headless(surface_id, cx)
            && let Some(ui) = self.tabs_ui.get(surface_id)
        {
            let input = ui.review_note_input.clone();
            input.update(cx, |inp, cx| {
                inp.set_text("", window, cx);
            });
        }
        cx.notify();
    }

    fn ensure_text_input(
        &mut self,
        surface_id: &str,
        field: &LinkField,
        current_str: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Entity<CreoInput> {
        let key = format!("{surface_id}::{}", field.id);
        if let Some(existing) = self.field_inputs.get(&key).cloned() {
            let needs_sync = !existing.focus_handle(cx).is_focused(window)
                && !existing.read(cx).is_composing()
                && existing.read(cx).text() != current_str;
            if needs_sync {
                let next_text = current_str.to_string();
                existing.update(cx, |input, cx| {
                    input.set_text(next_text, window, cx);
                });
            }
            return existing;
        }
        let initial_text = current_str.to_string();
        let surf = surface_id.to_string();
        let fid = field.id.clone();
        let weak = cx.weak_entity();
        let entity = cx.new(|cx| {
            CreoInput::new(format!("{} (Enter で適用)", field.label), cx)
                .with_text(initial_text)
                .on_submit(move |txt, _win, cx| {
                    let val = json!(txt.as_ref());
                    let s = surf.clone();
                    let f = fid.clone();
                    let _ = weak.update(cx, |this, cx| {
                        this.dispatch_deck_set(&s, &f, val, cx);
                    });
                })
        });
        self.field_inputs.insert(key, entity.clone());
        entity
    }

    fn render_process_tab(
        &self,
        desc: &SurfaceTabDescriptor,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let surf_id = desc.surface_id.clone();

        let (bg, hover_bg, fg, border, weight) = match desc.tier {
            SurfaceTabVisualTier::ActiveFigure => (
                to_rgba(theme.surface_surface),
                to_rgba(theme.surface_surface),
                to_rgba(theme.text_primary),
                to_rgba(theme.brand_primary).alpha(0.55),
                FontWeight::SEMIBOLD,
            ),
            SurfaceTabVisualTier::WarmPeer => (
                to_rgba(theme.surface_bg_subtle).alpha(0.0),
                to_rgba(theme.surface_bg_emphasis),
                to_rgba(theme.text_secondary),
                to_rgba(theme.surface_border_subtle),
                FontWeight::MEDIUM,
            ),
            SurfaceTabVisualTier::LatentGround => (
                to_rgba(theme.surface_bg_subtle).alpha(0.0),
                to_rgba(theme.surface_bg_emphasis).alpha(0.6),
                to_rgba(theme.text_tertiary),
                to_rgba(theme.surface_border_subtle).alpha(0.0),
                FontWeight::NORMAL,
            ),
        };

        let dot_color = if desc.is_mode_on {
            to_rgba(theme.brand_primary)
        } else {
            to_rgba(theme.text_tertiary).alpha(0.45)
        };

        let mut tab = div()
            .id(SharedString::from(format!("proc-tab-{surf_id}")))
            .role(Role::Button)
            .aria_label(SharedString::from(desc.display_title.clone()))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .cursor_pointer()
            .h(logical_px(25.0))
            .px(logical_px(9.0))
            .rounded(logical_px(6.0))
            .bg(bg)
            .border_1()
            .border_color(border)
            .hover(move |s| s.bg(hover_bg))
            .flex()
            .items_center()
            .gap(logical_px(6.0))
            .child(
                div()
                    .w(logical_px(6.0))
                    .h(logical_px(6.0))
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .bg(dot_color),
            )
            .child(
                div()
                    .text_size(logical_px(12.0))
                    .font_weight(weight)
                    .text_color(fg)
                    .max_w(logical_px(140.0))
                    .truncate()
                    .child(SharedString::from(desc.display_title.clone())),
            );

        if desc.change_count > 0 {
            let count_fg = readable_brand_text(&theme, theme.brand_primary_subtle);
            tab = tab.child(
                div()
                    .px(logical_px(5.0))
                    .h(logical_px(16.0))
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .bg(to_rgba(theme.brand_primary_subtle))
                    .font(cx.resolve_creo_mono_font())
                    .text_size(logical_px(10.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(count_fg)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(SharedString::from(desc.change_count.to_string())),
            );
        }

        tab.on_click(cx.listener(move |this, _ev, _win, cx| {
            this.switch_to_surface(surf_id.clone(), cx);
        }))
        .into_any_element()
    }

    fn render_external_target_row(
        &self,
        candidate: &ExternalTargetCandidate,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let cand_for_click = candidate.clone();
        let hover_bg = to_rgba(theme.surface_bg_emphasis);
        let icon = match candidate.kind {
            ExternalTargetKind::LocalUrl => CreoIconName::ExternalLink,
            ExternalTargetKind::Lane => CreoIconName::PlugsConnected,
            ExternalTargetKind::Custom => CreoIconName::Code,
        };
        let mut row = div()
            .id(SharedString::from(format!("ext-target-{}", candidate.id)))
            .role(Role::Button)
            .aria_label(SharedString::from(format!(
                "起動・接続候補: {}",
                candidate.label
            )))
            .cursor_pointer()
            .w_full()
            .px(logical_px(9.0))
            .py(logical_px(5.0))
            .rounded(logical_px(6.0))
            .border_1()
            .border_color(to_rgba(theme.surface_border_subtle).alpha(0.6))
            .hover(move |s| s.bg(hover_bg))
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(logical_px(6.0))
                    .min_w_0()
                    .flex_1()
                    .child(
                        CreoIcon::new(icon)
                            .size(CreoIconSize::Xs)
                            .color(to_rgba(theme.text_tertiary)),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(logical_px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(to_rgba(theme.text_primary))
                                    .truncate()
                                    .child(SharedString::from(candidate.label.clone())),
                            )
                            .when_some(candidate.detail.clone(), |el, detail| {
                                el.child(
                                    div()
                                        .font(cx.resolve_creo_mono_font())
                                        .text_size(logical_px(10.0))
                                        .text_color(to_rgba(theme.text_tertiary))
                                        .truncate()
                                        .child(SharedString::from(detail)),
                                )
                            }),
                    ),
            )
            .child(
                CreoPill::new("開く")
                    .variant(CreoPillVariant::Neutral)
                    .size(CreoPillSize::S),
            );

        row = row.on_click(cx.listener(move |this, _ev, win, cx| {
            this.select_external_target(cand_for_click.clone(), win, cx);
        }));
        row.into_any_element()
    }

    fn render_target_picker_dropdown(
        &self,
        tab_descriptors: &[SurfaceTabDescriptor],
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let mut container = div()
            .w_full()
            .px(logical_px(10.0))
            .py(logical_px(6.0))
            .bg(to_rgba(theme.surface_bg_subtle))
            .border_b_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .flex_col()
            .gap(logical_px(4.0));

        if !tab_descriptors.is_empty() {
            container = container.children(
                tab_descriptors
                    .iter()
                    .map(|d| self.render_process_tab(d, window, cx)),
            );
        }

        if !self.external_targets.is_empty() {
            container = container
                .child(
                    div()
                        .pt(logical_px(if tab_descriptors.is_empty() {
                            0.0
                        } else {
                            4.0
                        }))
                        .text_size(logical_px(10.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(to_rgba(theme.text_tertiary))
                        .child("起動・接続候補 (Local URLs)"),
                )
                .children(
                    self.external_targets
                        .iter()
                        .map(|c| self.render_external_target_row(c, window, cx)),
                );
        }

        container.into_any_element()
    }

    fn render_embedded_header_bar(
        &self,
        tab_descriptors: &[SurfaceTabDescriptor],
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let can_open = can_open_target_picker(tab_descriptors.len(), self.external_targets.len());
        let picker_open = self.surface_picker_open && can_open;
        let hover_bg = to_rgba(theme.surface_bg_emphasis);

        let (dot_color, title_text) = if let Some(active_desc) = tab_descriptors
            .iter()
            .find(|d| d.tier == SurfaceTabVisualTier::ActiveFigure)
            .or_else(|| tab_descriptors.first())
        {
            let dot = if active_desc.is_mode_on {
                to_rgba(theme.brand_primary)
            } else {
                to_rgba(theme.text_tertiary).alpha(0.5)
            };
            (dot, active_desc.display_title.clone())
        } else if !self.external_targets.is_empty() {
            (
                to_rgba(theme.text_tertiary).alpha(0.5),
                format!("ターゲット選択 ({})", self.external_targets.len()),
            )
        } else {
            (
                to_rgba(theme.text_tertiary).alpha(0.45),
                "接続待機中".to_owned(),
            )
        };

        let mut target_btn = div()
            .id("embedded-target-switcher")
            .aria_label(SharedString::from(format!("対象アプリ: {title_text}")))
            .h(logical_px(24.0))
            .px(logical_px(8.0))
            .rounded(logical_px(6.0))
            .bg(if picker_open {
                to_rgba(theme.surface_bg_emphasis)
            } else {
                to_rgba(theme.surface_surface)
            })
            .border_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .items_center()
            .gap(logical_px(6.0))
            .min_w_0()
            .child(
                div()
                    .w(logical_px(6.0))
                    .h(logical_px(6.0))
                    .flex_shrink_0()
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .bg(dot_color),
            )
            .child(
                div()
                    .text_size(logical_px(11.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(to_rgba(theme.text_primary))
                    .min_w_0()
                    .max_w(logical_px(180.0))
                    .truncate()
                    .child(SharedString::from(title_text)),
            );

        if can_open {
            target_btn = target_btn
                .role(Role::Button)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .child(
                    CreoIcon::new(if picker_open {
                        CreoIconName::ChevronUp
                    } else {
                        CreoIconName::ChevronDown
                    })
                    .size(CreoIconSize::Xs)
                    .color(to_rgba(theme.text_tertiary)),
                )
                .on_click(cx.listener(|this, _ev, _win, cx| {
                    this.toggle_surface_picker(cx);
                }));
        }

        div()
            .id("inspector-embedded-header")
            .w_full()
            .h(logical_px(28.0))
            .px(logical_px(10.0))
            .bg(to_rgba(theme.surface_bg_subtle).alpha(0.5))
            .border_b_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(6.0))
            .child(target_btn)
            .into_any_element()
    }

    fn render_rack_settings_panel(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let reduced_motion = cx.creo_reduced_motion();

        let (conn_state, conn_text) = match &self.hub_snap.mode {
            HubConnectionMode::VpControllerPeer { port } => {
                (PresenceState::Online, format!("VP Hub :{port}"))
            }
            HubConnectionMode::StandaloneServer { port } => {
                (PresenceState::Online, format!("単体 Hub :{port}"))
            }
            HubConnectionMode::Connecting => (PresenceState::Reconnecting, "Hub 接続中…".into()),
            HubConnectionMode::Disconnected { reason } => (PresenceState::Offline, reason.clone()),
        };

        let mut drawer = div()
            .w_full()
            .px(logical_px(10.0))
            .py(logical_px(8.0))
            .flex()
            .flex_col()
            .gap(logical_px(tokens::SPACING_S));

        // Row 1: Quiet Hub & LNX telemetry
        #[cfg_attr(not(feature = "midi-io"), allow(unused_mut))]
        let mut infra_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(tokens::SPACING_S))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(logical_px(6.0))
                    .child(PresenceDot::new("drawer-hub-dot", conn_state).diameter(7.0))
                    .child(
                        div()
                            .text_size(logical_px(11.0))
                            .text_color(to_rgba(theme.text_secondary))
                            .child(SharedString::from(conn_text)),
                    ),
            );

        #[cfg(feature = "midi-io")]
        {
            infra_row = infra_row.child(
                div()
                    .text_size(logical_px(11.0))
                    .text_color(to_rgba(theme.text_tertiary))
                    .child(SharedString::from(self.gear_snap.lnx_status.clone())),
            );
        }

        drawer = drawer.child(infra_row);

        // Row 2: 1-Liner LNX Controller `CreoSelect` (`[● LNX] [使用中/選択中コントローラ ▾] [接続/解除]`)
        // Non-selected, peer-held, and unplugged controllers stay hidden until the dropdown opens.
        #[cfg(feature = "midi-io")]
        {
            if let Some(gear_handle) = &self.gear {
                let raw_entries: Vec<LnxGearSelectEntry> = self
                    .gear_snap
                    .gears
                    .iter()
                    .map(|g| LnxGearSelectEntry {
                        gear_id: g.gear_id.clone(),
                        profile_id: g.profile_id.clone(),
                        name: g.name.clone(),
                        present: g.present,
                        held_by_us: g.held_by_us,
                        assigned_to_us: g.assigned_to_us,
                        peer_occupied: g.peer_occupied,
                        phase_label: g.phase_label.clone(),
                    })
                    .collect();
                let model =
                    build_lnx_gear_select_model(&raw_entries, self.selected_gear_id.as_deref());
                let any_held = model.entries.iter().any(|g| g.held_by_us);
                let lnx_dot_state = if !self.gear_snap.lnx_connected {
                    PresenceState::Offline
                } else if any_held {
                    PresenceState::Online
                } else {
                    PresenceState::Grace
                };
                let select_dot = if !self.gear_snap.lnx_connected {
                    Some(to_rgba(theme.text_tertiary).alpha(0.45))
                } else if any_held {
                    Some(to_rgba(theme.brand_primary))
                } else {
                    Some(to_rgba(theme.semantic_warning))
                };

                let lnx_badge = if let Some(toggle_cb) = self.on_toggle_hardware.clone() {
                    let hover_bg = to_rgba(theme.surface_bg_emphasis);
                    div()
                        .id("latent-hardware-opt-in")
                        .role(Role::Button)
                        .aria_label("LNX ハードウェア連携を OFF に切替")
                        .cursor_pointer()
                        .flex_shrink_0()
                        .h(logical_px(26.0))
                        .px(logical_px(7.0))
                        .rounded(logical_px(tokens::RADIUS_XS))
                        .bg(to_rgba(theme.surface_surface))
                        .border_1()
                        .border_color(to_rgba(theme.surface_border))
                        .hover(move |s| s.bg(hover_bg))
                        .flex()
                        .items_center()
                        .gap(logical_px(5.0))
                        .child(PresenceDot::new("lnx-1liner-dot", lnx_dot_state).diameter(6.5))
                        .child(
                            div()
                                .font(cx.resolve_creo_mono_font())
                                .text_size(logical_px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(to_rgba(theme.text_primary))
                                .child("LNX"),
                        )
                        .on_click(move |_ev, win, cx| {
                            toggle_cb(false, win, cx);
                        })
                        .into_any_element()
                } else {
                    div()
                        .flex_shrink_0()
                        .h(logical_px(26.0))
                        .px(logical_px(6.0))
                        .flex()
                        .items_center()
                        .gap(logical_px(5.0))
                        .child(PresenceDot::new("lnx-1liner-dot", lnx_dot_state).diameter(6.5))
                        .child(
                            div()
                                .font(cx.resolve_creo_mono_font())
                                .text_size(logical_px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(to_rgba(theme.text_secondary))
                                .child("LNX"),
                        )
                        .into_any_element()
                };

                let entries_for_sel = model.entries.clone();
                let tx_sel = gear_handle.cmd_tx.clone();
                let gear_select = CreoSelect::new(
                    "latent-lnx-controller-select",
                    model.option_labels.iter().cloned().map(SharedString::from),
                    model.selected_index,
                )
                .dropdown(self.lnx_gear_select_open)
                .display_value(SharedString::from(model.display_value))
                .placeholder("物理機材なし (仮想ラック可)")
                .disabled_options(model.disabled_mask)
                .leading_dot(select_dot)
                .on_toggle_open(cx.listener(|this, open: &bool, _win, cx| {
                    this.lnx_gear_select_open = *open;
                    cx.notify();
                }))
                .on_select(cx.listener(move |this, idx: &usize, _win, cx| {
                    if let Some(chosen) = entries_for_sel.get(*idx) {
                        this.selected_gear_id = Some(chosen.gear_id.clone());
                        if let Some(v) =
                            detect_inspect_rack_variant(&chosen.gear_id, &chosen.profile_id)
                        {
                            this.inspect_rack_variant = v;
                            this.inspect_rack_variant_manual = true;
                        }
                        if chosen.present && !chosen.held_by_us {
                            let _ = tx_sel.send(GearUiCommand::SetGearEnabled {
                                gear_id: chosen.gear_id.clone(),
                                enabled: true,
                            });
                        }
                        cx.notify();
                    }
                }));

                let mut one_liner = div()
                    .w_full()
                    .min_w_0()
                    .flex()
                    .items_start()
                    .gap(logical_px(6.0))
                    .child(lnx_badge)
                    .child(div().flex_1().min_w_0().child(gear_select));

                if let Some((toggle_gid, next_enable)) = model.lease_toggle {
                    let tx_btn = gear_handle.cmd_tx.clone();
                    let btn_label = if next_enable { "接続" } else { "解除" };
                    one_liner = one_liner.child(
                        CreoButton::new("lnx-selected-lease-toggle", btn_label)
                            .variant(CreoButtonVariant::Secondary)
                            .size(CreoButtonSize::S)
                            .on_click(cx.listener(move |this, _ev, _win, _cx| {
                                if !next_enable {
                                    this.external_lease_follow.suppress_next_release();
                                }
                                let _ = tx_btn.send(GearUiCommand::SetGearEnabled {
                                    gear_id: toggle_gid.clone(),
                                    enabled: next_enable,
                                });
                            })),
                    );
                }

                drawer = drawer.child(one_liner);

                for g in &self.gear_snap.gears {
                    if let Some(err) = &g.luau_error {
                        drawer = drawer.child(
                            CreoPill::new(SharedString::from(format!("{} Luau: {err}", g.name)))
                                .variant(CreoPillVariant::Error)
                                .size(CreoPillSize::S),
                        );
                    }
                }
            } else if let Some(toggle_cb) = self.on_toggle_hardware.clone() {
                drawer = drawer.child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(logical_px(6.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(logical_px(6.0))
                                .child(
                                    PresenceDot::new("lnx-1liner-off-dot", PresenceState::Offline)
                                        .diameter(6.5),
                                )
                                .child(
                                    div()
                                        .text_size(logical_px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(to_rgba(theme.text_secondary))
                                        .child("LNX コントローラ (未接続 · 仮想ラック操作可)"),
                                ),
                        )
                        .child(
                            CreoSwitch::new("latent-hardware-opt-in", false)
                                .label("LNX ON")
                                .size(CreoSwitchSize::S)
                                .on_change(move |next, win, cx| {
                                    toggle_cb(*next, win, cx);
                                }),
                        ),
                );
            }
        }

        // Row 2.5: KDL × Luau Deck Modeling Status & 1-Click Eject
        if let Some(deck_info) = self.active_deck_source() {
            let (tier_label, can_eject) = match &deck_info.kind {
                DeckSourceKind::UserFile {
                    kdl_path,
                    luau_path,
                } => {
                    let fname = kdl_path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("deck.kdl");
                    let suffix = if luau_path.is_some() { " + .luau" } else { "" };
                    (format!("ローカル上書き ({fname}{suffix})"), false)
                }
                DeckSourceKind::AppBundled { has_luau } => {
                    let suffix = if *has_luau { " + .luau" } else { "" };
                    (format!("App 同梱 ({}.kdl{suffix})", deck_info.stem), true)
                }
                DeckSourceKind::AutoDerived => {
                    (format!("自動構成 ({}.kdl 未作成)", deck_info.stem), true)
                }
            };
            let mut deck_row = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(tokens::SPACING_S))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .gap(logical_px(2.0))
                        .child(
                            div()
                                .text_size(logical_px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(to_rgba(theme.text_secondary))
                                .child("Deck 構成 (KDL × Luau)"),
                        )
                        .child(
                            div()
                                .font(cx.resolve_creo_mono_font())
                                .text_size(logical_px(10.5))
                                .text_color(to_rgba(theme.text_tertiary))
                                .truncate()
                                .child(SharedString::from(tier_label)),
                        ),
                );
            if can_eject {
                deck_row = deck_row.child(
                    CreoButton::new("latent-eject-deck-kdl", "KDL を書き出す")
                        .variant(CreoButtonVariant::Secondary)
                        .size(CreoButtonSize::S)
                        .on_click(cx.listener(|this, _ev, _win, cx| {
                            if let Err(err) = this.eject_active_deck(false, cx) {
                                this.active_deck_error = Some(err);
                                cx.notify();
                            }
                        })),
                );
            }
            drawer = drawer.child(deck_row);
        }

        drawer.with_panel_reveal(
            "rack-settings-inline-panel",
            PeekAxis::Vertical,
            reduced_motion,
        )
    }

    fn render_tree_nodes(
        &self,
        surface_id: &str,
        selected_target_id: Option<&str>,
        nodes: &[LinkTreeNode],
        depth: usize,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = cx.creo_theme_for_window(window);
        let mut out = Vec::new();
        for node in nodes {
            let nid = node.id.clone();
            let surf = surface_id.to_string();
            let is_selected = selected_target_id == Some(node.id.as_str());
            let indent_px = 14.0 + (depth as f32) * 14.0;
            let cmd_tx = self.hub.cmd_tx.clone();
            let hover_bg = to_rgba(theme.surface_bg_subtle);
            let row_bg = if is_selected {
                to_rgba(theme.brand_primary_subtle)
            } else {
                to_rgba(theme.surface_bg_base).alpha(0.0)
            };
            let label_fg = if is_selected {
                readable_brand_text(&theme, theme.brand_primary_subtle)
            } else {
                to_rgba(theme.text_primary)
            };

            let meta_text = if node.count > 1 {
                format!("×{} · {}", node.count, node.knob_count)
            } else {
                format!("{}", node.knob_count)
            };

            out.push(
                div()
                    .id(SharedString::from(format!("tree-{surf}-{nid}")))
                    .role(Role::Button)
                    .cursor_pointer()
                    .w_full()
                    .pl(logical_px(indent_px))
                    .pr(logical_px(14.0))
                    .py(logical_px(6.0))
                    .bg(row_bg)
                    .border_b_1()
                    .border_color(to_rgba(theme.surface_border_subtle).alpha(0.5))
                    .hover(move |s| s.bg(hover_bg))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(logical_px(tokens::SPACING_S))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(6.0))
                            .min_w_0()
                            .child(
                                CreoIcon::new(if node.children.is_empty() {
                                    CreoIconName::Code
                                } else {
                                    CreoIconName::TreeStructure
                                })
                                .size(CreoIconSize::Xs)
                                .color(to_rgba(theme.text_tertiary)),
                            )
                            .child(
                                div()
                                    .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                                    .font_weight(if is_selected {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(label_fg)
                                    .truncate()
                                    .child(SharedString::from(node.label.clone())),
                            ),
                    )
                    .child(
                        div()
                            .font(cx.resolve_creo_mono_font())
                            .text_size(logical_px(11.0))
                            .text_color(to_rgba(theme.text_tertiary))
                            .flex_shrink_0()
                            .child(SharedString::from(meta_text)),
                    )
                    .on_click(cx.listener(move |this, _ev, _window, cx| {
                        this.vcm.clear_pending_cursor();
                        this.tabs_core.state_mut(&surf).browsing_tree = false;
                        this.apply_optimistic_node_selection(&surf, &nid);
                        let _ = cmd_tx.send(ControllerInbound::SurfaceCmd {
                            surface: surf.clone(),
                            cmd: SurfaceInbound::SelectNode { id: nid.clone() },
                        });
                        cx.notify();
                    }))
                    .into_any_element(),
            );
            if !node.children.is_empty() {
                out.extend(self.render_tree_nodes(
                    surface_id,
                    selected_target_id,
                    &node.children,
                    depth + 1,
                    window,
                    cx,
                ));
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn render_field_strip(
        &mut self,
        surface: &SurfaceSnapshot,
        field: &LinkField,
        badge: Option<CreoKnobBadge>,
        hardware_cue: CreoSliderHardwareCue,
        ground_key: Option<&str>,
        slot_idx: Option<usize>,
        causal_highlight: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let surf_id = surface.surface.clone();
        let fid = field.id.clone();
        let current_val = surface.values.get(&fid);
        let modified = field_is_modified(field, current_val);
        let ground_key_str = SharedString::from(ground_key.unwrap_or("").to_owned());
        let ground_accent: Option<Rgba> = field
            .accent
            .as_deref()
            .and_then(parse_hex_rgb)
            .map(|(r, g, b)| to_rgba(tokens::Rgb { r, g, b, a: 255 }));

        let control_el: AnyElement = match field.field_type.as_str() {
            "number" => {
                let spec = slider_spec_for(field);
                let num = field_number_value(field, current_val);
                let init_num = field.initial.as_f64();
                let weak_set = cx.weak_entity();
                let weak_rst = cx.weak_entity();
                let surf_set = surf_id.clone();
                let fid_set = fid.clone();
                let surf_rst = surf_id.clone();
                let fid_rst = fid.clone();
                CreoSlider::new(
                    SharedString::from(format!("sl-{surf_id}-{fid}")),
                    SharedString::from(field.label.clone()),
                    num,
                    spec,
                )
                .initial_value(init_num)
                .compact_strip(true)
                .knob_badge(badge)
                .hardware_cue(hardware_cue)
                .ground_key(ground_key_str)
                .ground_accent(ground_accent)
                .modified(modified)
                .on_change(move |next, _win, cx| {
                    let v = json!(*next);
                    let s = surf_set.clone();
                    let f = fid_set.clone();
                    let _ = weak_set.update(cx, |this, cx| {
                        this.dispatch_deck_set(&s, &f, v, cx);
                    });
                })
                .on_reset(move |_win, cx| {
                    let s = surf_rst.clone();
                    let f = fid_rst.clone();
                    let _ = weak_rst.update(cx, |this, cx| {
                        this.dispatch_deck_reset(&s, Some(&f), cx);
                    });
                })
                .into_any_element()
            }
            "boolean" => {
                let checked = current_val
                    .and_then(Value::as_bool)
                    .or_else(|| field.initial.as_bool())
                    .unwrap_or(false);
                let weak_sw = cx.weak_entity();
                let surf_sw = surf_id.clone();
                let fid_sw = fid.clone();
                CreoSwitch::new(SharedString::from(format!("sw-{surf_id}-{fid}")), checked)
                    .label(SharedString::from(field.label.clone()))
                    .knob_badge(badge)
                    .ground_key(ground_key_str)
                    .ground_accent(ground_accent)
                    .size(CreoSwitchSize::S)
                    .on_change(move |next, _win, cx| {
                        let v = json!(*next);
                        let s = surf_sw.clone();
                        let f = fid_sw.clone();
                        let _ = weak_sw.update(cx, |this, cx| {
                            this.dispatch_deck_set(&s, &f, v, cx);
                        });
                    })
                    .into_any_element()
            }
            "trigger" => {
                let weak_tr = cx.weak_entity();
                let surf_tr = surf_id.clone();
                let fid_tr = fid.clone();
                let mut left = div()
                    .flex()
                    .items_center()
                    .gap(logical_px(6.0))
                    .min_w_0()
                    .child(
                        div()
                            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                            .text_color(to_rgba(theme.text_primary))
                            .truncate()
                            .child(SharedString::from(field.label.clone())),
                    );
                if !ground_key_str.is_empty() {
                    left = left.child(
                        div()
                            .font(cx.resolve_creo_mono_font())
                            .text_size(logical_px(10.0))
                            .text_color(
                                ground_accent.unwrap_or_else(|| to_rgba(theme.text_tertiary)),
                            )
                            .child(ground_key_str),
                    );
                }
                if let Some(b) = badge {
                    left = left.child(
                        CreoPill::new(SharedString::from(format!("K{}", b.slot)))
                            .variant(if b.armed {
                                CreoPillVariant::Brand
                            } else {
                                CreoPillVariant::Neutral
                            })
                            .size(CreoPillSize::S),
                    );
                }
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(logical_px(tokens::SPACING_S))
                    .child(left)
                    .child(
                        CreoButton::new(SharedString::from(format!("trg-{surf_id}-{fid}")), "実行")
                            .variant(CreoButtonVariant::Secondary)
                            .size(CreoButtonSize::S)
                            .on_click(move |_ev, _win, cx| {
                                let s = surf_tr.clone();
                                let f = fid_tr.clone();
                                let _ = weak_tr.update(cx, |this, cx| {
                                    this.dispatch_deck_set(&s, &f, json!(true), cx);
                                });
                            }),
                    )
                    .into_any_element()
            }
            "select" => {
                let opts = field
                    .constraints
                    .as_ref()
                    .and_then(|c| c.options.clone())
                    .unwrap_or_default();
                let cur_str = current_val
                    .and_then(Value::as_str)
                    .or_else(|| field.initial.as_str())
                    .unwrap_or("");
                let sel_idx = opts.iter().position(|o| o == cur_str).unwrap_or(0);
                let opts_for_cb = opts.clone();
                let weak_sel = cx.weak_entity();
                let weak_rst = cx.weak_entity();
                let surf_sel = surf_id.clone();
                let fid_sel = fid.clone();
                let surf_rst = surf_id.clone();
                let fid_rst = fid.clone();
                CreoSelect::new(
                    SharedString::from(format!("sel-{surf_id}-{fid}")),
                    opts,
                    sel_idx,
                )
                .label(SharedString::from(field.label.clone()))
                .knob_badge(badge)
                .ground_key(ground_key_str)
                .ground_accent(ground_accent)
                .modified(modified)
                .on_select(move |idx, _win, cx| {
                    if let Some(chosen) = opts_for_cb.get(*idx) {
                        let v = json!(chosen);
                        let s = surf_sel.clone();
                        let f = fid_sel.clone();
                        let _ = weak_sel.update(cx, |this, cx| {
                            this.dispatch_deck_set(&s, &f, v, cx);
                        });
                    }
                })
                .on_reset(move |_win, cx| {
                    let s = surf_rst.clone();
                    let f = fid_rst.clone();
                    let _ = weak_rst.update(cx, |this, cx| {
                        this.dispatch_deck_reset(&s, Some(&f), cx);
                    });
                })
                .into_any_element()
            }
            "color" => {
                let cur_str = current_val
                    .and_then(Value::as_str)
                    .or_else(|| field.initial.as_str())
                    .unwrap_or("");
                let input = self.ensure_text_input(&surf_id, field, cur_str, window, cx);
                let mut head = div().flex().items_center().gap(logical_px(6.0));
                head = head.child(
                    CreoColorSwatch::new(
                        SharedString::from(format!("col-{surf_id}-{fid}")),
                        SharedString::from(cur_str.to_string()),
                    )
                    .label(SharedString::from(field.label.clone())),
                );
                if !ground_key_str.is_empty() {
                    head = head.child(
                        div()
                            .font(cx.resolve_creo_mono_font())
                            .text_size(logical_px(10.0))
                            .text_color(to_rgba(theme.text_tertiary))
                            .child(ground_key_str),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .gap(logical_px(tokens::SPACING_XS))
                    .child(head)
                    .child(input)
                    .into_any_element()
            }
            _ => {
                let cur_str = current_val
                    .and_then(Value::as_str)
                    .or_else(|| field.initial.as_str())
                    .unwrap_or("");
                if field.field_type == "readonly-text" {
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(logical_px(tokens::SPACING_S))
                        .child(
                            div()
                                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                                .text_color(to_rgba(theme.text_tertiary))
                                .child(SharedString::from(field.label.clone())),
                        )
                        .child(
                            div()
                                .font(cx.resolve_creo_mono_font())
                                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                                .text_color(to_rgba(theme.text_secondary))
                                .truncate()
                                .child(SharedString::from(cur_str.to_string())),
                        )
                        .into_any_element()
                } else {
                    let input = self.ensure_text_input(&surf_id, field, cur_str, window, cx);
                    let mut head = div().flex().items_center().gap(logical_px(6.0));
                    head = head.child(
                        div()
                            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                            .text_color(if modified {
                                to_rgba(theme.text_primary)
                            } else {
                                to_rgba(theme.text_secondary)
                            })
                            .child(SharedString::from(field.label.clone())),
                    );
                    if !ground_key_str.is_empty() {
                        head = head.child(
                            div()
                                .font(cx.resolve_creo_mono_font())
                                .text_size(logical_px(10.0))
                                .text_color(to_rgba(theme.text_tertiary))
                                .child(ground_key_str),
                        );
                    }
                    div()
                        .flex()
                        .flex_col()
                        .gap(logical_px(4.0))
                        .child(head)
                        .child(input)
                        .into_any_element()
                }
            }
        };

        // Flat Ground strip with Figure left-margin accent bar (`modified` or causal slot highlight).
        let hover_bg = to_rgba(theme.surface_bg_subtle).alpha(0.6);
        let causal_accent = ground_accent.unwrap_or_else(|| to_rgba(theme.brand_primary));
        let row_bg = if causal_highlight {
            causal_accent.alpha(0.14)
        } else if modified {
            to_rgba(theme.brand_primary_subtle).alpha(0.22)
        } else {
            to_rgba(theme.surface_bg_base).alpha(0.0)
        };
        let accent_bar = if causal_highlight {
            causal_accent
        } else if modified {
            to_rgba(theme.brand_primary)
        } else {
            to_rgba(theme.surface_bg_base).alpha(0.0)
        };
        let border_col = if causal_highlight {
            causal_accent.alpha(0.55)
        } else {
            to_rgba(theme.surface_border_subtle).alpha(0.45)
        };

        let mut strip_row = div()
            .id(SharedString::from(format!("field-strip-{surf_id}-{fid}")))
            .w_full()
            .relative()
            .pl(logical_px(14.0))
            .pr(logical_px(14.0))
            .py(logical_px(7.0))
            .bg(row_bg)
            .border_b_1()
            .border_color(border_col)
            .hover(move |s| s.bg(hover_bg))
            .child(
                div()
                    .absolute()
                    .left(logical_px(0.0))
                    .top(logical_px(3.0))
                    .bottom(logical_px(3.0))
                    .w(logical_px(if causal_highlight { 3.0 } else { 2.0 }))
                    .rounded(logical_px(2.0))
                    .bg(accent_bar),
            )
            .child(control_el);

        if let Some(s_idx) = slot_idx {
            strip_row = strip_row.on_hover(cx.listener(move |this, hovered: &bool, _win, cx| {
                let next = if *hovered {
                    Some(s_idx)
                } else if this.hovered_strip_slot == Some(s_idx) {
                    None
                } else {
                    return;
                };
                if this.hovered_strip_slot != next {
                    this.hovered_strip_slot = next;
                    cx.notify();
                }
            }));
        }

        strip_row.into_any_element()
    }

    fn render_theme_designer_center(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let derived = self.theme_designer.derive_current();
        let preview = derived.creo_theme;
        let current_mode = self.theme_designer.mode;
        let current_step = self.theme_designer.step;
        let live_on = self.theme_designer.live_preview;
        let active_cat = self.theme_designer.active_category;
        let selected_slot = self.theme_designer.selected_slot;
        let override_count = self.theme_designer.current_overrides().len();
        #[cfg(feature = "midi-io")]
        let roto_connected = self.roto_is_held();
        #[cfg(not(feature = "midi-io"))]
        let roto_connected = false;

        let mut list_items: Vec<AnyElement> = Vec::new();

        // 0. 2-Step Studio Header (`1. Palette` | `2. Roles & Tune`) + Mode & Live toggle
        let step_tabs = div()
            .flex()
            .items_center()
            .gap(logical_px(4.0))
            .child(
                CreoButton::new("td-step-palette", "1. Palette")
                    .variant(if current_step == ThemeStudioStep::Palette {
                        CreoButtonVariant::Primary
                    } else {
                        CreoButtonVariant::Secondary
                    })
                    .size(CreoButtonSize::S)
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.theme_designer.set_step(ThemeStudioStep::Palette);
                        this.sync_theme_live_preview(cx);
                        cx.notify();
                    })),
            )
            .child(
                CreoButton::new("td-step-roles", "2. Roles & Tune")
                    .variant(if current_step == ThemeStudioStep::RolesAndTune {
                        CreoButtonVariant::Primary
                    } else {
                        CreoButtonVariant::Secondary
                    })
                    .size(CreoButtonSize::S)
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.theme_designer.set_step(ThemeStudioStep::RolesAndTune);
                        this.sync_theme_live_preview(cx);
                        cx.notify();
                    })),
            );

        let weak_live = cx.weak_entity();
        let mode_live_controls = div()
            .flex()
            .items_center()
            .gap(logical_px(6.0))
            .child(
                CreoButton::new("td-mode-toggle", current_mode.label())
                    .variant(CreoButtonVariant::Secondary)
                    .size(CreoButtonSize::S)
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.theme_designer.toggle_mode();
                        this.sync_theme_live_preview(cx);
                        cx.notify();
                    })),
            )
            .child(
                CreoSwitch::new("td-live-preview", live_on)
                    .label("Live")
                    .size(CreoSwitchSize::S)
                    .on_change(move |next, _win, cx| {
                        let _ = weak_live.update(cx, |this, cx| {
                            this.theme_designer.live_preview = *next;
                            this.sync_theme_live_preview(cx);
                            cx.notify();
                        });
                    }),
            );

        list_items.push(
            div()
                .w_full()
                .py(logical_px(4.0))
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(logical_px(6.0))
                .child(step_tabs)
                .child(mode_live_controls)
                .into_any_element(),
        );

        // Load existing KDL SSOT manifests (`protocol/themes/*.kdl`)
        let available_kdls = self.theme_designer.available_kdl_themes();
        let cur_slug = self.theme_designer.family_base_slug();
        let mut kdl_strip = div()
            .w_full()
            .pb(logical_px(4.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(logical_px(4.0))
            .child(
                div()
                    .text_size(logical_px(10.0))
                    .font(cx.resolve_creo_mono_font())
                    .text_color(to_rgba(theme.text_tertiary))
                    .child("KDL:"),
            );
        for kdl_id in available_kdls {
            let is_cur = kdl_id == cur_slug;
            let id_for_load = kdl_id.clone();
            kdl_strip = kdl_strip.child(
                CreoButton::new(
                    SharedString::from(format!("td-load-kdl-{kdl_id}")),
                    SharedString::from(kdl_id),
                )
                .variant(if is_cur {
                    CreoButtonVariant::Secondary
                } else {
                    CreoButtonVariant::Ghost
                })
                .size(CreoButtonSize::S)
                .on_click(cx.listener(move |this, _ev, win, cx| {
                    let target_id = id_for_load.clone();
                    if let Err(err) = this.theme_designer.load_kdl_theme(&target_id) {
                        this.theme_designer.status_notice = Some((false, err));
                    } else {
                        this.theme_id_input.update(cx, |inp, cx| {
                            inp.set_text(target_id, win, cx);
                        });
                        this.sync_theme_live_preview(cx);
                    }
                    cx.notify();
                })),
            );
        }
        list_items.push(kdl_strip.into_any_element());

        // ══════════════════════════════════════════════════════════════════════
        // STEP 1: 5-Color Palette Studio (Focus 100% on crafting C1..C5)
        // ══════════════════════════════════════════════════════════════════════
        if current_step == ThemeStudioStep::Palette {
            let sel_sw = self.theme_designer.selected_swatch % 5;
            let locks = self.theme_designer.locked_swatches;
            let any_locked = locks.iter().any(|&b| b);

            let mut swatch_columns = div().w_full().flex().items_center().gap(logical_px(5.0));

            for idx in 0..5 {
                let col = self.theme_designer.spec.palette[idx];
                let rgb = col.to_rgb();
                let is_sel = idx == sel_sw;
                let is_locked = locks[idx];
                let fg_on_swatch = if col.l > 0.60 {
                    to_rgba(tokens::Rgb::new(18, 20, 24))
                } else {
                    to_rgba(tokens::Rgb::new(246, 247, 250))
                };
                let border_c = if is_sel {
                    to_rgba(theme.focus_ring_color)
                } else {
                    to_rgba(theme.surface_border)
                };

                let lock_chip = div()
                    .id(SharedString::from(format!("td-sw-lock-{idx}")))
                    .role(Role::Button)
                    .cursor_pointer()
                    .px(logical_px(4.0))
                    .py(logical_px(1.0))
                    .rounded(logical_px(tokens::RADIUS_XS))
                    .bg(if is_locked {
                        Rgba {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.58,
                        }
                    } else {
                        Rgba {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.22,
                        }
                    })
                    .text_size(logical_px(9.0))
                    .font(cx.resolve_creo_mono_font())
                    .text_color(Rgba {
                        r: 1.0,
                        g: 1.0,
                        b: 1.0,
                        a: if is_locked { 0.98 } else { 0.72 },
                    })
                    .child(if is_locked { "LOCK" } else { "FREE" })
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        this.theme_designer.toggle_swatch_lock(idx);
                        cx.notify();
                    }));

                // Stacked vertical layout so 5 swatches fit cleanly at narrow 380px width
                let col_card = div()
                    .id(SharedString::from(format!("td-sw-card-{idx}")))
                    .role(Role::Button)
                    .cursor_pointer()
                    .flex_1()
                    .min_w_0()
                    .h(logical_px(82.0))
                    .p(logical_px(5.0))
                    .rounded(logical_px(tokens::RADIUS_M))
                    .bg(to_rgba(rgb))
                    .border_2()
                    .border_color(border_c)
                    .flex()
                    .flex_col()
                    .items_start()
                    .justify_between()
                    .overflow_hidden()
                    .child(
                        div()
                            .text_size(logical_px(11.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(fg_on_swatch)
                            .child(SharedString::from(if is_sel {
                                format!("●C{}", idx + 1)
                            } else {
                                format!("C{}", idx + 1)
                            })),
                    )
                    .child(lock_chip)
                    .child(
                        div()
                            .w_full()
                            .truncate()
                            .font(cx.resolve_creo_mono_font())
                            .text_size(logical_px(9.0))
                            .text_color(fg_on_swatch.alpha(0.88))
                            .child(SharedString::from(col.to_hex())),
                    )
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        this.theme_designer.selected_swatch = idx;
                        #[cfg(feature = "midi-io")]
                        this.push_hardware_projection();
                        cx.notify();
                    }));

                swatch_columns = swatch_columns.child(col_card);
            }

            let shuffle_bar = div()
                .w_full()
                .pt(logical_px(4.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(6.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(logical_px(6.0))
                        .child(
                            CreoButton::new("td-shuffle-palette", "Shuffle (再提案)")
                                .variant(CreoButtonVariant::Secondary)
                                .size(CreoButtonSize::S)
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    this.theme_designer.shuffle_palette();
                                    this.sync_theme_live_preview(cx);
                                    cx.notify();
                                })),
                        )
                        .when(any_locked, |el| {
                            el.child(
                                CreoButton::new("td-unlock-all", "全ロック解除")
                                    .variant(CreoButtonVariant::Ghost)
                                    .size(CreoButtonSize::S)
                                    .on_click(cx.listener(|this, _ev, _win, cx| {
                                        this.theme_designer.locked_swatches = [false; 5];
                                        cx.notify();
                                    })),
                            )
                        }),
                )
                .child(
                    CreoButton::new("td-goto-roles", "役割紐付けへ →")
                        .variant(CreoButtonVariant::Primary)
                        .size(CreoButtonSize::S)
                        .on_click(cx.listener(|this, _ev, _win, cx| {
                            this.theme_designer.set_step(ThemeStudioStep::RolesAndTune);
                            this.sync_theme_live_preview(cx);
                            cx.notify();
                        })),
                );

            list_items.push(
                div()
                    .w_full()
                    .p(logical_px(8.0))
                    .rounded(logical_px(tokens::RADIUS_M))
                    .bg(to_rgba(theme.surface_bg_subtle))
                    .border_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .flex()
                    .flex_col()
                    .gap(logical_px(4.0))
                    .child(swatch_columns)
                    .child(shuffle_bar)
                    .into_any_element(),
            );

            // Harmony Chord Knobs (ROTO Knobs 1..4)
            list_items.push(
                div()
                    .w_full()
                    .pt(logical_px(6.0))
                    .pb(logical_px(2.0))
                    .text_size(logical_px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(to_rgba(theme.text_tertiary))
                    .child("HARMONY CHORD · ロック外連動 (KNOB 1–4)")
                    .into_any_element(),
            );

            let h_now = self.theme_designer.harmony;
            let harmony_specs: [(
                usize,
                &'static str,
                &'static str,
                &'static str,
                f64,
                f64,
                f64,
                f64,
                &'static str,
                CreoSliderTrackGradient,
                bool,
            ); 4] = [
                (
                    0,
                    "base_hue",
                    "Base Hue",
                    "BASE H",
                    h_now.base_hue,
                    0.0,
                    359.0,
                    1.0,
                    "°",
                    CreoSliderTrackGradient::oklch_hue(0.72, h_now.chroma_balance),
                    false,
                ),
                (
                    1,
                    "hue_spread",
                    "Hue Spread (色相の開き)",
                    "SPREAD",
                    h_now.hue_spread,
                    15.0,
                    180.0,
                    1.0,
                    "°",
                    CreoSliderTrackGradient::Taper,
                    false,
                ),
                (
                    2,
                    "chroma_balance",
                    "Chroma Balance",
                    "CHROMA",
                    h_now.chroma_balance,
                    0.04,
                    0.24,
                    0.005,
                    "",
                    CreoSliderTrackGradient::oklch_chroma(0.72, h_now.base_hue, 0.24),
                    false,
                ),
                (
                    3,
                    "lightness_rhythm",
                    "Lightness Rhythm",
                    "RHYTHM",
                    h_now.lightness_rhythm,
                    0.60,
                    1.30,
                    0.02,
                    "x",
                    CreoSliderTrackGradient::Taper,
                    true,
                ),
            ];

            for (h_idx, hid, h_lbl, h_short, h_val, min, max, step, unit, grad, detent) in
                harmony_specs
            {
                let mut sp = SliderSpec::new(min, max).step(step);
                if !unit.is_empty() {
                    sp = sp.unit(unit);
                }
                let cue = if roto_connected {
                    CreoSliderHardwareCue::Motorized {
                        centre_indent: detent,
                    }
                } else {
                    CreoSliderHardwareCue::None
                };
                let weak_h = cx.weak_entity();
                list_items.push(
                    CreoSlider::new(
                        SharedString::from(format!("td-harm-{hid}")),
                        h_lbl,
                        h_val,
                        sp,
                    )
                    .compact_strip(true)
                    .knob_badge(CreoKnobBadge::new((h_idx + 1) as u8, true))
                    .ground_key(h_short)
                    .track_gradient(grad)
                    .hardware_cue(cue)
                    .on_change(move |next, _win, cx| {
                        let _ = weak_h.update(cx, |this, cx| {
                            this.theme_designer.set_harmony_field(h_idx, *next);
                            this.sync_theme_live_preview(cx);
                            cx.notify();
                        });
                    })
                    .into_any_element(),
                );
            }

            // Selected Swatch C{sel_sw+1} Solo OKLCH Editor (ROTO Knobs 5..7, Knob 8 selects C1..C5)
            let sw_col = self.theme_designer.spec.palette[sel_sw];
            list_items.push(
                div()
                    .w_full()
                    .pt(logical_px(8.0))
                    .pb(logical_px(2.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(logical_px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(to_rgba(theme.text_tertiary))
                            .child(SharedString::from(format!(
                                "SOLO SWATCH C{} · {} (KNOB 5–7 / 8=選択)",
                                sel_sw + 1,
                                sw_col.to_css_string()
                            ))),
                    )
                    .into_any_element(),
            );

            let solo_channels: [(
                u8,
                u8,
                &'static str,
                String,
                f64,
                f64,
                f64,
                f64,
                &'static str,
                CreoSliderTrackGradient,
            ); 3] = [
                (
                    0,
                    5,
                    "Lightness (L)",
                    format!("C{} L", sel_sw + 1),
                    sw_col.l,
                    0.0,
                    1.0,
                    0.01,
                    "",
                    CreoSliderTrackGradient::oklch_lightness(sw_col.c, sw_col.h),
                ),
                (
                    1,
                    6,
                    "Chroma (C)",
                    format!("C{} C", sel_sw + 1),
                    sw_col.c,
                    0.0,
                    0.30,
                    0.005,
                    "",
                    CreoSliderTrackGradient::oklch_chroma(sw_col.l, sw_col.h, 0.30),
                ),
                (
                    2,
                    7,
                    "Hue (H)",
                    format!("C{} H", sel_sw + 1),
                    sw_col.h,
                    0.0,
                    359.0,
                    1.0,
                    "°",
                    CreoSliderTrackGradient::oklch_hue(sw_col.l, sw_col.c.max(0.08)),
                ),
            ];

            for (ch, knob_num, lbl, short_k, val, min, max, step, unit, grad) in solo_channels {
                let mut sp = SliderSpec::new(min, max).step(step);
                if !unit.is_empty() {
                    sp = sp.unit(unit);
                }
                let cue = if roto_connected {
                    CreoSliderHardwareCue::Motorized {
                        centre_indent: false,
                    }
                } else {
                    CreoSliderHardwareCue::None
                };
                let weak_sw = cx.weak_entity();
                list_items.push(
                    CreoSlider::new(
                        SharedString::from(format!("td-sw-solo-{sel_sw}-{ch}")),
                        lbl,
                        val,
                        sp,
                    )
                    .compact_strip(true)
                    .knob_badge(CreoKnobBadge::new(knob_num, true))
                    .ground_key(SharedString::from(short_k))
                    .track_gradient(grad)
                    .hardware_cue(cue)
                    .on_change(move |next, _win, cx| {
                        let _ = weak_sw.update(cx, |this, cx| {
                            this.theme_designer.set_swatch_channel(sel_sw, ch, *next);
                            this.sync_theme_live_preview(cx);
                            cx.notify();
                        });
                    })
                    .into_any_element(),
                );
            }

            return CreoScrollList::new("theme-designer-scroll")
                .track_scroll(&self.theme_scroll)
                .padding(SurfacePadding::S)
                .gap(CreoListGap::Xs)
                .children(list_items)
                .into_any_element();
        }

        // ══════════════════════════════════════════════════════════════════════
        // STEP 2: Role Binding (`C1..C5` -> UI Concepts) + Fine-Tune
        // ══════════════════════════════════════════════════════════════════════
        let roles_toolbar = div()
            .w_full()
            .py(logical_px(2.0))
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(logical_px(4.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(logical_px(4.0))
                    .child(
                        CreoButton::new("td-roles-recommend", "自動おすすめ")
                            .variant(CreoButtonVariant::Secondary)
                            .size(CreoButtonSize::S)
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.theme_designer.recommend_roles_now();
                                this.sync_theme_live_preview(cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        CreoButton::new("td-roles-rotate", "主/副/差 ローテート")
                            .variant(CreoButtonVariant::Ghost)
                            .size(CreoButtonSize::S)
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.theme_designer.rotate_accents();
                                this.sync_theme_live_preview(cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        CreoButton::new("td-roles-swap", "主⇄副 入替")
                            .variant(CreoButtonVariant::Ghost)
                            .size(CreoButtonSize::S)
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.theme_designer.swap_primary_secondary();
                                this.sync_theme_live_preview(cx);
                                cx.notify();
                            })),
                    ),
            );
        list_items.push(roles_toolbar.into_any_element());

        // 5 Role Binding Rows (ROTO Knobs 1..5)
        let mut roles_card = div()
            .w_full()
            .p(logical_px(8.0))
            .rounded(logical_px(tokens::RADIUS_M))
            .bg(to_rgba(theme.surface_bg_subtle))
            .border_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .flex_col()
            .gap(logical_px(5.0));

        for (r_idx, role) in ThemeRole::ALL.into_iter().enumerate() {
            let assigned = self.theme_designer.spec.roles.get(role);
            let assigned_rgb = self.theme_designer.spec.palette[assigned].to_rgb();
            let mut pills = div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(logical_px(2.5));

            for sw_i in 0..5 {
                let sw_rgb = self.theme_designer.spec.palette[sw_i].to_rgb();
                let is_on = sw_i == assigned;
                let pill = div()
                    .id(SharedString::from(format!(
                        "td-bind-{}-{sw_i}",
                        role.short()
                    )))
                    .role(Role::Button)
                    .cursor_pointer()
                    .flex_shrink_0()
                    .px(logical_px(4.5))
                    .py(logical_px(2.0))
                    .rounded(logical_px(tokens::RADIUS_XS))
                    .border_1()
                    .border_color(if is_on {
                        to_rgba(theme.focus_ring_color)
                    } else {
                        to_rgba(theme.surface_border)
                    })
                    .bg(if is_on {
                        to_rgba(theme.surface_surface)
                    } else {
                        to_rgba(theme.surface_bg_base).alpha(0.35)
                    })
                    .flex()
                    .items_center()
                    .gap(logical_px(3.0))
                    .child(
                        div()
                            .flex_shrink_0()
                            .w(logical_px(7.0))
                            .h(logical_px(7.0))
                            .rounded(logical_px(2.0))
                            .bg(to_rgba(sw_rgb)),
                    )
                    .child(
                        div()
                            .font(cx.resolve_creo_mono_font())
                            .text_size(logical_px(9.5))
                            .font_weight(if is_on {
                                FontWeight::BOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if is_on {
                                to_rgba(theme.text_primary)
                            } else {
                                to_rgba(theme.text_tertiary)
                            })
                            .child(SharedString::from(format!("C{}", sw_i + 1))),
                    )
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        this.theme_designer.set_role(role, sw_i);
                        this.sync_theme_live_preview(cx);
                        cx.notify();
                    }));
                pills = pills.child(pill);
            }

            let mut left_lbl = div().flex().items_center().gap(logical_px(5.0)).min_w_0();
            if let Some(b) = CreoKnobBadge::new((r_idx + 1) as u8, true) {
                left_lbl = left_lbl.child(b.render_badge(&theme));
            }
            left_lbl = left_lbl
                .child(
                    div()
                        .flex_shrink_0()
                        .w(logical_px(11.0))
                        .h(logical_px(11.0))
                        .rounded(logical_px(3.0))
                        .bg(to_rgba(assigned_rgb))
                        .border_1()
                        .border_color(to_rgba(theme.surface_border)),
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(logical_px(11.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(to_rgba(theme.text_primary))
                        .child(role.label()),
                );

            roles_card = roles_card.child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(logical_px(6.0))
                    .child(left_lbl)
                    .child(pills),
            );
        }
        list_items.push(roles_card.into_any_element());

        // Live Component & 3-Accent Preview Card + WCAG Audit Badges
        let failing = derived.failing_check_count();
        let mut wcag_strip = div().flex().flex_wrap().items_center().gap(logical_px(4.0));
        for check in &derived.checks {
            let variant = if !check.passes() {
                CreoPillVariant::Error
            } else {
                match check.level {
                    WcagLevel::Aaa | WcagLevel::Aa => CreoPillVariant::Success,
                    WcagLevel::AaLarge => CreoPillVariant::Warning,
                    WcagLevel::Fail => CreoPillVariant::Error,
                }
            };
            wcag_strip = wcag_strip.child(
                CreoPill::new(SharedString::from(format!(
                    "{} {:.1} {}",
                    check.label,
                    check.ratio,
                    check.level.label()
                )))
                .variant(variant)
                .size(CreoPillSize::S),
            );
        }

        let preview_card = div()
            .w_full()
            .p(logical_px(10.0))
            .rounded(logical_px(tokens::RADIUS_M))
            .bg(to_rgba(preview.surface_bg_base))
            .border_1()
            .border_color(to_rgba(preview.surface_border))
            .flex()
            .flex_col()
            .gap(logical_px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(logical_px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(to_rgba(preview.text_primary))
                            .child(SharedString::from(format!(
                                "Preview · {}",
                                self.theme_designer.current_theme_slug()
                            ))),
                    )
                    .child(
                        CreoPill::new(SharedString::from(if failing == 0 {
                            "WCAG PASS".to_string()
                        } else {
                            format!("WCAG {failing} WARN")
                        }))
                        .variant(if failing == 0 {
                            CreoPillVariant::Success
                        } else {
                            CreoPillVariant::Warning
                        })
                        .size(CreoPillSize::S),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .p(logical_px(8.0))
                    .rounded(logical_px(tokens::RADIUS_S))
                    .bg(to_rgba(preview.surface_surface))
                    .border_1()
                    .border_color(to_rgba(preview.surface_border_subtle))
                    .flex()
                    .flex_col()
                    .gap(logical_px(6.0))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap(logical_px(4.0))
                            .child(
                                div()
                                    .text_size(logical_px(11.0))
                                    .text_color(to_rgba(preview.text_secondary))
                                    .child("Surface / 3 Accents"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(logical_px(4.0))
                                    .child(
                                        div()
                                            .px(logical_px(7.0))
                                            .py(logical_px(2.0))
                                            .rounded(logical_px(tokens::RADIUS_S))
                                            .bg(to_rgba(preview.brand_primary))
                                            .text_size(logical_px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(to_rgba(preview.text_inverse))
                                            .child("Primary"),
                                    )
                                    .child(
                                        div()
                                            .px(logical_px(7.0))
                                            .py(logical_px(2.0))
                                            .rounded(logical_px(tokens::RADIUS_S))
                                            .bg(to_rgba(preview.brand_secondary))
                                            .text_size(logical_px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(to_rgba(preview.text_inverse))
                                            .child("Secondary"),
                                    )
                                    .child(
                                        div()
                                            .px(logical_px(7.0))
                                            .py(logical_px(2.0))
                                            .rounded(logical_px(tokens::RADIUS_S))
                                            .bg(to_rgba(preview.brand_tertiary))
                                            .text_size(logical_px(10.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(to_rgba(preview.text_inverse))
                                            .child("Tertiary"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(4.0))
                            .child(
                                div()
                                    .px(logical_px(6.0))
                                    .py(logical_px(1.5))
                                    .rounded(logical_px(tokens::RADIUS_FULL))
                                    .bg(to_rgba(preview.semantic_success_subtle))
                                    .text_size(logical_px(10.5))
                                    .text_color(to_rgba(preview.semantic_success_text))
                                    .child("Success"),
                            )
                            .child(
                                div()
                                    .px(logical_px(6.0))
                                    .py(logical_px(1.5))
                                    .rounded(logical_px(tokens::RADIUS_FULL))
                                    .bg(to_rgba(preview.semantic_warning_subtle))
                                    .text_size(logical_px(10.5))
                                    .text_color(to_rgba(preview.semantic_warning_text))
                                    .child("Warning"),
                            )
                            .child(
                                div()
                                    .px(logical_px(6.0))
                                    .py(logical_px(1.5))
                                    .rounded(logical_px(tokens::RADIUS_FULL))
                                    .bg(to_rgba(preview.semantic_error_subtle))
                                    .text_size(logical_px(10.5))
                                    .text_color(to_rgba(preview.semantic_error_text))
                                    .child("Error"),
                            )
                            .child(
                                div()
                                    .px(logical_px(6.0))
                                    .py(logical_px(1.5))
                                    .rounded(logical_px(tokens::RADIUS_FULL))
                                    .bg(to_rgba(preview.semantic_info_subtle))
                                    .text_size(logical_px(10.5))
                                    .text_color(to_rgba(preview.semantic_info_text))
                                    .child("Info"),
                            ),
                    ),
            )
            .child(wcag_strip);

        list_items.push(preview_card.into_any_element());

        // Tuning Factors (ROTO Knobs 6 & 7)
        let cue_factor = if roto_connected {
            CreoSliderHardwareCue::Motorized {
                centre_indent: true,
            }
        } else {
            CreoSliderHardwareCue::None
        };
        let weak_cf = cx.weak_entity();
        let weak_cf_rst = cx.weak_entity();
        let cf_val = self.theme_designer.spec.contrast;
        list_items.push(
            CreoSlider::new(
                "td-tune-contrast",
                "Contrast",
                cf_val,
                SliderSpec::new(0.75, 1.25).step(0.02).unit("x"),
            )
            .initial_value(Some(1.0))
            .compact_strip(true)
            .knob_badge(CreoKnobBadge::new(6, true))
            .ground_key("CNTRST")
            .hardware_cue(cue_factor)
            .modified((cf_val - 1.0).abs() > 1e-6)
            .on_change(move |next, _win, cx| {
                let _ = weak_cf.update(cx, |this, cx| {
                    this.theme_designer.spec.contrast = next.clamp(0.75, 1.25);
                    this.sync_theme_live_preview(cx);
                    cx.notify();
                });
            })
            .on_reset(move |_win, cx| {
                let _ = weak_cf_rst.update(cx, |this, cx| {
                    this.theme_designer.spec.contrast = 1.0;
                    this.sync_theme_live_preview(cx);
                    cx.notify();
                });
            })
            .into_any_element(),
        );

        let weak_df = cx.weak_entity();
        let weak_df_rst = cx.weak_entity();
        let df_val = self.theme_designer.spec.surface_depth;
        list_items.push(
            CreoSlider::new(
                "td-tune-depth",
                "Surface Depth",
                df_val,
                SliderSpec::new(0.75, 1.25).step(0.02).unit("x"),
            )
            .initial_value(Some(1.0))
            .compact_strip(true)
            .knob_badge(CreoKnobBadge::new(7, true))
            .ground_key("DEPTH")
            .hardware_cue(cue_factor)
            .modified((df_val - 1.0).abs() > 1e-6)
            .on_change(move |next, _win, cx| {
                let _ = weak_df.update(cx, |this, cx| {
                    this.theme_designer.spec.surface_depth = next.clamp(0.75, 1.25);
                    this.sync_theme_live_preview(cx);
                    cx.notify();
                });
            })
            .on_reset(move |_win, cx| {
                let _ = weak_df_rst.update(cx, |this, cx| {
                    this.theme_designer.spec.surface_depth = 1.0;
                    this.sync_theme_live_preview(cx);
                    cx.notify();
                });
            })
            .into_any_element(),
        );

        // 52-Slot Individual Overrides
        let mut slot_header = div()
            .w_full()
            .pt(logical_px(10.0))
            .pb(logical_px(4.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(logical_px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(to_rgba(theme.text_tertiary))
                    .child(SharedString::from(if override_count > 0 {
                        format!("SLOTS (52) · OVERRIDES ({override_count})")
                    } else {
                        "SLOTS (52) · 個別微調整".to_string()
                    })),
            );
        if override_count > 0 {
            slot_header = slot_header.child(
                CreoButton::new("td-clear-overrides", "上書き全解除")
                    .variant(CreoButtonVariant::Ghost)
                    .size(CreoButtonSize::S)
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.theme_designer.current_overrides_mut().clear_all();
                        this.sync_theme_live_preview(cx);
                        cx.notify();
                    })),
            );
        }
        list_items.push(slot_header.into_any_element());

        let mut cat_strip = div()
            .w_full()
            .pb(logical_px(4.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(logical_px(4.0));
        for cat in ThemeSlotCategory::ALL {
            let is_cur = cat == active_cat;
            cat_strip = cat_strip.child(
                CreoButton::new(
                    SharedString::from(format!("td-cat-{}", cat.json_group())),
                    cat.label(),
                )
                .variant(if is_cur {
                    CreoButtonVariant::Secondary
                } else {
                    CreoButtonVariant::Ghost
                })
                .size(CreoButtonSize::S)
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.theme_designer.active_category = cat;
                    cx.notify();
                })),
            );
        }
        list_items.push(cat_strip.into_any_element());

        for slot in ThemeSlot::ALL
            .into_iter()
            .filter(|s| s.category() == active_cat)
        {
            let col = derived.slot(slot);
            let rgb = col.to_rgb();
            let is_overridden = self.theme_designer.current_overrides().contains(slot);
            let is_selected = selected_slot == Some(slot);
            let hover_bg = to_rgba(theme.surface_bg_subtle);

            let row = div()
                .id(SharedString::from(format!("td-slot-{}", slot.css_var())))
                .role(Role::Button)
                .cursor_pointer()
                .w_full()
                .px(logical_px(8.0))
                .py(logical_px(5.0))
                .rounded(logical_px(tokens::RADIUS_S))
                .bg(if is_selected {
                    to_rgba(theme.surface_bg_subtle)
                } else {
                    to_rgba(theme.surface_bg_base).alpha(0.0)
                })
                .hover(move |s| s.bg(hover_bg))
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(logical_px(8.0))
                        .min_w_0()
                        .child(
                            div()
                                .w(logical_px(16.0))
                                .h(logical_px(16.0))
                                .rounded(logical_px(4.0))
                                .bg(to_rgba(rgb))
                                .border_1()
                                .border_color(to_rgba(theme.surface_border)),
                        )
                        .child(
                            div()
                                .text_size(logical_px(12.0))
                                .font_weight(if is_overridden {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(if is_overridden {
                                    readable_brand_text(&theme, theme.surface_bg_base)
                                } else {
                                    to_rgba(theme.text_primary)
                                })
                                .child(SharedString::from(slot.json_key())),
                        ),
                )
                .child(
                    div()
                        .text_size(logical_px(10.5))
                        .text_color(to_rgba(theme.text_tertiary))
                        .child(SharedString::from(compact_oklch_label(col))),
                )
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.theme_designer.selected_slot =
                        if this.theme_designer.selected_slot == Some(slot) {
                            None
                        } else {
                            Some(slot)
                        };
                    cx.notify();
                }));

            list_items.push(row.into_any_element());

            if is_selected {
                let mut editor_box = div()
                    .w_full()
                    .px(logical_px(10.0))
                    .py(logical_px(6.0))
                    .rounded(logical_px(tokens::RADIUS_S))
                    .bg(to_rgba(theme.surface_bg_subtle))
                    .border_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .flex()
                    .flex_col()
                    .gap(logical_px(4.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(logical_px(10.5))
                                    .text_color(to_rgba(theme.text_secondary))
                                    .child(SharedString::from(format!(
                                        "{} · {}",
                                        slot.css_var(),
                                        col.to_hex()
                                    ))),
                            )
                            .when(is_overridden, |el| {
                                el.child(
                                    CreoButton::new(
                                        SharedString::from(format!(
                                            "td-slot-rst-{}",
                                            slot.css_var()
                                        )),
                                        "導出値に戻す",
                                    )
                                    .variant(CreoButtonVariant::Ghost)
                                    .size(CreoButtonSize::S)
                                    .on_click(cx.listener(
                                        move |this, _ev, _win, cx| {
                                            this.theme_designer.current_overrides_mut().clear(slot);
                                            this.sync_theme_live_preview(cx);
                                            cx.notify();
                                        },
                                    )),
                                )
                            }),
                    );

                let channels: [(u8, &'static str, f64, f64, f64, f64); 3] = [
                    (0, "Lightness (L)", col.l, 0.0, 1.0, 0.01),
                    (1, "Chroma (C)", col.c, 0.0, 0.30, 0.005),
                    (2, "Hue (H)", col.h, 0.0, 359.0, 1.0),
                ];
                for (ch, label, val, min, max, step) in channels {
                    let weak_ch = cx.weak_entity();
                    let ch_grad = match ch {
                        0 => CreoSliderTrackGradient::oklch_lightness(col.c, col.h),
                        1 => CreoSliderTrackGradient::oklch_chroma(col.l, col.h, max),
                        2 => CreoSliderTrackGradient::oklch_hue(col.l, col.c.max(0.08)),
                        _ => CreoSliderTrackGradient::Taper,
                    };
                    editor_box = editor_box.child(
                        CreoSlider::new(
                            SharedString::from(format!("td-ov-{}-{ch}", slot.css_var())),
                            label,
                            val,
                            SliderSpec::new(min, max).step(step),
                        )
                        .compact_strip(true)
                        .track_gradient(ch_grad)
                        .on_change(move |next, _win, cx| {
                            let _ = weak_ch.update(cx, |this, cx| {
                                this.theme_designer.set_slot_channel(slot, ch, *next);
                                this.sync_theme_live_preview(cx);
                                cx.notify();
                            });
                        }),
                    );
                }
                if slot.has_alpha() {
                    let weak_a = cx.weak_entity();
                    editor_box = editor_box.child(
                        CreoSlider::new(
                            SharedString::from(format!("td-ov-{}-a", slot.css_var())),
                            "Alpha (A)",
                            col.a,
                            SliderSpec::new(0.0, 1.0).step(0.02),
                        )
                        .compact_strip(true)
                        .on_change(move |next, _win, cx| {
                            let _ = weak_a.update(cx, |this, cx| {
                                this.theme_designer.set_slot_channel(slot, 3, *next);
                                this.sync_theme_live_preview(cx);
                                cx.notify();
                            });
                        }),
                    );
                }

                list_items.push(editor_box.into_any_element());
            }
        }

        CreoScrollList::new("theme-designer-scroll")
            .track_scroll(&self.theme_scroll)
            .padding(SurfacePadding::S)
            .gap(CreoListGap::Xs)
            .children(list_items)
            .into_any_element()
    }

    fn render_theme_designer_dock(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let base_slug = self.theme_designer.family_base_slug();
        let notice = self.theme_designer.status_notice.clone();

        let mut dock = div()
            .id("theme-designer-dock")
            .w_full()
            .px(logical_px(10.0))
            .py(logical_px(8.0))
            .bg(to_rgba(theme.surface_surface))
            .border_t_1()
            .border_color(to_rgba(theme.surface_border))
            .flex()
            .flex_col()
            .gap(logical_px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(logical_px(6.0))
                    .child(div().flex_1().min_w_0().child(self.theme_id_input.clone()))
                    .child(
                        div()
                            .max_w(logical_px(150.0))
                            .truncate()
                            .text_size(logical_px(10.5))
                            .text_color(to_rgba(theme.text_tertiary))
                            .child(SharedString::from(format!(
                                "protocol/themes/{base_slug}.kdl"
                            ))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(logical_px(6.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(6.0))
                            .child(
                                CreoButton::new(
                                    "td-save-kdl",
                                    if self.theme_build_in_flight {
                                        "ビルド中…"
                                    } else {
                                        "KDL 保存 & Build"
                                    },
                                )
                                .variant(CreoButtonVariant::Primary)
                                .size(CreoButtonSize::S)
                                .disabled(self.theme_build_in_flight)
                                .on_click(cx.listener(
                                    |this, _ev, _win, cx| {
                                        this.save_protocol_kdl_and_build(cx);
                                    },
                                )),
                            )
                            .child(
                                CreoButton::new("td-copy-kdl", "KDL コピー")
                                    .variant(CreoButtonVariant::Secondary)
                                    .size(CreoButtonSize::S)
                                    .on_click(cx.listener(|this, _ev, _win, cx| {
                                        let slug = this.theme_designer.family_base_slug();
                                        let kdl = this.theme_designer.spec.to_kdl_string();
                                        cx.write_to_clipboard(ClipboardItem::new_string(kdl));
                                        this.theme_designer.status_notice =
                                            Some((true, format!("✓ {slug}.kdl をコピーしました")));
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        CreoButton::new("td-reset-live", "適用リセット")
                            .variant(CreoButtonVariant::Ghost)
                            .size(CreoButtonSize::S)
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.clear_theme_live_preview(cx);
                                cx.notify();
                            })),
                    ),
            );

        if let Some((ok, msg)) = notice {
            dock = dock.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(logical_px(6.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(logical_px(10.5))
                            .text_color(if ok {
                                to_rgba(theme.text_secondary)
                            } else {
                                to_rgba(theme.semantic_error_text)
                            })
                            .child(SharedString::from(msg)),
                    )
                    .child(
                        CreoTitlebarButton::new("td-dismiss-notice", CreoIconName::Close)
                            .aria_label("通知を閉じる")
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.theme_designer.status_notice = None;
                                cx.notify();
                            })),
                    ),
            );
        }

        dock.into_any_element()
    }

    pub(crate) fn render_mini_float_hud_content(
        &mut self,
        window: &Window,
        on_restore: Arc<dyn Fn(&mut Window, &mut App) + 'static>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme_for_window(window);
        let active_surface = self.current_surface();
        let theme_active = self.theme_designer.active;

        let (app_label, is_live, scope_label, change_count, bank_idx, bank_count, surf_opt) =
            if let Some(raw_surf) = active_surface {
                let surf_id = raw_surf.surface.clone();
                let changes = collect_review_changes(&raw_surf).len();
                let proj = self.decks.project_surface(&raw_surf);
                self.active_deck_error = proj.source.error;
                let (scope, b_idx, b_cnt) = {
                    let st = self.tabs_core.state_mut(&surf_id);
                    let slots = st.knob_slots(
                        &proj.snapshot,
                        proj.global_bank_slots.as_deref(),
                        &proj.node_bank_slots,
                    );
                    let b_cnt = st.bank.bank_count(slots.len());
                    let b_idx = st.bank.clamped_bank_index(slots.len());
                    let sc = if theme_active {
                        "Theme".to_string()
                    } else if st.bank.tab == InspectorTab::Global {
                        "Global".to_string()
                    } else {
                        proj.snapshot
                            .selection
                            .as_ref()
                            .map(|s| s.target_id.clone())
                            .unwrap_or_else(|| "部品".to_string())
                    };
                    (sc, b_idx, b_cnt)
                };
                (
                    raw_surf.app.clone(),
                    raw_surf.mode == EditorMode::On
                        || self.external_lease_follow.is_lease_driven_live(),
                    scope,
                    changes,
                    b_idx,
                    b_cnt,
                    Some(raw_surf),
                )
            } else {
                let waiting_live = (theme_active && self.theme_designer.live_preview)
                    || self.standby_live
                    || self.external_lease_follow.is_lease_driven_live();
                (
                    if theme_active {
                        "ThemeDesigner".to_string()
                    } else {
                        "待機中".to_string()
                    },
                    waiting_live,
                    if theme_active {
                        self.theme_designer.mode.label().to_string()
                    } else if waiting_live {
                        "Live".to_string()
                    } else {
                        "Standby".to_string()
                    },
                    0,
                    0,
                    0,
                    None,
                )
            };

        // Row 1 (34px): Draggable Mini HUD header
        let dot_state = if surf_opt.is_some() || theme_active {
            if is_live {
                PresenceState::Online
            } else {
                PresenceState::Grace
            }
        } else {
            PresenceState::Offline
        };

        let mut header_left = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(logical_px(6.0))
            .child(PresenceDot::new("mini-hud-dot", dot_state))
            .child(
                div()
                    .max_w(logical_px(110.0))
                    .truncate()
                    .text_size(logical_px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(to_rgba(theme.text_primary))
                    .child(SharedString::from(app_label)),
            );

        if let Some(surf) = &surf_opt {
            let surf_for_mode = surf.surface.clone();
            let next_live = !is_live;
            header_left = header_left.child(
                div()
                    .id("mini-hud-live-toggle")
                    .role(Role::Button)
                    .cursor_pointer()
                    .flex_shrink_0()
                    .px(logical_px(6.0))
                    .py(logical_px(1.0))
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .bg(if is_live {
                        to_rgba(theme.brand_primary_subtle)
                    } else {
                        to_rgba(theme.surface_bg_subtle)
                    })
                    .text_size(logical_px(10.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if is_live {
                        readable_brand_text(&theme, theme.brand_primary_subtle)
                    } else {
                        to_rgba(theme.text_tertiary)
                    })
                    .child(if is_live { "Live" } else { "Standby" })
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _ev, win, cx| {
                        this.set_surface_live_mode(&surf_for_mode, next_live, Some(win), cx);
                    })),
            );
        }

        header_left = header_left.child(
            div()
                .max_w(logical_px(82.0))
                .truncate()
                .text_size(logical_px(10.5))
                .text_color(to_rgba(theme.text_tertiary))
                .child(SharedString::from(scope_label)),
        );

        let row1 = div()
            .id("mini-hud-header")
            .window_control_area(WindowControlArea::Drag)
            .w_full()
            .h(logical_px(34.0))
            .px(logical_px(10.0))
            .bg(to_rgba(theme.surface_surface))
            .border_b_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(6.0))
            .child(header_left)
            .child({
                let restore_cb = Arc::clone(&on_restore);
                CreoTitlebarButton::new("mini-hud-expand", CreoIconName::ExternalLink)
                    .aria_label("通常サイズへ戻す")
                    .on_click(move |_ev, win, cx| {
                        restore_cb(win, cx);
                    })
            });

        // Row 2 (34px): Live knob readout / Theme status + badge
        let (readout_text, badge_pill) = if theme_active {
            let derived = self.theme_designer.derive_current();
            let failing = derived.failing_check_count();
            let text = if let Some((_, msg)) = &self.theme_designer.status_notice {
                msg.clone()
            } else if let Some((lbl, val)) = &self.last_live_readout {
                format!("{lbl} · {val}")
            } else {
                format!("Theme · {}", self.theme_designer.current_theme_slug())
            };
            let pill = CreoPill::new(SharedString::from(if failing == 0 {
                "WCAG PASS".to_string()
            } else {
                format!("WCAG {failing}")
            }))
            .variant(if failing == 0 {
                CreoPillVariant::Success
            } else {
                CreoPillVariant::Warning
            })
            .size(CreoPillSize::S);
            (text, Some(pill))
        } else {
            let text = if let Some((lbl, val)) = &self.last_live_readout {
                format!("{lbl} · {val}")
            } else if bank_count > 0 {
                format!("ROTO Bank {}/{bank_count}", bank_idx + 1)
            } else if surf_opt.is_some() {
                "ノブまたはスライダーで調整".to_string()
            } else {
                "対象プロセス待機中…".to_string()
            };
            let pill = (change_count > 0).then(|| {
                CreoPill::new(SharedString::from(format!("変更 {change_count}")))
                    .variant(CreoPillVariant::Brand)
                    .size(CreoPillSize::S)
            });
            (text, pill)
        };

        let mut row2 = div()
            .w_full()
            .h(logical_px(34.0))
            .px(logical_px(10.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(6.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(logical_px(11.5))
                    .font(cx.resolve_creo_mono_font())
                    .text_color(to_rgba(theme.text_secondary))
                    .child(SharedString::from(readout_text)),
            );
        if let Some(p) = badge_pill {
            row2 = row2.child(div().flex_shrink_0().child(p));
        }

        // Row 3 (44px): Curated quick action strip
        let mut row3 = div()
            .w_full()
            .flex_1()
            .px(logical_px(10.0))
            .pb(logical_px(6.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(6.0));

        if theme_active {
            let weak_live = cx.weak_entity();
            let live_on = self.theme_designer.live_preview;
            let mode_lbl = self.theme_designer.mode.label();
            row3 = row3
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(logical_px(6.0))
                        .child(
                            CreoButton::new("mini-hud-theme-mode", mode_lbl)
                                .variant(CreoButtonVariant::Secondary)
                                .size(CreoButtonSize::S)
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    this.theme_designer.toggle_mode();
                                    this.sync_theme_live_preview(cx);
                                    cx.notify();
                                })),
                        )
                        .child(
                            CreoSwitch::new("mini-hud-theme-live", live_on)
                                .label("Live")
                                .size(CreoSwitchSize::S)
                                .on_change(move |next, _win, cx| {
                                    let _ = weak_live.update(cx, |this, cx| {
                                        this.theme_designer.live_preview = *next;
                                        this.sync_theme_live_preview(cx);
                                        cx.notify();
                                    });
                                }),
                        ),
                )
                .child(
                    CreoButton::new(
                        "mini-hud-save-kdl",
                        if self.theme_build_in_flight {
                            "ビルド中…"
                        } else {
                            "KDL 保存"
                        },
                    )
                    .variant(CreoButtonVariant::Primary)
                    .size(CreoButtonSize::S)
                    .disabled(self.theme_build_in_flight)
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.save_protocol_kdl_and_build(cx);
                    })),
                );
        } else if let Some(surf) = surf_opt {
            let surf_pick = surf.surface.clone();
            let surf_send = surf.surface.clone();
            let picking_now = surf.picking;
            let tx_pick = self.hub.cmd_tx.clone();
            let standalone = matches!(
                self.hub_snap.mode,
                HubConnectionMode::StandaloneServer { .. }
            );

            let mut left_actions = div().flex().items_center().gap(logical_px(4.0)).child(
                CreoButton::new("mini-hud-pick", "Pick")
                    .variant(if picking_now {
                        CreoButtonVariant::Primary
                    } else {
                        CreoButtonVariant::Secondary
                    })
                    .size(CreoButtonSize::S)
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        let st = this.tabs_core.state_mut(&surf_pick);
                        st.pick_cancelled_locally = picking_now;
                        let _ = tx_pick.send(ControllerInbound::SurfaceCmd {
                            surface: surf_pick.clone(),
                            cmd: SurfaceInbound::Pick {
                                active: !picking_now,
                            },
                        });
                        cx.notify();
                    })),
            );

            if bank_count > 1 {
                left_actions = left_actions
                    .child(
                        CreoTitlebarButton::new("mini-hud-bank-prev", CreoIconName::ChevronLeft)
                            .aria_label("前のバンク")
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.dispatch_action(InspectorAction::StepBank(-1), cx);
                            })),
                    )
                    .child(
                        div()
                            .font(cx.resolve_creo_mono_font())
                            .text_size(logical_px(10.5))
                            .text_color(to_rgba(theme.text_tertiary))
                            .child(SharedString::from(format!("{}/{bank_count}", bank_idx + 1))),
                    )
                    .child(
                        CreoTitlebarButton::new("mini-hud-bank-next", CreoIconName::ChevronRight)
                            .aria_label("次のバンク")
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.dispatch_action(InspectorAction::StepBank(1), cx);
                            })),
                    );
            }

            let send_btn =
                CreoButton::new("mini-hud-send", if standalone { "コピー" } else { "送信" })
                    .variant(if change_count > 0 {
                        CreoButtonVariant::Primary
                    } else {
                        CreoButtonVariant::Ghost
                    })
                    .size(CreoButtonSize::S)
                    .disabled(change_count == 0)
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        if standalone {
                            if let Some(s) = this
                                .hub_snap
                                .surfaces
                                .iter()
                                .find(|x| x.surface == surf_send)
                            {
                                let changes = collect_review_changes(s);
                                let md = format_review_markdown(
                                    &s.app,
                                    &s.surface,
                                    "",
                                    s.selection.as_ref(),
                                    &changes,
                                );
                                cx.write_to_clipboard(ClipboardItem::new_string(md));
                                this.last_live_readout =
                                    Some(("Review".into(), "Markdown コピー済み".into()));
                                cx.notify();
                            }
                        } else {
                            let _ = this.dispatch_review_headless(&surf_send, cx);
                        }
                    }));

            row3 = row3.child(left_actions).child(send_btn);
        } else {
            row3 = row3
                .child(
                    CreoButton::new("mini-hud-open-theme", "ThemeDesigner")
                        .variant(CreoButtonVariant::Secondary)
                        .size(CreoButtonSize::S)
                        .on_click(cx.listener(|this, _ev, _win, cx| {
                            this.theme_designer.active = true;
                            this.sync_theme_live_preview(cx);
                            cx.notify();
                        })),
                )
                .child({
                    let restore_cb = Arc::clone(&on_restore);
                    CreoButton::new("mini-hud-restore-standby", "通常表示へ")
                        .variant(CreoButtonVariant::Ghost)
                        .size(CreoButtonSize::S)
                        .on_click(move |_ev, win, cx| {
                            restore_cb(win, cx);
                        })
                });
        }

        div()
            .id("creo-inspector-mini-float-hud")
            .size_full()
            .bg(to_rgba(theme.surface_bg_base))
            .flex()
            .flex_col()
            .child(row1)
            .child(row2)
            .child(row3)
            .into_any_element()
    }
}

#[cfg(feature = "midi-io")]
impl Drop for InspectorPane {
    fn drop(&mut self) {
        if let Some(gear) = self.gear.take() {
            let _ = gear.cmd_tx.send(GearUiCommand::Shutdown);
        }
    }
}

impl Render for InspectorPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "midi-io")]
        if self.pending_auto_hardware_enable {
            self.pending_auto_hardware_enable = false;
            if self.gear.is_none()
                && self.is_live_sync_active()
                && let Some(cb) = self.on_toggle_hardware.clone()
            {
                window.defer(cx, move |w, cx| {
                    cb(true, w, cx);
                });
            }
        }
        let theme = cx.creo_theme_for_window(window);
        let reduced_motion = cx.creo_reduced_motion();
        let any_gear_held = self.any_gear_held();
        let active_id = self.active_surface_id();
        let active_raw_surface = self.current_surface();
        let projected_active: Option<ProjectedSurface> = active_raw_surface
            .as_ref()
            .map(|raw| self.decks.project_surface(raw));
        self.active_deck_error = projected_active
            .as_ref()
            .and_then(|p| p.source.error.clone());

        let tab_descriptors =
            build_surface_tab_descriptors(&self.hub_snap.surfaces, active_id.as_deref());

        if !can_open_target_picker(tab_descriptors.len(), self.external_targets.len()) {
            self.surface_picker_open = false;
        }

        let alert_banner: Option<(CreoPillVariant, String)> =
            if let HubConnectionMode::Disconnected { reason } = &self.hub_snap.mode {
                Some((CreoPillVariant::Warning, reason.clone()))
            } else {
                self.any_luau_error()
                    .map(|luau_err| (CreoPillVariant::Error, format!("Luau Error: {luau_err}")))
            };

        let mut up_stack = div().w_full().flex().flex_col();
        if self.show_embedded_header {
            up_stack =
                up_stack.child(self.render_embedded_header_bar(&tab_descriptors, window, cx));
        }
        if let Some((variant, msg)) = alert_banner {
            up_stack = up_stack.child(
                div()
                    .w_full()
                    .px(logical_px(10.0))
                    .py(logical_px(4.0))
                    .bg(to_rgba(theme.surface_bg_subtle))
                    .border_b_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .flex()
                    .items_center()
                    .overflow_hidden()
                    .child(
                        CreoPill::new(SharedString::from(msg))
                            .variant(variant)
                            .size(CreoPillSize::S),
                    ),
            );
        }
        if self.surface_picker_open
            && can_open_target_picker(tab_descriptors.len(), self.external_targets.len())
        {
            up_stack =
                up_stack.child(self.render_target_picker_dropdown(&tab_descriptors, window, cx));
        }

        // ──────────────────────────────────────────────────────────────────────
        // 2. EMPTY WAITING STATE (When 0 target processes are connected)
        // ──────────────────────────────────────────────────────────────────────
        let (Some(raw_surf), Some(proj)) = (active_raw_surface, projected_active) else {
            if self.show_inspect_rack {
                let link_state = self.inspect_rack_link_state();
                let mut waiting_rack = InspectRack::new(
                    "inspect-rack-waiting",
                    self.inspect_rack_variant,
                    std::iter::empty(),
                )
                .columns(self.inspect_rack_columns)
                .role_label(self.inspect_rack_role_label.clone())
                .link_state(link_state)
                .folded(self.inspect_rack_folded)
                .settings_open(self.latent_drawer_open)
                .live_toggle(
                    self.is_live_sync_active(),
                    cx.listener(|this, next_live: &bool, win, cx| {
                        this.set_standby_live_mode(*next_live, Some(win), cx);
                    }),
                )
                .on_toggle_fold(cx.listener(|this, folded: &bool, _win, cx| {
                    this.set_inspect_rack_folded(*folded, cx);
                }))
                .on_toggle_settings(cx.listener(|this, open: &bool, _win, cx| {
                    this.set_rack_settings_open(*open, cx);
                }))
                .on_switch_variant(cx.listener(
                    |this, next_var: &InspectRackVariant, _win, cx| {
                        this.set_inspect_rack_variant(*next_var, cx);
                    },
                ));
                if self.latent_drawer_open {
                    let panel = self.render_rack_settings_panel(window, cx);
                    waiting_rack = waiting_rack.settings_panel(panel);
                }
                #[cfg_attr(not(feature = "midi-io"), allow(unused_mut))]
                let mut waiting_bay = div()
                    .w_full()
                    .px(logical_px(8.0))
                    .py(logical_px(6.0))
                    .bg(to_rgba(theme.surface_bg_subtle).alpha(0.32))
                    .border_b_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .flex()
                    .flex_col()
                    .gap(logical_px(5.0))
                    .child(
                        CreoRack::new("creo-rack-bay-waiting")
                            .orientation(RackOrientation::Vertical)
                            .unit(waiting_rack),
                    );
                #[cfg(feature = "midi-io")]
                if let Some(hw_face) = self.gear_snap.roto_hardware_face
                    && let Some(warn_msg) = hw_face.warning_message()
                {
                    waiting_bay = waiting_bay.child(
                        div()
                            .w_full()
                            .px(logical_px(8.0))
                            .py(logical_px(5.0))
                            .rounded(logical_px(tokens::RADIUS_XS))
                            .bg(to_rgba(theme.semantic_warning).alpha(0.14))
                            .border_1()
                            .border_color(to_rgba(theme.semantic_warning).alpha(0.55))
                            .text_size(logical_px(10.5))
                            .text_color(to_rgba(theme.semantic_warning))
                            .child(SharedString::from(warn_msg)),
                    );
                }
                up_stack = up_stack.child(waiting_bay);
            } else if self.latent_drawer_open {
                up_stack = up_stack.child(
                    div()
                        .w_full()
                        .bg(to_rgba(theme.surface_bg_subtle))
                        .border_b_1()
                        .border_color(to_rgba(theme.surface_border_subtle))
                        .child(self.render_rack_settings_panel(window, cx)),
                );
            }
            if self.theme_designer.active {
                let standby_tabs = div()
                    .id("standby-theme-tabs")
                    .w_full()
                    .h(logical_px(30.0))
                    .px(logical_px(10.0))
                    .bg(to_rgba(theme.surface_bg_subtle).alpha(0.35))
                    .border_b_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .flex()
                    .items_center()
                    .gap(logical_px(4.0))
                    .child(
                        div()
                            .id("standby-tab-wait")
                            .role(Role::Button)
                            .cursor_pointer()
                            .px(logical_px(9.0))
                            .py(logical_px(2.0))
                            .rounded(logical_px(tokens::RADIUS_S))
                            .text_size(logical_px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(to_rgba(theme.text_secondary))
                            .hover(|s| s.bg(to_rgba(theme.surface_bg_emphasis)))
                            .child("待機中")
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.set_theme_designer_active(false);
                                #[cfg(feature = "midi-io")]
                                this.push_hardware_projection();
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .id("standby-tab-theme")
                            .px(logical_px(9.0))
                            .py(logical_px(2.0))
                            .rounded(logical_px(tokens::RADIUS_S))
                            .border_1()
                            .border_color(to_rgba(theme.surface_border_subtle))
                            .bg(to_rgba(theme.surface_surface))
                            .text_size(logical_px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(readable_brand_text(&theme, theme.surface_surface))
                            .child("Theme"),
                    );
                up_stack = up_stack.child(standby_tabs);
                let center = self.render_theme_designer_center(window, cx);
                let dock = self.render_theme_designer_dock(window, cx);
                return CreoEdgeShell::new()
                    .id("creo-inspector-pane-shell")
                    .up_edge(up_stack)
                    .center(center)
                    .down_edge(dock);
            }

            let empty_center = div()
                .size_full()
                .px(logical_px(tokens::SPACING_L))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(logical_px(tokens::SPACING_S))
                .child(
                    CreoIcon::new(CreoIconName::PlugsConnected)
                        .size(CreoIconSize::Xl)
                        .color(to_rgba(theme.text_tertiary)),
                )
                .child(
                    div()
                        .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(to_rgba(theme.text_secondary))
                        .child("接続中の対象プロセスを待機しています"),
                )
                .child(
                    div()
                        .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                        .text_color(to_rgba(theme.text_tertiary))
                        .child("VP または DEV アプリで Editor Mode を開くと上部に並列タブとして追加されます"),
                )
                .child(
                    div().pt(logical_px(8.0)).child(
                        CreoButton::new("open-theme-designer-standby", "ThemeDesigner を開く")
                            .variant(CreoButtonVariant::Secondary)
                            .size(CreoButtonSize::S)
                            .on_click(cx.listener(|this, _ev, _win, cx| {
                                this.theme_designer.active = true;
                                this.sync_theme_live_preview(cx);
                                cx.notify();
                            })),
                    ),
                );

            return CreoEdgeShell::new()
                .id("creo-inspector-pane-shell")
                .up_edge(up_stack)
                .center(empty_center);
        };

        // ──────────────────────────────────────────────────────────────────────
        // 3. ACTIVE PROCESS TAB: Context Strip + Flat Parameter List + Conditional Send Dock
        // ──────────────────────────────────────────────────────────────────────
        let surf = proj.snapshot;
        let surf_id = surf.surface.clone();
        let _ = self.ensure_surface_ui(&surf_id, cx);
        let scroll_handle = self
            .tabs_ui
            .get(&surf_id)
            .expect("surface ui")
            .scroll
            .clone();
        let search_input = self
            .tabs_ui
            .get(&surf_id)
            .expect("surface ui")
            .search_input
            .clone();
        let review_note_input = self
            .tabs_ui
            .get(&surf_id)
            .expect("surface ui")
            .review_note_input
            .clone();

        let change_count = collect_review_changes(&raw_surf).len();
        if change_count == 0 {
            self.tabs_core.state_mut(&surf_id).modified_only = false;
        }

        let motorized = self.active_motor_mode() == MotorMode::Motorized;
        let rack_motorized = match self.inspect_rack_variant {
            InspectRackVariant::Lpd8 => false,
            InspectRackVariant::Roto => motorized,
        };
        let (
            current_scope,
            modified_only,
            search_open,
            bank_count,
            bank_idx,
            badge_by_id,
            cue_by_id,
            ground_key_by_id,
            slot_by_field_id,
            pad_touch_active_snap,
            mut inspect_rack_slots,
            visible_fields,
            collapsed_groups,
            local_banner,
        ) = {
            let tab_state = self.tabs_core.state_mut(&surf_id);
            tab_state.sync_remote_selection(
                surf.selection.as_ref().map(|s| s.target_id.as_str()),
                surf.picking,
            );
            let slots = tab_state.knob_slots(
                &surf,
                proj.global_bank_slots.as_deref(),
                &proj.node_bank_slots,
            );
            let slice = tab_state.bank.active_bank_slots(&slots);
            tab_state.bank.sync_bank_option_slots(&slice, &surf);
            let b_count = tab_state.bank.bank_count(slots.len());
            let b_idx = tab_state.bank.clamped_bank_index(slots.len());
            let (rack_slots, _, _) = build_inspect_rack_slots_with_touch(
                &slice,
                &surf,
                &tab_state.bank.pickup,
                &tab_state.bank.pad_touch,
                &tab_state.bank.pad_touch_active,
                any_gear_held,
                rack_motorized,
            );

            // Canonical ROTO LCD / Ground UI key map derived from the exact same `slots` slice as `build_roto_seat_specs_from_slots`.
            let ground_keys = build_ground_key_map_from_slots(&slots, &surf.fields);

            let mut slot_map: HashMap<String, usize> = HashMap::new();
            for (slot_i, field_opt) in slice.iter().take(BANK_SIZE).enumerate() {
                if let Some(f) = field_opt {
                    slot_map.insert(f.id.clone(), slot_i);
                }
            }

            let mut badges: HashMap<String, CreoKnobBadge> = HashMap::new();
            let mut cues: HashMap<String, CreoSliderHardwareCue> = HashMap::new();
            if any_gear_held {
                for (slot_i, field_opt) in slice.iter().enumerate() {
                    let Some(f) = field_opt else {
                        continue;
                    };
                    let pickup_slot = &tab_state.bank.pickup[slot_i];
                    let needs_pickup = f.field_type == "number"
                        && f.resolved_shape().needs_pickup_when_non_motorized();
                    let armed = motorized || !needs_pickup || pickup_slot.armed;
                    if let Some(b) = CreoKnobBadge::new((slot_i + 1) as u8, armed) {
                        badges.insert(f.id.clone(), b);
                    }
                    let cue = if motorized {
                        CreoSliderHardwareCue::Motorized {
                            centre_indent: f.has_center_detent(),
                        }
                    } else {
                        CreoSliderHardwareCue::Pickup {
                            armed: pickup_slot.armed,
                            physical_norm: pickup_slot.last_knob_norm,
                        }
                    };
                    cues.insert(f.id.clone(), cue);
                }
            }

            let mut filtered: Vec<LinkField> = tab_state
                .filtered_fields(&surf)
                .into_iter()
                .cloned()
                .collect();
            // When a multi-page Global KDL Deck is active (and neither search nor modified-only is filtering),
            // scope the visible parameter list 1:1 to the active Deck page matching the current hardware bank.
            if proj.global_pages.len() > 1
                && tab_state.bank.tab == InspectorTab::Global
                && tab_state.search_query.trim().is_empty()
                && !tab_state.modified_only
                && let Some(page) = active_deck_page_index(&proj.global_pages, b_idx)
                    .and_then(|i| proj.global_pages.get(i))
            {
                let page_ids: HashSet<&str> = page.field_ids.iter().map(String::as_str).collect();
                filtered.retain(|f| page_ids.contains(f.id.as_str()));
            }

            (
                tab_state.bank.tab,
                tab_state.modified_only,
                tab_state.search_open,
                b_count,
                b_idx,
                badges,
                cues,
                ground_keys,
                slot_map,
                tab_state.bank.pad_touch_active,
                rack_slots,
                filtered,
                tab_state.collapsed_groups.clone(),
                tab_state.local_banner.clone(),
            )
        };
        let causal_slot = self.active_causal_slot(&pad_touch_active_snap);
        if let Some(s_idx) = causal_slot
            && s_idx < BANK_SIZE
            && inspect_rack_slots[s_idx].occupied
        {
            inspect_rack_slots[s_idx].highlighted = true;
        }

        // ──────────────────────────────────────────────────────────────────────
        // Unified 1-Piece Hierarchy (`mem_1Ci8Tax2ByrSrUe5JfqWuP`):
        //   1. FIXED TOP ROOT: `CreoRack` (`ROTO-CONTROL` / `LPD8`) with `[● Live]` + `[⚙]` inline settings
        //   2. Category Tabs + `[◎ Pick]` / `[🔍 Search]` single-row strip (`30px`)
        //   3. Scrollable parameter strips below (`CreoScrollList`)
        // ──────────────────────────────────────────────────────────────────────
        let browsing_tree = self.tabs_core.state_mut(&surf_id).browsing_tree;
        let is_live =
            surf.mode == EditorMode::On || self.external_lease_follow.is_lease_driven_live();
        let effective_sel = if current_scope == InspectorTab::Component && !browsing_tree {
            surf.selection.as_ref()
        } else {
            None
        };

        let parallel_tabs_for_vcm = build_parallel_scope_tabs_for_deck(
            &surf,
            current_scope,
            browsing_tree,
            self.theme_designer.active,
            &proj.global_pages,
            bank_idx,
        );
        let scene_tabs_for_vcm = build_parallel_scope_tabs(
            &surf,
            current_scope,
            browsing_tree,
            self.theme_designer.active,
        );
        let modified_field_ids_now: Vec<String> = surf
            .fields
            .iter()
            .filter(|f| field_is_modified(f, surf.values.get(&f.id)))
            .map(|f| f.id.clone())
            .collect();
        let surfaces_for_vcm = self.hub_snap.surfaces.clone();
        let mut vcm_snap = self.vcm.project_snapshot_with_scene(
            &surfaces_for_vcm,
            Some(surf_id.as_str()),
            &inspect_rack_slots,
            &proj.global_pages,
            &parallel_tabs_for_vcm,
            &scene_tabs_for_vcm,
            bank_idx,
            bank_count.max(1),
            &modified_field_ids_now,
            is_live,
            surf.picking,
            self.theme_designer.active,
            change_count > 0,
        );
        if self.theme_designer.active {
            self.overlay_theme_designer_controls(&mut vcm_snap);
            inspect_rack_slots = std::array::from_fn(|i| vcm_snap.upper[i].inspect_slot.clone());
        }

        if self.show_inspect_rack {
            let link_state = self.inspect_rack_link_state();
            let surf_for_live = surf_id.clone();
            let (upper_bank_idx, upper_bank_count) = if self.theme_designer.active {
                (
                    usize::from(self.theme_designer.step == ThemeStudioStep::RolesAndTune),
                    2,
                )
            } else {
                (bank_idx, bank_count.max(1))
            };
            let upper_card: AnyElement = match self.inspect_rack_variant {
                InspectRackVariant::Roto => {
                    let mut deck_unit = RotoKnobDeck::new(
                        SharedString::from(format!("roto-knob-deck-{surf_id}")),
                        inspect_rack_slots,
                    )
                    .columns(self.inspect_rack_columns)
                    .role_label(self.inspect_rack_role_label.clone())
                    .link_state(link_state)
                    .bank(upper_bank_idx, upper_bank_count)
                    .folded(self.inspect_rack_folded)
                    .settings_open(self.latent_drawer_open)
                    .live_toggle(
                        is_live,
                        cx.listener(move |this, next_live: &bool, win, cx| {
                            this.set_surface_live_mode(&surf_for_live, *next_live, Some(win), cx);
                        }),
                    )
                    .on_toggle_settings(cx.listener(|this, open: &bool, _win, cx| {
                        this.set_rack_settings_open(*open, cx);
                    }))
                    .on_knob_change(cx.listener(
                        |this, (slot_num, next_norm): &(u8, f64), _win, cx| {
                            let idx = (slot_num.saturating_sub(1)) as usize;
                            this.apply_virtual_inspect_knob(idx, *next_norm, cx);
                        },
                    ))
                    .on_slot_hover(cx.listener(
                        |this, (slot_num, hovered): &(u8, bool), _win, cx| {
                            let idx = (slot_num.saturating_sub(1)) as usize;
                            let next = if *hovered {
                                Some(idx)
                            } else if this.hovered_rack_slot == Some(idx) {
                                None
                            } else {
                                return;
                            };
                            if this.hovered_rack_slot != next {
                                this.hovered_rack_slot = next;
                                cx.notify();
                            }
                        },
                    ))
                    .on_step_bank(cx.listener(|this, delta: &i32, _win, cx| {
                        this.dispatch_action(InspectorAction::StepBank(*delta), cx);
                    }))
                    .on_toggle_fold(cx.listener(|this, folded: &bool, _win, cx| {
                        this.set_inspect_rack_folded(*folded, cx);
                    }))
                    .on_switch_variant(cx.listener(
                        |this, next_var: &InspectRackVariant, _win, cx| {
                            this.set_inspect_rack_variant(*next_var, cx);
                        },
                    ));

                    if self.latent_drawer_open {
                        let settings_panel = self.render_rack_settings_panel(window, cx);
                        deck_unit = deck_unit.settings_panel(settings_panel);
                    }
                    deck_unit.into_any_element()
                }
                InspectRackVariant::Lpd8 => {
                    let mut rack_unit = InspectRack::new(
                        SharedString::from(format!("inspect-rack-{surf_id}")),
                        InspectRackVariant::Lpd8,
                        inspect_rack_slots,
                    )
                    .columns(self.inspect_rack_columns)
                    .role_label(self.inspect_rack_role_label.clone())
                    .link_state(link_state)
                    .bank(upper_bank_idx, upper_bank_count)
                    .folded(self.inspect_rack_folded)
                    .settings_open(self.latent_drawer_open)
                    .live_toggle(
                        is_live,
                        cx.listener(move |this, next_live: &bool, win, cx| {
                            this.set_surface_live_mode(&surf_for_live, *next_live, Some(win), cx);
                        }),
                    )
                    .on_toggle_settings(cx.listener(|this, open: &bool, _win, cx| {
                        this.set_rack_settings_open(*open, cx);
                    }))
                    .on_knob_change(cx.listener(
                        |this, (slot_num, next_norm): &(u8, f64), _win, cx| {
                            let idx = (slot_num.saturating_sub(1)) as usize;
                            this.apply_virtual_inspect_knob(idx, *next_norm, cx);
                        },
                    ))
                    .on_slot_button(cx.listener(|this, slot_num: &u8, _win, cx| {
                        let idx = (slot_num.saturating_sub(1)) as usize;
                        this.press_inspect_slot_button(idx, cx);
                    }))
                    .on_slot_touch(cx.listener(
                        |this, (slot_num, touch_norm): &(u8, f64), _win, cx| {
                            let idx = (slot_num.saturating_sub(1)) as usize;
                            this.set_inspect_slot_touch(idx, *touch_norm, *touch_norm > 0.0, cx);
                        },
                    ))
                    .on_slot_hover(cx.listener(
                        |this, (slot_num, hovered): &(u8, bool), _win, cx| {
                            let idx = (slot_num.saturating_sub(1)) as usize;
                            let next = if *hovered {
                                Some(idx)
                            } else if this.hovered_rack_slot == Some(idx) {
                                None
                            } else {
                                return;
                            };
                            if this.hovered_rack_slot != next {
                                this.hovered_rack_slot = next;
                                cx.notify();
                            }
                        },
                    ))
                    .on_step_bank(cx.listener(|this, delta: &i32, _win, cx| {
                        this.dispatch_action(InspectorAction::StepBank(*delta), cx);
                    }))
                    .on_toggle_fold(cx.listener(|this, folded: &bool, _win, cx| {
                        this.set_inspect_rack_folded(*folded, cx);
                    }))
                    .on_switch_variant(cx.listener(
                        |this, next_var: &InspectRackVariant, _win, cx| {
                            this.set_inspect_rack_variant(*next_var, cx);
                        },
                    ));

                    if self.latent_drawer_open {
                        let settings_panel = self.render_rack_settings_panel(window, cx);
                        rack_unit = rack_unit.settings_panel(settings_panel);
                    }
                    rack_unit.into_any_element()
                }
            };

            let total_lower_pages = vcm_snap.total_pages;
            let total_scene_nodes = vcm_snap.total_scene_items;
            let total_app_surfaces = surfaces_for_vcm.len();
            let active_vcm_level = vcm_snap.level;
            let lower_card = RotoPadStrip::new(
                SharedString::from(format!("roto-pad-strip-{surf_id}")),
                vcm_snap.lower.iter().map(LowerPadSlot::to_gpui_spec),
            )
            .window(vcm_snap.lower_window_index, vcm_snap.lower_window_count)
            .focused(vcm_snap.strip_focused)
            .on_pad_button(
                cx.listener(|this, (slot_num, pressed): &(u8, bool), _win, cx| {
                    let idx = (slot_num.saturating_sub(1)) as usize;
                    this.handle_pad_button_edge(idx, *pressed, false, cx);
                }),
            )
            .on_step_window(cx.listener(move |this, delta: &i32, _win, cx| {
                let moved = match active_vcm_level {
                    VcmLevel::Scene => this.vcm.step_scene_window(*delta, total_scene_nodes),
                    VcmLevel::Apps => this.vcm.step_app_window(*delta, total_app_surfaces),
                    VcmLevel::Controls | VcmLevel::Pages => {
                        this.vcm.step_page_window(*delta, total_lower_pages)
                    }
                };
                if moved {
                    #[cfg(feature = "midi-io")]
                    this.push_hardware_projection();
                    cx.notify();
                }
            }));

            #[cfg_attr(not(feature = "midi-io"), allow(unused_mut))]
            let mut rack_bay = div()
                .w_full()
                .px(logical_px(8.0))
                .py(logical_px(6.0))
                .bg(to_rgba(theme.surface_bg_subtle).alpha(0.32))
                .border_b_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .flex()
                .flex_col()
                .gap(logical_px(5.0))
                .child(
                    CreoRack::new(SharedString::from(format!("creo-rack-bay-{surf_id}")))
                        .orientation(RackOrientation::Vertical)
                        .unit(upper_card)
                        .unit(lower_card),
                );

            // ROTO Hardware Face warning (when FUNC Focus / TRANSPORT / PLUGIN hides 02 0A 07 VCM projection)
            #[cfg(feature = "midi-io")]
            if let Some(hw_face) = self.gear_snap.roto_hardware_face
                && let Some(warn_msg) = hw_face.warning_message()
            {
                rack_bay = rack_bay.child(
                    div()
                        .w_full()
                        .px(logical_px(8.0))
                        .py(logical_px(5.0))
                        .rounded(logical_px(tokens::RADIUS_XS))
                        .bg(to_rgba(theme.semantic_warning).alpha(0.14))
                        .border_1()
                        .border_color(to_rgba(theme.semantic_warning).alpha(0.55))
                        .text_size(logical_px(10.5))
                        .text_color(to_rgba(theme.semantic_warning))
                        .child(SharedString::from(warn_msg)),
                );
            }

            // Clear 1-click Takeover CTA when `Live` is ON but a peer app currently holds ROTO / LPD8
            #[cfg(feature = "midi-io")]
            if is_live && let Some(gear_handle) = &self.gear {
                let raw_entries: Vec<LnxGearSelectEntry> = self
                    .gear_snap
                    .gears
                    .iter()
                    .map(|g| LnxGearSelectEntry {
                        gear_id: g.gear_id.clone(),
                        profile_id: g.profile_id.clone(),
                        name: g.name.clone(),
                        present: g.present,
                        held_by_us: g.held_by_us,
                        assigned_to_us: g.assigned_to_us,
                        peer_occupied: g.peer_occupied,
                        phase_label: g.phase_label.clone(),
                    })
                    .collect();
                if let Some(peer_gear) = find_peer_held_inspect_gear(&raw_entries) {
                    let gid = peer_gear.gear_id.clone();
                    let tx_takeover = gear_handle.cmd_tx.clone();
                    let label_text = format!(
                        "{} ({}) — 引き継いで LINK できます",
                        peer_gear.name, peer_gear.phase_label
                    );
                    rack_bay = rack_bay.child(
                        div()
                            .w_full()
                            .px(logical_px(8.0))
                            .py(logical_px(5.0))
                            .rounded(logical_px(tokens::RADIUS_XS))
                            .bg(to_rgba(theme.surface_surface))
                            .border_1()
                            .border_color(to_rgba(theme.semantic_warning).alpha(0.55))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(logical_px(6.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(logical_px(10.5))
                                    .text_color(to_rgba(theme.text_secondary))
                                    .child(SharedString::from(label_text)),
                            )
                            .child(
                                CreoButton::new("rack-peer-takeover", "引き継ぐ")
                                    .variant(CreoButtonVariant::Secondary)
                                    .size(CreoButtonSize::S)
                                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                                        this.selected_gear_id = Some(gid.clone());
                                        let _ = tx_takeover.send(GearUiCommand::SetGearEnabled {
                                            gear_id: gid.clone(),
                                            enabled: true,
                                        });
                                        cx.notify();
                                    })),
                            ),
                    );
                }
            }

            up_stack = up_stack.child(rack_bay);
        } else if self.latent_drawer_open {
            up_stack = up_stack.child(
                div()
                    .w_full()
                    .bg(to_rgba(theme.surface_bg_subtle))
                    .border_b_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .child(self.render_rack_settings_panel(window, cx)),
            );
        }

        // Category Tabs (`Deck Pages` 1:1 with banks, or `Global | Theme | Components...`)
        // + Right Action Tools (`[🎨 Theme]` on multi-page Deck + `[◎ Pick]` `[🔍 Search]`)
        let is_picking = surf.picking;
        let surf_for_pick = surf_id.clone();
        let tx_pick = self.hub.cmd_tx.clone();
        let surf_for_search_btn = surf_id.clone();
        let search_input_for_clear = search_input.clone();
        let has_multi_page_deck = proj.global_pages.len() > 1;
        let theme_active_now = self.theme_designer.active;
        let mut tab_actions = div()
            .flex()
            .items_center()
            .gap(logical_px(2.0))
            .flex_shrink_0();
        if has_multi_page_deck || self.show_inspect_rack {
            tab_actions = tab_actions.child(
                CreoTitlebarButton::new("ctx-theme-btn", CreoIconName::Palette)
                    .aria_label("テーマ・カラーパレット編集 (Theme)")
                    .active(theme_active_now)
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        if this.theme_designer.active {
                            this.set_theme_designer_active(false);
                            #[cfg(feature = "midi-io")]
                            {
                                let cur_bank = this
                                    .active_surface_id()
                                    .and_then(|sid| this.tabs_core.state(&sid))
                                    .map_or(0, |st| st.bank.bank_index);
                                this.push_hardware_projection();
                                this.sync_roto_hardware_page(cur_bank);
                            }
                        } else {
                            this.vcm.clear_pending_cursor();
                            this.enter_theme_designer(true, cx);
                            #[cfg(feature = "midi-io")]
                            this.sync_roto_hardware_page(0);
                        }
                        cx.notify();
                    })),
            );
        }
        let tab_actions = tab_actions
            .child(
                CreoTitlebarButton::new("ctx-pick-btn", CreoIconName::Crosshair)
                    .aria_label("画面から部品を選択 (Pick)")
                    .active(is_picking)
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        this.vcm.clear_pending_cursor();
                        this.pending_node_selections.remove(&surf_for_pick);
                        this.set_theme_designer_active(false);
                        let st = this.tabs_core.state_mut(&surf_for_pick);
                        st.pick_cancelled_locally = is_picking;
                        let _ = tx_pick.send(ControllerInbound::SurfaceCmd {
                            surface: surf_for_pick.clone(),
                            cmd: SurfaceInbound::Pick {
                                active: !is_picking,
                            },
                        });
                        if !is_picking {
                            st.set_tab(InspectorTab::Component);
                            #[cfg(feature = "midi-io")]
                            this.push_hardware_projection();
                        }
                        cx.notify();
                    })),
            )
            .child(
                CreoTitlebarButton::new("ctx-search-toggle", CreoIconName::Search)
                    .aria_label("絞り込み検索")
                    .active(search_open)
                    .on_click(cx.listener(move |this, _ev, win, cx| {
                        let next_open = {
                            let st = this.tabs_core.state_mut(&surf_for_search_btn);
                            st.search_open = !st.search_open;
                            if !st.search_open {
                                st.search_query.clear();
                            }
                            st.search_open
                        };
                        if !next_open {
                            search_input_for_clear.update(cx, |inp, cx| {
                                inp.set_text("", win, cx);
                            });
                        }
                        cx.notify();
                    })),
            );

        let parallel_tabs = build_parallel_scope_tabs_for_deck(
            &surf,
            current_scope,
            browsing_tree,
            self.theme_designer.active,
            &proj.global_pages,
            bank_idx,
        );
        let tab_hover_bg = to_rgba(theme.surface_bg_emphasis);
        let tab_active_bg = to_rgba(theme.surface_surface);
        let tab_active_fg = readable_brand_text(&theme, theme.surface_surface);
        let tab_active_border = to_rgba(theme.surface_border_subtle);
        let tab_idle_fg = to_rgba(theme.text_secondary);

        let mut tabs_scroll = div()
            .id(SharedString::from(format!("parallel-scope-tabs-{surf_id}")))
            .flex_1()
            .min_w_0()
            .overflow_x_scroll()
            .flex()
            .flex_nowrap()
            .items_center()
            .gap(logical_px(4.0));

        for (tab_idx, tab) in parallel_tabs.into_iter().enumerate() {
            let surf_for_tab = surf_id.clone();
            let tx_tab = self.hub.cmd_tx.clone();
            let picking_now = surf.picking;
            let is_active = tab.active;
            let target = tab.target;
            let mut pill = div()
                .id(SharedString::from(format!("scope-tab-{surf_id}-{tab_idx}")))
                .role(Role::Button)
                .cursor_pointer()
                .flex_shrink_0()
                .whitespace_nowrap()
                .px(logical_px(9.0))
                .py(logical_px(2.0))
                .rounded(logical_px(tokens::RADIUS_S))
                .border_1()
                .border_color(if is_active {
                    tab_active_border
                } else {
                    to_rgba(theme.surface_border_subtle).alpha(0.0)
                })
                .bg(if is_active {
                    tab_active_bg
                } else {
                    to_rgba(theme.surface_bg_subtle).alpha(0.0)
                })
                .text_size(logical_px(11.5))
                .font_weight(if is_active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if is_active {
                    tab_active_fg
                } else {
                    tab_idle_fg
                })
                .child(SharedString::from(tab.label));

            if !is_active {
                pill = pill.hover(move |s| s.bg(tab_hover_bg));
            }

            tabs_scroll =
                tabs_scroll.child(pill.on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.vcm.clear_pending_cursor();
                    match &target {
                        ParallelScopeTabTarget::Theme => {
                            this.suspend_optimistic_node_selection(&surf_for_tab);
                            this.enter_theme_designer(true, cx);
                            #[cfg(feature = "midi-io")]
                            this.sync_roto_hardware_page(0);
                        }
                        ParallelScopeTabTarget::DeckPage(page_idx) => {
                            this.suspend_optimistic_node_selection(&surf_for_tab);
                            this.set_theme_designer_active(false);
                            this.clear_causal_highlights();
                            let (prev_tab, prev_bank) = {
                                let st = this.tabs_core.state_mut(&surf_for_tab);
                                (st.bank.tab, st.bank.bank_index)
                            };
                            let (target_bank, slots_len) = if let Some(raw) = this.current_surface()
                            {
                                let proj = this.decks.project_surface(&raw);
                                this.active_deck_error = proj.source.error;
                                let target_bank =
                                    proj.global_pages.get(*page_idx).map_or(0, |p| p.bank_start);
                                let st = this.tabs_core.state_mut(&surf_for_tab);
                                st.set_tab(InspectorTab::Global);
                                let len = st
                                    .knob_slots(
                                        &proj.snapshot,
                                        proj.global_bank_slots.as_deref(),
                                        &proj.node_bank_slots,
                                    )
                                    .len();
                                (target_bank, len)
                            } else {
                                let st = this.tabs_core.state_mut(&surf_for_tab);
                                st.set_tab(InspectorTab::Global);
                                (*page_idx, 0)
                            };
                            let next_bank = {
                                let st = this.tabs_core.state_mut(&surf_for_tab);
                                st.bank.set_bank_index(target_bank, slots_len);
                                if picking_now {
                                    st.pick_cancelled_locally = true;
                                    let _ = tx_tab.send(ControllerInbound::SurfaceCmd {
                                        surface: surf_for_tab.clone(),
                                        cmd: SurfaceInbound::Pick { active: false },
                                    });
                                }
                                st.bank.bank_index
                            };
                            if prev_tab != InspectorTab::Global || next_bank != prev_bank {
                                this.last_deck_dir = deck_direction(Some(prev_bank), next_bank);
                                this.deck_anim_seq = this.deck_anim_seq.wrapping_add(1);
                            }
                            #[cfg(feature = "midi-io")]
                            {
                                this.push_hardware_projection();
                                this.sync_roto_hardware_page(next_bank);
                            }
                        }
                        ParallelScopeTabTarget::Global => {
                            this.suspend_optimistic_node_selection(&surf_for_tab);
                            this.set_theme_designer_active(false);
                            this.clear_causal_highlights();
                            let st = this.tabs_core.state_mut(&surf_for_tab);
                            let prev_idx = st.bank.tab.index();
                            st.set_tab(InspectorTab::Global);
                            if prev_idx != 0 {
                                this.last_deck_dir = deck_direction(Some(prev_idx), 0);
                                this.deck_anim_seq = this.deck_anim_seq.wrapping_add(1);
                            }
                            if picking_now {
                                st.pick_cancelled_locally = true;
                                let _ = tx_tab.send(ControllerInbound::SurfaceCmd {
                                    surface: surf_for_tab.clone(),
                                    cmd: SurfaceInbound::Pick { active: false },
                                });
                            }
                            #[cfg(feature = "midi-io")]
                            let cur_bank = st.bank.bank_index;
                            #[cfg(feature = "midi-io")]
                            {
                                this.push_hardware_projection();
                                this.sync_roto_hardware_page(cur_bank);
                            }
                        }
                        ParallelScopeTabTarget::Node(nid) => {
                            this.set_theme_designer_active(false);
                            this.clear_causal_highlights();
                            let prev_idx = {
                                let st = this.tabs_core.state_mut(&surf_for_tab);
                                let prev = st.bank.tab.index();
                                st.set_tab(InspectorTab::Component);
                                st.browsing_tree = false;
                                prev
                            };
                            this.apply_optimistic_node_selection(&surf_for_tab, nid);
                            #[cfg(feature = "midi-io")]
                            let cur_bank = this
                                .tabs_core
                                .state(&surf_for_tab)
                                .map_or(0, |st| st.bank.bank_index);
                            if prev_idx != 1 {
                                this.last_deck_dir = deck_direction(Some(prev_idx), 1);
                                this.deck_anim_seq = this.deck_anim_seq.wrapping_add(1);
                            }
                            let _ = tx_tab.send(ControllerInbound::SurfaceCmd {
                                surface: surf_for_tab.clone(),
                                cmd: SurfaceInbound::SelectNode { id: nid.clone() },
                            });
                            #[cfg(feature = "midi-io")]
                            {
                                this.push_hardware_projection();
                                this.sync_roto_hardware_page(cur_bank);
                            }
                        }
                        ParallelScopeTabTarget::AllComponents => {
                            this.suspend_optimistic_node_selection(&surf_for_tab);
                            this.set_theme_designer_active(false);
                            this.clear_causal_highlights();
                            let st = this.tabs_core.state_mut(&surf_for_tab);
                            let prev_idx = st.bank.tab.index();
                            st.set_tab(InspectorTab::Component);
                            st.browsing_tree = true;
                            #[cfg(feature = "midi-io")]
                            let cur_bank = st.bank.bank_index;
                            if prev_idx != 1 {
                                this.last_deck_dir = deck_direction(Some(prev_idx), 1);
                                this.deck_anim_seq = this.deck_anim_seq.wrapping_add(1);
                            }
                            #[cfg(feature = "midi-io")]
                            {
                                this.push_hardware_projection();
                                this.sync_roto_hardware_page(cur_bank);
                            }
                        }
                    }
                    cx.notify();
                })));
        }

        let strip_left: AnyElement = if self.show_inspect_rack {
            let active_page_title = if self.theme_designer.active {
                "Theme Studio".to_owned()
            } else if let Some(sel) = effective_sel {
                format!(
                    "部品 › {}",
                    sel.component_id
                        .as_deref()
                        .unwrap_or(sel.target_id.as_str())
                )
            } else if let Some(act_pad) = vcm_snap.lower.iter().find(|p| p.occupied && p.active) {
                format!("{} · {} 項目", act_pad.ui_label, visible_fields.len())
            } else {
                format!("Global · {} 項目", visible_fields.len())
            };
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(logical_px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(to_rgba(theme.text_tertiary))
                .child(SharedString::from(active_page_title))
                .into_any_element()
        } else {
            tabs_scroll.into_any_element()
        };

        up_stack = up_stack.child(
            div()
                .w_full()
                .h(logical_px(28.0))
                .px(logical_px(10.0))
                .bg(to_rgba(theme.surface_bg_subtle).alpha(0.35))
                .border_b_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(6.0))
                .child(strip_left)
                .child(tab_actions),
        );

        if self.theme_designer.active {
            let center = self.render_theme_designer_center(window, cx);
            let dock = self.render_theme_designer_dock(window, cx);
            return CreoEdgeShell::new()
                .id("creo-inspector-pane-shell")
                .up_edge(up_stack)
                .center(center)
                .down_edge(dock);
        }

        if search_open {
            up_stack = up_stack.child(
                div()
                    .w_full()
                    .px(logical_px(12.0))
                    .py(logical_px(6.0))
                    .bg(to_rgba(theme.surface_bg_subtle))
                    .border_b_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .child(search_input),
            );
        }

        // Build Flat Center List Items (Rack is fixed at the top root in `up_stack`)
        let mut list_items: Vec<AnyElement> = Vec::new();

        if current_scope == InspectorTab::Component
            && effective_sel.is_none()
            && !surf.tree.is_empty()
        {
            list_items.push(
                div()
                    .w_full()
                    .px(logical_px(14.0))
                    .py(logical_px(6.0))
                    .bg(to_rgba(theme.surface_bg_subtle).alpha(0.5))
                    .border_b_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .text_size(logical_px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(to_rgba(theme.text_tertiary))
                    .child("コンポーネント階層（クリックで選択）")
                    .into_any_element(),
            );
            list_items.extend(self.render_tree_nodes(
                &surf_id,
                surf.selection.as_ref().map(|s| s.target_id.as_str()),
                &surf.tree,
                0,
                window,
                cx,
            ));
        }

        // Render flat parameter strips with collapsible group headers when multiple groups exist
        let distinct_groups: usize = {
            let mut seen = std::collections::HashSet::new();
            for f in &visible_fields {
                if let Some(g) = f.group.as_deref().filter(|s| !s.is_empty()) {
                    seen.insert(g);
                }
            }
            seen.len()
        };

        let mut last_group: Option<String> = None;
        for field in &visible_fields {
            let grp = field.group.clone().filter(|g| !g.is_empty());
            if distinct_groups > 1
                && let Some(ref g_name) = grp
                && last_group.as_deref() != Some(g_name.as_str())
            {
                last_group = Some(g_name.clone());
                let is_collapsed = collapsed_groups.contains(g_name);
                let g_for_cb = g_name.clone();
                let surf_for_grp = surf_id.clone();
                let hover_bg = to_rgba(theme.surface_bg_subtle);
                list_items.push(
                    div()
                        .id(SharedString::from(format!("grp-{surf_id}-{g_name}")))
                        .role(Role::Button)
                        .cursor_pointer()
                        .w_full()
                        .px(logical_px(14.0))
                        .py(logical_px(5.0))
                        .bg(to_rgba(theme.surface_bg_subtle).alpha(0.45))
                        .border_b_1()
                        .border_color(to_rgba(theme.surface_border_subtle).alpha(0.5))
                        .hover(move |s| s.bg(hover_bg))
                        .flex()
                        .items_center()
                        .gap(logical_px(5.0))
                        .child(
                            CreoIcon::new(if is_collapsed {
                                CreoIconName::ChevronRight
                            } else {
                                CreoIconName::ChevronDown
                            })
                            .size(CreoIconSize::Xs)
                            .color(to_rgba(theme.text_tertiary)),
                        )
                        .child(
                            div()
                                .text_size(logical_px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(to_rgba(theme.text_tertiary))
                                .child(SharedString::from(g_name.clone())),
                        )
                        .on_click(cx.listener(move |this, _ev, _win, cx| {
                            this.tabs_core
                                .state_mut(&surf_for_grp)
                                .toggle_group_collapsed(&g_for_cb);
                            cx.notify();
                        }))
                        .into_any_element(),
                );
            }

            if distinct_groups > 1
                && let Some(ref g_name) = grp
                && collapsed_groups.contains(g_name)
            {
                continue;
            }

            let badge = badge_by_id.get(&field.id).copied();
            let cue = cue_by_id
                .get(&field.id)
                .copied()
                .unwrap_or(CreoSliderHardwareCue::None);
            let gkey = ground_key_by_id.get(&field.id).map(String::as_str);
            let slot_idx = slot_by_field_id.get(&field.id).copied();
            let causal_highlight = slot_idx.is_some() && slot_idx == causal_slot;
            let strip = self.render_field_strip(
                &surf,
                field,
                badge,
                cue,
                gkey,
                slot_idx,
                causal_highlight,
                window,
                cx,
            );
            list_items.push(strip);
        }

        let scroll_list = CreoScrollList::new("inspector-fields-scroll")
            .track_scroll(&scroll_handle)
            .gap(CreoListGap::None)
            .empty_text(if modified_only {
                "変更済みの項目はありません"
            } else {
                "表示する調整項目がありません（部品を選ぶか Editor Mode を ON にしてください）"
            })
            .children(list_items);

        let center_stage = div()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .child(scroll_list)
            .with_deck_enter(
                SharedString::from(format!("deck-{surf_id}-{}", self.deck_anim_seq)),
                self.last_deck_dir,
                reduced_motion,
            );

        // ──────────────────────────────────────────────────────────────────────
        // 4. DOWN EDGE: Bottom Send Dock (Figure — surfaces ONLY when changes >= 1 or per-tab banner exists)
        // ──────────────────────────────────────────────────────────────────────
        let status_feedback = local_banner;

        let down_dock_opt: Option<AnyElement> = if change_count > 0 || status_feedback.is_some() {
            let is_vp_hub = matches!(
                self.hub_snap.mode,
                HubConnectionMode::VpControllerPeer { .. }
            );
            let brand_fg = readable_brand_text(&theme, theme.surface_bg_subtle);
            let surf_for_filter = surf_id.clone();
            let surf_for_send = surf_id.clone();
            let surf_for_copy = surf_id.clone();
            let surf_for_dismiss = surf_id.clone();

            let mut dock = div()
                .w_full()
                .px(logical_px(12.0))
                .py(logical_px(if change_count > 0 { 10.0 } else { 7.0 }))
                .bg(to_rgba(theme.surface_bg_subtle))
                .border_t_1()
                .border_color(to_rgba(theme.brand_primary).alpha(0.38))
                .flex()
                .flex_col()
                .gap(logical_px(8.0));

            if change_count > 0 {
                let filter_bg = if modified_only {
                    to_rgba(theme.brand_primary_subtle)
                } else {
                    to_rgba(theme.surface_surface)
                };
                let filter_border = if modified_only {
                    to_rgba(theme.brand_primary)
                } else {
                    to_rgba(theme.surface_border)
                };
                let filter_fg = if modified_only {
                    readable_brand_text(&theme, theme.brand_primary_subtle)
                } else {
                    to_rgba(theme.text_secondary)
                };
                let meta_left = div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .gap(logical_px(8.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(5.0))
                            .child(
                                div()
                                    .w(logical_px(7.0))
                                    .h(logical_px(7.0))
                                    .rounded(logical_px(tokens::RADIUS_FULL))
                                    .bg(to_rgba(theme.brand_primary)),
                            )
                            .child(
                                div()
                                    .text_size(logical_px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(brand_fg)
                                    .whitespace_nowrap()
                                    .child(SharedString::from(format!("{change_count} 件の変更"))),
                            ),
                    )
                    .child(
                        div()
                            .id("dock-filter-modified")
                            .role(Role::Button)
                            .cursor_pointer()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .px(logical_px(7.0))
                            .py(logical_px(2.0))
                            .rounded(logical_px(tokens::RADIUS_FULL))
                            .bg(filter_bg)
                            .border_1()
                            .border_color(filter_border)
                            .text_size(logical_px(11.0))
                            .text_color(filter_fg)
                            .on_click(cx.listener(move |this, _ev, _win, cx| {
                                let st = this.tabs_core.state_mut(&surf_for_filter);
                                st.modified_only = !st.modified_only;
                                cx.notify();
                            }))
                            .child(if modified_only {
                                "変更のみ表示中"
                            } else {
                                "変更のみ絞込"
                            }),
                    )
                    .child({
                        let surf_for_reset = surf_id.clone();
                        CreoTitlebarButton::new("dock-reset-all", CreoIconName::Refresh)
                            .aria_label("すべての変更を初期値に戻す")
                            .on_click(cx.listener(move |this, _ev, _win, cx| {
                                this.reset_surface_all(&surf_for_reset);
                                cx.notify();
                            }))
                    });

                // Top row inside Send Dock: N changes + filter chip + target lane (when >1 lanes on VP Hub)
                let mut top_meta_row = div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(logical_px(tokens::SPACING_S))
                    .child(meta_left);

                if is_vp_hub
                    && let Some(resolved_target) = self.resolve_structured_review_target(&surf_id)
                {
                    let picker =
                        self.render_review_target_picker(&surf_id, &resolved_target, window, cx);
                    dock = dock.child(top_meta_row).child(picker);
                } else if is_vp_hub && !self.hub_snap.lanes.is_empty() {
                    let resolved_lane = self.resolve_target_lane(&surf_id);
                    if self.hub_snap.lanes.len() == 1 {
                        if let Some(single) = resolved_lane {
                            top_meta_row = top_meta_row.child(
                                div()
                                    .min_w_0()
                                    .font(cx.resolve_creo_mono_font())
                                    .text_size(logical_px(11.0))
                                    .text_color(to_rgba(theme.text_tertiary))
                                    .truncate()
                                    .child(SharedString::from(format!("→ {single}"))),
                            );
                        }
                        dock = dock.child(top_meta_row);
                    } else {
                        let mut lanes_for_cb = self.hub_snap.lanes.clone();
                        if let Some(ref cur) = resolved_lane
                            && !lanes_for_cb.iter().any(|l| l == cur)
                        {
                            lanes_for_cb.insert(0, cur.clone());
                        }
                        let lane_opts: Vec<SharedString> = lanes_for_cb
                            .iter()
                            .cloned()
                            .map(SharedString::from)
                            .collect();
                        let lane_idx = resolved_lane
                            .as_deref()
                            .and_then(|cur| lanes_for_cb.iter().position(|l| l == cur))
                            .unwrap_or(0);
                        let surf_for_lane = surf_id.clone();
                        dock = dock.child(top_meta_row).child(
                            CreoSelect::new("dock-lane-select", lane_opts, lane_idx).on_select(
                                cx.listener(move |this, idx: &usize, _win, cx| {
                                    if let Some(chosen) = lanes_for_cb.get(*idx) {
                                        this.tabs_core.state_mut(&surf_for_lane).selected_lane =
                                            Some(chosen.clone());
                                        cx.notify();
                                    }
                                }),
                            ),
                        );
                    }
                } else {
                    dock = dock.child(top_meta_row);
                }

                let note_for_copy = review_note_input.clone();
                dock = dock.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(logical_px(6.0))
                        .child(div().flex_1().min_w_0().child(review_note_input))
                        .child(
                            CreoButton::new(
                                "dock-send-wire",
                                if is_vp_hub {
                                    "wire 送信"
                                } else {
                                    "MD コピー"
                                },
                            )
                            .variant(CreoButtonVariant::Primary)
                            .size(CreoButtonSize::S)
                            .on_click(cx.listener(
                                move |this, _ev, win, cx| {
                                    this.submit_review_for(&surf_for_send, win, cx);
                                },
                            )),
                        )
                        .child(
                            CreoTitlebarButton::new("dock-copy-md", CreoIconName::Copy)
                                .aria_label("Review Markdown をクリップボードへコピー")
                                .on_click(cx.listener(move |this, _ev, _win, cx| {
                                    if let Some(s) = this
                                        .hub_snap
                                        .surfaces
                                        .iter()
                                        .find(|s| s.surface == surf_for_copy)
                                        .cloned()
                                    {
                                        let note = note_for_copy.read(cx).text().to_string();
                                        let changes = collect_review_changes(&s);
                                        let md = format_review_markdown(
                                            &s.app,
                                            &s.surface,
                                            &note,
                                            s.selection.as_ref(),
                                            &changes,
                                        );
                                        cx.write_to_clipboard(ClipboardItem::new_string(md));
                                        this.tabs_core.state_mut(&surf_for_copy).set_banner(
                                            "✓ Review Markdown をコピーしました",
                                            Instant::now(),
                                        );
                                        this.schedule_banner_expiry(cx);
                                        cx.notify();
                                    }
                                })),
                        ),
                );
            }

            if let Some(msg) = status_feedback {
                dock = dock.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(logical_px(6.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(logical_px(11.0))
                                .text_color(to_rgba(theme.text_secondary))
                                .child(SharedString::from(msg)),
                        )
                        .child(
                            CreoTitlebarButton::new("dock-dismiss-banner", CreoIconName::Close)
                                .aria_label("ステータスメッセージを閉じる")
                                .on_click(cx.listener(move |this, _ev, _win, cx| {
                                    this.tabs_core.state_mut(&surf_for_dismiss).clear_banner();
                                    cx.notify();
                                })),
                        ),
                );
            }

            Some(dock.with_panel_reveal("bottom-send-dock", PeekAxis::Vertical, reduced_motion))
        } else {
            None
        };

        CreoEdgeShell::new()
            .id("creo-inspector-pane-shell")
            .up_edge(up_stack)
            .center(center_stage)
            .down_edge_opt(down_dock_opt)
    }
}

/// Standalone 1-Window GPUI wrapper hosting [`InspectorPane`] with `CreoTitlebar`,
/// single-window IPC activation, Always-on-Top pin, and Mini Float HUD.
pub struct InspectorView {
    pane: Entity<InspectorPane>,
    _activate_task: Option<Task<()>>,
    pending_window_activate: bool,
    always_on_top: bool,
    mini_float_saved_rect: Option<WindowFloatRestore>,
    mini_float_transitioning: bool,
    window_persistence: Option<Arc<WindowStatePersistence>>,
    window_state_debounce_task: Option<Task<()>>,
    _window_state_subs: Vec<Subscription>,
}

impl InspectorView {
    pub fn new(
        hub: HubHandle,
        #[cfg(feature = "midi-io")] gear: GearBridgeHandle,
        initial_focus_surface: Option<String>,
        mut activate_rx: mpsc::UnboundedReceiver<ActivateCommand>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let pane = cx.new(|cx| {
            #[cfg_attr(not(feature = "midi-io"), allow(unused_mut))]
            let mut p = InspectorPane::new(
                hub,
                InspectorPaneConfig {
                    initial_focus_surface,
                    default_review_lane: None,
                    show_embedded_header: false,
                    decks_dir: None,
                },
                window,
                cx,
            );
            #[cfg(feature = "midi-io")]
            p.attach_gear_bridge(gear, cx);
            p
        });

        cx.observe(&pane, |_, _, cx| {
            cx.notify();
        })
        .detach();

        let activate_task = Some(cx.spawn(async move |this, cx| {
            while let Some(cmd) = activate_rx.recv().await {
                let keep = this
                    .update(cx, |view, cx| {
                        view.pending_window_activate = true;
                        view.pane.update(cx, |p, cx| {
                            p.handle_window_activate(cmd, cx);
                        });
                        cx.activate(true);
                        cx.notify();
                    })
                    .is_ok();
                if !keep {
                    break;
                }
            }
        }));

        Self {
            pane,
            _activate_task: activate_task,
            pending_window_activate: false,
            always_on_top: false,
            mini_float_saved_rect: None,
            mini_float_transitioning: false,
            window_persistence: None,
            window_state_debounce_task: None,
            _window_state_subs: Vec::new(),
        }
    }

    #[must_use]
    pub fn pane(&self) -> &Entity<InspectorPane> {
        &self.pane
    }

    /// Attach debounced + exit-flushed multi-display window geometry persistence.
    pub fn attach_window_state_persistence(
        &mut self,
        persistence: Arc<WindowStatePersistence>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_mini_float_guarded()
            && let Some(st) = capture_window_state(window, cx)
        {
            persistence.record(st);
        }
        self.window_persistence = Some(persistence);

        let bounds_sub = cx.observe_window_bounds(window, |view, window, cx| {
            view.on_window_geometry_changed(window, cx);
        });
        let weak = cx.weak_entity();
        let display_sub = window.observe_window_display(move |window, cx| {
            let _ = weak.update(cx, |view, cx| {
                view.on_window_geometry_changed(window, cx);
            });
        });
        self._window_state_subs = vec![bounds_sub, display_sub];
    }

    #[inline]
    const fn is_mini_float_guarded(&self) -> bool {
        self.mini_float_transitioning || self.mini_float_saved_rect.is_some()
    }

    fn on_window_geometry_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_mini_float_guarded() {
            return;
        }
        let Some(persistence) = self.window_persistence.as_ref().map(Arc::clone) else {
            return;
        };
        let Some(captured) = capture_window_state(window, cx) else {
            return;
        };
        if !persistence.record(captured) {
            return;
        }
        let bg = cx.background_executor().clone();
        self.window_state_debounce_task = Some(cx.spawn(async move |_this, _cx| {
            bg.timer(WINDOW_STATE_SAVE_DEBOUNCE).await;
            bg.spawn(async move {
                let _ = persistence.flush();
            })
            .await;
        }));
    }

    fn toggle_always_on_top(&mut self, cx: &mut Context<Self>) {
        let next = !self.always_on_top;
        if set_window_always_on_top(next) {
            self.always_on_top = next;
            cx.notify();
        }
    }

    fn toggle_mini_float(&mut self, cx: &mut Context<Self>) {
        if let Some(saved) = self.mini_float_saved_rect {
            self.mini_float_transitioning = true;
            if exit_window_mini_float(saved, self.always_on_top) {
                self.mini_float_saved_rect = None;
                self.mini_float_transitioning = false;
                cx.notify();
            } else {
                self.mini_float_transitioning = false;
            }
        } else {
            // Raise `mini_float_transitioning` BEFORE `enter_window_mini_float` invokes AppKit
            // `setFrame:display:animate:`, which synchronously posts `windowDidResize:` / `windowDidMove:`.
            self.mini_float_transitioning = true;
            if let Some(saved) = enter_window_mini_float(
                MINI_FLOAT_WIDTH_PX,
                MINI_FLOAT_HEIGHT_PX,
                MINI_FLOAT_MARGIN_PX,
            ) {
                self.pane.update(cx, |p, cx| p.close_overlays(cx));
                self.mini_float_saved_rect = Some(saved);
                self.mini_float_transitioning = false;
                cx.notify();
            } else {
                self.mini_float_transitioning = false;
            }
        }
    }
}

impl Render for InspectorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.pending_window_activate {
            self.pending_window_activate = false;
            window.activate_window();
        }
        if self.mini_float_saved_rect.is_some() {
            let weak_self = cx.weak_entity();
            let on_restore: Arc<dyn Fn(&mut Window, &mut App) + 'static> =
                Arc::new(move |_win, cx| {
                    let _ = weak_self.update(cx, |view, cx| {
                        view.toggle_mini_float(cx);
                    });
                });
            let hud = self.pane.update(cx, |pane, cx| {
                pane.render_mini_float_hud_content(window, on_restore, cx)
            });
            return CreoEdgeShell::new().id("creo-inspector-shell").center(hud);
        }

        let theme = cx.creo_theme_for_window(window);
        let (tab_descriptors, hub_mode, external_count, picker_open, drawer_open, gear_pill) =
            self.pane.update(cx, |pane, _cx| {
                (
                    pane.surface_tab_descriptors(),
                    pane.hub_mode().clone(),
                    pane.external_targets().len(),
                    pane.surface_picker_open(),
                    pane.latent_drawer_open(),
                    pane.titlebar_gear_pill(),
                )
            });

        let mut titlebar = CreoTitlebar::new().id("inspector-titlebar");
        let can_open = can_open_target_picker(tab_descriptors.len(), external_count);

        if tab_descriptors.is_empty() && external_count == 0 {
            let conn_state = match &hub_mode {
                HubConnectionMode::VpControllerPeer { .. }
                | HubConnectionMode::StandaloneServer { .. } => PresenceState::Online,
                HubConnectionMode::Connecting => PresenceState::Reconnecting,
                HubConnectionMode::Disconnected { .. } => PresenceState::Offline,
            };
            titlebar = titlebar
                .title("Creo Inspector")
                .left_child(PresenceDot::new("idle-hub-dot", conn_state).diameter(7.0));
        } else {
            let (dot_color, display_title) = if let Some(active_desc) = tab_descriptors
                .iter()
                .find(|d| d.tier == SurfaceTabVisualTier::ActiveFigure)
                .or_else(|| tab_descriptors.first())
            {
                let dot = if active_desc.is_mode_on {
                    to_rgba(theme.brand_primary)
                } else {
                    to_rgba(theme.text_tertiary).alpha(0.5)
                };
                (dot, active_desc.display_title.clone())
            } else {
                (
                    to_rgba(theme.text_tertiary).alpha(0.5),
                    format!("ターゲット選択 ({external_count})"),
                )
            };

            let hover_bg = to_rgba(theme.surface_bg_emphasis);
            let mut switcher = div()
                .id("titlebar-surface-switcher")
                .aria_label(SharedString::from(format!("対象アプリ: {display_title}")))
                .h(logical_px(25.0))
                .px(logical_px(8.0))
                .rounded(logical_px(6.0))
                .bg(if picker_open {
                    to_rgba(theme.surface_bg_emphasis)
                } else {
                    to_rgba(theme.surface_surface)
                })
                .border_1()
                .border_color(to_rgba(theme.surface_border_subtle))
                .flex()
                .items_center()
                .gap(logical_px(6.0))
                .child(
                    div()
                        .w(logical_px(6.0))
                        .h(logical_px(6.0))
                        .flex_shrink_0()
                        .rounded(logical_px(tokens::RADIUS_FULL))
                        .bg(dot_color),
                )
                .child(
                    div()
                        .text_size(logical_px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(to_rgba(theme.text_primary))
                        .min_w_0()
                        .max_w(logical_px(160.0))
                        .truncate()
                        .child(SharedString::from(display_title)),
                );

            if can_open {
                switcher = switcher
                    .role(Role::Button)
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .child(
                        CreoIcon::new(if picker_open {
                            CreoIconName::ChevronUp
                        } else {
                            CreoIconName::ChevronDown
                        })
                        .size(CreoIconSize::Xs)
                        .color(to_rgba(theme.text_tertiary)),
                    )
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.pane.update(cx, |p, cx| p.toggle_surface_picker(cx));
                        cx.notify();
                    }));
            }

            titlebar = titlebar.left(switcher);
        }

        let gear_active = gear_pill.as_ref().is_some_and(|(_, active)| *active);
        let gear_aria = match &gear_pill {
            Some((summary, true)) => format!("ラック・LNX・Deck 設定 ({summary} 連動中)"),
            Some((summary, false)) => format!("ラック・LNX・Deck 設定 ({summary})"),
            None => "ラック・LNX・Deck 設定".to_owned(),
        };
        titlebar = titlebar.right_child(
            CreoTitlebarButton::new("toggle-latent-drawer", CreoIconName::Gear)
                .aria_label(gear_aria)
                .active(drawer_open || gear_active)
                .on_click(cx.listener(|this, _ev, _win, cx| {
                    this.pane.update(cx, |p, cx| p.toggle_latent_drawer(cx));
                    cx.notify();
                })),
        );

        if supports_window_mini_float() {
            titlebar = titlebar.right_child(
                CreoTitlebarButton::new("toggle-mini-float", CreoIconName::ChevronUp)
                    .aria_label("ミニ Float HUD へ縮小（ディスプレイ右上）")
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.toggle_mini_float(cx);
                    })),
            );
        }

        if supports_window_always_on_top() {
            let pinned = self.always_on_top;
            titlebar = titlebar.right_child(
                CreoTitlebarButton::new(
                    "toggle-always-on-top",
                    if pinned {
                        CreoIconName::PushPinFill
                    } else {
                        CreoIconName::PushPin
                    },
                )
                .aria_label(if pinned {
                    "最前面固定を解除 (Always on Top: ON)"
                } else {
                    "ウィンドウを最前面に固定 (Always on Top: OFF)"
                })
                .active(pinned)
                .on_click(cx.listener(|this, _ev, _win, cx| {
                    this.toggle_always_on_top(cx);
                })),
            );
        }

        CreoEdgeShell::new()
            .id("creo-inspector-shell")
            .up_edge(titlebar)
            .center(div().size_full().child(self.pane.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_picker_opens_for_multiple_surfaces_or_any_external_candidate() {
        assert!(!can_open_target_picker(0, 0));
        assert!(!can_open_target_picker(1, 0));
        assert!(can_open_target_picker(2, 0));
        assert!(can_open_target_picker(0, 1));
        assert!(can_open_target_picker(1, 1));
    }

    #[test]
    fn external_lane_binder_links_clicked_local_url_lane_to_newly_connected_surface() {
        let mut binder = ExternalLaneBinder::default();
        binder.arm(
            Some("creo-site".into()),
            Some("agent@creo-ui/my-lane".into()),
        );

        // Unrelated surface does not steal the hint-scoped binding.
        assert_eq!(
            binder.take_for_new_surface("vp-app#0", "Vantage Point"),
            None
        );

        // Matching surface consumes the bound lane once.
        assert_eq!(
            binder.take_for_new_surface("site#1", "creo-site"),
            Some("agent@creo-ui/my-lane".into())
        );
        assert_eq!(binder.take_for_new_surface("site#2", "creo-site"), None);

        // Hint-free external target binds the very next new surface.
        binder.arm(None, Some("agent@vantage-point".into()));
        assert_eq!(
            binder.take_for_new_surface("any#0", "AnyApp"),
            Some("agent@vantage-point".into())
        );

        // Arming with None lane clears any stale binding, and bindings expire after TTL.
        let t0 = Instant::now();
        binder.arm_at(None, Some("agent@stale".into()), t0);
        binder.arm_at(None, None, t0);
        assert_eq!(binder.take_for_new_surface_at("any#1", "AnyApp", t0), None);

        binder.arm_at(None, Some("agent@expiring".into()), t0);
        assert_eq!(
            binder.take_for_new_surface_at("any#2", "AnyApp", t0 + Duration::from_secs(61)),
            None
        );
    }

    #[test]
    fn external_lease_follow_tracks_lnx_grant_and_revoke_without_feedback_loops() {
        let mut follow = ExternalLeaseFollow::default();

        // 1. External LNX (`LnxCreare` / `lnx` CLI/MCP) grants Inspect gear while UI is Standby -> FollowLiveOn
        assert_eq!(
            follow.reconcile(true, true, false),
            ExternalLeaseAction::FollowLiveOn
        );
        assert!(follow.is_lease_driven_live());
        // Steady-state snapshot while still held emits None
        assert_eq!(
            follow.reconcile(true, true, true),
            ExternalLeaseAction::None
        );

        // 2. Transient ROTO <-> LPD8 handover assigned to us (`now_held == false, pending_for_us == true`) does NOT drop Live
        assert_eq!(
            follow.reconcile(false, true, true),
            ExternalLeaseAction::None
        );
        assert_eq!(
            follow.reconcile(true, true, true),
            ExternalLeaseAction::None
        );

        // 3. External LNX revokes lease (`now_held == false, pending_for_us == false`) -> FollowLiveOff
        assert_eq!(
            follow.reconcile(false, false, true),
            ExternalLeaseAction::FollowLiveOff
        );
        assert!(!follow.is_lease_driven_live());

        // 4. App-initiated `[● Live]` ON -> LNX lease acquired -> App-initiated `[● Live]` OFF does NOT echo FollowLiveOff
        assert_eq!(
            follow.reconcile(true, true, true),
            ExternalLeaseAction::None
        );
        follow.note_ui_live_change(false);
        assert_eq!(
            follow.reconcile(false, false, false),
            ExternalLeaseAction::None
        );

        // 5. App-initiated `[● Live]` ON -> LNX lease acquired -> External LNX revokes lease -> FollowLiveOff
        assert_eq!(
            follow.reconcile(true, true, true),
            ExternalLeaseAction::None
        );
        assert_eq!(
            follow.reconcile(false, false, true),
            ExternalLeaseAction::FollowLiveOff
        );

        // 6. Explicit hardware disconnect `[解除]` inside Inspector `⚙` panel keeps Virtual Rack Live
        assert_eq!(
            follow.reconcile(true, true, true),
            ExternalLeaseAction::None
        );
        follow.suppress_next_release();
        assert_eq!(
            follow.reconcile(false, false, true),
            ExternalLeaseAction::None
        );
    }
}
