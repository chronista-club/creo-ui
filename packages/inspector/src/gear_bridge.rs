//! LNX (`lnx-client` + `lnx-gear`) + `midir` virtual-port bridge for ROTO (MIDI mode `SETUP 10`) & Luau controllers.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use lnx_client::{
    ApplyGearSetup, Client, ControlMode, Event, GearView, Hello, KnobConfig, KnobHaptics, Quiesced,
    SelectGearPage, SetEnabled, SetGearSetups, SetupContent, Snapshot, SwitchAction, SwitchConfig,
    protocol::{PROTOCOL_VERSION, Phase},
};
use lnx_gear::roto_palette::closest_index;
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use tokio::sync::{mpsc, watch};

use crate::{
    bank::{
        ROTO_DEFAULT_SETUP, ROTO_MIDI_CHANNEL, ROTO_SEAT_COUNT, ROTO_SWITCH_CC_BASE, RotoMidiSync,
        RotoSeatHaptics, RotoSeatSpec,
    },
    luau::{LedReconciler, LuauScriptHost, MidiMsg, ScriptAction, ScriptEditorState},
};

pub const INSPECTOR_CLIENT_ID: &str = "creo-inspector";
const ROTO_APPLY_DEBOUNCE: Duration = Duration::from_millis(350);
const ROTO_ERROR_BACKOFF: Duration = Duration::from_secs(3);
/// ROTO-CONTROL exposes 4 hardware pages (`0..=3` = Page 1..4 / `B1/4..B4/4`).
pub const ROTO_MAX_PAGES: u8 = 4;

/// Pure page-sync state machine for a single leased ROTO-CONTROL unit.
/// - UI tab / `< B1/4 >` switches call [`Self::note_ui_page`] to schedule a `SelectGearPage` RPC.
/// - Physical ROTO touch-to-follow (`SetRotoKnob`) calls [`Self::note_hardware_page`] so we never
///   echo `SelectGearPage` back to a hardware unit that is already on that page.
/// - Fresh leases and completed `ApplyGearSetup` calls invoke [`Self::reset_hardware_page`] so the
///   physical ROTO immediately aligns with the UI's currently displayed page (`0..=3`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RotoPageSync {
    known_hardware_page: Option<u8>,
    desired_page: Option<u8>,
}

impl RotoPageSync {
    pub(crate) fn note_ui_page(&mut self, page: u8) {
        if page < ROTO_MAX_PAGES {
            self.desired_page = Some(page);
        }
    }

    pub(crate) fn seed_ui_page_if_unset(&mut self, page: u8) {
        if self.desired_page.is_none() && page < ROTO_MAX_PAGES {
            self.desired_page = Some(page);
        }
    }

    pub(crate) fn note_hardware_page(&mut self, page: u8) {
        if page < ROTO_MAX_PAGES {
            self.known_hardware_page = Some(page);
            self.desired_page = Some(page);
        }
    }

    pub(crate) fn reset_hardware_page(&mut self) {
        self.known_hardware_page = None;
        self.desired_page = None;
    }

    #[must_use]
    pub(crate) fn pending_select_page(&self) -> Option<u8> {
        let desired = self.desired_page?;
        if desired < ROTO_MAX_PAGES && self.known_hardware_page != Some(desired) {
            Some(desired)
        } else {
            None
        }
    }

