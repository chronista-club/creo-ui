//! 8-knob banking, nanoKONTROL2 soft-takeover Pickup, ROTO `ParamSpec` & Touch arbitration.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::time::{Duration, Instant};

use creo_ui_gpui::{
    ControlShape, CreoSliderHardwareCue, InspectRackVariant, InspectSlotSpec, SliderSpec,
    derive_mini_lcd_label, format_mini_lcd_value, quantize_rgb_to_monochrome_led,
    quantize_rgb_to_xtouch8, tokens::Rgb as CreoRgb,
};
use lnx_gear::{gear_profile::ParamSpec, roto_palette::closest_index};
use serde_json::{Value, json};

use crate::protocol::{EditorMode, LinkField, ReviewChange, SurfaceSnapshot};

/// Runtime motorization capability of an attached physical controller.
///
/// View authors declare only logical `Knob` / `Fader` / `Button` controls; the runtime adapts:
/// - [`MotorMode::Motorized`] (ROTO-CONTROL 14-bit CC14 / X-Touch motorized faders): immediate
///   value projection with capacitive Touch arbitration.
/// - [`MotorMode::NonMotorized`] (nanoKONTROL2 / LPD8): automatic Soft-Takeover Pickup for
///   continuous `Knob` / `Fader` slots, while `Toggle` / `Trigger` buttons respond immediately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotorMode {
    Motorized,
    NonMotorized,
}

/// Canonical 5-verb contract shared between physical controllers and Inspector UI
/// (`mem_1Ci5qip7DjFcXFq2uomTGr` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InspectorVerb {
    /// 1. Target app / window switching (`SURFACE` ⇔ `[● Target ▾]`)
    Target,
    /// 2. Live / Standby mode toggle (`EDITOR` ⇔ `[● Live / ○ Standby]`)
    Mode,
    /// 3. Global or component scope / Pick (`TAB` / `PICK` ⇔ hover outline & click `SelectNode`)
    PickScope,
    /// 4. 8-control bank navigation & actuation (`< BANK` / `BANK >` + 8 slots)
    BankControls,
    /// 5. Reset values & commit diff review to VP `wire` (`RESET` / `SEND` ⇔ Send Dock)
    ResetCommit,
}

/// Typed command dispatched across the 5 canonical Inspector verbs.
#[derive(Debug, Clone, PartialEq)]
pub enum InspectorAction {
    StepTarget(i32),
    SelectTarget(String),
    ToggleMode,
    SetMode(EditorMode),
    TogglePick,
    StepScope(i32),
    SelectNode(String),
    StepBank(i32),
    ControlInput {
        slot: usize,
        norm: f64,
        motor_mode: MotorMode,
    },
    ControlTouch {
        slot: usize,
        pressed: bool,
    },
    ResetField(String),
    ResetAll,
    CommitReview,
}

impl InspectorAction {
    /// Return which of the 5 canonical verbs this action belongs to.
    #[inline]
    #[must_use]
    pub const fn verb(&self) -> InspectorVerb {
        match self {
            Self::StepTarget(_) | Self::SelectTarget(_) => InspectorVerb::Target,
            Self::ToggleMode | Self::SetMode(_) => InspectorVerb::Mode,
            Self::TogglePick | Self::StepScope(_) | Self::SelectNode(_) => InspectorVerb::PickScope,
            Self::StepBank(_) | Self::ControlInput { .. } | Self::ControlTouch { .. } => {
                InspectorVerb::BankControls
            }
            Self::ResetField(_) | Self::ResetAll | Self::CommitReview => InspectorVerb::ResetCommit,
        }
    }
}

/// Hardware-quantized color bundle derived from an optional `#RRGGBB` accent for all device tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldHardwareColors {
    pub rgb: (u8, u8, u8),
    pub roto83: u8,
    pub xtouch8: u8,
    pub monochrome_led: bool,
}

/// Quantize a field's accent color (or default shape color) across Full RGB, ROTO 83, X-Touch 8, and Mono LED.
#[must_use]
pub fn quantize_field_hardware_colors(field: &LinkField) -> FieldHardwareColors {
    let default_rgb = match field.resolved_shape() {
        ControlShape::Knob => (68, 194, 181),
        ControlShape::Fader => (90, 178, 255),
        ControlShape::Toggle => (245, 176, 65),
        ControlShape::Trigger => (255, 107, 107),
    };
    let (r, g, b) = field
        .accent
        .as_deref()
        .and_then(parse_hex_rgb)
        .unwrap_or(default_rgb);
    let creo_rgb = CreoRgb::new(r, g, b);
    FieldHardwareColors {
        rgb: (r, g, b),
        roto83: closest_index(r, g, b),
        xtouch8: quantize_rgb_to_xtouch8(creo_rgb),
        monochrome_led: quantize_rgb_to_monochrome_led(creo_rgb),
    }
}

pub const BANK_SIZE: usize = 8;
pub const ROTO_DEFAULT_SETUP: u8 = 9;
pub const ROTO_MIDI_CHANNEL: u8 = 15;
pub const ROTO_SEAT_COUNT: usize = 32;
pub const ROTO_SWITCH_CC_BASE: u8 = 64;
pub const ROTO_HOLD_DURATION: Duration = Duration::from_millis(300);
pub const PICKUP_EPS: f64 = 1.5 / 127.0;
const SAME_VALUE_EPS: f64 = 1e-6;
const MAX_PICKUP_IN_FLIGHT: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Global,
    Component,
}

impl InspectorTab {
    pub const ALL: [Self; 2] = [Self::Global, Self::Component];

    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Global => 0,
            Self::Component => 1,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Global => "全体",
            Self::Component => "部品",
        }
    }

    #[must_use]
    pub const fn from_index(idx: usize) -> Self {
        match idx % 2 {
            0 => Self::Global,
            _ => Self::Component,
        }
    }

    #[must_use]
    pub const fn step(self, delta: i32) -> Self {
        let next = (self.index() as i32 + delta).rem_euclid(2);
        Self::from_index(next as usize)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickupSlot {
    pub field_id: Option<String>,
    pub armed: bool,
    pub last_knob_norm: Option<f64>,
    /// Bounded FIFO queue of surface values we expect to observe (pre-apply value + in-flight applied values).
    /// When an async WS echo arrives matching entry `i`, entries `0..i` are retired so multi-step
    /// fast turns never self-disarm while genuine external resets back to retired values still disarm.
    pub in_flight_values: Vec<f64>,
    pub trigger_latched: bool,
}

impl PickupSlot {
    fn reconcile_surface_value(&mut self, cur: f64) -> bool {
        if !self.armed || self.in_flight_values.is_empty() {
            return true;
        }
        if let Some(pos) = self
            .in_flight_values
            .iter()
            .rposition(|v| (cur - *v).abs() <= SAME_VALUE_EPS)
        {
            if pos > 0 {
                self.in_flight_values.drain(0..pos);
            }
            true
        } else {
            false
        }
    }

    fn record_applied_value(&mut self, snapped: f64) {
        if self
            .in_flight_values
            .last()
            .is_none_or(|last| (*last - snapped).abs() > SAME_VALUE_EPS)
        {
            if self.in_flight_values.len() >= MAX_PICKUP_IN_FLIGHT {
                self.in_flight_values.remove(0);
            }
            self.in_flight_values.push(snapped);
        }
    }
}

pub fn slider_spec_for(field: &LinkField) -> SliderSpec {
    let (min, max) = field.constraints.as_ref().map_or((0.0, 100.0), |c| {
        (
            c.min.filter(|v| v.is_finite()).unwrap_or(0.0),
            c.max.filter(|v| v.is_finite()).unwrap_or(100.0),
        )
    });
    let mut spec = SliderSpec::new(min, max);
    if let Some(c) = &field.constraints {
        if let Some(step) = c.step.filter(|v| v.is_finite()) {
            spec = spec.step(step);
        }
        if let Some(unit) = &c.unit {
            spec = spec.unit(unit.clone());
        }
    }
    spec
}

pub fn field_number_value(field: &LinkField, current_val: Option<&Value>) -> f64 {
    current_val
        .and_then(Value::as_f64)
        .or_else(|| field.initial.as_f64())
        .unwrap_or(0.0)
}

fn values_differ(a: &Value, b: &Value) -> bool {
    if let (Some(fa), Some(fb)) = (a.as_f64(), b.as_f64()) {
        return (fa - fb).abs() > SAME_VALUE_EPS;
    }
    a != b
}

/// Return `true` when `field` is editable and its current value differs from `field.initial`.
#[must_use]
pub fn field_is_modified(field: &LinkField, current_val: Option<&Value>) -> bool {
    !matches!(field.field_type.as_str(), "readonly-text" | "trigger")
        && current_val.is_some_and(|cur| values_differ(cur, &field.initial))
}

/// Perceptual Figure / Ground hierarchy tier for a connected process tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceTabVisualTier {
    /// Active focused process tab (`図` — primary foreground surface).
    ActiveFigure,
    /// Non-focused process tab currently in `EditorMode::On` or holding unsent changes (`準図`).
    WarmPeer,
    /// Non-focused idle connected process (`Mode::Off` and `0` changes) — recedes quietly into `地`.
    LatentGround,
}

/// Derived display model for a single connected process tab in the 1-window parallel tab bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceTabDescriptor {
    pub surface_id: String,
    pub app_name: String,
    pub display_title: String,
    pub is_active: bool,
    pub is_mode_on: bool,
    pub is_picking: bool,
    pub change_count: usize,
    pub tier: SurfaceTabVisualTier,
}

fn short_surface_discriminator(surface_id: &str) -> &str {
    if let Some((_, suffix)) = surface_id.rsplit_once('#')
        && !suffix.is_empty()
    {
        return suffix;
    }
    let len = surface_id.len();
    if len <= 6 {
        surface_id
    } else {
        let mut idx = len - 6;
        while !surface_id.is_char_boundary(idx) && idx < len {
            idx += 1;
        }
        &surface_id[idx..]
    }
}

/// Derive concise, Figure/Ground-classified parallel process tabs from `surfaces`.
#[must_use]
pub fn build_surface_tab_descriptors(
    surfaces: &[SurfaceSnapshot],
    active_surface_id: Option<&str>,
) -> Vec<SurfaceTabDescriptor> {
    let mut app_counts: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for s in surfaces {
        *app_counts.entry(s.app.as_str()).or_insert(0) += 1;
    }

    surfaces
        .iter()
        .map(|s| {
            let is_active = active_surface_id == Some(s.surface.as_str());
            let is_mode_on = s.mode == crate::protocol::EditorMode::On;
            let change_count = collect_review_changes(s).len();
            let duplicated_app = app_counts.get(s.app.as_str()).copied().unwrap_or(0) > 1;
            let display_title = if duplicated_app {
                format!("{} · #{}", s.app, short_surface_discriminator(&s.surface))
            } else {
                s.app.clone()
            };
            let tier = if is_active {
                SurfaceTabVisualTier::ActiveFigure
            } else if is_mode_on || change_count > 0 {
                SurfaceTabVisualTier::WarmPeer
            } else {
                SurfaceTabVisualTier::LatentGround
            };

            SurfaceTabDescriptor {
                surface_id: s.surface.clone(),
                app_name: s.app.clone(),
                display_title,
                is_active,
                is_mode_on,
                is_picking: s.picking,
                change_count,
                tier,
            }
        })
        .collect()
}

/// Independent per-process tab state (scope, bank/pickup, modified filter, search, collapsed groups, target lane).
#[derive(Debug, Clone, Default)]
pub struct SurfaceTabCoreState {
    pub bank: BankController,
    pub modified_only: bool,
    pub search_open: bool,
    pub search_query: String,
    pub collapsed_groups: std::collections::HashSet<String>,
    pub selected_lane: Option<String>,
    pub local_banner: Option<String>,
    pub local_banner_expires_at: Option<std::time::Instant>,
    /// When `true`, the user explicitly navigated back to the component tree list (`部品`) via
    /// Breadcrumb, so `surf.tree` is shown even if the target surface still holds a previous `selection`.
    pub browsing_tree: bool,
    /// Tracks the last observed `surface.selection.target_id` so a fresh pick/selection automatically
    /// exits `browsing_tree` mode.
    pub last_selection_target_id: Option<String>,
    /// Tracks whether the remote surface was in `picking` mode on the previous snapshot so finishing
    /// a pick (even on the exact same `target_id`) cleanly exits `browsing_tree`.
    pub was_picking: bool,
    /// Set when Inspector itself cancels `Pick { active: false }` so the remote echo
    /// (`picking: true -> false`) is NOT mistaken for a completed pick that exits `browsing_tree`.
    pub pick_cancelled_locally: bool,
    /// Armed when `SurfaceOutbound::Picking { active: false }` arrives ahead of its companion
    /// `SurfaceOutbound::Selection` frame (GPUI `editor_host` emits them as two sequential frames).
    pub awaiting_pick_selection: bool,
}

/// Target of a single parallel scope tab (`Global`, `DeckPage`, `Theme`, or a component node in `surface.tree`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParallelScopeTabTarget {
    Global,
    /// Multi-page KDL Deck page index (`0..global_pages.len()`), synced 1:1 with hardware bank ranges.
    DeckPage(usize),
    Theme,
    Node(String),
    AllComponents,
}

/// Parallel tab descriptor rendered in the Context Bar (`Global` + each component as 1 flat tab).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParallelScopeTab {
    pub label: String,
    pub target: ParallelScopeTabTarget,
    pub active: bool,
}

fn find_tree_node_by_id<'a>(
    nodes: &'a [crate::protocol::LinkTreeNode],
    node_id: &str,
) -> Option<&'a crate::protocol::LinkTreeNode> {
    for node in nodes {
        if node.id == node_id {
            return Some(node);
        }
        if let Some(found) = find_tree_node_by_id(&node.children, node_id) {
            return Some(found);
        }
    }
    None
}

/// Synthesize an immediate local [`crate::protocol::LinkSelection`] for `node_id` from `surface.tree`
/// and `surface.fields` so `Center` and `UPPER` update on Frame 0 while `SelectNode` is in flight.
#[must_use]
pub fn synthesize_optimistic_node_selection(
    surface: &SurfaceSnapshot,
    node_id: &str,
) -> crate::protocol::LinkSelection {
    let comp_id = find_tree_node_by_id(&surface.tree, node_id)
        .map_or(node_id, |node| node.component_id.as_str());
    let node_prefix = format!("{node_id}.");
    let comp_prefix = format!("{comp_id}.");
    let css_prefix = format!("--_{comp_id}__");

    let field_ids: Vec<String> = surface
        .fields
        .iter()
        .filter(|f| {
            f.semantic != "global"
                && (f.group.as_deref() == Some(node_id)
                    || f.group.as_deref() == Some(comp_id)
                    || f.id.starts_with(&node_prefix)
                    || f.id.starts_with(&comp_prefix)
                    || f.css_var
                        .as_deref()
                        .is_some_and(|v| v.starts_with(&css_prefix)))
        })
        .map(|f| f.id.clone())
        .collect();

    crate::protocol::LinkSelection {
        target_id: node_id.to_owned(),
        field_ids,
        component_id: Some(comp_id.to_owned()),
    }
}

/// Return `true` when an incoming remote [`crate::protocol::LinkSelection`] corresponds to `desired`
/// (handling both GPUI's exact `target_id == node_id` and Web `editor-host`'s `.creo-<component>` selector).
#[must_use]
pub fn selection_matches_pending_node(
    remote: Option<&crate::protocol::LinkSelection>,
    desired: &crate::protocol::LinkSelection,
) -> bool {
    let Some(rem) = remote else {
        return false;
    };
    rem.target_id == desired.target_id
        || (rem.target_id.starts_with('.')
            && desired.component_id.is_some()
            && rem.component_id == desired.component_id)
}

const MAX_IN_FLIGHT_NODE_SELECTIONS: usize = 16;

/// Ordered FIFO reconciliation queue for in-flight `SurfaceInbound::SelectNode` requests.
///
/// Ensures rapid `A -> B -> A` (ABA) cursor movements never drop their optimistic guard prematurely
/// when an older snapshot still reporting `A` arrives before `B`'s echo, preventing `Center` and
/// `UPPER` from flickering back to `B` when the intermediate echo arrives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptimisticNodeSelectionQueue {
    baseline_remote: Option<crate::protocol::LinkSelection>,
    queue: std::collections::VecDeque<crate::protocol::LinkSelection>,
    apply_override: bool,
    expires_at: Instant,
}

impl OptimisticNodeSelectionQueue {
    #[must_use]
    pub fn new(
        current_remote: Option<&crate::protocol::LinkSelection>,
        desired: crate::protocol::LinkSelection,
        expires_at: Instant,
    ) -> Self {
        let mut queue = std::collections::VecDeque::with_capacity(4);
        queue.push_back(desired);
        Self {
            baseline_remote: current_remote.cloned(),
            queue,
            apply_override: true,
            expires_at,
        }
    }

    /// Suspend `s.selection` overriding when switching temporarily to `Theme` / `Global` / `DeckPage`
    /// while preserving in-flight `SelectNode` echo expectations so returning to a `ComponentNode`
    /// before older echoes drain cannot be fooled by stale snapshots.
    pub fn suspend_override(&mut self) {
        self.apply_override = false;
    }

    pub fn push_request(
        &mut self,
        current_remote: Option<&crate::protocol::LinkSelection>,
        desired: crate::protocol::LinkSelection,
        expires_at: Instant,
    ) {
        if self.queue.is_empty() {
            self.baseline_remote = current_remote.cloned();
        }
        if self.queue.len() >= MAX_IN_FLIGHT_NODE_SELECTIONS {
            self.queue.pop_front();
        }
        self.queue.push_back(desired);
        self.apply_override = true;
        self.expires_at = expires_at;
    }

