//! LNX (`lnx-client` + `lnx-gear`) + `midir` virtual-port bridge for ROTO & Luau controllers.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use lnx_client::{
    Client, Event, GearView, Hello, Quiesced, SetEnabled, Snapshot,
    protocol::{PROTOCOL_VERSION, Phase},
};
use lnx_gear::{
    gear_input::{ControlEvent, GearInput, roto::RotoInput},
    gear_profile::{
        GearProfile, ParamSpec,
        roto::{self, RotoProfile},
    },
};
use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
use tokio::sync::{mpsc, watch};

use crate::luau::{LedReconciler, LuauScriptHost, MidiMsg, ScriptAction, ScriptEditorState};

pub const INSPECTOR_CLIENT_ID: &str = "creo-inspector";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GearPillStatus {
    pub gear_id: String,
    pub name: String,
    pub present: bool,
    pub held_by_us: bool,
    pub is_roto_native: bool,
    pub assigned_to_us: bool,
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
    SyncEditorState {
        editor: ScriptEditorState,
        roto_bank: Vec<Option<ParamSpec>>,
        roto_touched: [bool; 8],
    },
    Shutdown,
}

#[derive(Debug, Clone)]
pub enum GearHardwareEvent {
    Script(ScriptAction),
    RotoKnob { slot: u8, value: f64 },
    RotoTouch { slot: u8, pressed: bool },
    RotoBankStep(i32),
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

struct ActiveGearIo {
    lease_token: String,
    _inputs: Vec<MidiInputConnection<()>>,
    outputs: Arc<Mutex<Vec<MidiOutputConnection>>>,
    kind: ActiveGearKind,
}

type RotoParamSig = (String, u8, Vec<String>, bool);

enum ActiveGearKind {
    Roto {
        profile: RotoProfile,
        last_specs: Vec<Option<RotoParamSig>>,
        last_ping: Instant,
    },
    Luau {
        host: LuauScriptHost,
        reconciler: LedReconciler,
    },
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

fn open_virtual_outputs(port_names: &[String]) -> Vec<MidiOutputConnection> {
    let mut out = Vec::new();
    for target_name in port_names {
        let Ok(midi_out) = MidiOutput::new("creo-inspector-out") else {
            continue;
        };
        let ports = midi_out.ports();
        if let Some(port) = ports
            .into_iter()
            .find(|p| midi_out.port_name(p).ok().as_deref() == Some(target_name.as_str()))
            && let Ok(conn) = midi_out.connect(&port, "creo-inspector-out")
        {
            out.push(conn);
        }
    }
    out
}

fn open_roto_inputs(
    port_names: &[String],
    outputs: Arc<Mutex<Vec<MidiOutputConnection>>>,
    ev_tx: mpsc::UnboundedSender<GearHardwareEvent>,
) -> Vec<MidiInputConnection<()>> {
    let mut conns = Vec::new();
    for target_name in port_names {
        let Ok(mut midi_in) = MidiInput::new("creo-inspector-roto-in") else {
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
        let mut parser = RotoInput::default();
        let out_clone = Arc::clone(&outputs);
        let tx = ev_tx.clone();
        if let Ok(conn) = midi_in.connect(
            &port,
            "creo-inspector-roto-in",
            move |_ts, bytes, ()| {
                // ROTO DAW heartbeat `F0 00 22 03 02 0A 02 ... F7` -> reply immediately with `roto::ping()`
                if bytes.len() >= 7
                    && bytes[..5] == [0xF0, 0x00, 0x22, 0x03, 0x02]
                    && bytes[5] == 0x0A
                    && bytes[6] == 0x02
                {
                    send_midi_batch(&out_clone, &[roto::ping()]);
                    return;
                }
                if let Some(ev) = parser.parse(bytes) {
                    match ev {
                        ControlEvent::Knob { index, value } if index < 8 => {
                            let _ = tx.send(GearHardwareEvent::RotoKnob {
                                slot: index,
                                value: f64::from(value),
                            });
                        }
                        ControlEvent::KnobTouch { index, pressed } if index < 8 => {
                            let _ = tx.send(GearHardwareEvent::RotoTouch {
                                slot: index,
                                pressed,
                            });
                        }
                        // Transport `◄` (index 16 = CC 36) / `►` (index 17 = CC 37) step 8-knob banks
                        ControlEvent::Button {
                            index: 16,
                            pressed: true,
                        } => {
                            let _ = tx.send(GearHardwareEvent::RotoBankStep(-1));
                        }
                        ControlEvent::Button {
                            index: 17,
                            pressed: true,
                        } => {
                            let _ = tx.send(GearHardwareEvent::RotoBankStep(1));
                        }
                        _ => {}
                    }
                }
            },
            (),
        ) {
            conns.push(conn);
        }
    }
    conns
}

fn open_raw_midi_inputs(
    gear_id: String,
    port_names: &[String],
    raw_tx: mpsc::UnboundedSender<(String, Vec<u8>)>,
) -> Vec<MidiInputConnection<()>> {
    let mut conns = Vec::new();
    for target_name in port_names {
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
        let gid = gear_id.clone();
        let tx = raw_tx.clone();
        if let Ok(conn) = midi_in.connect(
            &port,
            "creo-inspector-luau-in",
            move |_ts, bytes, ()| {
                let _ = tx.send((gid.clone(), bytes.to_vec()));
            },
            (),
        ) {
            conns.push(conn);
        }
    }
    conns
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

fn build_bridge_snapshot(
    snap: &Snapshot,
    active_ios: &HashMap<String, ActiveGearIo>,
) -> GearBridgeSnapshot {
    let mut gears = Vec::new();
    for g in snap.gears.iter().filter(|g| is_relevant_gear(g)) {
        let held_by_us = g.state.phase == Phase::Active
            && g.state
                .lease
                .as_ref()
                .is_some_and(|l| l.session_id == snap.session_id);
        let assigned_to_us = is_assigned_to_inspector(g);
        let is_roto_native = if let Some(io) = active_ios.get(&g.state.gear_id) {
            matches!(io.kind, ActiveGearKind::Roto { .. })
        } else {
            (g.state.profile_id == "roto" || g.state.gear_id == "roto")
                && !LuauScriptHost::has_custom_script(&g.state.gear_id, None)
                && !LuauScriptHost::has_custom_script(&g.state.profile_id, None)
        };
        let luau_error = active_ios
            .get(&g.state.gear_id)
            .and_then(|io| match &io.kind {
                ActiveGearKind::Luau { host, .. } => host.last_error().map(str::to_owned),
                ActiveGearKind::Roto { .. } => None,
            });
        let phase_label = if !g.state.present {
            "未接続".into()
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
            name: g.state.name.clone(),
            present: g.state.present,
            held_by_us,
            is_roto_native,
            assigned_to_us,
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

fn reconcile_active_gears(
    snap: &Snapshot,
    active: &mut HashMap<String, ActiveGearIo>,
    ev_tx: &mpsc::UnboundedSender<GearHardwareEvent>,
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
        if active.contains_key(&gear_id) {
            continue;
        }
        let outputs = Arc::new(Mutex::new(open_virtual_outputs(&g.native_ports.outputs)));
        let custom_luau = LuauScriptHost::load_for_gear(&gear_id, None)
            .ok()
            .or_else(|| {
                if matches!(g.state.profile_id.as_str(), "nanokontrol" | "nanokontrol2") {
                    None
                } else {
                    LuauScriptHost::load_for_gear(&g.state.profile_id, None).ok()
                }
            });
        let has_roto_override = LuauScriptHost::has_custom_script(&gear_id, None)
            || LuauScriptHost::has_custom_script(&g.state.profile_id, None);
        let is_roto_native =
            (g.state.profile_id == "roto" || gear_id == "roto") && !has_roto_override;

        if is_roto_native {
            let profile = RotoProfile::default();
            let hs = profile.handshake();
            send_midi_batch(&outputs, &hs);
            let inputs =
                open_roto_inputs(&g.native_ports.inputs, Arc::clone(&outputs), ev_tx.clone());
            active.insert(
                gear_id,
                ActiveGearIo {
                    lease_token,
                    _inputs: inputs,
                    outputs,
                    kind: ActiveGearKind::Roto {
                        profile,
                        last_specs: vec![None; 8],
                        last_ping: Instant::now(),
                    },
                },
            );
        } else if let Some(host) =
            custom_luau.or_else(|| LuauScriptHost::load_for_gear(&g.state.profile_id, None).ok())
        {
            let inputs =
                open_raw_midi_inputs(gear_id.clone(), &g.native_ports.inputs, raw_tx.clone());
            active.insert(
                gear_id,
                ActiveGearIo {
                    lease_token,
                    _inputs: inputs,
                    outputs,
                    kind: ActiveGearKind::Luau {
                        host,
                        reconciler: LedReconciler::default(),
                    },
                },
            );
        }
    }
}

fn project_to_active_gears(
    active: &mut HashMap<String, ActiveGearIo>,
    editor: &ScriptEditorState,
    roto_bank: &[Option<ParamSpec>],
    roto_touched: &[bool; 8],
) {
    for io in active.values_mut() {
        match &mut io.kind {
            ActiveGearKind::Luau { host, reconciler } => {
                if host.reload_if_changed() {
                    reconciler.reset();
                }
                if let Ok(leds) = host.render_leds(editor, reconciler) {
                    send_midi_batch(&io.outputs, &leds);
                }
            }
            ActiveGearKind::Roto {
                profile,
                last_specs,
                last_ping,
            } => {
                if last_ping.elapsed() >= Duration::from_secs(1) {
                    send_midi_batch(&io.outputs, &[roto::ping()]);
                    *last_ping = Instant::now();
                }
                let mut batch = Vec::new();
                for (slot, &touched) in roto_touched.iter().enumerate().take(8usize) {
                    let next_spec = roto_bank.get(slot).and_then(Clone::clone);
                    let sig = next_spec.as_ref().map(|s| {
                        (
                            s.id.clone().unwrap_or_else(|| s.name.clone()),
                            s.steps,
                            s.step_names.clone(),
                            s.center_detent,
                        )
                    });
                    if last_specs.get(slot).and_then(Clone::clone) != sig {
                        if let Some(spec) = &next_spec {
                            batch.extend(profile.learn_parameter(slot as u8, spec));
                        } else {
                            let blank = ParamSpec::continuous("", 0.0);
                            batch.extend(profile.learn_parameter(slot as u8, &blank));
                        }
                        if let Some(entry) = last_specs.get_mut(slot) {
                            *entry = sig;
                        }
                    }
                    if !touched && let Some(spec) = &next_spec {
                        batch.extend(roto::knob_position(slot as u8, spec.value));
                    }
                }
                send_midi_batch(&io.outputs, &batch);
            }
        }
    }
}

pub fn spawn_gear_bridge() -> GearBridgeHandle {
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
            let mut latest_roto_bank: Vec<Option<ParamSpec>> = vec![None; 8];
            let mut latest_roto_touched = [false; 8];

            loop {
                let hello = Hello {
                    protocol_version: PROTOCOL_VERSION,
                    client_id: INSPECTOR_CLIENT_ID.into(),
                    display_name: "Creo Inspector".into(),
                    auth_token: String::new(),
                    native_midi: true,
                    initial_enabled_profiles: Vec::new(),
                };

                match Client::connect_default(hello).await {
                    Ok((client, mut snapshot)) => {
                        let (raw_tx, mut raw_rx) = mpsc::unbounded_channel::<(String, Vec<u8>)>();
                        let mut active_ios: HashMap<String, ActiveGearIo> = HashMap::new();
                        reconcile_active_gears(&snapshot, &mut active_ios, &ev_tx, &raw_tx);
                        let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));

                        let mut tick = tokio::time::interval(Duration::from_millis(750));
                        let mut shutdown = false;

                        loop {
                            tokio::select! {
                                _ = tick.tick() => {
                                    project_to_active_gears(
                                        &mut active_ios,
                                        &latest_editor,
                                        &latest_roto_bank,
                                        &latest_roto_touched,
                                    );
                                    let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                }
                                Some((gear_id, raw_bytes)) = raw_rx.recv() => {
                                    if let Some(msg) = MidiMsg::from_raw(&raw_bytes)
                                        && let Some(io) = active_ios.get_mut(&gear_id)
                                        && let ActiveGearKind::Luau { host, reconciler } = &mut io.kind
                                    {
                                        if host.reload_if_changed() {
                                            reconciler.reset();
                                        }
                                        if let Ok(acts) = host.on_midi(&msg, &latest_editor) {
                                            for act in acts {
                                                let _ = ev_tx.send(GearHardwareEvent::Script(act));
                                            }
                                        }
                                    }
                                }
                                lnx_ev = client.recv_event() => match lnx_ev {
                                    Ok(Event::State { snapshot: next_snap }) => {
                                        snapshot = next_snap;
                                        reconcile_active_gears(&snapshot, &mut active_ios, &ev_tx, &raw_tx);
                                        project_to_active_gears(
                                            &mut active_ios,
                                            &latest_editor,
                                            &latest_roto_bank,
                                            &latest_roto_touched,
                                        );
                                        let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                    }
                                    Ok(Event::Quiesce { gear_id, lease_token, .. }) => {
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
                                                reconcile_active_gears(&snapshot, &mut active_ios, &ev_tx, &raw_tx);
                                                project_to_active_gears(
                                                    &mut active_ios,
                                                    &latest_editor,
                                                    &latest_roto_bank,
                                                    &latest_roto_touched,
                                                );
                                                let _ = state_tx.send(build_bridge_snapshot(&snapshot, &active_ios));
                                            }
                                        }
                                    }
                                    Some(GearUiCommand::SyncEditorState { editor, roto_bank, roto_touched }) => {
                                        latest_editor = editor;
                                        latest_roto_bank = roto_bank;
                                        latest_roto_touched = roto_touched;
                                        project_to_active_gears(
                                            &mut active_ios,
                                            &latest_editor,
                                            &latest_roto_bank,
                                            &latest_roto_touched,
                                        );
                                    }
                                    Some(GearUiCommand::Shutdown) | None => {
                                        shutdown = true;
                                        break;
                                    }
                                }
                            }
                        }

                        // Release any gears assigned to creo-inspector cleanly before closing!
                        active_ios.clear();
                        let _ = tokio::time::timeout(Duration::from_millis(1200), async {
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
                        if shutdown {
                            return;
                        }
                    }
                    Err(_) => {
                        let _ = state_tx.send(GearBridgeSnapshot {
                            lnx_connected: false,
                            lnx_status: "LNX 未起動 (単体 UI 稼働中)".into(),
                            gears: Vec::new(),
                        });
                    }
                }

                let sleep = tokio::time::sleep(Duration::from_secs(3));
                tokio::pin!(sleep);
                loop {
                    tokio::select! {
                        () = &mut sleep => break,
                        cmd = cmd_rx.recv() => match cmd {
                            Some(GearUiCommand::SyncEditorState { editor, roto_bank, roto_touched }) => {
                                latest_editor = editor;
                                latest_roto_bank = roto_bank;
                                latest_roto_touched = roto_touched;
                            }
                            Some(GearUiCommand::SetGearEnabled { .. }) => {}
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
}