    pub(crate) fn mark_page_sent(&mut self, page: u8) {
        if page < ROTO_MAX_PAGES {
            self.known_hardware_page = Some(page);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GearPillStatus {
    pub gear_id: String,
    pub profile_id: String,
    pub name: String,
    pub present: bool,
    pub held_by_us: bool,
    pub is_roto_native: bool,
    pub assigned_to_us: bool,
    /// `true` when another LNX client actively holds or expects this gear (`AutoGearCandidate::is_owned_or_active_by_peer`).
    pub peer_occupied: bool,
    pub phase_label: String,
    pub luau_error: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct GearBridgeSnapshot {
    pub lnx_connected: bool,
    pub lnx_status: String,
    pub gears: Vec<GearPillStatus>,
}

#[derive(Debug, Clone)]
pub enum GearUiCommand {
    SetGearEnabled {
        gear_id: String,
        enabled: bool,
    },
    /// Re-arm automatic Inspect gear interlock after external peer `Quiesce` when the user actively focuses Inspector.
    ReclaimAutoGears,
    /// Synchronize `Live` (EditorMode ON/OFF) state with LNX:
    /// - `active == true`: auto-claim present Inspect-dedicated gear (`ROTO` first, `LPD8` fallback) if idle/unassigned.
    /// - `active == false`: cleanly release all Inspect-dedicated gears held by `creo-inspector` so peers (e.g. `ladyland`) can use them immediately.
    SetLiveSync {
        active: bool,
    },
    SyncEditorState {
        editor: ScriptEditorState,
        roto_seats: Vec<RotoSeatSpec>,
        roto_targets: Box<[Option<f64>; ROTO_SEAT_COUNT]>,
    },
    /// Explicitly switch the physical ROTO-CONTROL hardware page (`0..=3` = `B1/4..B4/4`)
    /// when initiated by UI Deck tab click or `< B1/4 >` bank stepping (never on ROTO touch-to-follow).
    SelectRotoPage {
        page: u8,
    },
    Shutdown,
}

const AUTO_CLAIM_COOLDOWN: Duration = Duration::from_millis(1500);

/// Pure snapshot projection of a single LNX gear used by [`AutoGearInterlock`] to decide automatic acquisition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoGearCandidate {
    pub gear_id: String,
    pub profile_id: String,
    pub present: bool,
    pub phase: Phase,
    pub assigned_to_us: bool,
    /// `true` when `assignment.client_id` belongs to another LNX client (e.g. `"vp"`).
    pub assigned_to_peer: bool,
    /// Mirrors `assignment.expected` (whether the assigned client expects auto-reacquisition).
    pub expected: bool,
    /// `true` when `state.lease.is_some()` (an active session currently holds the lease).
    pub has_lease: bool,
    pub revision: u64,
}

impl AutoGearCandidate {
    #[must_use]
    pub fn from_gear_view(g: &GearView) -> Self {
        let assigned_to_us = is_assigned_to_inspector(g);
        let assigned_to_peer = g.state.assignment.client_id.is_some() && !assigned_to_us;
        Self {
            gear_id: g.state.gear_id.clone(),
            profile_id: g.state.profile_id.clone(),
            present: g.state.present,
            phase: g.state.phase.clone(),
            assigned_to_us,
            assigned_to_peer,
            expected: g.state.assignment.expected,
            has_lease: g.state.lease.is_some(),
            revision: g.state.assignment.revision,
        }
    }

    /// Inspect-dedicated controller priority (`0` = `ROTO-CONTROL`, `1` = `AKAI LPD8`, `None` = non-Inspect gear such as `nanoKONTROL2` / `X-Touch`).
    #[must_use]
    pub fn inspect_priority(&self) -> Option<u8> {
        let p = self.profile_id.to_ascii_lowercase();
        let g = self.gear_id.to_ascii_lowercase();
        if p.contains("roto") || g.contains("roto") {
            Some(0)
        } else if p.contains("lpd8") || g.contains("lpd8") {
            Some(1)
        } else {
            None
        }
    }

    #[must_use]
    pub fn is_primary_controller(&self) -> bool {
        self.inspect_priority().is_some()
    }

    /// Returns `true` when another LNX client actively holds or expects this gear, so automatic
    /// interlock MUST NOT steal it on launch or focus.
    #[must_use]
    pub fn is_owned_or_active_by_peer(&self) -> bool {
        if self.assigned_to_us {
            return false;
        }
        self.has_lease || self.phase == Phase::Active || (self.assigned_to_peer && self.expected)
    }

    /// Returns `true` when this gear is eligible for automatic acquisition without stealing from a peer:
    /// - unassigned (`!assigned_to_us && !assigned_to_peer`, idle/off/waiting),
    /// - already assigned to us (`assigned_to_us` and currently `Phase::Off` with no lease), or
    /// - completely idle peer gear (`assigned_to_peer && phase == Phase::Off && !expected && !has_lease`).
    #[must_use]
    pub fn is_eligible_for_auto_claim(&self) -> bool {
        if self.is_owned_or_active_by_peer() || self.phase == Phase::Releasing {
            return false;
        }
        if self.assigned_to_us {
            return self.phase == Phase::Off && !self.has_lease;
        }
        if self.assigned_to_peer {
            return self.phase == Phase::Off && !self.expected && !self.has_lease;
        }
        true
    }
}

/// Pure state machine managing One-Tap Live Sync LNX lease acquisition for Inspect-dedicated
/// controllers (`ROTO` priority 0, `LPD8` priority 1) while leaving Lane controllers (`nanoKONTROL2`)
/// untouched and honoring manual user disables in the Latent drawer and external peer `Event::Quiesce` yields.
#[derive(Debug, Default)]
pub struct AutoGearInterlock {
    live_active: bool,
    manual_disabled: HashSet<String>,
    yielded_to_peer: HashSet<String>,
    last_attempt: HashMap<String, (u64, Instant)>,
}

impl AutoGearInterlock {
    /// Update whether Inspector is currently in `Live` (`EditorMode::On` / Theme Live Preview).
    /// Entering `Live` clears prior peer-yield guards and cooldowns so One-Tap Live Sync links promptly.
    pub fn set_live_active(&mut self, active: bool) {
        if active && !self.live_active {
            self.yielded_to_peer.clear();
            self.last_attempt.clear();
        }
        self.live_active = active;
    }

    #[must_use]
    pub const fn is_live_active(&self) -> bool {
        self.live_active
    }

    /// Record an explicit user click on a gear pill in the Latent drawer.
    pub fn note_manual_set(&mut self, gear_id: &str, enabled: bool) {
        self.last_attempt.remove(gear_id);
        if enabled {
            self.manual_disabled.remove(gear_id);
            self.yielded_to_peer.remove(gear_id);
        } else {
            self.manual_disabled.insert(gear_id.to_owned());
        }
    }

    /// Record an external `Event::Quiesce` so `creo-inspector` yields cleanly without fighting the peer app.
    pub fn note_quiesced(&mut self, gear_id: &str) {
        self.last_attempt.remove(gear_id);
        self.yielded_to_peer.insert(gear_id.to_owned());
    }

    /// Re-arm peer-yielded Inspect controllers when the user explicitly re-activates or focuses `creo-inspector`
    /// (does NOT override explicit manual OFF toggles made by the user in the Latent drawer).
    pub fn reclaim_on_user_focus(&mut self) {
        self.yielded_to_peer.clear();
        self.last_attempt.clear();
    }

    /// Plan `SetEnabled(false)` release requests for all Inspect-dedicated gears (`ROTO` / `LPD8`)
    /// currently leased or expected by `creo-inspector` when `Live` transitions OFF.
    pub fn plan_live_off_releases(&mut self, candidates: &[AutoGearCandidate]) -> Vec<SetEnabled> {
        let mut out = Vec::new();
        for c in candidates {
            if c.inspect_priority().is_none() || !c.assigned_to_us {
                continue;
            }
            if c.has_lease || c.expected || c.phase != Phase::Off {
                self.last_attempt.remove(&c.gear_id);
                out.push(SetEnabled {
                    gear_id: c.gear_id.clone(),
                    enabled: false,
                    expected_revision: c.revision,
                    takeover: false,
                });
            }
        }
        out
    }

    /// Plan `SetEnabled` requests for idle/unassigned Inspect-dedicated controllers (`ROTO` > `LPD8`)
    /// while `live_active == true`.
    ///
    /// Never issues automatic `takeover: true` against a gear actively leased or `expected: true`
    /// by another LNX client (such as `vp` or `ladyland`). Users may still explicitly take over any
    /// gear via the 1-click Takeover CTA or Latent drawer (`GearUiCommand::SetGearEnabled`).
    pub fn plan_acquisitions(
        &mut self,
        candidates: &[AutoGearCandidate],
        now: Instant,
    ) -> Vec<SetEnabled> {
        if !self.live_active {
            return Vec::new();
        }
        let mut inspect_gears: Vec<&AutoGearCandidate> = candidates
            .iter()
            .filter(|c| c.present && c.inspect_priority().is_some())
            .collect();
        inspect_gears.sort_by(|a, b| {
            a.inspect_priority()
                .unwrap_or(u8::MAX)
                .cmp(&b.inspect_priority().unwrap_or(u8::MAX))
                .then_with(|| a.gear_id.cmp(&b.gear_id))
        });

        // If an Inspect-dedicated gear is already held/active by us, do not auto-claim a lower-priority backup.
        for c in &inspect_gears {
            if c.assigned_to_us
                && (c.has_lease || c.phase == Phase::Active || c.phase == Phase::Waiting)
            {
                self.last_attempt.remove(&c.gear_id);
                return Vec::new();
            }
        }

        for c in inspect_gears {
            if !c.is_eligible_for_auto_claim() {
                continue;
            }
            if self.manual_disabled.contains(&c.gear_id)
                || self.yielded_to_peer.contains(&c.gear_id)
            {
                continue;
            }
            if let Some(&(prev_rev, since)) = self.last_attempt.get(&c.gear_id)
                && prev_rev == c.revision
                && now.duration_since(since) < AUTO_CLAIM_COOLDOWN
            {
                return Vec::new();
            }
            self.last_attempt
                .insert(c.gear_id.clone(), (c.revision, now));
            return vec![SetEnabled {
                gear_id: c.gear_id.clone(),
                enabled: true,
                expected_revision: c.revision,
                // Only needed when reassigning a completely idle (`Phase::Off`, `!expected`, no lease)
                // gear whose stale `assignment.client_id` still references another client.
                takeover: c.assigned_to_peer,
            }];
        }
        Vec::new()
    }
}

#[derive(Debug, Clone)]
pub enum GearHardwareEvent {
    Script {
        action: ScriptAction,
        motor_mode: crate::bank::MotorMode,
    },
}

#[derive(Clone)]
pub struct GearShutdownHandle {
    cmd_tx: mpsc::UnboundedSender<GearUiCommand>,
    done: Arc<(Mutex<bool>, Condvar)>,
}

impl GearShutdownHandle {
    /// Signals shutdown to the LNX worker thread and waits up to `timeout`
    /// for QUIC `set_enabled(false)` + `client.close()` lease release to complete.
    pub fn shutdown_blocking(&self, timeout: Duration) {
        let _ = self.cmd_tx.send(GearUiCommand::Shutdown);
        let (lock, cvar) = &*self.done;
        if let Ok(guard) = lock.lock() {
            let _ = cvar.wait_timeout_while(guard, timeout, |finished| !*finished);
        }
    }
}

struct WorkerDoneGuard(Arc<(Mutex<bool>, Condvar)>);

impl Drop for WorkerDoneGuard {
    fn drop(&mut self) {
        let (lock, cvar) = &*self.0;
        if let Ok(mut finished) = lock.lock() {
            *finished = true;
            cvar.notify_all();
        }
    }
}

pub struct GearBridgeHandle {
    pub cmd_tx: mpsc::UnboundedSender<GearUiCommand>,
    pub state_rx: watch::Receiver<GearBridgeSnapshot>,
    pub event_rx: Arc<Mutex<mpsc::UnboundedReceiver<GearHardwareEvent>>>,
    shutdown: GearShutdownHandle,
}

impl GearBridgeHandle {
    #[must_use]
    pub fn shutdown_handle(&self) -> GearShutdownHandle {
        self.shutdown.clone()
    }
}

struct RotoHardwareState {
    setup_slot: u8,
    motor_sync: RotoMidiSync,
    page_sync: RotoPageSync,
    applied_content: Option<SetupContent>,
    in_flight_content: Option<SetupContent>,
    pending_content: Option<(SetupContent, Instant)>,
    was_configuring: bool,
    last_current_setup: Option<u8>,
    backoff_until: Option<Instant>,
}

impl RotoHardwareState {
    fn new(setup_slot: u8, current_setup: Option<u8>, configuring: bool) -> Self {
        Self {
            setup_slot,
            motor_sync: RotoMidiSync::default(),
            page_sync: RotoPageSync::default(),
            applied_content: None,
            in_flight_content: None,
            pending_content: None,
            was_configuring: configuring,
            last_current_setup: current_setup,
            backoff_until: None,
        }
    }
}

struct ActiveGearIo {
    lease_token: String,
    opened_input_names: HashSet<String>,
    opened_output_names: HashSet<String>,
    inputs: Vec<MidiInputConnection<()>>,
    outputs: Arc<Mutex<Vec<MidiOutputConnection>>>,
    host: LuauScriptHost,
    reconciler: LedReconciler,
    roto: Option<RotoHardwareState>,
}

fn is_roto_gear(g: &GearView) -> bool {
    g.state.profile_id == "roto" || g.state.gear_id == "roto"
}

fn choose_roto_setup_slot(g: &GearView) -> u8 {
    if let Some(owned) = g
        .setup_owners
        .get(INSPECTOR_CLIENT_ID)
        .and_then(|s| s.first().copied())
    {
        return owned;
    }
    let taken_by_other = |slot: u8| {
        g.setup_owners
            .iter()
            .any(|(owner, slots)| owner != INSPECTOR_CLIENT_ID && slots.contains(&slot))
    };
    if !taken_by_other(ROTO_DEFAULT_SETUP) {
        return ROTO_DEFAULT_SETUP;
    }
    (9..64u8).find(|&s| !taken_by_other(s)).unwrap_or(63)
}

#[must_use]
pub fn build_roto_setup_content(seats: &[RotoSeatSpec]) -> SetupContent {
    let knobs: Vec<KnobConfig> = seats
        .iter()
        .filter(|s| (s.seat as usize) < ROTO_SEAT_COUNT)
        .map(|s| KnobConfig {
            control: s.seat,
            mode: ControlMode::Cc14,
            channel: ROTO_MIDI_CHANNEL,
            param: s.seat,
            nrpn_address: 0,
            min: 0,
            max: 16383,
            name: s.name.clone(),
            color: s.color,
            haptics: match &s.haptics {
                RotoSeatHaptics::Smooth => KnobHaptics::Smooth {
                    indents: Vec::new(),
                },
                RotoSeatHaptics::CentreIndent => KnobHaptics::CentreIndent,
                RotoSeatHaptics::Steps(names) => KnobHaptics::Steps {
                    names: names.clone(),
                },
            },
        })
        .collect();

    let mint = closest_index(68, 194, 181);
    let dim_mint = closest_index(18, 52, 48);
    let cyan = closest_index(90, 178, 255);
    let dim_cyan = closest_index(22, 46, 68);
    let amber = closest_index(245, 176, 65);
    let dim_amber = closest_index(60, 42, 16);
    let slate = closest_index(140, 152, 165);
    let dim_slate = closest_index(36, 40, 46);
    let white = closest_index(255, 255, 255);

    let button_defs: [(&str, u8, u8, u8); 8] = [
        ("< BANK", slate, mint, dim_slate),
        ("BANK >", slate, mint, dim_slate),
        ("TAB", cyan, cyan, dim_cyan),
        ("PICK", cyan, white, dim_cyan),
        ("EDITOR", mint, mint, dim_mint),
        ("SURFACE", slate, white, dim_slate),
        ("RESET", amber, amber, dim_amber),
        ("SEND WIRE", mint, white, dim_mint),
    ];

    let mut switches = Vec::with_capacity(32);
    for page in 0..4u8 {
        for (sw, &(name, color, led_on, led_off)) in button_defs.iter().enumerate() {
            switches.push(SwitchConfig {
                control: page * 8 + (sw as u8),
                mode: ControlMode::Cc7,
                channel: ROTO_MIDI_CHANNEL,
                param: ROTO_SWITCH_CC_BASE + (sw as u8),
                nrpn_address: 0,
                min: 0,
                max: 127,
                name: name.into(),
                color,
                led_on,
                led_off,
                action: SwitchAction::Push,
                step_names: Vec::new(),
            });
        }
    }

    SetupContent {
        name: "CREO".into(),
        knobs,
        switches,
    }
}

fn send_midi_batch(outputs: &Arc<Mutex<Vec<MidiOutputConnection>>>, batch: &[Vec<u8>]) {
    if batch.is_empty() {
        return;
    }
    if let Ok(mut conns) = outputs.lock() {
        for conn in conns.iter_mut() {
            for msg in batch {
                let _ = conn.send(msg);
            }
        }
    }
}

fn connect_missing_virtual_outputs(
    port_names: &[String],
    opened_names: &mut HashSet<String>,
    outputs: &Arc<Mutex<Vec<MidiOutputConnection>>>,
) -> usize {
    let mut newly_opened = 0usize;
    for target_name in port_names {
        if opened_names.contains(target_name) {
            continue;
        }
        let Ok(midi_out) = MidiOutput::new("creo-inspector-out") else {
            continue;
        };
        let ports = midi_out.ports();
        if let Some(port) = ports
            .into_iter()
            .find(|p| midi_out.port_name(p).ok().as_deref() == Some(target_name.as_str()))
            && let Ok(conn) = midi_out.connect(&port, "creo-inspector-out")
        {
            if let Ok(mut guard) = outputs.lock() {
                guard.push(conn);
            }
            opened_names.insert(target_name.clone());
            newly_opened += 1;
        }
    }
    newly_opened
}

fn connect_missing_raw_midi_inputs(
    gear_id: &str,
    port_names: &[String],
    opened_names: &mut HashSet<String>,
    inputs: &mut Vec<MidiInputConnection<()>>,
    raw_tx: &mpsc::UnboundedSender<(String, Vec<u8>)>,
) -> usize {
    let mut newly_opened = 0usize;
    for target_name in port_names {
        if opened_names.contains(target_name) {
            continue;
        }
        let Ok(mut midi_in) = MidiInput::new("creo-inspector-luau-in") else {
            continue;
        };
        midi_in.ignore(Ignore::None);
        let ports = midi_in.ports();
        let Some(port) = ports
            .into_iter()
            .find(|p| midi_in.port_name(p).ok().as_deref() == Some(target_name.as_str()))
        else {
            continue;
        };
        let gid = gear_id.to_owned();
        let tx = raw_tx.clone();
        if let Ok(conn) = midi_in.connect(
            &port,
            "creo-inspector-luau-in",
            move |_ts, bytes, ()| {
                let _ = tx.send((gid.clone(), bytes.to_vec()));
            },
            (),
        ) {
            inputs.push(conn);
            opened_names.insert(target_name.clone());
            newly_opened += 1;
        }
    }
    newly_opened
}

fn is_relevant_gear(g: &GearView) -> bool {
    matches!(
        g.state.profile_id.as_str(),
        "roto" | "nanokontrol" | "lpd8" | "xtouch" | "maru"
    ) || matches!(g.state.gear_id.as_str(), "roto" | "nanokontrol")
        || LuauScriptHost::has_script_for_gear(&g.state.gear_id, &g.state.profile_id, None)
}

fn is_assigned_to_inspector(g: &GearView) -> bool {
    g.state.assignment.client_id.as_deref() == Some(INSPECTOR_CLIENT_ID)
}

fn is_held_by_session(g: &GearView, session_id: &str) -> bool {
    g.state.phase == Phase::Active
        && g.state
            .lease
            .as_ref()
            .is_some_and(|l| l.session_id == session_id)
}

fn build_bridge_snapshot(
    snap: &Snapshot,
    active_ios: &HashMap<String, ActiveGearIo>,
) -> GearBridgeSnapshot {
    let mut gears = Vec::new();
    for g in snap.gears.iter().filter(|g| is_relevant_gear(g)) {
        let held_by_us = is_held_by_session(g, &snap.session_id);
        let assigned_to_us = is_assigned_to_inspector(g)
            && g.state.assignment.expected
            && g.state.phase != Phase::Off;
        let peer_occupied = AutoGearCandidate::from_gear_view(g).is_owned_or_active_by_peer();
        let is_roto_native = is_roto_gear(g);
        let luau_error = active_ios
            .get(&g.state.gear_id)
            .and_then(|io| io.host.last_error().map(str::to_owned))
            .or_else(|| {
                if held_by_us {
                    g.config_error.clone()
                } else {
                    None
                }
            });
        let phase_label = if !g.state.present {
            "未接続".into()
        } else if held_by_us && g.configuring {
            "書込中…".into()
        } else if held_by_us {
            "使用中".into()
        } else {
            match g.state.phase {
                Phase::Off => "待機".into(),
                Phase::Waiting => "要求中".into(),
                Phase::Active => format!(
                    "他アプリ ({})",
                    g.state.assignment.client_id.as_deref().unwrap_or("other")
                ),
                Phase::Releasing => "引継中".into(),
                Phase::Error => "エラー".into(),
            }
        };
        gears.push(GearPillStatus {
            gear_id: g.state.gear_id.clone(),
            profile_id: g.state.profile_id.clone(),
            name: g.state.name.clone(),
            present: g.state.present,
            held_by_us,
            is_roto_native,
            assigned_to_us,
            peer_occupied,
            phase_label,
            luau_error,
        });
    }
    GearBridgeSnapshot {
        lnx_connected: true,
        lnx_status: format!("LNX v{}", snap.service.version),
        gears,
    }
}

async fn ensure_roto_setups_registered(client: &Client, snapshot: &mut Snapshot) {
    let targets: Vec<(String, u8)> = snapshot
        .gears
        .iter()
        .filter(|g| is_roto_gear(g))
        .filter_map(|g| {
            let slot = choose_roto_setup_slot(g);
            let already = g
                .setup_owners
                .get(INSPECTOR_CLIENT_ID)
                .is_some_and(|s| s.contains(&slot));
            (!already).then(|| (g.state.gear_id.clone(), slot))
        })
        .collect();

    for (gear_id, slot) in targets {
        if let Ok(next_snap) = client
            .set_gear_setups(&SetGearSetups {
                gear_id,
                setups: vec![slot],
            })
            .await
        {
            *snapshot = next_snap;
        }
    }
}

fn reconcile_active_gears(
    snap: &Snapshot,
    active: &mut HashMap<String, ActiveGearIo>,
    raw_tx: &mpsc::UnboundedSender<(String, Vec<u8>)>,
) {
    let mut keep = HashMap::new();
    for g in &snap.gears {
        let Some(lease) = &g.state.lease else {
            continue;
        };
        if g.state.phase == Phase::Active && lease.session_id == snap.session_id {
            keep.insert(g.state.gear_id.clone(), (lease.token.clone(), g));
        }
    }

    active.retain(|gear_id, io| {
        keep.get(gear_id)
            .is_some_and(|(tok, _)| tok == &io.lease_token)
    });

    for (gear_id, (lease_token, g)) in keep {
        if let Some(existing) = active.get_mut(&gear_id) {
            let new_out = connect_missing_virtual_outputs(
                &g.native_ports.outputs,
                &mut existing.opened_output_names,
                &existing.outputs,
            );
            let _ = connect_missing_raw_midi_inputs(
                &gear_id,
                &g.native_ports.inputs,
                &mut existing.opened_input_names,
                &mut existing.inputs,
                raw_tx,
            );
            if new_out > 0 {
                if let Some(roto) = &mut existing.roto {
                    roto.motor_sync.forget_sent();
                }
                existing.reconciler.reset();
            }
            if let Some(roto) = &mut existing.roto {
                if roto.was_configuring && !g.configuring {
                    if g.config_error.is_none() {
                        if let Some(done) = roto.in_flight_content.take() {
                            roto.applied_content = Some(done);
                        }
                        roto.motor_sync.forget_sent();
                        roto.page_sync.reset_hardware_page();
                        existing.reconciler.reset();
                    } else {
                        roto.in_flight_content = None;
                        roto.backoff_until = Some(Instant::now() + ROTO_ERROR_BACKOFF);
                    }
                }
                if g.current_setup != roto.last_current_setup {
                    roto.last_current_setup = g.current_setup;
                    roto.motor_sync.forget_sent();
                    roto.page_sync.reset_hardware_page();
                    existing.reconciler.reset();
                }
                roto.was_configuring = g.configuring;
            }
            continue;
        }

        let Some(host) = LuauScriptHost::load_for_gear(&gear_id, None)
            .ok()
            .or_else(|| LuauScriptHost::load_for_gear(&g.state.profile_id, None).ok())
        else {
            continue;
        };
        let mut opened_output_names = HashSet::new();
        let outputs = Arc::new(Mutex::new(Vec::new()));
        let _ = connect_missing_virtual_outputs(
            &g.native_ports.outputs,
            &mut opened_output_names,
            &outputs,
        );
        let mut opened_input_names = HashSet::new();
        let mut inputs = Vec::new();
        let _ = connect_missing_raw_midi_inputs(
            &gear_id,
            &g.native_ports.inputs,
            &mut opened_input_names,
            &mut inputs,
            raw_tx,
        );
        let roto = is_roto_gear(g).then(|| {
            RotoHardwareState::new(choose_roto_setup_slot(g), g.current_setup, g.configuring)
        });

        active.insert(
            gear_id,
            ActiveGearIo {
                lease_token,
                opened_input_names,
                opened_output_names,
                inputs,
                outputs,
                host,
                reconciler: LedReconciler::default(),
                roto,
            },
        );
    }
}

async fn sync_roto_setup_and_project(
    client: &Client,
    snapshot: &mut Snapshot,
    active: &mut HashMap<String, ActiveGearIo>,
    editor: &ScriptEditorState,
    roto_seats: &[RotoSeatSpec],
    roto_targets: &[Option<f64>; ROTO_SEAT_COUNT],
) {
    ensure_roto_setups_registered(client, snapshot).await;

    let desired_setup = build_roto_setup_content(roto_seats);
    let now = Instant::now();

    let gear_ids: Vec<String> = active.keys().cloned().collect();
    for gear_id in gear_ids {
        let g_opt = snapshot
            .gears
            .iter()
            .find(|g| g.state.gear_id == gear_id)
            .cloned();
        let configuring = g_opt.as_ref().is_some_and(|g| g.configuring);
        let setup_registered = g_opt.as_ref().is_some_and(|g| {
            g.setup_owners
                .get(INSPECTOR_CLIENT_ID)
                .is_some_and(|s| !s.is_empty())
        });

        let mut apply_req: Option<ApplyGearSetup> = None;
        if let Some(io) = active.get_mut(&gear_id)
            && let Some(roto) = &mut io.roto
        {
            let already_matches = roto.applied_content.as_ref() == Some(&desired_setup)
                || roto.in_flight_content.as_ref() == Some(&desired_setup);
            if already_matches {
                roto.pending_content = None;
            } else {
                match &roto.pending_content {
                    Some((prev, _)) if prev == &desired_setup => {}
                    _ => {
                        roto.pending_content = Some((desired_setup.clone(), now));
                    }
                }
                // If no setup has been written yet and seats are already populated, apply immediately (0ms);
                // if seats are momentarily empty during startup WS handshake, wait `ROTO_APPLY_DEBOUNCE` (350ms)
                // so we flash USB serial once with real knob labels rather than twice.
                let debounce_ready = (roto.applied_content.is_none() && !roto_seats.is_empty())
                    || roto.pending_content.as_ref().is_some_and(|(_, since)| {
                        now.duration_since(*since) >= ROTO_APPLY_DEBOUNCE
                    });
                let backoff_clear = roto.backoff_until.is_none_or(|until| now >= until);

                if !configuring
                    && setup_registered
                    && roto.in_flight_content.is_none()
                    && debounce_ready
                    && backoff_clear
                {
                    apply_req = Some(ApplyGearSetup {
                        gear_id: gear_id.clone(),
                        lease_token: io.lease_token.clone(),
                        setup: roto.setup_slot,
                        content: desired_setup.clone(),
                    });
                }
            }
        }

        if let Some(req) = apply_req {
            match client.apply_gear_setup(&req).await {
                Ok(next_snap) => {
                    *snapshot = next_snap;
                    let still_configuring = snapshot
                        .gears
                        .iter()
                        .find(|g| g.state.gear_id == gear_id)
                        .is_some_and(|g| g.configuring);
                    let has_err = snapshot
                        .gears
                        .iter()
                        .find(|g| g.state.gear_id == gear_id)
                        .is_some_and(|g| g.config_error.is_some());
                    if let Some(io) = active.get_mut(&gear_id)
                        && let Some(roto) = &mut io.roto
                    {
                        roto.pending_content = None;
                        roto.was_configuring = still_configuring;
                        if still_configuring {
                            roto.in_flight_content = Some(req.content);
                        } else if !has_err {
                            roto.applied_content = Some(req.content);
                            roto.motor_sync.forget_sent();
                            roto.page_sync.reset_hardware_page();
                            io.reconciler.reset();
                        } else {
                            roto.backoff_until = Some(Instant::now() + ROTO_ERROR_BACKOFF);
                        }
                    }
                }
                Err(_) => {
                    if let Some(io) = active.get_mut(&gear_id)
                        && let Some(roto) = &mut io.roto
                    {
                        roto.backoff_until = Some(Instant::now() + ROTO_ERROR_BACKOFF);
                    }
                }
            }
        }

        let now_configuring = snapshot
            .gears
            .iter()
            .find(|g| g.state.gear_id == gear_id)
            .is_some_and(|g| g.configuring);
        if now_configuring {
            continue;
        }

        // Align physical ROTO page (`0..=3`) after setup is applied and whenever the UI switches banks/tabs.
        let mut page_req: Option<SelectGearPage> = None;
        if let Some(io) = active.get_mut(&gear_id)
            && let Some(roto) = &mut io.roto
        {
            if editor.bank_index > 0
                && let Ok(ui_page) = u8::try_from(editor.bank_index - 1)
            {
                roto.page_sync.seed_ui_page_if_unset(ui_page);
            }
            let backoff_clear = roto
                .backoff_until
                .is_none_or(|until| Instant::now() >= until);
            if setup_registered
                && roto.in_flight_content.is_none()
                && roto.applied_content.is_some()
                && backoff_clear
                && let Some(page) = roto.page_sync.pending_select_page()
            {
                page_req = Some(SelectGearPage {
                    gear_id: gear_id.clone(),
                    lease_token: io.lease_token.clone(),
                    page,
                });
            }
        }
        if let Some(req) = page_req {
            match client.select_gear_page(&req).await {
                Ok(next_snap) => {
                    *snapshot = next_snap;
                    if let Some(io) = active.get_mut(&gear_id)
                        && let Some(roto) = &mut io.roto
                    {
                        roto.page_sync.mark_page_sent(req.page);
                    }
                }
                Err(_) => {
                    if let Some(io) = active.get_mut(&gear_id)
                        && let Some(roto) = &mut io.roto
                    {
                        roto.backoff_until = Some(Instant::now() + ROTO_ERROR_BACKOFF);
                    }
                }
            }
        }

        if let Some(io) = active.get_mut(&gear_id) {
            if io.host.reload_if_changed() {
                io.reconciler.reset();
            }
            let mut batch: Vec<Vec<u8>> = Vec::new();
            if let Some(roto) = &mut io.roto {
                for cc_msg in roto.motor_sync.pending_sends(roto_targets, Instant::now()) {
                    batch.push(cc_msg.to_vec());
                }
            }
            if let Ok(leds) = io.host.render_leds(editor, &mut io.reconciler) {
                batch.extend(leds);
            }
            send_midi_batch(&io.outputs, &batch);
        }
    }
}

async fn apply_auto_interlock(
    client: &Client,
    snapshot: &mut Snapshot,
    interlock: &mut AutoGearInterlock,
) {
    let candidates: Vec<AutoGearCandidate> = snapshot
        .gears
        .iter()
        .map(AutoGearCandidate::from_gear_view)
        .collect();
    let reqs = interlock.plan_acquisitions(&candidates, Instant::now());
    for req in reqs {
        if let Ok(next_snap) = client.set_enabled(&req).await {
            *snapshot = next_snap;
        }
    }
}

struct TerminationSignals {
    #[cfg(unix)]
    sigterm: Option<tokio::signal::unix::Signal>,
    #[cfg(unix)]
    sigint: Option<tokio::signal::unix::Signal>,
}

impl TerminationSignals {
    fn new() -> Self {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            Self {
                sigterm: signal(SignalKind::terminate()).ok(),
                sigint: signal(SignalKind::interrupt()).ok(),
            }
        }
        #[cfg(not(unix))]
        {
            Self {}
        }
    }

    async fn recv(&mut self) {
        #[cfg(unix)]
        {
            tokio::select! {
                _ = async {
                    match &mut self.sigterm {
                        Some(s) => { let _ = s.recv().await; }
                        None => std::future::pending::<()>().await,
                    }
                } => {}
                _ = async {
                    match &mut self.sigint {
                        Some(s) => { let _ = s.recv().await; }
                        None => std::future::pending::<()>().await,
                    }
                } => {}
            }
        }
        #[cfg(not(unix))]
        {
            std::future::pending::<()>().await;
        }
    }
}

pub fn spawn_gear_bridge() -> GearBridgeHandle {
    spawn_gear_bridge_with_cleanup(None)
}

pub fn spawn_gear_bridge_with_cleanup(
    on_signal_cleanup: Option<Arc<dyn Fn() + Send + Sync>>,
) -> GearBridgeHandle {
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<GearUiCommand>();
    let (ev_tx, ev_rx) = mpsc::unbounded_channel::<GearHardwareEvent>();
    let (state_tx, state_rx) = watch::channel(GearBridgeSnapshot {
        lnx_connected: false,
        lnx_status: "LNX 未接続".into(),
        gears: Vec::new(),
    });
    let done = Arc::new((Mutex::new(false), Condvar::new()));
    let worker_done = Arc::clone(&done);

    std::thread::spawn(move || {
        let _done_guard = WorkerDoneGuard(worker_done);
        let Ok(rt) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        else {
            return;
        };
        rt.block_on(async move {
            let mut latest_editor = ScriptEditorState::default();
            let mut latest_roto_seats: Vec<RotoSeatSpec> = Vec::new();
            let mut latest_roto_targets = [None; ROTO_SEAT_COUNT];
            let mut auto_interlock = AutoGearInterlock::default();
            let mut term_signals = TerminationSignals::new();

            loop {
                let hello = Hello {
                    protocol_version: PROTOCOL_VERSION,
                    client_id: INSPECTOR_CLIENT_ID.into(),
                    display_name: "Creo Inspector".into(),
                    auth_token: String::new(),
                    native_midi: true,
                    initial_enabled_profiles: Vec::new(),
                };

                let mut retry_delay = Duration::from_secs(3);

                let connect_res = tokio::select! {
                    () = term_signals.recv() => {
                        if let Some(hook) = &on_signal_cleanup {
                            hook();
                        }
                        std::process::exit(0);
                    }
                    res = Client::connect_default(hello) => res,
                };

                match connect_res {
                    Ok((client, mut snapshot)) => {
                        let (raw_tx, mut raw_rx) = mpsc::unbounded_channel::<(String, Vec<u8>)>();
                        let mut active_ios: HashMap<String, ActiveGearIo> = HashMap::new();
                        ensure_roto_setups_registered(&client, &mut snapshot).await;
                        apply_auto_interlock(&client, &mut snapshot, &mut auto_interlock).await;
                        reconcile_active_gears(&snapshot, &mut active_ios, &raw_tx);
                        sync_roto_setup_and_project(
                            &client,
                            &mut snapshot,
                            &mut active_ios,
                            &latest_editor,
                            &latest_roto_seats,
                            &latest_roto_targets,
                        )
                        .await;
                        let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));

                        let mut tick = tokio::time::interval(Duration::from_millis(400));
                        let mut shutdown = false;
                        let mut terminated_by_signal = false;

                        loop {
                            tokio::select! {
                                () = term_signals.recv() => {
                                    shutdown = true;
                                    terminated_by_signal = true;
                                    break;
                                }
                                _ = tick.tick() => {
                                    let needs_port_refresh = snapshot.gears.iter().any(|g| {
                                        is_held_by_session(g, &snapshot.session_id)
                                            && (g.configuring
                                                || g.native_ports.inputs.is_empty()
                                                || active_ios.get(&g.state.gear_id).is_none_or(|io| {
                                                    io.opened_input_names.len() < g.native_ports.inputs.len()
                                                        || io.opened_output_names.len() < g.native_ports.outputs.len()
                                                }))
                                    });
                                    if needs_port_refresh
                                        && let Ok(fresh) = client.snapshot().await
                                    {
                                        snapshot = fresh;
                                    }
                                    apply_auto_interlock(&client, &mut snapshot, &mut auto_interlock).await;
                                    reconcile_active_gears(&snapshot, &mut active_ios, &raw_tx);
                                    sync_roto_setup_and_project(
                                        &client,
                                        &mut snapshot,
                                        &mut active_ios,
                                        &latest_editor,
                                        &latest_roto_seats,
                                        &latest_roto_targets,
                                    )
                                    .await;
                                    let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                }
                                Some((gear_id, raw_bytes)) = raw_rx.recv() => {
                                    let is_configuring = snapshot
                                        .gears
                                        .iter()
                                        .find(|g| g.state.gear_id == gear_id)
                                        .is_some_and(|g| g.configuring);
                                    if !is_configuring
                                        && let Some(msg) = MidiMsg::from_raw(&raw_bytes)
                                        && let Some(io) = active_ios.get_mut(&gear_id)
                                    {
                                        if let (
                                            Some(roto),
                                            MidiMsg::Cc {
                                                channel,
                                                cc,
                                                value,
                                            },
                                        ) = (&mut io.roto, &msg)
                                        {
                                            roto.motor_sync.note_received(
                                                *channel,
                                                *cc,
                                                *value,
                                                Instant::now(),
                                            );
                                        }
                                        if io.host.reload_if_changed() {
                                            io.reconciler.reset();
                                        }
                                        if let Ok(acts) = io.host.on_midi(&msg, &latest_editor) {
                                            let gid_lower = gear_id.to_ascii_lowercase();
                                            let motor_mode = if io.roto.is_some()
                                                || gid_lower.contains("xtouch")
                                                || gid_lower.contains("x-touch")
                                            {
                                                crate::bank::MotorMode::Motorized
                                            } else {
                                                crate::bank::MotorMode::NonMotorized
                                            };
                                            for action in acts {
                                                if let ScriptAction::SetRotoKnob { seat, .. } = &action
                                                    && let Some(roto) = &mut io.roto
                                                {
                                                    let hw_page = (seat.saturating_sub(1) / 8) as u8;
                                                    roto.page_sync.note_hardware_page(hw_page);
                                                }
                                                let _ = ev_tx.send(GearHardwareEvent::Script {
                                                    action,
                                                    motor_mode,
                                                });
                                            }
                                        }
                                    }
                                }
                                lnx_ev = client.recv_event() => match lnx_ev {
                                    Ok(Event::State { snapshot: next_snap }) => {
                                        snapshot = next_snap;
                                        apply_auto_interlock(&client, &mut snapshot, &mut auto_interlock).await;
                                        reconcile_active_gears(&snapshot, &mut active_ios, &raw_tx);
                                        sync_roto_setup_and_project(
                                            &client,
                                            &mut snapshot,
                                            &mut active_ios,
                                            &latest_editor,
                                            &latest_roto_seats,
                                            &latest_roto_targets,
                                        )
                                        .await;
                                        let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                    }
                                    Ok(Event::Quiesce { gear_id, lease_token, .. }) => {
                                        auto_interlock.note_quiesced(&gear_id);
                                        active_ios.remove(&gear_id);
                                        if let Ok(next_snap) = client.quiesced(&Quiesced { gear_id, lease_token }).await {
                                            snapshot = next_snap;
                                            let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                        }
                                    }
                                    Ok(Event::Input { .. }) => {}
                                    Err(_) => break,
                                },
                                cmd = cmd_rx.recv() => match cmd {
                                    Some(GearUiCommand::SetGearEnabled { gear_id, enabled }) => {
                                        auto_interlock.note_manual_set(&gear_id, enabled);
                                        if let Some(g) = snapshot.gears.iter().find(|g| g.state.gear_id == gear_id) {
                                            let req = SetEnabled {
                                                gear_id: gear_id.clone(),
                                                enabled,
                                                expected_revision: g.state.assignment.revision,
                                                takeover: enabled,
                                            };
                                            if !enabled {
                                                active_ios.remove(&gear_id);
                                            }
                                            if let Ok(next_snap) = client.set_enabled(&req).await {
                                                snapshot = next_snap;
                                                reconcile_active_gears(&snapshot, &mut active_ios, &raw_tx);
                                                sync_roto_setup_and_project(
                                                    &client,
                                                    &mut snapshot,
                                                    &mut active_ios,
                                                    &latest_editor,
                                                    &latest_roto_seats,
                                                    &latest_roto_targets,
                                                )
                                                .await;
                                                let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                            }
                                        }
                                    }
                                    Some(GearUiCommand::ReclaimAutoGears) => {
                                        auto_interlock.reclaim_on_user_focus();
                                        apply_auto_interlock(&client, &mut snapshot, &mut auto_interlock).await;
                                        reconcile_active_gears(&snapshot, &mut active_ios, &raw_tx);
                                        sync_roto_setup_and_project(
                                            &client,
                                            &mut snapshot,
                                            &mut active_ios,
                                            &latest_editor,
                                            &latest_roto_seats,
                                            &latest_roto_targets,
                                        )
                                        .await;
                                        let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                    }
                                    Some(GearUiCommand::SetLiveSync { active }) => {
                                        auto_interlock.set_live_active(active);
                                        if active {
                                            apply_auto_interlock(&client, &mut snapshot, &mut auto_interlock).await;
                                        } else {
                                            let candidates: Vec<AutoGearCandidate> = snapshot
                                                .gears
                                                .iter()
                                                .map(AutoGearCandidate::from_gear_view)
                                                .collect();
                                            let releases = auto_interlock.plan_live_off_releases(&candidates);
                                            for req in releases {
                                                active_ios.remove(&req.gear_id);
                                                match client.set_enabled(&req).await {
                                                    Ok(next_snap) => snapshot = next_snap,
                                                    Err(_) => {
                                                        // Retry once against fresh snapshot on transient revision mismatch
                                                        if let Ok(fresh) = client.snapshot().await {
                                                            snapshot = fresh;
                                                            if let Some(g) = snapshot
                                                                .gears
                                                                .iter()
                                                                .find(|g| {
                                                                    g.state.gear_id == req.gear_id
                                                                        && is_assigned_to_inspector(g)
                                                                })
                                                            {
                                                                let retry = SetEnabled {
                                                                    gear_id: req.gear_id.clone(),
                                                                    enabled: false,
                                                                    expected_revision: g.state.assignment.revision,
                                                                    takeover: false,
                                                                };
                                                                if let Ok(next_snap) = client.set_enabled(&retry).await {
                                                                    snapshot = next_snap;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        reconcile_active_gears(&snapshot, &mut active_ios, &raw_tx);
                                        sync_roto_setup_and_project(
                                            &client,
                                            &mut snapshot,
                                            &mut active_ios,
                                            &latest_editor,
                                            &latest_roto_seats,
                                            &latest_roto_targets,
                                        )
                                        .await;
                                        let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                    }
                                    Some(GearUiCommand::SyncEditorState { editor, roto_seats, roto_targets }) => {
                                        latest_editor = editor;
                                        latest_roto_seats = roto_seats;
                                        latest_roto_targets = *roto_targets;
                                        sync_roto_setup_and_project(
                                            &client,
                                            &mut snapshot,
                                            &mut active_ios,
                                            &latest_editor,
                                            &latest_roto_seats,
                                            &latest_roto_targets,
                                        )
                                        .await;
                                    }
                                    Some(GearUiCommand::SelectRotoPage { page }) => {
                                        if page < ROTO_MAX_PAGES {
                                            latest_editor.bank_index = usize::from(page) + 1;
                                        }
                                        for io in active_ios.values_mut() {
                                            if let Some(roto) = &mut io.roto {
                                                roto.page_sync.note_ui_page(page);
                                            }
                                        }
                                        sync_roto_setup_and_project(
                                            &client,
                                            &mut snapshot,
                                            &mut active_ios,
                                            &latest_editor,
                                            &latest_roto_seats,
                                            &latest_roto_targets,
                                        )
                                        .await;
                                    }
                                    Some(GearUiCommand::Shutdown) | None => {
                                        shutdown = true;
                                        break;
                                    }
                                }
                            }
                        }

                        // Release any gears assigned to creo-inspector cleanly before closing QUIC!
                        active_ios.clear();
                        let _ = tokio::time::timeout(Duration::from_millis(800), async {
                            for g in &snapshot.gears {
                                if is_assigned_to_inspector(g) {
                                    let _ = client
                                        .set_enabled(&SetEnabled {
                                            gear_id: g.state.gear_id.clone(),
                                            enabled: false,
                                            expected_revision: g.state.assignment.revision,
                                            takeover: false,
                                        })
                                        .await;
                                }
                            }
                            let _ = client.close().await;
                        })
                        .await;
                        if terminated_by_signal {
                            if let Some(hook) = &on_signal_cleanup {
                                hook();
                            }
                            std::process::exit(0);
                        }
                        if shutdown {
                            return;
                        }
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        let status = if msg.contains("already has a live session") {
                            retry_delay = Duration::from_secs(1);
                            "LNX セッション引継待機中…"
                        } else {
                            "LNX 未起動 (単体 UI 稼働中)"
                        };
                        let _ = state_tx.send(GearBridgeSnapshot {
                            lnx_connected: false,
                            lnx_status: status.into(),
                            gears: Vec::new(),
                        });
                    }
                }

                let sleep = tokio::time::sleep(retry_delay);
                tokio::pin!(sleep);
                loop {
                    tokio::select! {
                        () = term_signals.recv() => {
                            if let Some(hook) = &on_signal_cleanup {
                                hook();
                            }
                            std::process::exit(0);
                        }
                        () = &mut sleep => break,
                        cmd = cmd_rx.recv() => match cmd {
                            Some(GearUiCommand::SyncEditorState { editor, roto_seats, roto_targets }) => {
                                latest_editor = editor;
                                latest_roto_seats = roto_seats;
                                latest_roto_targets = *roto_targets;
                            }
                            Some(GearUiCommand::SetGearEnabled { gear_id, enabled }) => {
                                auto_interlock.note_manual_set(&gear_id, enabled);
                            }
                            Some(GearUiCommand::ReclaimAutoGears) => {
                                auto_interlock.reclaim_on_user_focus();
                            }
                            Some(GearUiCommand::SetLiveSync { active }) => {
                                auto_interlock.set_live_active(active);
                            }
                            Some(GearUiCommand::SelectRotoPage { page }) => {
                                if page < ROTO_MAX_PAGES {
                                    latest_editor.bank_index = usize::from(page) + 1;
                                }
                            }
                            Some(GearUiCommand::Shutdown) | None => return,
                        }
                    }
                }
            }
        });
    });

    let shutdown = GearShutdownHandle {
        cmd_tx: cmd_tx.clone(),
        done,
    };

    GearBridgeHandle {
        cmd_tx,
        state_rx,
        event_rx: Arc::new(Mutex::new(ev_rx)),
        shutdown,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::*;

    #[test]
    fn shutdown_blocking_waits_for_worker_cleanup_completion() {
        let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<GearUiCommand>();
        let done = Arc::new((Mutex::new(false), Condvar::new()));
        let worker_done = Arc::clone(&done);
        let cleanup_finished = Arc::new(AtomicBool::new(false));
        let cleanup_flag = Arc::clone(&cleanup_finished);

        std::thread::spawn(move || {
            let _guard = WorkerDoneGuard(worker_done);
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async move {
                let _ = cmd_rx.recv().await;
                tokio::time::sleep(Duration::from_millis(40)).await;
                cleanup_flag.store(true, Ordering::SeqCst);
            });
        });

        let handle = GearShutdownHandle { cmd_tx, done };
        handle.shutdown_blocking(Duration::from_millis(1500));
        assert!(cleanup_finished.load(Ordering::SeqCst));
    }

    #[test]
    fn build_roto_setup_content_satisfies_lnx_ascii_and_32_seat_invariants() {
        let seats = vec![
            RotoSeatSpec {
                seat: 0,
                name: "text.body".into(),
                color: 12,
                haptics: RotoSeatHaptics::Smooth,
            },
            RotoSeatSpec {
                seat: 1,
                name: "Elevation".into(),
                color: 14,
                haptics: RotoSeatHaptics::Steps(vec!["flat".into(), "raised".into()]),
            },
        ];
        let content = build_roto_setup_content(&seats);
        assert_eq!(content.name, "CREO");
        assert_eq!(content.knobs.len(), 2);
        assert_eq!(content.switches.len(), 32);
        for k in &content.knobs {
            assert!(k.control < 32);
            assert_eq!(k.mode, ControlMode::Cc14);
            assert_eq!(k.max, 16383);
            assert_eq!(k.channel, ROTO_MIDI_CHANNEL);
            assert!(k.name.len() <= 12 && k.name.is_ascii());
            assert!(k.color <= 0x52);
        }
        for s in &content.switches {
            assert!(s.control < 32);
            assert_eq!(s.channel, ROTO_MIDI_CHANNEL);
            assert!((64..72).contains(&s.param));
            assert!(s.name.len() <= 12 && s.name.is_ascii());
            assert!(s.color <= 0x52 && s.led_on <= 0x52 && s.led_off <= 0x52);
        }
    }

    #[test]
    fn auto_interlock_never_steals_peer_active_or_expected_gears_and_claims_only_idle_or_unassigned()
     {
        let t0 = Instant::now();
        let mut interlock = AutoGearInterlock::default();

        let initial_candidates = vec![
            // ROTO unassigned & idle -> MAY auto-claim with `takeover: false`
            AutoGearCandidate {
                gear_id: "roto".into(),
                profile_id: "roto".into(),
                present: true,
                phase: Phase::Off,
                assigned_to_us: false,
                assigned_to_peer: false,
                expected: false,
                has_lease: false,
                revision: 7,
            },
            // nanoKONTROL2 actively leased by VP (`assigned_to_peer && Phase::Active && has_lease`) -> MUST NOT steal!
            AutoGearCandidate {
                gear_id: "nanokontrol".into(),
                profile_id: "nanokontrol".into(),
                present: true,
                phase: Phase::Active,
                assigned_to_us: false,
                assigned_to_peer: true,
                expected: true,
                has_lease: true,
                revision: 3,
            },
            // X-Touch present & unassigned -> NOT a primary auto-interlock controller, must remain opt-in!
            AutoGearCandidate {
                gear_id: "xtouch".into(),
                profile_id: "xtouch".into(),
                present: true,
                phase: Phase::Off,
                assigned_to_us: false,
                assigned_to_peer: false,
                expected: false,
                has_lease: false,
                revision: 2,
            },
            // Unplugged ROTO#2 -> must NOT attempt claim!
            AutoGearCandidate {
                gear_id: "roto-2".into(),
                profile_id: "roto".into(),
                present: false,
                phase: Phase::Waiting,
                assigned_to_us: false,
                assigned_to_peer: false,
                expected: false,
                has_lease: false,
                revision: 1,
            },
        ];

        // Standby (`live_active == false`): MUST NOT auto-claim ROTO or LPD8 until `Live` is pressed!
        assert!(
            interlock
                .plan_acquisitions(&initial_candidates, t0)
                .is_empty()
        );

        // Press `Live` ON: auto-claims highest-priority Inspect gear (`ROTO` priority 0 over `LPD8` priority 1)
        interlock.set_live_active(true);
        let reqs = interlock.plan_acquisitions(&initial_candidates, t0);
        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].gear_id, "roto");
        assert!(reqs[0].enabled && !reqs[0].takeover);
        assert_eq!(reqs[0].expected_revision, 7);

        // Cooldown prevents duplicate SetEnabled spam at the same revision within 1.5s:
        assert!(
            interlock
                .plan_acquisitions(&initial_candidates, t0 + Duration::from_millis(200))
                .is_empty()
        );

        // When ROTO is absent or occupied by a peer, `Live` ON falls back to present idle `LPD8`:
        let lpd8_fallback_candidates = vec![
            AutoGearCandidate {
                gear_id: "roto".into(),
                profile_id: "roto".into(),
                present: true,
                phase: Phase::Active,
                assigned_to_us: false,
                assigned_to_peer: true,
                expected: true,
                has_lease: true,
                revision: 8,
            },
            AutoGearCandidate {
                gear_id: "lpd8".into(),
                profile_id: "lpd8".into(),
                present: true,
                phase: Phase::Off,
                assigned_to_us: false,
                assigned_to_peer: false,
                expected: false,
                has_lease: false,
                revision: 2,
            },
        ];
        let lpd8_reqs =
            interlock.plan_acquisitions(&lpd8_fallback_candidates, t0 + Duration::from_secs(1));
        assert_eq!(lpd8_reqs.len(), 1);
        assert_eq!(lpd8_reqs[0].gear_id, "lpd8");
        assert!(lpd8_reqs[0].enabled && !lpd8_reqs[0].takeover);

        // Peer gear with `expected: true` (even if currently `Phase::Off`, e.g. peer restarting) MUST NOT be stolen:
        let peer_expected_off = vec![AutoGearCandidate {
            gear_id: "roto".into(),
            profile_id: "roto".into(),
            present: true,
            phase: Phase::Off,
            assigned_to_us: false,
            assigned_to_peer: true,
            expected: true,
            has_lease: false,
            revision: 4,
        }];
        assert!(
            interlock
                .plan_acquisitions(&peer_expected_off, t0 + Duration::from_secs(2))
                .is_empty()
        );
        // Even `reclaim_on_user_focus` MUST NOT steal a peer's Active or `expected: true` gear!
        interlock.reclaim_on_user_focus();
        assert!(
            interlock
                .plan_acquisitions(&peer_expected_off, t0 + Duration::from_secs(3))
                .is_empty()
        );

        // Once peer explicitly disables it (`Phase::Off`, `expected: false`, `has_lease: false`),
        // Inspector may politely claim the idle ROTO (while leaving `nanokontrol` as Lane-dedicated):
        let idle_peer_gear = vec![
            AutoGearCandidate {
                gear_id: "roto".into(),
                profile_id: "roto".into(),
                present: true,
                phase: Phase::Off,
                assigned_to_us: false,
                assigned_to_peer: true,
                expected: false,
                has_lease: false,
                revision: 9,
            },
            AutoGearCandidate {
                gear_id: "nanokontrol".into(),
                profile_id: "nanokontrol".into(),
                present: true,
                phase: Phase::Off,
                assigned_to_us: false,
                assigned_to_peer: true,
                expected: false,
                has_lease: false,
                revision: 5,
            },
        ];
        interlock.note_quiesced("roto");
        assert!(
            interlock
                .plan_acquisitions(&idle_peer_gear, t0 + Duration::from_secs(4))
                .is_empty()
        );

        // `reclaim_on_user_focus` re-arms yielded idle ROTO while never claiming Lane-dedicated nanoKONTROL2:
        interlock.reclaim_on_user_focus();
        let reclaimed = interlock.plan_acquisitions(&idle_peer_gear, t0 + Duration::from_secs(5));
        assert_eq!(reclaimed.len(), 1);
        assert_eq!(reclaimed[0].gear_id, "roto");
        assert!(reclaimed[0].enabled && reclaimed[0].takeover);
        assert_eq!(reclaimed[0].expected_revision, 9);

        // Already active & assigned to us, or `Phase::Releasing`, emits no redundant requests:
        let active_or_releasing = vec![
            AutoGearCandidate {
                gear_id: "roto".into(),
                profile_id: "roto".into(),
                present: true,
                phase: Phase::Active,
                assigned_to_us: true,
                assigned_to_peer: false,
                expected: true,
                has_lease: true,
                revision: 10,
            },
            AutoGearCandidate {
                gear_id: "lpd8".into(),
                profile_id: "lpd8".into(),
                present: true,
                phase: Phase::Off,
                assigned_to_us: false,
                assigned_to_peer: false,
                expected: false,
                has_lease: false,
                revision: 6,
            },
        ];
        assert!(
            interlock
                .plan_acquisitions(&active_or_releasing, t0 + Duration::from_secs(7))
                .is_empty()
        );

        // Pressing `Live` OFF cleanly releases our leased ROTO so `ladyland` / peers can use it immediately!
        interlock.set_live_active(false);
        let releases = interlock.plan_live_off_releases(&active_or_releasing);
        assert_eq!(releases.len(), 1);
        assert_eq!(releases[0].gear_id, "roto");
        assert!(!releases[0].enabled && !releases[0].takeover);
        assert_eq!(releases[0].expected_revision, 10);
    }

    #[test]
    fn roto_page_sync_deduplicates_suppresses_hardware_loopback_and_realigns_after_setup() {
        let mut sync = RotoPageSync::default();
        assert_eq!(sync.pending_select_page(), None);

        // Fresh lease seeds from currently displayed UI page (e.g. Page 3 = index 2)
        sync.seed_ui_page_if_unset(2);
        assert_eq!(sync.pending_select_page(), Some(2));
        sync.mark_page_sent(2);
        // Same page does not re-send
        sync.note_ui_page(2);
        assert_eq!(sync.pending_select_page(), None);

        // UI switches to Page 4 (index 3) -> sends once
        sync.note_ui_page(3);
        assert_eq!(sync.pending_select_page(), Some(3));
        sync.mark_page_sent(3);
        assert_eq!(sync.pending_select_page(), None);

        // Out-of-range page (>= 4) is ignored
        sync.note_ui_page(4);
        assert_eq!(sync.pending_select_page(), None);

        // Physical ROTO touch-to-follow on Page 1 (index 0) updates both known & desired -> zero loopback!
        sync.note_hardware_page(0);
        assert_eq!(sync.pending_select_page(), None);

        // After ApplyGearSetup completes or setup slot switches (e.g. Deck Page 3 -> Theme / Page 1),
        // both known & desired reset so we re-seed from the fresh UI bank (Page 1 = 0) instead of stale Page 3!
        sync.note_ui_page(2);
        sync.mark_page_sent(2);
        sync.reset_hardware_page();
        assert_eq!(sync.pending_select_page(), None);
        sync.seed_ui_page_if_unset(0);
        assert_eq!(sync.pending_select_page(), Some(0));
    }
}