    /// Reconcile an incoming remote `surface_selection` snapshot against queued `SelectNode` requests.
    /// Returns `true` while unconfirmed requests remain in flight (overwriting `surface_selection` with
    /// the newest desired selection when `apply_override` is active), or `false` once all queued
    /// requests have echoed or TTL expired.
    pub fn reconcile(
        &mut self,
        surface_selection: &mut Option<crate::protocol::LinkSelection>,
        now: Instant,
    ) -> bool {
        if now >= self.expires_at || self.queue.is_empty() {
            self.queue.clear();
            return false;
        }

        let matches_front = self
            .queue
            .front()
            .is_some_and(|front| selection_matches_pending_node(surface_selection.as_ref(), front));
        if matches_front {
            self.queue.pop_front();
            self.baseline_remote = surface_selection.clone();
        } else {
            let is_baseline_repeat = self.baseline_remote.as_ref().is_some_and(|base| {
                selection_matches_pending_node(surface_selection.as_ref(), base)
            });
            if !is_baseline_repeat
                && let Some(pos) = self
                    .queue
                    .iter()
                    .position(|q| selection_matches_pending_node(surface_selection.as_ref(), q))
            {
                // `tokio::sync::watch` coalesced intermediate echoes `0..pos` directly into `pos`.
                for _ in 0..=pos {
                    self.queue.pop_front();
                }
                self.baseline_remote = surface_selection.clone();
            }
        }

        let Some(latest_mut) = self.queue.back_mut() else {
            return false;
        };
        if let Some(rem) = surface_selection.as_ref()
            && selection_matches_pending_node(Some(rem), latest_mut)
            && !rem.field_ids.is_empty()
        {
            latest_mut.field_ids = rem.field_ids.clone();
        }
        if self.apply_override {
            *surface_selection = Some(latest_mut.clone());
        }
        true
    }
}

fn collect_tree_tabs_rec(
    nodes: &[crate::protocol::LinkTreeNode],
    selected_id: Option<&str>,
    out: &mut Vec<ParallelScopeTab>,
) {
    for node in nodes {
        let active = selected_id.is_some_and(|sid| sid == node.id);
        out.push(ParallelScopeTab {
            label: node.label.clone(),
            target: ParallelScopeTabTarget::Node(node.id.clone()),
            active,
        });
        if !node.children.is_empty() {
            collect_tree_tabs_rec(&node.children, selected_id, out);
        }
    }
}

/// Resolve the active 0-based index into `global_pages` for the given hardware `bank_index`.
#[must_use]
pub fn active_deck_page_index(
    global_pages: &[crate::deck::ProjectedDeckPage],
    bank_index: usize,
) -> Option<usize> {
    if global_pages.is_empty() {
        return None;
    }
    global_pages
        .iter()
        .position(|p| {
            p.bank_count > 0
                && bank_index >= p.bank_start
                && bank_index < p.bank_start.saturating_add(p.bank_count)
        })
        .or(Some(0))
}

/// Builds parallel 1-level scope tabs: `Global`, `Theme`, followed by each component node in `surface.tree`.
#[must_use]
pub fn build_parallel_scope_tabs(
    surface: &SurfaceSnapshot,
    scope: InspectorTab,
    browsing_tree: bool,
    theme_active: bool,
) -> Vec<ParallelScopeTab> {
    build_parallel_scope_tabs_for_deck(surface, scope, browsing_tree, theme_active, &[], 0)
}

/// Builds parallel 1-level scope tabs, switching to strict 1:1 KDL Deck page tabs (`Page 1..N` only,
/// keeping `1 tab == 1 bank`, while `Theme` moves to the trailing palette icon button) whenever a
/// multi-page Global Deck (`global_pages.len() > 1`) is active.
/// When no Deck is active or only 1 Global page exists, preserves the standard `Global | Theme | <components>` tabs.
#[must_use]
pub fn build_parallel_scope_tabs_for_deck(
    surface: &SurfaceSnapshot,
    scope: InspectorTab,
    browsing_tree: bool,
    theme_active: bool,
    global_pages: &[crate::deck::ProjectedDeckPage],
    bank_index: usize,
) -> Vec<ParallelScopeTab> {
    if global_pages.len() > 1 {
        let active_page = active_deck_page_index(global_pages, bank_index);
        let mut tabs: Vec<ParallelScopeTab> = global_pages
            .iter()
            .enumerate()
            .map(|(idx, page)| ParallelScopeTab {
                label: page.label.clone(),
                target: ParallelScopeTabTarget::DeckPage(idx),
                active: !theme_active && scope == InspectorTab::Global && active_page == Some(idx),
            })
            .collect();

        if !theme_active
            && scope == InspectorTab::Component
            && !browsing_tree
            && let Some(sel) = &surface.selection
        {
            tabs.push(ParallelScopeTab {
                label: sel.target_id.clone(),
                target: ParallelScopeTabTarget::Node(sel.target_id.clone()),
                active: true,
            });
        }

        return tabs;
    }

    let mut tabs = vec![
        ParallelScopeTab {
            label: "Global".to_owned(),
            target: ParallelScopeTabTarget::Global,
            active: !theme_active && scope == InspectorTab::Global,
        },
        ParallelScopeTab {
            label: "Theme".to_owned(),
            target: ParallelScopeTabTarget::Theme,
            active: theme_active,
        },
    ];

    let selected_id = if !theme_active && scope == InspectorTab::Component && !browsing_tree {
        surface.selection.as_ref().map(|s| s.target_id.as_str())
    } else {
        None
    };

    if !surface.tree.is_empty() {
        collect_tree_tabs_rec(&surface.tree, selected_id, &mut tabs);
        // If selection points to a node not present in `tree`, still expose it as a tab.
        if let Some(sid) = selected_id
            && !tabs
                .iter()
                .any(|t| matches!(&t.target, ParallelScopeTabTarget::Node(id) if id == sid))
        {
            tabs.push(ParallelScopeTab {
                label: sid.to_owned(),
                target: ParallelScopeTabTarget::Node(sid.to_owned()),
                active: true,
            });
        }
    } else if let Some(sel) = &surface.selection {
        tabs.push(ParallelScopeTab {
            label: sel.target_id.clone(),
            target: ParallelScopeTabTarget::Node(sel.target_id.clone()),
            active: !theme_active && scope == InspectorTab::Component && !browsing_tree,
        });
    } else if surface.fields.iter().any(|f| f.semantic != "global") {
        tabs.push(ParallelScopeTab {
            label: "部品".to_owned(),
            target: ParallelScopeTabTarget::AllComponents,
            active: !theme_active && scope == InspectorTab::Component,
        });
    }

    tabs
}

/// Interactive action triggered when clicking a segment in the Inspector Breadcrumb bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreadcrumbAction {
    /// Switch to Global (`全体`) scope.
    SelectGlobal,
    /// Switch to Component (`部品`) scope and return to the component tree list.
    ShowComponentTree,
    /// Jump to an ancestor node inside `surface.tree`.
    SelectTreeNode(String),
}

/// Single rendered segment in the Inspector Breadcrumb bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbItem {
    pub label: String,
    pub action: Option<BreadcrumbAction>,
    pub is_current: bool,
}

fn find_tree_path_rec(
    nodes: &[crate::protocol::LinkTreeNode],
    target_id: &str,
    component_id: Option<&str>,
    match_by_component: bool,
    out: &mut Vec<(String, String)>,
) -> bool {
    for node in nodes {
        let matched = if match_by_component {
            component_id.is_some_and(|cid| node.component_id == cid)
        } else {
            node.id == target_id
        };
        out.push((node.id.clone(), node.label.clone()));
        if matched
            || find_tree_path_rec(
                &node.children,
                target_id,
                component_id,
                match_by_component,
                out,
            )
        {
            return true;
        }
        out.pop();
    }
    false
}

/// Resolves the `(node_id, label)` ancestor chain from root to the selected component inside `tree`.
#[must_use]
pub fn resolve_tree_breadcrumb_path(
    tree: &[crate::protocol::LinkTreeNode],
    target_id: &str,
    component_id: Option<&str>,
) -> Vec<(String, String)> {
    let mut path = Vec::new();
    if find_tree_path_rec(tree, target_id, component_id, false, &mut path) {
        return path;
    }
    path.clear();
    if component_id.is_some() && find_tree_path_rec(tree, target_id, component_id, true, &mut path)
    {
        return path;
    }
    Vec::new()
}

/// Builds the compact clickable Breadcrumb trail (`Global` or `Global › Ancestor › Selected`).
/// The application name is already shown in the Titlebar switcher, so omitting it preserves
/// horizontal breathing room at narrow (`380–450px`, 1/3-screen) widths.
#[must_use]
pub fn build_breadcrumbs(
    surface: &SurfaceSnapshot,
    scope: InspectorTab,
    browsing_tree: bool,
) -> Vec<BreadcrumbItem> {
    match scope {
        InspectorTab::Global => vec![BreadcrumbItem {
            label: "Global".to_owned(),
            action: None,
            is_current: true,
        }],
        InspectorTab::Component => {
            let mut items = vec![BreadcrumbItem {
                label: "Global".to_owned(),
                action: Some(BreadcrumbAction::SelectGlobal),
                is_current: false,
            }];
            let effective_sel = if browsing_tree {
                None
            } else {
                surface.selection.as_ref()
            };
            if let Some(sel) = effective_sel {
                let path = resolve_tree_breadcrumb_path(
                    &surface.tree,
                    &sel.target_id,
                    sel.component_id.as_deref(),
                );
                if path.is_empty() {
                    items.push(BreadcrumbItem {
                        label: sel.target_id.clone(),
                        action: None,
                        is_current: true,
                    });
                } else {
                    let last_idx = path.len() - 1;
                    for (idx, (nid, nlabel)) in path.into_iter().enumerate() {
                        let is_last = idx == last_idx;
                        items.push(BreadcrumbItem {
                            label: nlabel,
                            action: if is_last {
                                None
                            } else {
                                Some(BreadcrumbAction::SelectTreeNode(nid))
                            },
                            is_current: is_last,
                        });
                    }
                }
            } else {
                items.push(BreadcrumbItem {
                    label: "一覧".to_owned(),
                    action: None,
                    is_current: true,
                });
            }
            items
        }
    }
}

const LOCAL_BANNER_TTL: std::time::Duration = std::time::Duration::from_secs(5);

impl SurfaceTabCoreState {
    /// Switches scope tab and clears `browsing_tree` when returning to `Global`.
    pub fn set_tab(&mut self, tab: InspectorTab) {
        self.bank.set_tab(tab);
        if tab == InspectorTab::Global {
            self.browsing_tree = false;
            self.awaiting_pick_selection = false;
        }
    }

    /// Steps scope tab (`Global` <-> `Component`) and clears `browsing_tree` when returning to `Global`.
    pub fn step_tab(&mut self, delta: i32) {
        self.bank.step_tab(delta);
        if self.bank.tab == InspectorTab::Global {
            self.browsing_tree = false;
            self.awaiting_pick_selection = false;
        }
    }

    /// Reconcile an incoming remote `picking` / `selection` snapshot edge against local cursor state.
    ///
    /// Handles both single-snapshot `(picking: false, selection: B)` updates and GPUI `editor_host`'s
    /// split two-frame `Picking(false)` (still carrying old `selection: A` or `None`) followed by
    /// `Selection(B)`, returning `(promote_component_and_clear_pending, reseed_vcm_cursor)`.
    pub fn consume_external_pick_or_selection(
        &mut self,
        was_picking: bool,
        is_picking: bool,
        has_in_flight_local_select: bool,
        prev_raw: Option<&crate::protocol::LinkSelection>,
        next_raw: Option<&crate::protocol::LinkSelection>,
        theme_active: bool,
    ) -> (bool, bool) {
        if is_picking {
            self.awaiting_pick_selection = false;
            return (false, false);
        }
        let raw_changed = prev_raw != next_raw;
        if was_picking && !self.pick_cancelled_locally {
            if !raw_changed || next_raw.is_none() {
                self.awaiting_pick_selection = true;
            } else {
                self.awaiting_pick_selection = false;
            }
            if next_raw.is_some() {
                self.set_tab(InspectorTab::Component);
                self.browsing_tree = false;
                return (true, true);
            }
            return (true, false);
        }
        if self.awaiting_pick_selection && raw_changed {
            self.awaiting_pick_selection = false;
            if next_raw.is_some() {
                self.set_tab(InspectorTab::Component);
                self.browsing_tree = false;
                return (true, true);
            }
            return (false, false);
        }
        if !has_in_flight_local_select
            && raw_changed
            && next_raw.is_some()
            && !theme_active
            && self.bank.tab == InspectorTab::Component
            && !self.browsing_tree
        {
            return (false, true);
        }
        (false, false)
    }

    /// Syncs `last_selection_target_id` and `was_picking` with the remote surface snapshot.
    /// Exits `browsing_tree` when a new selection arrives OR when `picking` finishes (`true -> false`)
    /// with an active selection (including re-picking the same `target_id`).
    pub fn sync_remote_selection(&mut self, current_target_id: Option<&str>, is_picking: bool) {
        let next = current_target_id.map(ToOwned::to_owned);
        let finished_pick =
            self.was_picking && !is_picking && next.is_some() && !self.pick_cancelled_locally;
        if next != self.last_selection_target_id {
            if next.is_some() {
                self.browsing_tree = false;
            }
            self.last_selection_target_id = next;
        } else if finished_pick {
            self.browsing_tree = false;
        }
        if !is_picking {
            self.pick_cancelled_locally = false;
        }
        self.was_picking = is_picking;
    }

    /// Single source of truth for visible fields in the active scope (shared by UI list, banks, and hardware projection).
    #[must_use]
    pub fn visible_fields<'a>(&self, surface: &'a SurfaceSnapshot) -> Vec<&'a LinkField> {
        if self.bank.tab == InspectorTab::Component && self.browsing_tree {
            let mut fields: Vec<&'a LinkField> = surface
                .fields
                .iter()
                .filter(|f| f.semantic != "global")
                .collect();
            fields.sort_by_key(|f| f.order.unwrap_or(0));
            fields
        } else {
            self.bank.visible_fields(surface)
        }
    }

    /// Single source of truth for hardware-bindable control fields (consistent with `visible_fields`).
    /// Includes continuous numbers plus discrete `boolean`, `trigger`, and 2..=16 `select` controls so
    /// 8-slot bank positions stay invariant across `Motorized` and `NonMotorized` hardware.
    #[must_use]
    pub fn knob_fields<'a>(
        &self,
        surface: &'a SurfaceSnapshot,
        _include_discrete: bool,
    ) -> Vec<&'a LinkField> {
        self.visible_fields(surface)
            .into_iter()
            .filter(|f| is_hardware_bindable_field(f))
            .collect()
    }

    /// Resolve 8-slot page-aligned hardware/bank slots for the active scope, honoring optional
    /// KDL Deck slot layouts (`global_slots` / `node_slots`) when present.
    #[must_use]
    pub fn knob_slots<'a>(
        &self,
        surface: &'a SurfaceSnapshot,
        global_slots: Option<&[Option<String>]>,
        node_slots: &std::collections::HashMap<String, Vec<Option<String>>>,
    ) -> Vec<Option<&'a LinkField>> {
        let custom_ids = match self.bank.tab {
            InspectorTab::Global => global_slots,
            InspectorTab::Component if !self.browsing_tree => surface
                .selection
                .as_ref()
                .and_then(|sel| node_slots.get(&sel.target_id).map(Vec::as_slice)),
            InspectorTab::Component => None,
        };
        if let Some(slot_ids) = custom_ids {
            let by_id: std::collections::HashMap<&str, &'a LinkField> =
                surface.fields.iter().map(|f| (f.id.as_str(), f)).collect();
            return slot_ids
                .iter()
                .map(|opt| {
                    opt.as_deref()
                        .and_then(|id| by_id.get(id).copied())
                        .filter(|f| is_hardware_bindable_field(f))
                })
                .collect();
        }
        self.knob_fields(surface, true)
            .into_iter()
            .map(Some)
            .collect()
    }
    /// Return fields visible in the current scope (`Global` / `Component`), filtered by `modified_only` and `search_query`.
    #[must_use]
    pub fn filtered_fields<'a>(&self, surface: &'a SurfaceSnapshot) -> Vec<&'a LinkField> {
        let query = self.search_query.trim().to_ascii_lowercase();
        let has_query = !query.is_empty();
        self.visible_fields(surface)
            .into_iter()
            .filter(|f| {
                if self.modified_only && !field_is_modified(f, surface.values.get(&f.id)) {
                    return false;
                }
                if has_query {
                    let in_label = f.label.to_ascii_lowercase().contains(&query);
                    let in_id = f.id.to_ascii_lowercase().contains(&query);
                    let in_group = f
                        .group
                        .as_ref()
                        .is_some_and(|g| g.to_ascii_lowercase().contains(&query));
                    let in_var = f
                        .css_var
                        .as_ref()
                        .is_some_and(|v| v.to_ascii_lowercase().contains(&query));
                    if !(in_label || in_id || in_group || in_var) {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    pub fn toggle_group_collapsed(&mut self, group: &str) {
        if !self.collapsed_groups.remove(group) {
            self.collapsed_groups.insert(group.to_owned());
        }
    }

    pub fn set_banner(&mut self, message: impl Into<String>, now: std::time::Instant) {
        self.local_banner = Some(message.into());
        self.local_banner_expires_at = Some(now + LOCAL_BANNER_TTL);
    }

    pub fn clear_banner(&mut self) {
        self.local_banner = None;
        self.local_banner_expires_at = None;
    }

    pub fn expire_banner_if_due(&mut self, now: std::time::Instant) -> bool {
        if self.local_banner_expires_at.is_some_and(|exp| now >= exp) {
            self.clear_banner();
            true
        } else {
            false
        }
    }
}

/// Store managing isolated `SurfaceTabCoreState` per connected process (`surface_id`) and active tab selection.
#[derive(Debug, Clone, Default)]
pub struct SurfaceTabStore {
    tabs: std::collections::HashMap<String, SurfaceTabCoreState>,
    selected_surface_id: Option<String>,
    pending_focus_surface: Option<String>,
}

impl SurfaceTabStore {
    #[must_use]
    pub fn state_mut(&mut self, surface_id: &str) -> &mut SurfaceTabCoreState {
        self.tabs.entry(surface_id.to_owned()).or_default()
    }

    #[must_use]
    pub fn state(&self, surface_id: &str) -> Option<&SurfaceTabCoreState> {
        self.tabs.get(surface_id)
    }

    /// Select an already-connected surface tab explicitly (clears any pending `--surface` / IPC focus).
    pub fn select_surface(&mut self, surface_id: impl Into<String>) {
        let id = surface_id.into();
        self.tabs.entry(id.clone()).or_default();
        self.pending_focus_surface = None;
        self.selected_surface_id = Some(id);
    }

    /// Queue a `--surface` / IPC `ACTIVATE` focus target that survives intermediate renders until that surface connects.
    pub fn request_focus_surface(&mut self, surface_or_app: impl Into<String>) {
        let target = surface_or_app.into();
        let trimmed = target.trim();
        if !trimmed.is_empty() {
            self.pending_focus_surface = Some(trimmed.to_owned());
        }
    }

    /// Expire any due per-tab banners across all tabs; returns `true` if at least one banner expired.
    pub fn expire_banners(&mut self, now: std::time::Instant) -> bool {
        let mut expired = false;
        for st in self.tabs.values_mut() {
            if st.expire_banner_if_due(now) {
                expired = true;
            }
        }
        expired
    }

    /// Prune per-tab state for disconnected `/link` surfaces.
    pub fn retain_surfaces(&mut self, live_ids: &std::collections::HashSet<String>) {
        self.tabs.retain(|k, _| live_ids.contains(k));
    }

    /// Cycle across connected process tabs by `delta` (`-1` / `+1`, e.g. ROTO `SURFACE` button or nK2 `TRACK ◀/▶`).
    pub fn step_surface(
        &mut self,
        surfaces: &[SurfaceSnapshot],
        hub_active: Option<&str>,
        delta: i32,
    ) -> Option<String> {
        if surfaces.is_empty() {
            return None;
        }
        let current_id = self.resolve_active_surface_id(surfaces, hub_active);
        let cur_idx = current_id
            .as_deref()
            .and_then(|id| surfaces.iter().position(|s| s.surface == id))
            .unwrap_or(0);
        let next_idx = (cur_idx as i32 + delta).rem_euclid(surfaces.len() as i32) as usize;
        let next_id = surfaces[next_idx].surface.clone();
        self.select_surface(next_id.clone());
        Some(next_id)
    }

    /// Resolve the active process tab ID, promoting any pending `--surface` / IPC focus once connected.
    pub fn resolve_active_surface_id(
        &mut self,
        surfaces: &[SurfaceSnapshot],
        hub_active: Option<&str>,
    ) -> Option<String> {
        if surfaces.is_empty() {
            return None;
        }
        if let Some(pending) = &self.pending_focus_surface
            && let Some(matched) = surfaces
                .iter()
                .find(|s| s.surface == *pending || s.app == *pending)
        {
            let resolved = matched.surface.clone();
            self.tabs.entry(resolved.clone()).or_default();
            self.selected_surface_id = Some(resolved.clone());
            self.pending_focus_surface = None;
            return Some(resolved);
        }
        if let Some(sel) = &self.selected_surface_id
            && surfaces.iter().any(|s| &s.surface == sel)
        {
            return Some(sel.clone());
        }
        if let Some(hub_id) = hub_active
            && surfaces.iter().any(|s| s.surface == hub_id)
        {
            self.selected_surface_id = Some(hub_id.to_owned());
            return Some(hub_id.to_owned());
        }
        let fallback = surfaces
            .iter()
            .find(|s| s.mode == crate::protocol::EditorMode::On)
            .unwrap_or(&surfaces[0])
            .surface
            .clone();
        self.selected_surface_id = Some(fallback.clone());
        Some(fallback)
    }
}

#[must_use]
pub fn collect_review_changes(surface: &SurfaceSnapshot) -> Vec<ReviewChange> {
    let mut out = Vec::new();
    for field in &surface.fields {
        if matches!(field.field_type.as_str(), "readonly-text" | "trigger") {
            continue;
        }
        let Some(current) = surface.values.get(&field.id) else {
            continue;
        };
        if values_differ(current, &field.initial) {
            out.push(ReviewChange {
                id: field.id.clone(),
                label: field.label.clone(),
                css_var: field.css_var.clone(),
                initial: field.initial.clone(),
                value: current.clone(),
            });
        }
    }
    out
}

/// Review 送信の実行条件（変更が 1 件以上あるか、空白以外の 1 行メモが入力されていること）。
#[must_use]
pub fn can_submit_review(changes: &[ReviewChange], note: &str) -> bool {
    !changes.is_empty() || !note.trim().is_empty()
}

/// Structured Review destination candidate injected by an embedding host (e.g. VP `VpShell`
/// repo/session list) so the Review Dock displays human-readable `(<group>) <short_label>`
/// labels and a 2-tier grouped picker instead of raw wire addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewTargetCandidate {
    /// Grouping label such as repository display name (e.g. `"Vantage Point"`, `"creo-ui"`).
    pub group: String,
    /// Engine / session short handle (e.g. `"agy@smT"`, `"claude@a1b"`, `"Lead"`).
    pub short_label: String,
    /// Optional descriptive subtitle (e.g. Japanese session title).
    pub detail: Option<String>,
    /// Actual VP wire address sent on Review commit (e.g. `"agent@vantage-point"`).
    pub wire_address: String,
    /// `true` when this candidate is the host's currently focused session.
    pub focused: bool,
    /// `true` for actively running sessions; `false` for idle/standby repos.
    pub running: bool,
}

impl ReviewTargetCandidate {
    /// Canonical compact label shown on the Review Dock button: `(<group>) <short_label>`.
    #[must_use]
    pub fn display_label(&self) -> String {
        let group = self.group.trim();
        let short = self.short_label.trim();
        if !group.is_empty() && !short.is_empty() {
            format!("({group}) {short}")
        } else if !short.is_empty() {
            short.to_owned()
        } else if !group.is_empty() {
            group.to_owned()
        } else {
            self.wire_address.trim().to_owned()
        }
    }

    /// Primary row label inside a grouped running section, falling back to `display_label()`.
    #[must_use]
    pub fn row_label(&self) -> String {
        let short = self.short_label.trim();
        if !short.is_empty() {
            short.to_owned()
        } else {
            self.display_label()
        }
    }
}

/// Resolved Review destination for display & dispatch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedReviewTarget {
    pub wire_address: String,
    pub display_label: String,
    pub is_manual_override: bool,
    pub is_focused: bool,
}

/// Two-tier grouped view of [`ReviewTargetCandidate`]s (running sessions grouped by repo + standby repos).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupedReviewTargets<'a> {
    pub running_groups: Vec<(&'a str, Vec<&'a ReviewTargetCandidate>)>,
    pub idle_targets: Vec<&'a ReviewTargetCandidate>,
}

/// Group [`ReviewTargetCandidate`]s into running-by-repo groups (preserving first-seen group order)
/// and standby/idle targets.
#[must_use]
pub fn group_review_targets(targets: &[ReviewTargetCandidate]) -> GroupedReviewTargets<'_> {
    let mut running_groups: Vec<(&str, Vec<&ReviewTargetCandidate>)> = Vec::new();
    let mut idle_targets: Vec<&ReviewTargetCandidate> = Vec::new();

    for cand in targets {
        if cand.running {
            let group_key = cand.group.trim();
            if let Some((_, list)) = running_groups.iter_mut().find(|(g, _)| *g == group_key) {
                list.push(cand);
            } else {
                running_groups.push((group_key, vec![cand]));
            }
        } else {
            idle_targets.push(cand);
        }
    }

    GroupedReviewTargets {
        running_groups,
        idle_targets,
    }
}

/// Resolve the active Review destination from structured `targets` (when non-empty),
/// honoring an explicit `manual_override` first, then the host-`focused` session,
/// then `default_review_lane`, then the first running or first available candidate.
#[must_use]
pub fn resolve_review_target(
    targets: &[ReviewTargetCandidate],
    manual_override: Option<&str>,
    default_review_lane: Option<&str>,
) -> Option<ResolvedReviewTarget> {
    if targets.is_empty() {
        return None;
    }

    if let Some(override_addr) = manual_override
        && let Some(cand) = targets.iter().find(|c| c.wire_address == override_addr)
    {
        return Some(ResolvedReviewTarget {
            wire_address: cand.wire_address.clone(),
            display_label: cand.display_label(),
            is_manual_override: !cand.focused,
            is_focused: cand.focused,
        });
    }

    if let Some(focused) = targets.iter().find(|c| c.focused) {
        return Some(ResolvedReviewTarget {
            wire_address: focused.wire_address.clone(),
            display_label: focused.display_label(),
            is_manual_override: false,
            is_focused: true,
        });
    }

    if let Some(def) = default_review_lane.map(str::trim).filter(|s| !s.is_empty())
        && let Some(cand) = targets.iter().find(|c| c.wire_address == def)
    {
        return Some(ResolvedReviewTarget {
            wire_address: cand.wire_address.clone(),
            display_label: cand.display_label(),
            is_manual_override: false,
            is_focused: cand.focused,
        });
    }

    let fallback = targets
        .iter()
        .find(|c| c.running)
        .or_else(|| targets.first())?;
    Some(ResolvedReviewTarget {
        wire_address: fallback.wire_address.clone(),
        display_label: fallback.display_label(),
        is_manual_override: false,
        is_focused: fallback.focused,
    })
}

/// 接続中 Surface の `全体` (`global`) / `部品` (`component` または選択中部品) の表示対象件数を返す。
#[must_use]
pub fn count_scope_fields(surface: &SurfaceSnapshot, browsing_tree: bool) -> (usize, usize) {
    let global_count = surface
        .fields
        .iter()
        .filter(|f| f.semantic == "global")
        .count();
    let effective_sel = if browsing_tree {
        None
    } else {
        surface.selection.as_ref()
    };
    let component_count = if let Some(sel) = effective_sel {
        surface
            .fields
            .iter()
            .filter(|f| sel.field_ids.contains(&f.id))
            .count()
    } else {
        surface
            .fields
            .iter()
            .filter(|f| f.semantic != "global")
            .count()
    };
    (global_count, component_count)
}

/// コンテキストバーの `全体` / `部品` セグメント表示ラベルを件数付きで生成する。
#[must_use]
pub fn format_scope_tab_labels(surface: &SurfaceSnapshot, browsing_tree: bool) -> [String; 2] {
    let (global_count, component_count) = count_scope_fields(surface, browsing_tree);
    [
        format!("全体 {global_count}"),
        format!("部品 {component_count}"),
    ]
}

#[derive(Debug, Clone)]
pub struct BankController {
    pub tab: InspectorTab,
    pub bank_index: usize,
    pub pickup: [PickupSlot; BANK_SIZE],
    pub roto_touched: [bool; BANK_SIZE],
    pub pad_touch: [f32; BANK_SIZE],
    pub pad_touch_active: [bool; BANK_SIZE],
}

impl Default for BankController {
    fn default() -> Self {
        Self {
            tab: InspectorTab::Global,
            bank_index: 0,
            pickup: std::array::from_fn(|_| PickupSlot::default()),
            roto_touched: [false; BANK_SIZE],
            pad_touch: [0.0; BANK_SIZE],
            pad_touch_active: [false; BANK_SIZE],
        }
    }
}

#[inline]
#[must_use]
pub fn is_hardware_bindable_field(f: &LinkField) -> bool {
    match f.field_type.as_str() {
        "number" | "boolean" | "trigger" => true,
        "select" => f
            .constraints
            .as_ref()
            .and_then(|c| c.options.as_ref())
            .is_some_and(|opts| (2..=16).contains(&opts.len())),
        _ => false,
    }
}

impl BankController {
    pub fn reset_pickup(&mut self) {
        self.pickup = std::array::from_fn(|_| PickupSlot::default());
        self.pad_touch = [0.0; BANK_SIZE];
        self.pad_touch_active = [false; BANK_SIZE];
    }

    /// Update continuous pad touch / pressure (`0.0..=1.0`) and active touch gate for `slot` (`0..8`).
    /// Returns `true` when the visual/LED touch state changed enough to warrant a UI/hardware sync.
    pub fn set_slot_touch(&mut self, slot: usize, norm: f64, active: bool) -> bool {
        if slot >= BANK_SIZE {
            return false;
        }
        let next_touch = if active && norm.is_finite() {
            (norm.clamp(0.0, 1.0)) as f32
        } else {
            0.0
        };
        let prev_touch = self.pad_touch[slot];
        let prev_active = self.pad_touch_active[slot];
        if prev_active == active && (prev_touch - next_touch).abs() < 0.002 {
            return false;
        }
        self.pad_touch[slot] = next_touch;
        self.pad_touch_active[slot] = active;
        true
    }

    pub fn set_tab(&mut self, tab: InspectorTab) {
        if self.tab != tab {
            self.tab = tab;
            self.bank_index = 0;
            self.reset_pickup();
        }
    }

    pub fn step_tab(&mut self, delta: i32) {
        self.set_tab(self.tab.step(delta));
    }

    #[must_use]
    pub fn visible_fields<'a>(&self, surface: &'a SurfaceSnapshot) -> Vec<&'a LinkField> {
        let mut fields: Vec<&'a LinkField> = match self.tab {
            InspectorTab::Global => surface
                .fields
                .iter()
                .filter(|f| f.semantic == "global")
                .collect(),
            InspectorTab::Component => {
                if let Some(sel) = &surface.selection {
                    surface
                        .fields
                        .iter()
                        .filter(|f| sel.field_ids.contains(&f.id))
                        .collect()
                } else {
                    surface
                        .fields
                        .iter()
                        .filter(|f| f.semantic != "global")
                        .collect()
                }
            }
        };
        fields.sort_by_key(|f| f.order.unwrap_or(0));
        fields
    }

    #[must_use]
    pub fn knob_fields<'a>(
        &self,
        surface: &'a SurfaceSnapshot,
        _include_discrete: bool,
    ) -> Vec<&'a LinkField> {
        self.visible_fields(surface)
            .into_iter()
            .filter(|f| is_hardware_bindable_field(f))
            .collect()
    }

    #[must_use]
    pub fn bank_count(&self, knob_fields_len: usize) -> usize {
        knob_fields_len.div_ceil(BANK_SIZE)
    }

    #[must_use]
    pub fn clamped_bank_index(&self, knob_fields_len: usize) -> usize {
        let count = self.bank_count(knob_fields_len);
        if count == 0 {
            0
        } else {
            self.bank_index.min(count - 1)
        }
    }

    #[must_use]
    pub fn active_bank_slice<'a>(&self, knob_fields: &[&'a LinkField]) -> Vec<&'a LinkField> {
        if knob_fields.is_empty() {
            return Vec::new();
        }
        let idx = self.clamped_bank_index(knob_fields.len());
        let start = idx * BANK_SIZE;
        let end = (start + BANK_SIZE).min(knob_fields.len());
        knob_fields[start..end].to_vec()
    }

    #[must_use]
    pub fn active_bank_slots<'a>(
        &self,
        knob_slots: &[Option<&'a LinkField>],
    ) -> Vec<Option<&'a LinkField>> {
        if knob_slots.is_empty() {
            return Vec::new();
        }
        let idx = self.clamped_bank_index(knob_slots.len());
        let start = idx * BANK_SIZE;
        let end = (start + BANK_SIZE).min(knob_slots.len());
        knob_slots[start..end].to_vec()
    }

    pub fn step_bank(&mut self, delta: i32, knob_fields_len: usize) {
        let count = self.bank_count(knob_fields_len);
        if count == 0 {
            self.bank_index = 0;
            return;
        }
        let cur = self.clamped_bank_index(knob_fields_len) as i32;
        let next = (cur + delta).clamp(0, (count - 1) as i32) as usize;
        if next != self.bank_index {
            self.bank_index = next;
            self.reset_pickup();
        }
    }

    /// Jump directly to a specific 0-based hardware bank (clamped to valid range), resetting pickup if changed.
    pub fn set_bank_index(&mut self, index: usize, knob_fields_len: usize) -> bool {
        let count = self.bank_count(knob_fields_len);
        let next = if count == 0 { 0 } else { index.min(count - 1) };
        if next != self.bank_index {
            self.bank_index = next;
            self.reset_pickup();
            true
        } else {
            false
        }
    }

    pub fn sync_bank_slots(&mut self, bank_fields: &[&LinkField], surface: &SurfaceSnapshot) {
        let slots: Vec<Option<&LinkField>> = bank_fields.iter().copied().map(Some).collect();
        self.sync_bank_option_slots(&slots, surface);
    }

    pub fn sync_bank_option_slots(
        &mut self,
        bank_slots: &[Option<&LinkField>],
        surface: &SurfaceSnapshot,
    ) {
        for (slot_idx, slot) in self.pickup.iter_mut().enumerate().take(BANK_SIZE) {
            let field_opt = bank_slots.get(slot_idx).copied().flatten();
            let expected_id = field_opt.map(|f| f.id.as_str());
            if slot.field_id.as_deref() != expected_id {
                *slot = PickupSlot {
                    field_id: expected_id.map(str::to_owned),
                    ..PickupSlot::default()
                };
                self.pad_touch[slot_idx] = 0.0;
                self.pad_touch_active[slot_idx] = false;
                continue;
            }
            if field_opt.is_none() {
                self.pad_touch[slot_idx] = 0.0;
                self.pad_touch_active[slot_idx] = false;
            }
            if let Some(field) = field_opt
                && field.field_type == "number"
                && slot.armed
            {
                let cur = field_number_value(field, surface.values.get(&field.id));
                if !slot.reconcile_surface_value(cur) {
                    *slot = PickupSlot {
                        field_id: Some(field.id.clone()),
                        ..PickupSlot::default()
                    };
                }
            }
        }
    }

    pub fn apply_pickup_knob(
        &mut self,
        slot: usize,
        knob_norm: f64,
        field: &LinkField,
        current_val: Option<&Value>,
    ) -> Option<Value> {
        if slot >= BANK_SIZE || field.field_type != "number" || !knob_norm.is_finite() {
            return None;
        }
        let norm = knob_norm.clamp(0.0, 1.0);
        let spec = slider_spec_for(field);
        let cur_num = field_number_value(field, current_val);

        if self.pickup[slot].field_id.as_deref() != Some(field.id.as_str()) {
            self.pickup[slot] = PickupSlot {
                field_id: Some(field.id.clone()),
                ..PickupSlot::default()
            };
        }

        if self.pickup[slot].armed && !self.pickup[slot].reconcile_surface_value(cur_num) {
            self.pickup[slot] = PickupSlot {
                field_id: Some(field.id.clone()),
                ..PickupSlot::default()
            };
        }

        let target_norm = spec.normalize(cur_num);
        if !self.pickup[slot].armed {
            let prev = self.pickup[slot].last_knob_norm;
            let crossed = prev.is_some_and(|p| {
                (p <= target_norm && norm >= target_norm)
                    || (p >= target_norm && norm <= target_norm)
            });
            let close = (norm - target_norm).abs() <= PICKUP_EPS;
            self.pickup[slot].last_knob_norm = Some(norm);
            if !crossed && !close {
                return None;
            }
            self.pickup[slot].armed = true;
            self.pickup[slot].in_flight_values.clear();
            self.pickup[slot].in_flight_values.push(cur_num);
        } else {
            self.pickup[slot].last_knob_norm = Some(norm);
        }

        let snapped = spec.denormalize_and_snap(norm);
        self.pickup[slot].record_applied_value(snapped);
        Some(json!(snapped))
    }

    pub fn apply_roto_knob(
        &mut self,
        slot: usize,
        knob_norm: f64,
        field: &LinkField,
    ) -> Option<Value> {
        if slot >= BANK_SIZE || !knob_norm.is_finite() {
            return None;
        }
        let norm = knob_norm.clamp(0.0, 1.0);
        match field.field_type.as_str() {
            "number" => {
                let spec = slider_spec_for(field);
                let snapped = spec.denormalize_and_snap(norm);
                self.pickup[slot] = PickupSlot {
                    field_id: Some(field.id.clone()),
                    armed: true,
                    last_knob_norm: Some(norm),
                    in_flight_values: vec![snapped],
                    trigger_latched: false,
                };
                Some(json!(snapped))
            }
            "boolean" => Some(json!(norm >= 0.5)),
            "trigger" => {
                if self.pickup[slot].field_id.as_deref() != Some(field.id.as_str()) {
                    self.pickup[slot] = PickupSlot {
                        field_id: Some(field.id.clone()),
                        ..PickupSlot::default()
                    };
                }
                if norm >= 0.5 {
                    if !self.pickup[slot].trigger_latched {
                        self.pickup[slot].trigger_latched = true;
                        Some(json!(true))
                    } else {
                        None
                    }
                } else {
                    self.pickup[slot].trigger_latched = false;
                    None
                }
            }
            "select" => {
                let opts = field.constraints.as_ref()?.options.as_ref()?;
                if opts.is_empty() {
                    return None;
                }
                let idx = ((norm * ((opts.len() - 1) as f64)).round() as usize).min(opts.len() - 1);
                Some(json!(opts[idx]))
            }
            _ => None,
        }
    }

    /// Apply an on-screen virtual knob drag (`InspectRack`) without falsely arming or overwriting
    /// a non-motorized physical controller's Soft-Takeover Pickup position (`last_knob_norm`).
    ///
    /// Disarms `pickup[slot]` on `"number"` fields while preserving `last_knob_norm` so leased
    /// LPD8 / nanoKONTROL2 knobs keep their Soft-Takeover Pickup guard (and amber ghost dot),
    /// while leased ROTO-CONTROL motors still track immediately via `build_roto_target_norms_from_slots`.
    pub fn apply_virtual_rack_knob(
        &mut self,
        slot: usize,
        knob_norm: f64,
        field: &LinkField,
    ) -> Option<Value> {
        if slot >= BANK_SIZE || !knob_norm.is_finite() {
            return None;
        }
        let norm = knob_norm.clamp(0.0, 1.0);
        match field.field_type.as_str() {
            "number" => {
                let spec = slider_spec_for(field);
                let snapped = spec.denormalize_and_snap(norm);
                if self.pickup[slot].field_id.as_deref() == Some(field.id.as_str()) {
                    self.pickup[slot].armed = false;
                    self.pickup[slot].in_flight_values.clear();
                } else {
                    self.pickup[slot] = PickupSlot {
                        field_id: Some(field.id.clone()),
                        ..PickupSlot::default()
                    };
                }
                Some(json!(snapped))
            }
            "boolean" => Some(json!(norm >= 0.5)),
            "trigger" => {
                if self.pickup[slot].field_id.as_deref() != Some(field.id.as_str()) {
                    self.pickup[slot] = PickupSlot {
                        field_id: Some(field.id.clone()),
                        ..PickupSlot::default()
                    };
                }
                if norm >= 0.5 {
                    if !self.pickup[slot].trigger_latched {
                        self.pickup[slot].trigger_latched = true;
                        Some(json!(true))
                    } else {
                        None
                    }
                } else {
                    self.pickup[slot].trigger_latched = false;
                    None
                }
            }
            "select" => {
                let opts = field.constraints.as_ref()?.options.as_ref()?;
                if opts.is_empty() {
                    return None;
                }
                let idx = ((norm * ((opts.len() - 1) as f64)).round() as usize).min(opts.len() - 1);
                Some(json!(opts[idx]))
            }
            _ => None,
        }
    }

    /// Unified motorized/non-motorized hardware adaptation entry point (`mem_1Ci5qip7DjFcXFq2uomTGr` §2.3):
    /// - [`MotorMode::Motorized`] (ROTO / X-Touch): immediate direct tracking without Pickup lag.
    /// - [`MotorMode::NonMotorized`] (nanoKONTROL2 / LPD8): inserts Soft-Takeover Pickup for
    ///   continuous `Knob` / `Fader` shapes while letting `Toggle` / `Trigger` buttons respond immediately.
    pub fn apply_control_input(
        &mut self,
        slot: usize,
        norm: f64,
        field: &LinkField,
        current_val: Option<&Value>,
        motor_mode: MotorMode,
    ) -> Option<Value> {
        if slot >= BANK_SIZE || !norm.is_finite() {
            return None;
        }
        match motor_mode {
            MotorMode::Motorized => self.apply_roto_knob(slot, norm, field),
            MotorMode::NonMotorized => {
                if field.field_type == "number"
                    && field.resolved_shape().needs_pickup_when_non_motorized()
                {
                    self.apply_pickup_knob(slot, norm, field, current_val)
                } else {
                    self.apply_roto_knob(slot, norm, field)
                }
            }
        }
    }

    pub fn set_roto_touch(&mut self, slot: usize, pressed: bool) {
        if slot < BANK_SIZE {
            self.roto_touched[slot] = pressed;
        }
    }

    #[must_use]
    pub fn should_drive_roto_motor(&self, slot: usize) -> bool {
        slot < BANK_SIZE && !self.roto_touched[slot]
    }

    /// Applies a 0-based ROTO MIDI-mode seat (`0..32`, 4 pages × 8 knobs),
    /// auto-following the visible UI 8-knob bank to `seat / 8`.
    pub fn apply_roto_seat(
        &mut self,
        seat: usize,
        knob_norm: f64,
        knob_fields: &[&LinkField],
    ) -> Option<(String, Value)> {
        let slots: Vec<Option<&LinkField>> = knob_fields.iter().copied().map(Some).collect();
        self.apply_roto_seat_slots(seat, knob_norm, &slots)
    }

    pub fn apply_roto_seat_slots(
        &mut self,
        seat: usize,
        knob_norm: f64,
        knob_slots: &[Option<&LinkField>],
    ) -> Option<(String, Value)> {
        if seat >= ROTO_SEAT_COUNT || !knob_norm.is_finite() {
            return None;
        }
        let field = (*knob_slots.get(seat)?)?;
        let target_bank = seat / BANK_SIZE;
        if self.bank_index != target_bank {
            self.bank_index = target_bank;
            self.reset_pickup();
        }
        let slot_in_bank = seat % BANK_SIZE;
        let val = self.apply_roto_knob(slot_in_bank, knob_norm, field)?;
        Some((field.id.clone(), val))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RotoSeatHaptics {
    Smooth,
    CentreIndent,
    Steps(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RotoSeatSpec {
    pub seat: u8,
    pub name: String,
    pub color: u8,
    pub haptics: RotoSeatHaptics,
}

fn is_printable_ascii(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| (0x20..=0x7E).contains(&b))
}

fn clip_ascii_12(s: &str) -> String {
    let clipped: String = s
        .chars()
        .filter(|c| c.is_ascii() && !c.is_ascii_control())
        .take(12)
        .collect();
    clipped.trim().to_string()
}

/// Parses `#RRGGBB` / `RRGGBB` / `#RGB` hex color strings into `(r, g, b)` bytes.
#[must_use]
pub fn parse_hex_rgb(raw: &str) -> Option<(u8, u8, u8)> {
    let hex = raw.trim().strip_prefix('#').unwrap_or_else(|| raw.trim());
    match hex.len() {
        6 if hex.is_ascii() => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some((r, g, b))
        }
        3 if hex.is_ascii() => {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some((r, g, b))
        }
        _ => None,
    }
}

/// Single SSOT derivation for a `1..=12` printable-ASCII key shared 1:1 between
/// ROTO-CONTROL's track LCD and Creo Inspector's Ground (`地`) UI layer (`mem_1ChwTz8f1yLyyFAZrRyQug`).
///
/// Delegates directly to [`creo_ui_gpui::derive_mini_lcd_label`] so GPUI Views and Inspector never drift.
#[must_use]
pub fn roto_ascii_label_with_short(
    short: Option<&str>,
    label: &str,
    field_id: &str,
    css_var: Option<&str>,
    seat_num: usize,
) -> String {
    derive_mini_lcd_label(short, label, field_id, css_var, seat_num)
}

/// Derives a guaranteed `1..=12` printable-ASCII label without explicit `short` override.
#[must_use]
pub fn roto_ascii_label(
    label: &str,
    field_id: &str,
    css_var: Option<&str>,
    seat_num: usize,
) -> String {
    roto_ascii_label_with_short(None, label, field_id, css_var, seat_num)
}

/// Derives the canonical `1..=12` printable-ASCII key for a [`LinkField`] (used identically by ROTO LCD and Ground UI).
#[must_use]
pub fn roto_field_label(field: &LinkField, seat_num: usize) -> String {
    roto_ascii_label_with_short(
        field.short.as_deref(),
        &field.label,
        &field.id,
        field.css_var.as_deref(),
        seat_num,
    )
}

/// Builds a per-field Ground key lookup map whose entries for ROTO knob seats are guaranteed
/// 100% identical to [`build_roto_seat_specs`].
#[must_use]
pub fn build_ground_key_map(
    roto_knob_fields: &[&LinkField],
    all_fields: &[LinkField],
) -> std::collections::HashMap<String, String> {
    let slots: Vec<Option<&LinkField>> = roto_knob_fields.iter().copied().map(Some).collect();
    build_ground_key_map_from_slots(&slots, all_fields)
}

#[must_use]
pub fn build_ground_key_map_from_slots(
    roto_knob_slots: &[Option<&LinkField>],
    all_fields: &[LinkField],
) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::with_capacity(all_fields.len());
    for (idx, field_opt) in roto_knob_slots.iter().enumerate() {
        if let Some(field) = field_opt {
            out.insert(field.id.clone(), roto_field_label(field, idx + 1));
        }
    }
    for (idx, field) in all_fields.iter().enumerate() {
        if field.field_type != "readonly-text" && !out.contains_key(&field.id) {
            out.insert(field.id.clone(), roto_field_label(field, idx + 1));
        }
    }
    out
}

#[must_use]
pub fn roto_ascii_step_name(option: &str, idx: usize) -> String {
    let trimmed = option.trim();
    if is_printable_ascii(trimmed) {
        let out = clip_ascii_12(trimmed);
        if !out.is_empty() {
            return out;
        }
    }
    let fallback = clip_ascii_12(trimmed);
    if fallback.len() >= 2 {
        fallback
    } else {
        format!("OPT {}", idx + 1)
    }
}

#[must_use]
pub fn build_roto_seat_specs(fields: &[&LinkField]) -> Vec<RotoSeatSpec> {
    let slots: Vec<Option<&LinkField>> = fields.iter().copied().map(Some).collect();
    build_roto_seat_specs_from_slots(&slots)
}

#[must_use]
pub fn build_roto_seat_specs_from_slots(slots: &[Option<&LinkField>]) -> Vec<RotoSeatSpec> {
    let cyan = closest_index(90, 178, 255);

    let mut out = Vec::new();
    for (idx, field_opt) in slots.iter().take(ROTO_SEAT_COUNT).enumerate() {
        let Some(field) = field_opt else {
            continue;
        };
        let name = roto_field_label(field, idx + 1);
        let quantized_roto = quantize_field_hardware_colors(field).roto83;
        match field.field_type.as_str() {
            "number" => {
                let bipolar = field.has_center_detent();
                out.push(RotoSeatSpec {
                    seat: idx as u8,
                    name,
                    color: quantized_roto,
                    haptics: if bipolar {
                        RotoSeatHaptics::CentreIndent
                    } else {
                        RotoSeatHaptics::Smooth
                    },
                });
            }
            "select" => {
                let Some(opts) = field.constraints.as_ref().and_then(|c| c.options.as_ref()) else {
                    continue;
                };
                if !(2..=16).contains(&opts.len()) {
                    continue;
                }
                let names = opts
                    .iter()
                    .enumerate()
                    .map(|(i, o)| roto_ascii_step_name(o, i))
                    .collect();
                let sel_color = if field.accent.is_some() || field.control_shape.is_some() {
                    quantized_roto
                } else {
                    cyan
                };
                out.push(RotoSeatSpec {
                    seat: idx as u8,
                    name,
                    color: sel_color,
                    haptics: RotoSeatHaptics::Steps(names),
                });
            }
            "boolean" => {
                out.push(RotoSeatSpec {
                    seat: idx as u8,
                    name,
                    color: quantized_roto,
                    haptics: RotoSeatHaptics::Steps(vec!["OFF".into(), "ON".into()]),
                });
            }
            "trigger" => {
                out.push(RotoSeatSpec {
                    seat: idx as u8,
                    name,
                    color: quantized_roto,
                    haptics: RotoSeatHaptics::Steps(vec!["IDLE".into(), "TRIG".into()]),
                });
            }
            _ => {}
        }
    }
    out
}

#[must_use]
pub fn build_roto_target_norms(
    fields: &[&LinkField],
    surface: &SurfaceSnapshot,
) -> [Option<f64>; ROTO_SEAT_COUNT] {
    let slots: Vec<Option<&LinkField>> = fields.iter().copied().map(Some).collect();
    build_roto_target_norms_from_slots(&slots, surface)
}

/// Outcome of pressing the RGB push-button / pad paired with slot `1..=8` on an [`InspectRack`].
#[derive(Debug, Clone, PartialEq)]
pub enum SlotButtonOutcome {
    /// Set a new field value (e.g. toggle a `boolean`, fire a `trigger`, or cycle a `select`).
    SetValue { field_id: String, value: Value },
    /// Reset a continuous `number` field back to its initial baseline.
    ResetField { field_id: String },
}

/// Resolve the canonical action when pressing a slot's paired RGB push-button (ROTO) or RGB pad (LPD8).
#[must_use]
pub fn resolve_inspect_slot_button_action(
    field: &LinkField,
    current_val: Option<&Value>,
) -> Option<SlotButtonOutcome> {
    match field.field_type.as_str() {
        "boolean" => {
            let cur = current_val
                .and_then(Value::as_bool)
                .or_else(|| field.initial.as_bool())
                .unwrap_or(false);
            Some(SlotButtonOutcome::SetValue {
                field_id: field.id.clone(),
                value: json!(!cur),
            })
        }
        "trigger" => Some(SlotButtonOutcome::SetValue {
            field_id: field.id.clone(),
            value: json!(true),
        }),
        "select" => {
            let opts = field
                .constraints
                .as_ref()
                .and_then(|c| c.options.as_ref())
                .filter(|o| !o.is_empty())?;
            let cur = current_val
                .and_then(Value::as_str)
                .or_else(|| field.initial.as_str())
                .unwrap_or("");
            let next_idx = opts
                .iter()
                .position(|o| o == cur)
                .map_or(0, |i| (i + 1) % opts.len());
            Some(SlotButtonOutcome::SetValue {
                field_id: field.id.clone(),
                value: json!(opts[next_idx]),
            })
        }
        "number" => Some(SlotButtonOutcome::ResetField {
            field_id: field.id.clone(),
        }),
        _ => None,
    }
}

/// Project an 8-slot active bank slice (`[Option<&LinkField>; 8]`) into isomorphic [`InspectSlotSpec`]s
/// shared 1:1 between `ROTO Rack` and `LPD8 Rack` (plus raw `(slot_rgbs, slot_active)` for LPD8 SysEx LEDs).
#[must_use]
pub fn build_inspect_rack_slots(
    bank_slice: &[Option<&LinkField>],
    surface: &SurfaceSnapshot,
    pickup: &[PickupSlot; BANK_SIZE],
    any_gear_held: bool,
    motorized: bool,
) -> (
    [InspectSlotSpec; BANK_SIZE],
    [[u8; 3]; BANK_SIZE],
    [bool; BANK_SIZE],
) {
    build_inspect_rack_slots_with_touch(
        bank_slice,
        surface,
        pickup,
        &[0.0; BANK_SIZE],
        &[false; BANK_SIZE],
        any_gear_held,
        motorized,
    )
}

/// Project an 8-slot active bank slice with live per-slot pad touch / aftertouch (`pad_touch`, `pad_touch_active`)
/// into isomorphic [`InspectSlotSpec`]s shared 1:1 between `ROTO Rack` and `LPD8 Rack`.
#[must_use]
pub fn build_inspect_rack_slots_with_touch(
    bank_slice: &[Option<&LinkField>],
    surface: &SurfaceSnapshot,
    pickup: &[PickupSlot; BANK_SIZE],
    pad_touch: &[f32; BANK_SIZE],
    pad_touch_active: &[bool; BANK_SIZE],
    any_gear_held: bool,
    motorized: bool,
) -> (
    [InspectSlotSpec; BANK_SIZE],
    [[u8; 3]; BANK_SIZE],
    [bool; BANK_SIZE],
) {
    let mut out = std::array::from_fn(|i| InspectSlotSpec::empty((i + 1) as u8));
    let mut slot_rgbs = [[0_u8; 3]; BANK_SIZE];
    let mut slot_active = [false; BANK_SIZE];

    for (idx, field_opt) in bank_slice.iter().take(BANK_SIZE).enumerate() {
        let slot_num = (idx + 1) as u8;
        let Some(field) = field_opt else {
            continue;
        };
        let cur = surface.values.get(&field.id);
        let modified = field_is_modified(field, cur);
        let label_12 = roto_field_label(field, idx + 1);
        let hw_colors = quantize_field_hardware_colors(field);
        let (r, g, b) = hw_colors.rgb;
        let accent_rgb = CreoRgb::new(r, g, b);
        slot_rgbs[idx] = [r, g, b];
        let touch_val = pad_touch[idx];
        let touch_act = pad_touch_active[idx];

        let cue = if !any_gear_held {
            CreoSliderHardwareCue::None
        } else if motorized {
            CreoSliderHardwareCue::Motorized {
                centre_indent: field.has_center_detent(),
            }
        } else {
            CreoSliderHardwareCue::Pickup {
                armed: pickup[idx].armed
                    || field.field_type != "number"
                    || !field.resolved_shape().needs_pickup_when_non_motorized(),
                physical_norm: pickup[idx].last_knob_norm,
            }
        };

        match field.field_type.as_str() {
            "number" => {
                let spec = slider_spec_for(field);
                let num = field_number_value(field, cur);
                let norm = spec.normalize(num);
                let init_norm = field.initial.as_f64().map(|v| spec.normalize(v));
                let val_text = format_mini_lcd_value(
                    &json!(num),
                    spec.step,
                    field.constraints.as_ref().and_then(|c| c.unit.as_deref()),
                );
                slot_active[idx] = modified;
                out[idx] = InspectSlotSpec::occupied(slot_num, label_12, val_text, norm)
                    .accent(accent_rgb)
                    .initial_norm(init_norm)
                    .center_detent(field.has_center_detent())
                    .modified(modified)
                    .button_active(modified)
                    .button_label("RESET")
                    .value_bar_linked(true)
                    .pad_touch(touch_val)
                    .touch_active(touch_act)
                    .hardware_cue(cue);
            }
            "boolean" => {
                let checked = cur
                    .and_then(Value::as_bool)
                    .or_else(|| field.initial.as_bool())
                    .unwrap_or(false);
                let val_text = if checked { "ON" } else { "OFF" };
                slot_active[idx] = checked;
                out[idx] = InspectSlotSpec::occupied(
                    slot_num,
                    label_12,
                    val_text,
                    if checked { 1.0 } else { 0.0 },
                )
                .accent(accent_rgb)
                .steps(Some(2))
                .modified(modified)
                .button_active(checked)
                .button_label(val_text)
                .pad_touch(touch_val)
                .touch_active(touch_act)
                .hardware_cue(cue);
            }
            "trigger" => {
                slot_active[idx] = false;
                out[idx] = InspectSlotSpec::occupied(slot_num, label_12, "READY", 0.0)
                    .accent(accent_rgb)
                    .steps(Some(2))
                    .button_active(false)
                    .button_label("TRIG")
                    .pad_touch(touch_val)
                    .touch_active(touch_act)
                    .hardware_cue(cue);
            }
            "select" => {
                let opts = field.constraints.as_ref().and_then(|c| c.options.as_ref());
                let cur_str = cur
                    .and_then(Value::as_str)
                    .or_else(|| field.initial.as_str())
                    .unwrap_or("");
                let (norm, steps) = if let Some(o) = opts.filter(|o| o.len() >= 2) {
                    let pos = o.iter().position(|x| x == cur_str).unwrap_or(0);
                    let step_u8 = u8::try_from(o.len().min(16)).ok();
                    ((pos as f64) / ((o.len() - 1) as f64), step_u8)
                } else {
                    (0.0, None)
                };
                let val_text =
                    format_mini_lcd_value(&Value::String(cur_str.to_owned()), None, None);
                slot_active[idx] = modified;
                out[idx] = InspectSlotSpec::occupied(slot_num, label_12, val_text, norm)
                    .accent(accent_rgb)
                    .steps(steps)
                    .modified(modified)
                    .button_active(modified)
                    .button_label("NEXT")
                    .pad_touch(touch_val)
                    .touch_active(touch_act)
                    .hardware_cue(cue);
            }
            _ => {}
        }
    }

    (out, slot_rgbs, slot_active)
}

/// Pure projection of an LNX hardware gear entry for the 1-liner `CreoSelect::dropdown` controller row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LnxGearSelectEntry {
    pub gear_id: String,
    pub profile_id: String,
    pub name: String,
    pub present: bool,
    pub held_by_us: bool,
    pub assigned_to_us: bool,
    /// `true` when another LNX client actively holds or expects this gear (`AutoGearCandidate::is_owned_or_active_by_peer`).
    pub peer_occupied: bool,
    pub phase_label: String,
}

/// Computed 1-liner `CreoSelect::dropdown` view-model for LNX physical controllers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LnxGearSelectModel {
    /// Sorted entries (`held_by_us` first -> `present` idle/peer -> unplugged last).
    pub entries: Vec<LnxGearSelectEntry>,
    /// Option strings passed to `CreoSelect::new(...).dropdown(open)`.
    pub option_labels: Vec<String>,
    /// Per-option disabled flags (unplugged gears not held/assigned to us are disabled in dropdown).
    pub disabled_mask: Vec<bool>,
    /// Active selected index inside `entries`.
    pub selected_index: usize,
    /// Closed 1-line summary string (`display_value`).
    pub display_value: String,
    /// Optional `(gear_id, next_enabled)` for an explicit lease connect/release toggle button.
    pub lease_toggle: Option<(String, bool)>,
}

/// Detect whether a gear ID / profile ID corresponds to `LPD8` or `ROTO` for [`InspectRackVariant`].
#[must_use]
pub fn detect_inspect_rack_variant(gear_id: &str, profile_id: &str) -> Option<InspectRackVariant> {
    let g = gear_id.to_ascii_lowercase();
    let p = profile_id.to_ascii_lowercase();
    if p.contains("lpd8") || g.contains("lpd8") {
        Some(InspectRackVariant::Lpd8)
    } else if p.contains("roto") || g.contains("roto") {
        Some(InspectRackVariant::Roto)
    } else {
        None
    }
}

/// Resolve the automatic [`InspectRackVariant`] (`ROTO` > `LPD8`) from connected LNX gears:
/// 1. Prefer any actively leased (`held_by_us`) Inspect gear (`ROTO` priority 0 > `LPD8` priority 1).
/// 2. Fall back to any physically connected (`present`) Inspect gear (`ROTO` > `LPD8`), so
///    LPD8-only environments (e.g. mitomac without ROTO) immediately display `AKAI LPD8` at the top root.
#[must_use]
pub fn resolve_auto_inspect_rack_variant(
    entries: &[LnxGearSelectEntry],
) -> Option<InspectRackVariant> {
    let pick_best = |only_held: bool| -> Option<InspectRackVariant> {
        let mut best: Option<(u8, InspectRackVariant)> = None;
        for g in entries {
            if only_held {
                if !g.held_by_us {
                    continue;
                }
            } else if !g.present {
                continue;
            }
            let Some(var) = detect_inspect_rack_variant(&g.gear_id, &g.profile_id) else {
                continue;
            };
            let prio = match var {
                InspectRackVariant::Roto => 0,
                InspectRackVariant::Lpd8 => 1,
            };
            if best.is_none_or(|(b_prio, _)| prio < b_prio) {
                best = Some((prio, var));
            }
        }
        best.map(|(_, var)| var)
    };
    pick_best(true).or_else(|| pick_best(false))
}

/// Find the highest-priority present Inspect-dedicated gear (`ROTO` > `LPD8`) currently held by another
/// LNX client when Inspector itself holds no Inspect-dedicated gear — used to surface a 1-click Takeover CTA.
#[must_use]
pub fn find_peer_held_inspect_gear(entries: &[LnxGearSelectEntry]) -> Option<&LnxGearSelectEntry> {
    if entries.iter().any(|g| {
        (g.held_by_us || g.assigned_to_us)
            && detect_inspect_rack_variant(&g.gear_id, &g.profile_id).is_some()
    }) {
        return None;
    }
    let mut best: Option<(u8, &LnxGearSelectEntry)> = None;
    for g in entries {
        if !g.present || g.held_by_us || g.assigned_to_us || !g.peer_occupied {
            continue;
        }
        let Some(var) = detect_inspect_rack_variant(&g.gear_id, &g.profile_id) else {
            continue;
        };
        let prio = match var {
            InspectRackVariant::Roto => 0,
            InspectRackVariant::Lpd8 => 1,
        };
        if best.is_none_or(|(b_prio, _)| prio < b_prio) {
            best = Some((prio, g));
        }
    }
    best.map(|(_, g)| g)
}

/// Build the compact 1-liner `CreoSelect::dropdown` model from an LNX gear list.
///
/// Guarantees that multi-device setups (`maru`, `nanoKONTROL2`, `ROTO-CONTROL`, `X-TOUCH`, `LPD8`)
/// collapse to a single line when closed while keeping every peer-held, idle, and unplugged device
/// inspectable inside the opened dropdown menu.
#[must_use]
pub fn build_lnx_gear_select_model(
    raw_gears: &[LnxGearSelectEntry],
    preferred_gear_id: Option<&str>,
) -> LnxGearSelectModel {
    if raw_gears.is_empty() {
        return LnxGearSelectModel {
            entries: Vec::new(),
            option_labels: Vec::new(),
            disabled_mask: Vec::new(),
            selected_index: 0,
            display_value: "物理機材なし (仮想ラック可)".into(),
            lease_toggle: None,
        };
    }

    let mut entries = raw_gears.to_vec();
    entries.sort_by_key(|g| {
        if g.held_by_us {
            0_u8
        } else if g.present {
            1_u8
        } else {
            2_u8
        }
    });

    let held_count = entries.iter().filter(|g| g.held_by_us).count();
    let present_count = entries.iter().filter(|g| g.present).count();

    // Only honor `preferred_gear_id` while that device is connected or actively held (or if 0 devices
    // are connected at all), so unplugging a previously selected controller immediately falls back
    // to any leased or connected controller instead of pinning `<Device> · 未接続`.
    let selected_index = preferred_gear_id
        .and_then(|pref| {
            entries.iter().position(|g| {
                g.gear_id == pref
                    && (g.present || g.held_by_us || (held_count == 0 && present_count == 0))
            })
        })
        .or_else(|| entries.iter().position(|g| g.held_by_us))
        .or_else(|| entries.iter().position(|g| g.present))
        .unwrap_or(0);

    let option_labels: Vec<String> = entries
        .iter()
        .map(|g| format!("{} · {}", g.name, g.phase_label))
        .collect();
    let disabled_mask: Vec<bool> = entries
        .iter()
        .map(|g| !g.present && !g.held_by_us)
        .collect();

    let selected = &entries[selected_index];
    let display_value = if held_count > 1 && selected.held_by_us {
        format!(
            "{} (+{}) · {}",
            selected.name,
            held_count - 1,
            selected.phase_label
        )
    } else if selected.held_by_us || selected.present {
        format!("{} · {}", selected.name, selected.phase_label)
    } else if present_count > 0 {
        format!("{} · {}", selected.name, selected.phase_label)
    } else {
        format!("未接続 ({} 台登録)", entries.len())
    };

    let lease_toggle = if selected.present || selected.held_by_us || selected.assigned_to_us {
        let next_enable = !selected.held_by_us && !selected.assigned_to_us;
        Some((selected.gear_id.clone(), next_enable))
    } else {
        None
    };

    LnxGearSelectModel {
        entries,
        option_labels,
        disabled_mask,
        selected_index,
        display_value,
        lease_toggle,
    }
}

#[must_use]
pub fn build_roto_target_norms_from_slots(
    slots: &[Option<&LinkField>],
    surface: &SurfaceSnapshot,
) -> [Option<f64>; ROTO_SEAT_COUNT] {
    let mut out = [None; ROTO_SEAT_COUNT];
    for (idx, field_opt) in slots.iter().take(ROTO_SEAT_COUNT).enumerate() {
        let Some(field) = field_opt else {
            continue;
        };
        let cur = surface.values.get(&field.id);
        out[idx] = match field.field_type.as_str() {
            "number" => {
                let spec = slider_spec_for(field);
                Some(spec.normalize(field_number_value(field, cur)))
            }
            "select" => {
                let opts = field
                    .constraints
                    .as_ref()
                    .and_then(|c| c.options.as_ref())
                    .filter(|o| (2..=16).contains(&o.len()));
                opts.map(|o| {
                    let s = cur
                        .and_then(Value::as_str)
                        .or_else(|| field.initial.as_str())
                        .unwrap_or("");
                    let pos = o.iter().position(|x| x == s).unwrap_or(0);
                    (pos as f64) / ((o.len() - 1) as f64)
                })
            }
            "boolean" => {
                let b = cur
                    .and_then(Value::as_bool)
                    .or_else(|| field.initial.as_bool())
                    .unwrap_or(false);
                Some(if b { 1.0 } else { 0.0 })
            }
            "trigger" => Some(0.0),
            _ => None,
        };
    }
    out
}

/// Differential 14-bit CC (`0..=16383`, MSB `CC 0..31` + LSB `CC 32..63`) motor follower for ROTO-CONTROL (`0.3s` hand-hold suppression).
#[derive(Debug, Clone)]
pub struct RotoMidiSync {
    last_val14: [Option<u16>; ROTO_SEAT_COUNT],
    last_rx_msb: [Option<u8>; ROTO_SEAT_COUNT],
    hold_until: [Option<Instant>; ROTO_SEAT_COUNT],
}

impl Default for RotoMidiSync {
    fn default() -> Self {
        Self {
            last_val14: [None; ROTO_SEAT_COUNT],
            last_rx_msb: [None; ROTO_SEAT_COUNT],
            hold_until: [None; ROTO_SEAT_COUNT],
        }
    }
}

impl RotoMidiSync {
    pub fn note_received(&mut self, channel: u8, cc: u8, value: u8, now: Instant) {
        if channel == ROTO_MIDI_CHANNEL && (cc as usize) < (ROTO_SEAT_COUNT * 2) {
            let seat = (cc as usize) % ROTO_SEAT_COUNT;
            let v7 = value & 0x7F;
            self.hold_until[seat] = Some(now + ROTO_HOLD_DURATION);
            if (cc as usize) < ROTO_SEAT_COUNT {
                self.last_rx_msb[seat] = Some(v7);
            } else if let Some(msb) = self.last_rx_msb[seat] {
                self.last_val14[seat] = Some((u16::from(msb) << 7) | u16::from(v7));
            }
        }
    }

    pub fn pending_sends(
        &mut self,
        targets: &[Option<f64>; ROTO_SEAT_COUNT],
        now: Instant,
    ) -> Vec<[u8; 3]> {
        let mut sends = Vec::new();
        let status = 0xB0 | (ROTO_MIDI_CHANNEL - 1);
        for (seat, target_opt) in targets.iter().enumerate().take(ROTO_SEAT_COUNT) {
            if self.hold_until[seat].is_some_and(|until| until > now) {
                continue;
            }
            let Some(norm) = target_opt else {
                continue;
            };
            let val14 = (norm.clamp(0.0, 1.0) * 16383.0).round() as u16;
            if self.last_val14[seat] != Some(val14) {
                self.last_val14[seat] = Some(val14);
                let msb = ((val14 >> 7) & 0x7F) as u8;
                let lsb = (val14 & 0x7F) as u8;
                sends.push([status, seat as u8, msb]);
                sends.push([status, (seat + ROTO_SEAT_COUNT) as u8, lsb]);
            }
        }
        sends
    }

    /// Clears sent-value cache so motors resync after setup switch / `configuring` completion,
    /// while keeping active `hold_until` guards intact.
    pub fn forget_sent(&mut self) {
        self.last_val14 = [None; ROTO_SEAT_COUNT];
    }

    pub fn reset(&mut self) {
        self.last_val14 = [None; ROTO_SEAT_COUNT];
        self.last_rx_msb = [None; ROTO_SEAT_COUNT];
        self.hold_until = [None; ROTO_SEAT_COUNT];
    }
}

#[must_use]
pub fn to_roto_param_spec(field: &LinkField, current_val: Option<&Value>) -> Option<ParamSpec> {
    match field.field_type.as_str() {
        "number" => {
            let spec = slider_spec_for(field);
            let cur = field_number_value(field, current_val);
            let norm = spec.normalize(cur) as f32;
            let bipolar = field.has_center_detent();
            Some(ParamSpec {
                name: field.label.clone(),
                id: Some(field.id.clone()),
                value: norm,
                center_detent: bipolar,
                steps: 0,
                step_names: Vec::new(),
                is_macro: false,
            })
        }
        "select" => {
            let opts = field.constraints.as_ref()?.options.as_ref()?;
            if !(2..=16).contains(&opts.len()) {
                return None;
            }
            let cur_str = current_val
                .and_then(Value::as_str)
                .or_else(|| field.initial.as_str())
                .unwrap_or("");
            let idx = opts.iter().position(|o| o == cur_str).unwrap_or(0);
            let norm = (idx as f32) / ((opts.len() - 1) as f32);
            Some(ParamSpec {
                name: field.label.clone(),
                id: Some(field.id.clone()),
                value: norm,
                center_detent: false,
                steps: opts.len() as u8,
                step_names: opts.clone(),
                is_macro: false,
            })
        }
        "boolean" => {
            let b = current_val
                .and_then(Value::as_bool)
                .or_else(|| field.initial.as_bool())
                .unwrap_or(false);
            Some(ParamSpec {
                name: field.label.clone(),
                id: Some(field.id.clone()),
                value: if b { 1.0 } else { 0.0 },
                center_detent: false,
                steps: 2,
                step_names: vec!["OFF".into(), "ON".into()],
                is_macro: false,
            })
        }
        "trigger" => Some(ParamSpec {
            name: field.label.clone(),
            id: Some(field.id.clone()),
            value: 0.0,
            center_detent: false,
            steps: 2,
            step_names: vec!["IDLE".into(), "TRIG".into()],
            is_macro: false,
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{EditorMode, LinkFieldConstraints};
    use serde_json::{Map, json};

    fn sample_number_field(id: &str, min: f64, max: f64, step: f64, initial: f64) -> LinkField {
        LinkField {
            id: id.into(),
            label: id.into(),
            field_type: "number".into(),
            semantic: "global".into(),
            scope: Some("token".into()),
            group: Some("Global".into()),
            order: Some(0),
            role: None,
            persistence: None,
            constraints: Some(LinkFieldConstraints {
                min: Some(min),
                max: Some(max),
                step: Some(step),
                unit: None,
                options: None,
            }),
            initial: json!(initial),
            css_var: None,
            short: None,
            accent: None,
            control_shape: None,
            center_detent: None,
        }
    }

    #[test]
    fn pickup_waits_until_crossing_current_value_and_disarms_on_external_change() {
        let mut ctrl = BankController::default();
        let field = sample_number_field("scale", 0.0, 100.0, 1.0, 50.0);

        assert_eq!(
            ctrl.apply_pickup_knob(0, 0.10, &field, Some(&json!(50.0))),
            None
        );
        assert!(!ctrl.pickup[0].armed);

        assert_eq!(
            ctrl.apply_pickup_knob(0, 0.60, &field, Some(&json!(50.0))),
            Some(json!(60.0))
        );
        assert!(ctrl.pickup[0].armed);

        assert_eq!(
            ctrl.apply_pickup_knob(0, 0.62, &field, Some(&json!(20.0))),
            None
        );
        assert!(!ctrl.pickup[0].armed);
    }

    #[test]
    fn roto_param_spec_maps_bipolar_numbers_and_discrete_selects_with_touch_arbitration() {
        let bipolar = sample_number_field("offset", -20.0, 20.0, 1.0, 0.0);
        let spec = to_roto_param_spec(&bipolar, Some(&json!(0.0))).expect("bipolar spec");
        assert!(spec.center_detent);
        assert_eq!(spec.steps, 0);
        assert!((spec.value - 0.5).abs() < 1e-5);

        let select_field = LinkField {
            id: "elev".into(),
            label: "Elevation".into(),
            field_type: "select".into(),
            semantic: "tool".into(),
            scope: None,
            group: None,
            order: None,
            role: None,
            persistence: None,
            constraints: Some(LinkFieldConstraints {
                min: None,
                max: None,
                step: None,
                unit: None,
                options: Some(vec!["flat".into(), "raised".into(), "floating".into()]),
            }),
            initial: json!("raised"),
            css_var: None,
            short: None,
            accent: None,
            control_shape: None,
            center_detent: None,
        };
        let sel_spec =
            to_roto_param_spec(&select_field, Some(&json!("floating"))).expect("select spec");
        assert_eq!(sel_spec.steps, 3);
        assert_eq!(sel_spec.step_names, vec!["flat", "raised", "floating"]);
        assert!((sel_spec.value - 1.0).abs() < 1e-5);

        let mut ctrl = BankController::default();
        assert!(ctrl.should_drive_roto_motor(0));
        ctrl.set_roto_touch(0, true);
        assert!(!ctrl.should_drive_roto_motor(0));
        assert_eq!(
            ctrl.apply_roto_knob(0, 0.0, &select_field),
            Some(json!("flat"))
        );
    }

    #[test]
    fn collect_review_changes_skips_unchanged_and_readonly_text() {
        let mut values = Map::new();
        values.insert("a".into(), json!(20.0));
        values.insert("b".into(), json!(10.0));
        values.insert("ro".into(), json!("modified"));

        let snap = SurfaceSnapshot {
            surface: "s1".into(),
            app: "creo-ui".into(),
            mode: EditorMode::On,
            picking: false,
            fields: vec![
                sample_number_field("a", 0.0, 50.0, 1.0, 10.0),
                sample_number_field("b", 0.0, 50.0, 1.0, 10.0),
                LinkField {
                    id: "ro".into(),
                    label: "RO".into(),
                    field_type: "readonly-text".into(),
                    semantic: "tool".into(),
                    scope: None,
                    group: None,
                    order: None,
                    role: None,
                    persistence: None,
                    constraints: None,
                    initial: json!("init"),
                    css_var: None,
                    short: None,
                    accent: None,
                    control_shape: None,
                    center_detent: None,
                },
            ],
            selection: None,
            values,
            tree: Vec::new(),
            deck: None,
            deck_error: None,
        };

        let changes = collect_review_changes(&snap);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].id, "a");
        assert!(can_submit_review(&changes, ""));
        assert!(can_submit_review(&changes, "   "));
        assert!(!can_submit_review(&[], ""));
        assert!(!can_submit_review(&[], "  \t "));
        assert!(can_submit_review(&[], "少し余白を詰めたい"));

        assert_eq!(count_scope_fields(&snap, false), (2, 1));
        assert_eq!(format_scope_tab_labels(&snap, false), ["全体 2", "部品 1"]);
    }

    #[test]
    fn breadcrumbs_resolve_tree_ancestors_and_allow_returning_to_tree() {
        let mut snap = SurfaceSnapshot::new("vp-app#0".into(), "Vantage Point".into());
        snap.tree = vec![crate::protocol::LinkTreeNode {
            id: "root-workspace".into(),
            component_id: "workspace".into(),
            label: "Workspace".into(),
            count: 1,
            knob_count: 1,
            children: vec![crate::protocol::LinkTreeNode {
                id: "chat-pane".into(),
                component_id: "chat".into(),
                label: "Chat Pane".into(),
                count: 1,
                knob_count: 3,
                children: vec![],
            }],
        }];
        snap.selection = Some(crate::protocol::LinkSelection {
            target_id: "chat-pane".into(),
            field_ids: vec![],
            component_id: Some("chat".into()),
        });

        let crumbs = build_breadcrumbs(&snap, InspectorTab::Component, false);
        assert_eq!(crumbs.len(), 3);
        assert_eq!(crumbs[0].label, "Global");
        assert_eq!(crumbs[0].action, Some(BreadcrumbAction::SelectGlobal));
        assert_eq!(crumbs[1].label, "Workspace");
        assert_eq!(
            crumbs[1].action,
            Some(BreadcrumbAction::SelectTreeNode("root-workspace".into()))
        );
        assert_eq!(crumbs[2].label, "Chat Pane");
        assert!(crumbs[2].is_current);
        assert_eq!(crumbs[2].action, None);

        // Parallel tabs list `Global`, `Theme`, + every component node in flat order.
        let tabs = build_parallel_scope_tabs(&snap, InspectorTab::Component, false, false);
        assert_eq!(tabs.len(), 4);
        assert_eq!(tabs[0].label, "Global");
        assert!(!tabs[0].active);
        assert_eq!(tabs[1].label, "Theme");
        assert!(!tabs[1].active);
        assert_eq!(tabs[2].label, "Workspace");
        assert!(!tabs[2].active);
        assert_eq!(tabs[3].label, "Chat Pane");
        assert!(tabs[3].active);

        // When Theme tab is active, only Theme is active.
        let theme_tabs = build_parallel_scope_tabs(&snap, InspectorTab::Component, false, true);
        assert!(!theme_tabs[0].active);
        assert!(theme_tabs[1].active);
        assert!(!theme_tabs[3].active);

        // When on Global, single `Global` crumb has action == None.
        let global_crumbs = build_breadcrumbs(&snap, InspectorTab::Global, false);
        assert_eq!(global_crumbs.len(), 1);
        assert_eq!(global_crumbs[0].label, "Global");
        assert_eq!(global_crumbs[0].action, None);
        assert!(global_crumbs[0].is_current);

        // sync_remote_selection exits browsing_tree on new target OR pick completion on the same target.
        let mut st = SurfaceTabCoreState::default();
        st.sync_remote_selection(Some("chat-pane"), false);
        st.browsing_tree = true;
        st.sync_remote_selection(Some("chat-pane"), false);
        assert!(st.browsing_tree);
        // Simulate re-picking the exact same node (`picking: true -> false`)
        st.sync_remote_selection(Some("chat-pane"), true);
        st.sync_remote_selection(Some("chat-pane"), false);
        assert!(!st.browsing_tree);

        // Local pick cancel must NOT bounce back out of `browsing_tree`
        st.browsing_tree = true;
        st.sync_remote_selection(Some("chat-pane"), true);
        st.pick_cancelled_locally = true;
        st.sync_remote_selection(Some("chat-pane"), false);
        assert!(st.browsing_tree);
        assert!(!st.pick_cancelled_locally);
    }

    #[test]
    fn roto_midi_ascii_labels_and_motor_sync_respect_12_char_ascii_and_hand_hold() {
        assert_eq!(
            roto_ascii_label(
                "Typography scale",
                "typography.scale",
                Some("--typography-scale"),
                1
            ),
            "Typography s"
        );
        assert_eq!(
            roto_ascii_label("本文", "chat.text.body", Some("--chat-text-body"), 2),
            "TEXT BODY"
        );
        assert_eq!(
            roto_ascii_label("左 peek の幅", "shell.leftEdge.peek.width", None, 3),
            "PEEK WIDTH"
        );
        assert_eq!(
            roto_ascii_label("選択輪郭", "sb.selection.border", None, 4),
            "SEL BORDER"
        );

        let mut sync = RotoMidiSync::default();
        let t0 = Instant::now();
        let mut targets = [None; ROTO_SEAT_COUNT];
        targets[0] = Some(0.5);
        targets[1] = Some(1.0);

        let first = sync.pending_sends(&targets, t0);
        // 0.5 * 16383 -> 8192 (MSB=64, LSB=0); 1.0 * 16383 -> 16383 (MSB=127, LSB=127)
        assert_eq!(
            first,
            vec![
                [0xBE, 0, 64],
                [0xBE, 32, 0],
                [0xBE, 1, 127],
                [0xBE, 33, 127]
            ]
        );
        assert!(sync.pending_sends(&targets, t0).is_empty());

        // Seat 0 turned by hand on ROTO (14-bit MSB CC 0 + LSB CC 32) -> hold suppresses echo for 300ms
        sync.note_received(ROTO_MIDI_CHANNEL, 0, 30, t0);
        sync.note_received(ROTO_MIDI_CHANNEL, 32, 15, t0);
        targets[0] = Some(0.25); // 0.25 * 16383 -> 4096 (MSB=32, LSB=0)
        assert!(
            sync.pending_sends(&targets, t0 + Duration::from_millis(100))
                .is_empty()
        );
        // Once 300ms hold expires, corrective 14-bit snap (MSB 32 + LSB 0) is emitted once
        let snapped = sync.pending_sends(&targets, t0 + Duration::from_millis(350));
        assert_eq!(snapped, vec![[0xBE, 0, 32], [0xBE, 32, 0]]);
    }

    #[test]
    fn parallel_surface_tabs_disambiguate_titles_classify_figure_ground_and_isolate_per_tab_state()
    {
        let mut vp_vals = Map::new();
        vp_vals.insert("scale".into(), json!(1.25));

        let surfaces = vec![
            SurfaceSnapshot {
                surface: "vp-app#0".into(),
                app: "Vantage Point".into(),
                mode: EditorMode::On,
                picking: false,
                fields: vec![
                    sample_number_field("scale", 0.5, 2.0, 0.05, 1.0),
                    sample_number_field("gap", 0.0, 32.0, 1.0, 8.0),
                ],
                selection: None,
                values: vp_vals,
                tree: Vec::new(),
                deck: None,
                deck_error: None,
            },
            SurfaceSnapshot {
                surface: "creo-memories#0".into(),
                app: "Creo Memories".into(),
                mode: EditorMode::Off,
                picking: false,
                fields: vec![sample_number_field("font", 10.0, 24.0, 1.0, 14.0)],
                selection: None,
                values: Map::new(),
                tree: Vec::new(),
                deck: None,
                deck_error: None,
            },
            SurfaceSnapshot {
                surface: "creo-memories#1".into(),
                app: "Creo Memories".into(),
                mode: EditorMode::On,
                picking: true,
                fields: vec![sample_number_field("font", 10.0, 24.0, 1.0, 14.0)],
                selection: None,
                values: Map::new(),
                tree: Vec::new(),
                deck: None,
                deck_error: None,
            },
        ];

        let tabs = build_surface_tab_descriptors(&surfaces, Some("vp-app#0"));
        assert_eq!(tabs.len(), 3);
        // Unique app hides noisy `#0` suffix; active tab is ActiveFigure with 1 modification.
        assert_eq!(tabs[0].display_title, "Vantage Point");
        assert_eq!(tabs[0].change_count, 1);
        assert_eq!(tabs[0].tier, SurfaceTabVisualTier::ActiveFigure);

        // Duplicated app names disambiguate with `#0` / `#1`; idle Mode::Off tab recedes to LatentGround!
        assert_eq!(tabs[1].display_title, "Creo Memories · #0");
        assert_eq!(tabs[1].tier, SurfaceTabVisualTier::LatentGround);
        assert_eq!(tabs[2].display_title, "Creo Memories · #1");
        assert_eq!(tabs[2].tier, SurfaceTabVisualTier::WarmPeer);

        // Per-tab state store isolates scope, bank, modified filter, search, and target lane per surface!
        let mut store = SurfaceTabStore::default();
        assert_eq!(
            store.resolve_active_surface_id(&surfaces, None).as_deref(),
            Some("vp-app#0")
        );

        {
            let vp_state = store.state_mut("vp-app#0");
            vp_state.bank.set_tab(InspectorTab::Component);
            vp_state.modified_only = true;
            vp_state.selected_lane = Some("agent@vantage-point".into());
        }
        {
            let mem_state = store.state_mut("creo-memories#1");
            mem_state.search_query = "font".into();
            mem_state.selected_lane = Some("agent@creo-memories".into());
        }

        // Stepping across tabs preserves each tab's independent state untouched!
        let stepped = store.step_surface(&surfaces, Some("vp-app#0"), 1);
        assert_eq!(stepped.as_deref(), Some("creo-memories#0"));
        assert_eq!(
            store.state("vp-app#0").unwrap().bank.tab,
            InspectorTab::Component
        );
        assert!(store.state("vp-app#0").unwrap().modified_only);
        assert_eq!(
            store.state("vp-app#0").unwrap().selected_lane.as_deref(),
            Some("agent@vantage-point")
        );
        assert_eq!(
            store
                .state("creo-memories#1")
                .unwrap()
                .selected_lane
                .as_deref(),
            Some("agent@creo-memories")
        );

        // Modified filter on vp-app#0 (switched back to Global) shows only `scale` (1.25 != 1.0), hiding `gap`.
        store
            .state_mut("vp-app#0")
            .bank
            .set_tab(InspectorTab::Global);
        let filtered = store
            .state("vp-app#0")
            .unwrap()
            .filtered_fields(&surfaces[0]);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, "scale");

        // Pending `--surface` / IPC focus survives intermediate renders before that surface's WS `hello` arrives!
        let mut late_store = SurfaceTabStore::default();
        late_store.request_focus_surface("creo-memories#1");
        // Render 1: only vp-app#0 is connected so far -> temporarily displays vp-app#0 without losing pending target!
        assert_eq!(
            late_store
                .resolve_active_surface_id(&surfaces[..1], None)
                .as_deref(),
            Some("vp-app#0")
        );
        // Render 2: creo-memories#1 connects -> automatically promotes focus to creo-memories#1!
        assert_eq!(
            late_store
                .resolve_active_surface_id(&surfaces, None)
                .as_deref(),
            Some("creo-memories#1")
        );

        // Per-tab local banner auto-expires after TTL and never leaks across tabs!
        let t0 = std::time::Instant::now();
        late_store
            .state_mut("creo-memories#1")
            .set_banner("✓ wire 送信完了", t0);
        assert!(
            late_store
                .state("vp-app#0")
                .is_none_or(|s| s.local_banner.is_none())
        );
        assert!(!late_store.expire_banners(t0 + std::time::Duration::from_secs(2)));
        assert!(late_store.expire_banners(t0 + std::time::Duration::from_secs(6)));
        assert!(
            late_store
                .state("creo-memories#1")
                .unwrap()
                .local_banner
                .is_none()
        );
    }

    #[test]
    fn roto_lcd_strings_are_100_percent_identical_to_inspector_ground_keys_and_map_accents() {
        let mut f_unfold = sample_number_field("unfold", 0.0, 1.0, 0.01, 0.5);
        f_unfold.label = "アンフォールド".into();
        f_unfold.short = Some("A1 UNFOLD".into());
        f_unfold.accent = Some("#FF6B6B".into());

        let mut f_wave = sample_number_field("waveCycleSec", 0.1, 10.0, 0.1, 2.0);
        f_wave.label = "波の周期".into();
        f_wave.accent = Some("#4D96FF".into());

        let mut f_pt_int = sample_number_field("pointIntensity", 0.0, 2.0, 0.05, 1.0);
        f_pt_int.label = "ポイント輝度".into();

        let mut f_pt_sharp = sample_number_field("pointSharpness", 0.0, 1.0, 0.01, 0.5);
        f_pt_sharp.label = "シャープネス".into();

        let mut f_fg = sample_number_field("fgScaleMul", 0.5, 2.0, 0.05, 1.0);
        f_fg.label = "前景スケール倍率".into();

        let mut f_stop = sample_number_field("s2_linear", 0.0, 1.0, 0.01, 0.5);
        f_stop.label = "Stop 3 リニア".into();
        f_stop.short = Some("S3 SHAPE".into());
        f_stop.accent = Some("#F5B041".into());

        let all_fields = vec![f_unfold, f_wave, f_pt_int, f_pt_sharp, f_fg, f_stop];
        let refs: Vec<&LinkField> = all_fields.iter().collect();

        let seats = build_roto_seat_specs(&refs);
        let ground_map = build_ground_key_map(&refs, &all_fields);

        assert_eq!(seats.len(), 6);
        assert_eq!(seats[0].name, "A1 UNFOLD");
        assert_eq!(seats[1].name, "WAVE CYCLE");
        assert_eq!(seats[2].name, "PT INTENSITY");
        assert_eq!(seats[3].name, "PT SHARPNESS");
        assert_eq!(seats[4].name, "FG SCALE MUL");
        assert_eq!(seats[5].name, "S3 SHAPE");

        // Core SSOT invariant: ROTO track LCD string === Inspector Ground display string!
        for seat in &seats {
            let field = refs[seat.seat as usize];
            assert!(seat.name.len() <= 12 && !seat.name.is_empty());
            assert!(seat.name.bytes().all(|b| (0x20..=0x7E).contains(&b)));
            assert_eq!(
                Some(&seat.name),
                ground_map.get(&field.id),
                "LCD string and Ground UI key diverged for field {}",
                field.id
            );
        }

        // Group accent colors map to distinct ROTO 83-color palette indices instead of uniform mint!
        assert_eq!(seats[0].color, closest_index(0xFF, 0x6B, 0x6B));
        assert_eq!(seats[1].color, closest_index(0x4D, 0x96, 0xFF));
        assert_eq!(seats[2].color, closest_index(68, 194, 181)); // default mint
        assert_eq!(seats[5].color, closest_index(0xF5, 0xB0, 0x41));
        assert_ne!(seats[0].color, seats[1].color);
        assert_ne!(seats[0].color, seats[2].color);
    }

    #[test]
    fn motorized_vs_non_motorized_adaptation_and_five_verbs_contract() {
        let mut ctrl = BankController::default();
        let mut fader = sample_number_field("sidebar.width", 200.0, 500.0, 10.0, 350.0);
        fader.control_shape = Some(ControlShape::Fader);
        fader.accent = Some("#FF2020".into());

        // Non-motorized continuous fader inserts Pickup automatically (far value ignored until crossing).
        assert_eq!(
            ctrl.apply_control_input(
                0,
                0.10,
                &fader,
                Some(&json!(350.0)),
                MotorMode::NonMotorized
            ),
            None
        );
        // Motorized actuator applies immediately without Pickup wait.
        assert_eq!(
            ctrl.apply_control_input(0, 0.10, &fader, Some(&json!(350.0)), MotorMode::Motorized),
            Some(json!(230.0))
        );

        // Toggle & Trigger buttons bypass Pickup even on non-motorized controllers.
        let toggle = LinkField {
            id: "sidebar.show".into(),
            label: "Show".into(),
            field_type: "boolean".into(),
            semantic: "tool".into(),
            scope: None,
            group: None,
            order: None,
            role: None,
            persistence: None,
            constraints: None,
            initial: json!(false),
            css_var: None,
            short: Some("SHOW".into()),
            accent: None,
            control_shape: Some(ControlShape::Toggle),
            center_detent: None,
        };
        assert_eq!(
            ctrl.apply_control_input(
                1,
                0.9,
                &toggle,
                Some(&json!(false)),
                MotorMode::NonMotorized
            ),
            Some(json!(true))
        );

        let trigger = LinkField {
            id: "panel.reset".into(),
            label: "Reset".into(),
            field_type: "trigger".into(),
            semantic: "tool".into(),
            scope: None,
            group: None,
            order: None,
            role: None,
            persistence: None,
            constraints: None,
            initial: json!(0),
            css_var: None,
            short: Some("RESET".into()),
            accent: None,
            control_shape: Some(ControlShape::Trigger),
            center_detent: None,
        };
        assert_eq!(
            ctrl.apply_control_input(2, 0.8, &trigger, Some(&json!(0)), MotorMode::NonMotorized),
            Some(json!(true))
        );
        assert_eq!(
            ctrl.apply_control_input(2, 0.2, &trigger, Some(&json!(0)), MotorMode::NonMotorized),
            None
        );

        // Hardware color quantization across ROTO 83 / X-Touch 8 / Mono LED.
        let colors = quantize_field_hardware_colors(&fader);
        assert_eq!(colors.xtouch8, 1); // Red
        assert!(colors.monochrome_led);

        // Five canonical verbs mapping.
        assert_eq!(InspectorAction::StepTarget(1).verb(), InspectorVerb::Target);
        assert_eq!(InspectorAction::ToggleMode.verb(), InspectorVerb::Mode);
        assert_eq!(InspectorAction::TogglePick.verb(), InspectorVerb::PickScope);
        assert_eq!(
            InspectorAction::StepBank(1).verb(),
            InspectorVerb::BankControls
        );
        assert_eq!(
            InspectorAction::CommitReview.verb(),
            InspectorVerb::ResetCommit
        );
    }

    #[test]
    fn pickup_stays_armed_before_async_ws_echo_and_trigger_latches_on_rising_edge() {
        let mut ctrl = BankController::default();
        let field = sample_number_field("font", 0.0, 100.0, 1.0, 50.0);

        // 1. Starts below 50.0 (0.45 -> None), then crosses 50.0 (0.55 -> arms with pre_apply = 50.0, last_applied = 55.0)
        assert_eq!(
            ctrl.apply_pickup_knob(0, 0.45, &field, Some(&json!(50.0))),
            None
        );
        assert_eq!(
            ctrl.apply_pickup_knob(0, 0.55, &field, Some(&json!(50.0))),
            Some(json!(55.0))
        );
        assert!(ctrl.pickup[0].armed);

        // 2. Multi-step rapid turns BEFORE async WS echo updates `surface.values` (still 50.0):
        //    55.0 -> 62.0 -> 70.0 -> 78.0 are all in-flight simultaneously!
        assert_eq!(
            ctrl.apply_pickup_knob(0, 0.62, &field, Some(&json!(50.0))),
            Some(json!(62.0))
        );
        assert_eq!(
            ctrl.apply_pickup_knob(0, 0.70, &field, Some(&json!(50.0))),
            Some(json!(70.0))
        );
        assert_eq!(
            ctrl.apply_pickup_knob(0, 0.78, &field, Some(&json!(50.0))),
            Some(json!(78.0))
        );
        assert!(ctrl.pickup[0].armed);

        // 3. Intermediate WS echoes (55 -> 62 -> 70 -> 78) arrive sequentially without false disarm!
        let mut snap = SurfaceSnapshot::new("s#0".into(), "App".into());
        snap.fields = vec![field.clone()];
        for echoed in [55.0, 62.0, 70.0, 78.0] {
            snap.values.insert("font".into(), json!(echoed));
            ctrl.sync_bank_slots(&[&field], &snap);
            assert!(
                ctrl.pickup[0].armed,
                "intermediate echo {echoed} must not disarm"
            );
        }

        // Once 78.0 has echoed, an external reset back to retired value 50.0 MUST cleanly disarm!
        snap.values.insert("font".into(), json!(50.0));
        ctrl.sync_bank_slots(&[&field], &snap);
        assert!(!ctrl.pickup[0].armed);

        // Unaccented `Fader` uses cyan `(90, 178, 255)` on ROTO seat specs (matching `quantize_field_hardware_colors`).
        let mut unaccented_fader = sample_number_field("rail.w", 100.0, 400.0, 1.0, 200.0);
        unaccented_fader.control_shape = Some(ControlShape::Fader);
        let fader_seats = build_roto_seat_specs(&[&unaccented_fader]);
        assert_eq!(fader_seats[0].color, closest_index(90, 178, 255));

        // 4. Trigger fires only on rising edge (`< 0.5 -> >= 0.5`), preventing CC spam, and resets motor to 0.0.
        let trigger = LinkField {
            id: "recalc".into(),
            label: "Recalc".into(),
            field_type: "trigger".into(),
            semantic: "global".into(),
            scope: None,
            group: None,
            order: None,
            role: None,
            persistence: None,
            constraints: None,
            initial: json!(0),
            css_var: None,
            short: Some("RECALC".into()),
            accent: None,
            control_shape: Some(ControlShape::Trigger),
            center_detent: None,
        };
        assert_eq!(
            ctrl.apply_control_input(1, 0.65, &trigger, Some(&json!(0)), MotorMode::Motorized),
            Some(json!(true))
        );
        assert_eq!(
            ctrl.apply_control_input(1, 0.80, &trigger, Some(&json!(1)), MotorMode::Motorized),
            None
        );
        assert_eq!(
            ctrl.apply_control_input(1, 0.20, &trigger, Some(&json!(1)), MotorMode::Motorized),
            None
        );
        assert_eq!(
            ctrl.apply_control_input(1, 0.75, &trigger, Some(&json!(1)), MotorMode::Motorized),
            Some(json!(true))
        );
        let pspec = to_roto_param_spec(&trigger, Some(&json!(2))).expect("trigger ParamSpec");
        assert_eq!(pspec.steps, 2);
        assert!((pspec.value - 0.0).abs() < 1e-6);
    }

    #[test]
    fn inspect_rack_slots_and_lnx_1liner_select_model_cover_all_gear_states() {
        let mut snap = SurfaceSnapshot::new("vp-app#0".into(), "Vantage Point".into());
        let mut font = sample_number_field("terminal.fontSize", 10.0, 24.0, 1.0, 14.0);
        font.short = Some("TERM FONT".into());
        font.accent = Some("#3B82F6".into());
        let toggle = LinkField {
            id: "grid.snap".into(),
            label: "Grid Snap".into(),
            field_type: "boolean".into(),
            semantic: "global".into(),
            scope: None,
            group: None,
            order: None,
            role: None,
            persistence: None,
            constraints: None,
            initial: json!(false),
            css_var: None,
            short: Some("GRID SNAP".into()),
            accent: Some("#10B981".into()),
            control_shape: Some(ControlShape::Toggle),
            center_detent: None,
        };
        snap.fields = vec![font.clone(), toggle.clone()];
        snap.values.insert("terminal.fontSize".into(), json!(18.0));
        snap.values.insert("grid.snap".into(), json!(true));

        let mut slice: [Option<&LinkField>; BANK_SIZE] = [None; BANK_SIZE];
        slice[0] = Some(&snap.fields[0]);
        slice[1] = Some(&snap.fields[1]);
        let pickup: [PickupSlot; BANK_SIZE] = std::array::from_fn(|_| PickupSlot::default());

        let (slots, rgbs, active) = build_inspect_rack_slots(&slice, &snap, &pickup, true, true);
        assert!(slots[0].occupied);
        assert_eq!(slots[0].lcd_label.as_ref(), "TERM FONT");
        assert_eq!(slots[0].lcd_value.as_ref(), "18");
        assert!(slots[0].modified);
        assert!(slots[0].button_active);
        assert_eq!(slots[0].button_label.as_deref(), Some("RESET"));
        assert!(slots[0].value_bar_linked);
        assert_eq!(rgbs[0], [59, 130, 246]);
        assert!(active[0]);

        assert!(slots[1].occupied);
        assert_eq!(slots[1].lcd_label.as_ref(), "GRID SNAP");
        assert_eq!(slots[1].lcd_value.as_ref(), "ON");
        assert!(slots[1].button_active);
        assert_eq!(slots[1].button_label.as_deref(), Some("ON"));
        assert!(!slots[1].value_bar_linked);
        assert!(!slots[2].occupied);

        // Slot button actions: number resets to baseline, boolean toggles!
        assert_eq!(
            resolve_inspect_slot_button_action(&font, Some(&json!(18.0))),
            Some(SlotButtonOutcome::ResetField {
                field_id: "terminal.fontSize".into()
            })
        );
        assert_eq!(
            resolve_inspect_slot_button_action(&toggle, Some(&json!(true))),
            Some(SlotButtonOutcome::SetValue {
                field_id: "grid.snap".into(),
                value: json!(false),
            })
        );

        // 1-liner LNX controller select model sorts leased -> connected -> unplugged
        let gears = vec![
            LnxGearSelectEntry {
                gear_id: "lpd8".into(),
                profile_id: "lpd8".into(),
                name: "AKAI LPD8 mk2".into(),
                present: false,
                held_by_us: false,
                assigned_to_us: false,
                peer_occupied: false,
                phase_label: "未接続".into(),
            },
            LnxGearSelectEntry {
                gear_id: "maru".into(),
                profile_id: "maru".into(),
                name: "Chronista maru".into(),
                present: true,
                held_by_us: false,
                assigned_to_us: false,
                peer_occupied: true,
                phase_label: "他アプリ (vp)".into(),
            },
            LnxGearSelectEntry {
                gear_id: "roto".into(),
                profile_id: "roto".into(),
                name: "Melbourne Instruments ROTO-CONTROL".into(),
                present: true,
                held_by_us: true,
                assigned_to_us: true,
                peer_occupied: false,
                phase_label: "使用中".into(),
            },
            LnxGearSelectEntry {
                gear_id: "nanokontrol".into(),
                profile_id: "nanokontrol".into(),
                name: "KORG nanoKONTROL2".into(),
                present: true,
                held_by_us: true,
                assigned_to_us: true,
                peer_occupied: false,
                phase_label: "使用中".into(),
            },
        ];
        let model = build_lnx_gear_select_model(&gears, None);
        assert_eq!(model.entries[0].gear_id, "roto");
        assert_eq!(model.selected_index, 0);
        assert_eq!(
            model.display_value,
            "Melbourne Instruments ROTO-CONTROL (+1) · 使用中"
        );
        assert_eq!(model.disabled_mask, vec![false, false, false, true]);
        assert_eq!(model.lease_toggle, Some(("roto".into(), false)));
        assert_eq!(
            detect_inspect_rack_variant("lpd8-1", "lpd8"),
            Some(InspectRackVariant::Lpd8)
        );
        assert_eq!(
            detect_inspect_rack_variant("roto", "roto"),
            Some(InspectRackVariant::Roto)
        );

        // Preferred unplugged device ("lpd8") yields to actively leased controller ("roto"),
        // and a released connected device (`held_by_us=false, assigned_to_us=false`) exposes `("接続", true)`.
        let fallback_model = build_lnx_gear_select_model(&gears, Some("lpd8"));
        assert_eq!(
            fallback_model.entries[fallback_model.selected_index].gear_id,
            "roto"
        );
        let released_model = build_lnx_gear_select_model(&gears, Some("maru"));
        assert_eq!(released_model.lease_toggle, Some(("maru".into(), true)));

        // Virtual mouse drag on `InspectRack` disarms Pickup without wiping physical `last_knob_norm`!
        let mut ctrl = BankController::default();
        assert_eq!(
            ctrl.apply_control_input(0, 0.10, &font, Some(&json!(18.0)), MotorMode::NonMotorized),
            None
        );
        assert_eq!(ctrl.pickup[0].last_knob_norm, Some(0.10));
        assert_eq!(
            ctrl.apply_virtual_rack_knob(0, 1.0, &font),
            Some(json!(24.0))
        );
        assert!(!ctrl.pickup[0].armed);
        assert_eq!(ctrl.pickup[0].last_knob_norm, Some(0.10));
        // Next tiny physical LPD8 Q-Link tick (0.12) stays blocked by Soft-Takeover Pickup!
        assert_eq!(
            ctrl.apply_control_input(0, 0.12, &font, Some(&json!(24.0)), MotorMode::NonMotorized),
            None
        );

        // Continuous pad touch state projects into `InspectSlotSpec` and clears on bank reset
        assert!(ctrl.set_slot_touch(1, 0.85, true));
        assert!(!ctrl.set_slot_touch(1, 0.8505, true)); // sub-deadband jitter ignored
        let (touched_slots, _, _) = build_inspect_rack_slots_with_touch(
            &slice,
            &snap,
            &ctrl.pickup,
            &ctrl.pad_touch,
            &ctrl.pad_touch_active,
            true,
            false,
        );
        assert!((touched_slots[1].pad_touch - 0.85).abs() < 1e-4);
        assert!(touched_slots[1].touch_active);
        ctrl.reset_pickup();
        assert_eq!(ctrl.pad_touch[1], 0.0);
        assert!(!ctrl.pad_touch_active[1]);

        // `find_peer_held_inspect_gear` picks present peer-held ROTO > LPD8 when we hold none,
        // and ignores idle (`待機`), releasing (`引継中`), or errored (`エラー`) gears with `peer_occupied == false`!
        let non_peer_gears = vec![
            LnxGearSelectEntry {
                gear_id: "roto".into(),
                profile_id: "roto".into(),
                name: "ROTO-CONTROL".into(),
                present: true,
                held_by_us: false,
                assigned_to_us: false,
                peer_occupied: false,
                phase_label: "待機".into(),
            },
            LnxGearSelectEntry {
                gear_id: "lpd8".into(),
                profile_id: "lpd8".into(),
                name: "AKAI LPD8 mk2".into(),
                present: true,
                held_by_us: false,
                assigned_to_us: false,
                peer_occupied: false,
                phase_label: "引継中".into(),
            },
        ];
        assert!(find_peer_held_inspect_gear(&non_peer_gears).is_none());

        let peer_gears = vec![
            LnxGearSelectEntry {
                gear_id: "lpd8".into(),
                profile_id: "lpd8".into(),
                name: "AKAI LPD8 mk2".into(),
                present: true,
                held_by_us: false,
                assigned_to_us: false,
                peer_occupied: true,
                phase_label: "他アプリ (ladyland)".into(),
            },
            LnxGearSelectEntry {
                gear_id: "roto".into(),
                profile_id: "roto".into(),
                name: "ROTO-CONTROL".into(),
                present: true,
                held_by_us: false,
                assigned_to_us: false,
                peer_occupied: true,
                phase_label: "他アプリ (vp)".into(),
            },
        ];
        assert_eq!(
            find_peer_held_inspect_gear(&peer_gears).map(|g| g.gear_id.as_str()),
            Some("roto")
        );
        assert!(find_peer_held_inspect_gear(&gears).is_none());

        // `resolve_auto_inspect_rack_variant`: LPD8-only present (mitomac) auto-selects `Lpd8`,
        // while held or dual-present prefers `Roto` > `Lpd8`.
        let lpd8_only = vec![LnxGearSelectEntry {
            gear_id: "lpd8".into(),
            profile_id: "lpd8".into(),
            name: "AKAI LPD8 mk2".into(),
            present: true,
            held_by_us: false,
            assigned_to_us: false,
            peer_occupied: false,
            phase_label: "待機".into(),
        }];
        assert_eq!(
            resolve_auto_inspect_rack_variant(&lpd8_only),
            Some(InspectRackVariant::Lpd8)
        );
        assert_eq!(
            resolve_auto_inspect_rack_variant(&peer_gears),
            Some(InspectRackVariant::Roto)
        );
        // Actively held LPD8 overrides unheld present ROTO; empty/non-inspect gears return None
        let held_lpd8_with_idle_roto = vec![
            LnxGearSelectEntry {
                gear_id: "roto".into(),
                profile_id: "roto".into(),
                name: "ROTO-CONTROL".into(),
                present: true,
                held_by_us: false,
                assigned_to_us: false,
                peer_occupied: false,
                phase_label: "待機".into(),
            },
            LnxGearSelectEntry {
                gear_id: "lpd8".into(),
                profile_id: "lpd8".into(),
                name: "AKAI LPD8 mk2".into(),
                present: true,
                held_by_us: true,
                assigned_to_us: true,
                peer_occupied: false,
                phase_label: "使用中".into(),
            },
        ];
        assert_eq!(
            resolve_auto_inspect_rack_variant(&held_lpd8_with_idle_roto),
            Some(InspectRackVariant::Lpd8)
        );
        assert_eq!(resolve_auto_inspect_rack_variant(&[]), None);
    }

    #[test]
    fn multi_page_deck_tabs_sync_bidirectionally_with_hardware_banks_and_fall_back_for_single_page()
    {
        use crate::deck::ProjectedDeckPage;

        let snap = SurfaceSnapshot {
            surface: "vp".into(),
            app: "vp-app".into(),
            mode: crate::protocol::EditorMode::On,
            picking: false,
            fields: vec![],
            selection: None,
            values: serde_json::Map::new(),
            tree: vec![crate::protocol::LinkTreeNode {
                id: "sidebar".into(),
                label: "Sidebar".into(),
                component_id: "sidebar".into(),
                count: 1,
                knob_count: 1,
                children: vec![],
            }],
            deck: None,
            deck_error: None,
        };

        // 1. Single-page deck preserves legacy `Global | Theme | <components>` tabs.
        let single_page = vec![ProjectedDeckPage {
            id: "main".into(),
            label: "Main".into(),
            lcd: "MAIN".into(),
            accent: None,
            bank_start: 0,
            bank_count: 1,
            field_ids: vec!["a".into()],
        }];
        let single_tabs = build_parallel_scope_tabs_for_deck(
            &snap,
            InspectorTab::Global,
            false,
            false,
            &single_page,
            0,
        );
        assert_eq!(
            single_tabs
                .iter()
                .map(|t| t.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Global", "Theme", "Sidebar"]
        );

        // 2. Multi-page deck (4 pages) maps strictly 1:1 to 4 Deck page tabs (1 tab == 1 bank;
        //    `Theme` lives on the trailing palette icon button).
        let four_pages = vec![
            ProjectedDeckPage {
                id: "perf".into(),
                label: "Performance".into(),
                lcd: "PERFORMANCE".into(),
                accent: None,
                bank_start: 0,
                bank_count: 1,
                field_ids: vec!["f1".into()],
            },
            ProjectedDeckPage {
                id: "shell".into(),
                label: "Shell & Layout".into(),
                lcd: "SHELL LAYOUT".into(),
                accent: None,
                bank_start: 1,
                bank_count: 1,
                field_ids: vec!["f2".into()],
            },
            ProjectedDeckPage {
                id: "sidebar".into(),
                label: "Sidebar · Chat".into(),
                lcd: "SIDEBAR CHAT".into(),
                accent: None,
                bank_start: 2,
                bank_count: 1,
                field_ids: vec!["f3".into()],
            },
            ProjectedDeckPage {
                id: "rhythm".into(),
                label: "Rhythm & Ambient".into(),
                lcd: "RHYTHM".into(),
                accent: None,
                bank_start: 3,
                bank_count: 1,
                field_ids: vec!["f4".into()],
            },
        ];

        // Bank 0 -> Page 0 active (strictly 4 tabs)
        let tabs_b0 = build_parallel_scope_tabs_for_deck(
            &snap,
            InspectorTab::Global,
            false,
            false,
            &four_pages,
            0,
        );
        assert_eq!(
            tabs_b0.iter().map(|t| t.label.as_str()).collect::<Vec<_>>(),
            vec![
                "Performance",
                "Shell & Layout",
                "Sidebar · Chat",
                "Rhythm & Ambient",
            ]
        );
        assert!(tabs_b0[0].active);
        assert_eq!(tabs_b0[0].target, ParallelScopeTabTarget::DeckPage(0));

        // Bank 2 -> Page 2 (`Sidebar · Chat`) active
        let tabs_b2 = build_parallel_scope_tabs_for_deck(
            &snap,
            InspectorTab::Global,
            false,
            false,
            &four_pages,
            2,
        );
        assert_eq!(active_deck_page_index(&four_pages, 2), Some(2));
        assert!(!tabs_b2[0].active);
        assert!(tabs_b2[2].active);

        // Theme active -> all 4 Deck page tabs inactive (palette icon button shows active)
        let tabs_theme = build_parallel_scope_tabs_for_deck(
            &snap,
            InspectorTab::Global,
            false,
            true,
            &four_pages,
            2,
        );
        assert!(tabs_theme.iter().all(|t| !t.active));

        // `BankController::set_bank_index` clamps & resets pickup only on change
        let mut ctrl = BankController::default();
        assert!(ctrl.set_bank_index(3, 32));
        assert_eq!(ctrl.bank_index, 3);
        assert!(!ctrl.set_bank_index(3, 32));
        assert!(!ctrl.set_bank_index(99, 32));
        assert_eq!(ctrl.bank_index, 3);
        assert!(ctrl.set_bank_index(1, 32));
        assert_eq!(ctrl.bank_index, 1);
    }

    #[test]
    fn review_target_candidates_group_resolve_and_format_consistently() {
        let targets = vec![
            ReviewTargetCandidate {
                group: "Vantage Point".into(),
                short_label: "agy@smT".into(),
                detail: Some("Chat画像プレビューとBoard導線".into()),
                wire_address: "agent@vantage-point/chat-media-preview".into(),
                focused: true,
                running: true,
            },
            ReviewTargetCandidate {
                group: "creo-ui".into(),
                short_label: "claude@a1b".into(),
                detail: Some("Inspector Rack ROOT 固定".into()),
                wire_address: "agent@creo-ui".into(),
                focused: false,
                running: true,
            },
            ReviewTargetCandidate {
                group: "Vantage Point".into(),
                short_label: "Lead".into(),
                detail: None,
                wire_address: "agent@vantage-point".into(),
                focused: false,
                running: true,
            },
            ReviewTargetCandidate {
                group: "FleetStage".into(),
                short_label: "Lead".into(),
                detail: None,
                wire_address: "agent@fleetstage".into(),
                focused: false,
                running: false,
            },
        ];

        assert_eq!(targets[0].display_label(), "(Vantage Point) agy@smT");
        assert_eq!(targets[1].display_label(), "(creo-ui) claude@a1b");

        // Grouping preserves first-seen repo order and splits running vs standby
        let grouped = group_review_targets(&targets);
        assert_eq!(grouped.running_groups.len(), 2);
        assert_eq!(grouped.running_groups[0].0, "Vantage Point");
        assert_eq!(grouped.running_groups[0].1.len(), 2);
        assert_eq!(grouped.running_groups[1].0, "creo-ui");
        assert_eq!(grouped.running_groups[1].1.len(), 1);
        assert_eq!(grouped.idle_targets.len(), 1);
        assert_eq!(grouped.idle_targets[0].group, "FleetStage");

        // Default resolution tracks `focused == true`
        let res_default = resolve_review_target(&targets, None, Some("agent@vantage-point"))
            .expect("focused target");
        assert_eq!(
            res_default.wire_address,
            "agent@vantage-point/chat-media-preview"
        );
        assert_eq!(res_default.display_label, "(Vantage Point) agy@smT");
        assert!(res_default.is_focused);
        assert!(!res_default.is_manual_override);

        // Manual override selects alternate session and marks `is_manual_override`
        let res_override =
            resolve_review_target(&targets, Some("agent@creo-ui"), Some("agent@vantage-point"))
                .expect("override target");
        assert_eq!(res_override.wire_address, "agent@creo-ui");
        assert_eq!(res_override.display_label, "(creo-ui) claude@a1b");
        assert!(!res_override.is_focused);
        assert!(res_override.is_manual_override);

        // Stale manual override (closed session) falls back cleanly to focused session
        let res_stale =
            resolve_review_target(&targets, Some("agent@closed-repo"), None).expect("fallback");
        assert_eq!(
            res_stale.wire_address,
            "agent@vantage-point/chat-media-preview"
        );
        assert!(res_stale.is_focused);
        assert!(!res_stale.is_manual_override);

        // Empty targets -> None (caller uses legacy default_review_lane / hub lanes)
        assert!(resolve_review_target(&[], None, Some("agent@vantage-point")).is_none());

        // Edge cases: empty group/short_label falls back to wire_address; focused == 0 with empty or
        // unknown default_review_lane falls back cleanly to running -> first idle target.
        let bare = ReviewTargetCandidate {
            group: "  ".into(),
            short_label: "".into(),
            detail: None,
            wire_address: "agent@bare-repo".into(),
            focused: false,
            running: false,
        };
        assert_eq!(bare.display_label(), "agent@bare-repo");
        assert_eq!(bare.row_label(), "agent@bare-repo");

        let idle_only = vec![bare];
        let res_empty_def = resolve_review_target(&idle_only, None, Some("   ")).expect("idle");
        assert_eq!(res_empty_def.wire_address, "agent@bare-repo");
        let res_unknown_def =
            resolve_review_target(&idle_only, None, Some("agent@missing")).expect("idle");
        assert_eq!(res_unknown_def.wire_address, "agent@bare-repo");
    }

    #[test]
    fn optimistic_node_selection_updates_center_and_upper_slots_before_remote_echo_and_rejects_stale_echo()
     {
        use crate::protocol::{LinkFieldConstraints, LinkSelection, LinkTreeNode};

        let make_num_field =
            |id: &str, label: &str, semantic: &str, min: f64, max: f64, init: f64| LinkField {
                id: id.into(),
                label: label.into(),
                field_type: "number".into(),
                semantic: semantic.into(),
                scope: None,
                group: None,
                order: Some(0),
                role: None,
                persistence: None,
                constraints: Some(LinkFieldConstraints {
                    min: Some(min),
                    max: Some(max),
                    step: Some(1.0),
                    unit: None,
                    options: None,
                }),
                initial: serde_json::json!(init),
                css_var: None,
                short: None,
                accent: None,
                control_shape: None,
                center_detent: None,
            };

        let mut surface = SurfaceSnapshot::new("vp#0".into(), "Vantage Point".into());
        surface.fields = vec![
            make_num_field("g.gap", "Gap", "global", 0.0, 24.0, 8.0),
            {
                let mut f = make_num_field("ui.scale", "UI Scale", "component", 0.5, 2.0, 1.0);
                f.group = Some("ui".into());
                f
            },
            {
                let mut f = make_num_field("btn.depth", "厚み", "component", 0.0, 8.0, 3.0);
                f.group = Some("button".into());
                f.css_var = Some("--_button__depth".into());
                f
            },
        ];
        surface.tree = vec![
            LinkTreeNode {
                id: "ui-node".into(),
                component_id: "ui".into(),
                label: "UI".into(),
                count: 1,
                knob_count: 1,
                children: vec![],
            },
            LinkTreeNode {
                id: "btn-node".into(),
                component_id: "button".into(),
                label: "ボタン".into(),
                count: 1,
                knob_count: 1,
                children: vec![],
            },
        ];
        // Initially selected on `ui-node`
        let stale_ui_sel = LinkSelection {
            target_id: "ui-node".into(),
            field_ids: vec!["ui.scale".into()],
            component_id: Some("ui".into()),
        };
        surface.selection = Some(stale_ui_sel.clone());

        // User moves cursor to `btn-node` before remote `SurfaceOutbound::Selection` responds:
        let optimistic = synthesize_optimistic_node_selection(&surface, "btn-node");
        assert_eq!(optimistic.target_id, "btn-node");
        assert_eq!(optimistic.component_id.as_deref(), Some("button"));
        assert_eq!(optimistic.field_ids, vec!["btn.depth"]);

        // Stale echo for `ui-node` is rejected; GPUI exact echo and Web `.creo-button` echo both match!
        assert!(!selection_matches_pending_node(
            Some(&stale_ui_sel),
            &optimistic
        ));
        assert!(selection_matches_pending_node(
            Some(&optimistic),
            &optimistic
        ));
        let web_echo = LinkSelection {
            target_id: ".creo-button".into(),
            field_ids: vec!["btn.depth".into()],
            component_id: Some("button".into()),
        };
        assert!(selection_matches_pending_node(Some(&web_echo), &optimistic));

        // Applying optimistic selection immediately switches `visible_fields` (Center) & `knob_slots` (UPPER)!
        surface.selection = Some(optimistic);
        let mut st = SurfaceTabCoreState::default();
        st.set_tab(InspectorTab::Component);
        let center_ids: Vec<&str> = st
            .visible_fields(&surface)
            .into_iter()
            .map(|f| f.id.as_str())
            .collect();
        assert_eq!(center_ids, vec!["btn.depth"]);
        let upper_slots = st.knob_slots(&surface, None, &std::collections::HashMap::new());
        assert_eq!(upper_slots[0].map(|f| f.id.as_str()), Some("btn.depth"));

        // ABA FIFO queue regression (`A = ui-node` -> `B = btn-node` -> `A = ui-node`):
        // 1) Old snapshot still at `A` (`stale_ui_sel`) arrives BEFORE `B` was processed
        // 2) Intermediate `B` echo arrives
        // 3) Final `A` echo arrives
        // Across ALL 3 snapshots, `Center` (`visible_fields`), `UPPER` (`knob_slots`), and VCM Cursor
        // must remain locked on `A` (`ui.scale`), NEVER flickering back to `B` (`btn.depth`)!
        let t0 = Instant::now();
        let ttl = t0 + Duration::from_secs(2);
        let opt_b = synthesize_optimistic_node_selection(&surface, "btn-node");
        let opt_a = synthesize_optimistic_node_selection(&surface, "ui-node");

        let mut fifo = OptimisticNodeSelectionQueue::new(Some(&stale_ui_sel), opt_b.clone(), ttl);
        fifo.push_request(Some(&stale_ui_sel), opt_a.clone(), ttl);

        // Snapshot 1: pre-B stale `A` snapshot arrives (e.g. from unrelated `Values` broadcast)
        let mut incoming_1 = Some(stale_ui_sel.clone());
        assert!(fifo.reconcile(&mut incoming_1, t0));
        surface.selection = incoming_1;
        assert_eq!(
            st.visible_fields(&surface)[0].id.as_str(),
            "ui.scale",
            "stale A snapshot must keep Center on A without retiring queue"
        );

        // Snapshot 2: intermediate `B` echo arrives -> popped from front, overridden by back (`A`)!
        let mut incoming_2 = Some(opt_b.clone());
        assert!(fifo.reconcile(&mut incoming_2, t0));
        surface.selection = incoming_2;
        assert_eq!(
            st.visible_fields(&surface)[0].id.as_str(),
            "ui.scale",
            "intermediate B echo must NEVER flicker Center to B"
        );
        assert_eq!(
            st.knob_slots(&surface, None, &std::collections::HashMap::new())[0]
                .map(|f| f.id.as_str()),
            Some("ui.scale"),
            "intermediate B echo must NEVER flicker UPPER to B"
        );

        // Snapshot 3: final `A` echo arrives -> queue drains to empty and retires (`false`)!
        let mut incoming_3 = Some(stale_ui_sel.clone());
        assert!(!fifo.reconcile(&mut incoming_3, t0));
        surface.selection = incoming_3;
        assert_eq!(st.visible_fields(&surface)[0].id.as_str(), "ui.scale");

        // Cross-Theme palindrome regression (`NodeA -> NodeB -> NodeA -> Theme -> NodeA` before echoes):
        // Visiting `Theme` suspends override without discarding `[NodeB, NodeA]`, so returning to `NodeA`
        // keeps `baseline_remote = NodeA` and rejects stale `NodeA` + delayed `NodeB` echoes!
        let mut fifo_theme =
            OptimisticNodeSelectionQueue::new(Some(&stale_ui_sel), opt_b.clone(), ttl);
        fifo_theme.push_request(Some(&stale_ui_sel), opt_a.clone(), ttl);
        fifo_theme.suspend_override(); // `-> Theme`
        fifo_theme.push_request(Some(&stale_ui_sel), opt_a.clone(), ttl); // `-> NodeA`

        let mut s1_old_a = Some(stale_ui_sel.clone());
        assert!(fifo_theme.reconcile(&mut s1_old_a, t0));
        surface.selection = s1_old_a;
        assert_eq!(st.visible_fields(&surface)[0].id.as_str(), "ui.scale");

        let mut s2_delayed_b = Some(opt_b);
        assert!(fifo_theme.reconcile(&mut s2_delayed_b, t0));
        surface.selection = s2_delayed_b;
        assert_eq!(
            st.visible_fields(&surface)[0].id.as_str(),
            "ui.scale",
            "delayed B echo after Theme detour must NEVER revert Center/UPPER to B"
        );

        let mut s3_echo_a1 = Some(stale_ui_sel.clone());
        assert!(fifo_theme.reconcile(&mut s3_echo_a1, t0));
        let mut s4_echo_a2 = Some(stale_ui_sel.clone());
        assert!(!fifo_theme.reconcile(&mut s4_echo_a2, t0));

        // Split two-snapshot Pick completion regression (`Picking(false, old A)` -> `Selection(new B)`):
        // GPUI `editor_host` emits `SurfaceOutbound::Picking { active: false }` before
        // `SurfaceOutbound::Selection { selection: Some(B) }`. Focused VCM cursor must land on `B`!
        let mut vcm = crate::vcm::VirtualControlMachine::default();
        let empty_slots: [creo_ui_gpui::InspectSlotSpec; BANK_SIZE] =
            std::array::from_fn(|i| creo_ui_gpui::InspectSlotSpec::empty((i + 1) as u8));
        assert_eq!(vcm.toggle_strip_focus(false), crate::vcm::VcmLevel::Scene);

        let sel_b = LinkSelection {
            target_id: "btn-node".into(),
            field_ids: vec!["btn.depth".into()],
            component_id: Some("button".into()),
        };
        let mut tab_pick = SurfaceTabCoreState::default();
        surface.picking = true;
        surface.selection = Some(stale_ui_sel.clone()); // `ui-node` (Scene index 2)

        // Seed focused VCM cursor while `ui-node` is active (`Global=0, Theme=1, ui-node=2, btn-node=3`)
        let tabs_initial =
            build_parallel_scope_tabs(&surface, InspectorTab::Component, false, false);
        let snap_init = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &empty_slots,
            &[],
            &tabs_initial,
            &tabs_initial,
            0,
            1,
            &[],
            true,
            true,
            false,
            false,
        );
        assert_eq!(snap_init.active_strip_index, Some(2));

        // Snapshot 1: `Picking(false)` arrives FIRST while `selection` is STILL `ui-node` (`stale_ui_sel`)
        surface.picking = false;
        let (promote_1, reseed_1) = tab_pick.consume_external_pick_or_selection(
            true,
            false,
            false,
            Some(&stale_ui_sel),
            surface.selection.as_ref(),
            false,
        );
        assert!(promote_1 && reseed_1);
        assert!(tab_pick.awaiting_pick_selection);
        vcm.clear_pending_cursor();
        let tabs_s1 = build_parallel_scope_tabs(&surface, tab_pick.bank.tab, false, false);
        let snap_s1 = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &empty_slots,
            &[],
            &tabs_s1,
            &tabs_s1,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(snap_s1.active_strip_index, Some(2)); // Temporarily re-seeded to `A` on Snapshot 1

        // Snapshot 2: `Selection(btn-node)` arrives (`was_picking == false` now!)
        surface.selection = Some(sel_b.clone());
        let (promote_2, reseed_2) = tab_pick.consume_external_pick_or_selection(
            false,
            false,
            false,
            Some(&stale_ui_sel),
            surface.selection.as_ref(),
            false,
        );
        assert!(promote_2 && reseed_2);
        assert!(!tab_pick.awaiting_pick_selection);
        vcm.clear_pending_cursor();
        let tabs_s2 = build_parallel_scope_tabs(&surface, tab_pick.bank.tab, false, false);
        let snap_s2 = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &empty_slots,
            &[],
            &tabs_s2,
            &tabs_s2,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(
            snap_s2.active_strip_index,
            Some(3),
            "focused cursor must sync to newly picked btn-node (index 3) on split Selection frame"
        );
        assert_eq!(
            tab_pick.visible_fields(&surface)[0].id.as_str(),
            "btn.depth"
        );

        // Local `SelectNode` while `picking == true` sets `pick_cancelled_locally = true`,
        // so the resulting `Picking(false, old A)` echo must NOT wipe the in-flight queue or cursor!
        tab_pick.pick_cancelled_locally = true;
        assert_eq!(
            tab_pick.consume_external_pick_or_selection(
                true,
                false,
                true,
                Some(&stale_ui_sel),
                Some(&stale_ui_sel),
                false,
            ),
            (false, false)
        );
    }
}
