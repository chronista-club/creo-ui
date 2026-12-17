//! Sandboxed `mlua` (Luau) MIDI script host, hot-reloader, and differential `LedReconciler`.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::time::SystemTime;

use mlua::{Function, Lua, RegistryKey, Table, UserData, UserDataMethods, Value, VmState};

pub const BUILTIN_NANOKONTROL2_LUAU: &str = include_str!("../builtin/nanokontrol2.luau");
pub const BUILTIN_ROTO_LUAU: &str = include_str!("../builtin/roto.luau");
pub const BUILTIN_LPD8_LUAU: &str = include_str!("../builtin/lpd8.luau");
const DEFAULT_MEMORY_LIMIT: usize = 4 * 1024 * 1024;
const INSTRUCTION_LIMIT: usize = 100_000;

#[derive(Debug, Clone, PartialEq)]
pub enum MidiMsg {
    Cc {
        channel: u8,
        cc: u8,
        value: u8,
    },
    NoteOn {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    NoteOff {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    /// Monophonic Channel Pressure / Aftertouch (`0xD0 | ch, pressure`, 2 bytes).
    Aftertouch {
        channel: u8,
        pressure: u8,
    },
    /// Polyphonic Key Pressure / Aftertouch (`0xA0 | ch, note, pressure`, 3 bytes).
    PolyAftertouch {
        channel: u8,
        note: u8,
        pressure: u8,
    },
    PitchBend {
        channel: u8,
        bend: i16,
    },
    SysEx {
        bytes: Vec<u8>,
    },
}

impl MidiMsg {
    #[must_use]
    pub fn from_raw(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() {
            return None;
        }
        if bytes[0] == 0xF0 && bytes.last() == Some(&0xF7) {
            return Some(Self::SysEx {
                bytes: bytes.to_vec(),
            });
        }
        let status = bytes[0] & 0xF0;
        let channel = (bytes[0] & 0x0F) + 1;
        if status == 0xD0 && bytes.len() >= 2 {
            return Some(Self::Aftertouch {
                channel,
                pressure: bytes[1] & 0x7F,
            });
        }
        if bytes.len() < 3 {
            return None;
        }
        let d1 = bytes[1] & 0x7F;
        let d2 = bytes[2] & 0x7F;
        match status {
            0x80 => Some(Self::NoteOff {
                channel,
                note: d1,
                velocity: d2,
            }),
            0x90 if d2 == 0 => Some(Self::NoteOff {
                channel,
                note: d1,
                velocity: 0,
            }),
            0x90 => Some(Self::NoteOn {
                channel,
                note: d1,
                velocity: d2,
            }),
            0xA0 => Some(Self::PolyAftertouch {
                channel,
                note: d1,
                pressure: d2,
            }),
            0xB0 => Some(Self::Cc {
                channel,
                cc: d1,
                value: d2,
            }),
            0xE0 => {
                let raw = (i16::from(d2) << 7) | i16::from(d1);
                Some(Self::PitchBend {
                    channel,
                    bend: raw - 8192,
                })
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScriptEditorState {
    pub open: bool,
    pub picking: bool,
    pub section: Option<String>,
    pub bank_index: usize,
    pub bank_count: usize,
    pub has_prev_bank: bool,
    pub has_next_bank: bool,
    pub change_count: usize,
    pub armed_slots: [bool; 8],
    /// Per-slot RGB color (`[0, 0, 0]` when unoccupied) for full-RGB pad controllers (e.g. AKAI LPD8 mk2).
    pub slot_rgbs: [[u8; 3]; 8],
    /// Per-slot active/illuminated flag (`true` when toggled ON or modified from initial baseline).
    pub slot_active: [bool; 8],
    /// Per-slot continuous touch/pressure (`0.0..=1.0`) for pressure-sensitive RGB pads (e.g. AKAI LPD8 mk2).
    pub slot_touches: [f32; 8],
    /// Per-slot active finger/mouse touch gate (`true` while a pad is held down).
    pub slot_touch_active: [bool; 8],
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScriptAction {
    ToggleEditor,
    TogglePick,
    StepEditorTab(i32),
    StepEditorBank(i32),
    SetEditorKnob { slot: u8, value: f64 },
    PressEditorSlotButton { slot: u8 },
    SetEditorSlotTouch { slot: u8, value: f64, active: bool },
    SetRotoKnob { seat: u8, value: f64 },
    SendEditorReview,
    ResetAll,
    StepSurface(i32),
    SelectPin(u8),
    StepLane(i32),
    SelectLane(String),
    SetPaneShare { pane_index: u8, share: f64 },
}

#[derive(Clone, Default)]
struct ActionSink {
    actions: Arc<Mutex<Vec<ScriptAction>>>,
}

impl UserData for ActionSink {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("toggle_editor", |_, this, ()| {
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::ToggleEditor);
            Ok(())
        });
        methods.add_method("toggle_pick", |_, this, ()| {
            this.actions.lock().unwrap().push(ScriptAction::TogglePick);
            Ok(())
        });
        methods.add_method("send_editor_review", |_, this, ()| {
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::SendEditorReview);
            Ok(())
        });
        methods.add_method("reset_all", |_, this, ()| {
            this.actions.lock().unwrap().push(ScriptAction::ResetAll);
            Ok(())
        });
        methods.add_method("step_editor_tab", |_, this, delta: i64| {
            let d = i32::try_from(delta).map_err(|_| {
                mlua::Error::RuntimeError("step_editor_tab: delta out of range".into())
            })?;
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::StepEditorTab(d));
            Ok(())
        });
        methods.add_method("step_editor_bank", |_, this, delta: i64| {
            let d = i32::try_from(delta).map_err(|_| {
                mlua::Error::RuntimeError("step_editor_bank: delta out of range".into())
            })?;
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::StepEditorBank(d));
            Ok(())
        });
        methods.add_method("step_surface", |_, this, delta: i64| {
            let d = i32::try_from(delta).map_err(|_| {
                mlua::Error::RuntimeError("step_surface: delta out of range".into())
            })?;
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::StepSurface(d));
            Ok(())
        });
        methods.add_method("set_editor_knob", |_, this, (slot, value): (i64, f64)| {
            if !(1..=8).contains(&slot) || !value.is_finite() {
                return Err(mlua::Error::RuntimeError(
                    "set_editor_knob: slot must be 1..=8 and value finite".into(),
                ));
            }
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::SetEditorKnob {
                    slot: slot as u8,
                    value: value.clamp(0.0, 1.0),
                });
            Ok(())
        });
        methods.add_method("press_editor_slot_button", |_, this, slot: i64| {
            if !(1..=8).contains(&slot) {
                return Err(mlua::Error::RuntimeError(
                    "press_editor_slot_button: slot must be 1..=8".into(),
                ));
            }
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::PressEditorSlotButton { slot: slot as u8 });
            Ok(())
        });
        methods.add_method(
            "set_editor_slot_touch",
            |_, this, (slot, value, active_opt): (i64, f64, Option<bool>)| {
                if !(1..=8).contains(&slot) || !value.is_finite() {
                    return Err(mlua::Error::RuntimeError(
                        "set_editor_slot_touch: slot must be 1..=8 and value finite".into(),
                    ));
                }
                let clamped = value.clamp(0.0, 1.0);
                let active = active_opt.unwrap_or(clamped > 0.0);
                this.actions
                    .lock()
                    .unwrap()
                    .push(ScriptAction::SetEditorSlotTouch {
                        slot: slot as u8,
                        value: if active { clamped } else { 0.0 },
                        active,
                    });
                Ok(())
            },
        );
        methods.add_method("set_roto_knob", |_, this, (seat, value): (i64, f64)| {
            if !(1..=32).contains(&seat) || !value.is_finite() {
                return Err(mlua::Error::RuntimeError(
                    "set_roto_knob: seat must be 1..=32 and value finite".into(),
                ));
            }
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::SetRotoKnob {
                    seat: seat as u8,
                    value: value.clamp(0.0, 1.0),
                });
            Ok(())
        });
        // Compatibility stubs so user-ejected `~/.config/vp/midi/nanokontrol2.luau` scripts run unmodified
        methods.add_method("select_pin", |_, this, slot: i64| {
            if !(1..=8).contains(&slot) {
                return Err(mlua::Error::RuntimeError("select_pin: slot 1..=8".into()));
            }
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::SelectPin(slot as u8));
            Ok(())
        });
        methods.add_method("step_lane", |_, this, delta: i64| {
            let d = i32::try_from(delta)
                .map_err(|_| mlua::Error::RuntimeError("step_lane: delta out of range".into()))?;
            this.actions.lock().unwrap().push(ScriptAction::StepLane(d));
            Ok(())
        });
        methods.add_method("select_lane", |_, this, address: String| {
            if address.is_empty() {
                return Err(mlua::Error::RuntimeError(
                    "select_lane: empty address".into(),
                ));
            }
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::SelectLane(address));
            Ok(())
        });
        methods.add_method("set_pane_share", |_, this, (idx, share): (i64, f64)| {
            if !(1..=8).contains(&idx) || !share.is_finite() {
                return Err(mlua::Error::RuntimeError(
                    "set_pane_share: invalid args".into(),
                ));
            }
            this.actions
                .lock()
                .unwrap()
                .push(ScriptAction::SetPaneShare {
                    pane_index: (idx - 1) as u8,
                    share: share.clamp(0.0, 1.0),
                });
            Ok(())
        });
    }
}

pub type LedMap = BTreeMap<(u8, u8), [u8; 3]>;

#[derive(Clone, Default)]
struct MidiOutSink {
    leds: Arc<Mutex<LedMap>>,
    sysex: Arc<Mutex<Vec<Vec<u8>>>>,
}

fn check_ch_u7(ch: i64, a: i64, b: i64) -> mlua::Result<(u8, u8, u8)> {
    if !(1..=16).contains(&ch) || !(0..=127).contains(&a) || !(0..=127).contains(&b) {
        return Err(mlua::Error::RuntimeError(
            "MidiOut: channel must be 1..=16 and data bytes 0..=127".into(),
        ));
    }
    Ok(((ch - 1) as u8, a as u8, b as u8))
}

impl UserData for MidiOutSink {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("cc", |_, this, (ch, cc, val): (i64, i64, i64)| {
            let (c, k, v) = check_ch_u7(ch, cc, val)?;
            let status = 0xB0 | c;
            this.leds
                .lock()
                .unwrap()
                .insert((status, k), [status, k, v]);
            Ok(())
        });
        methods.add_method("note", |_, this, (ch, note, vel): (i64, i64, i64)| {
            let (c, n, v) = check_ch_u7(ch, note, vel)?;
            let status = 0x90 | c;
            this.leds
                .lock()
                .unwrap()
                .insert((status, n), [status, n, v]);
            Ok(())
        });
        methods.add_method("note_on", |_, this, (ch, note, vel): (i64, i64, i64)| {
            let (c, n, v) = check_ch_u7(ch, note, vel)?;
            let status = 0x90 | c;
            this.leds
                .lock()
                .unwrap()
                .insert((status, n), [status, n, v]);
            Ok(())
        });
        methods.add_method(
            "note_off",
            |_, this, (ch, note, vel): (i64, i64, Option<i64>)| {
                let (c, n, v) = check_ch_u7(ch, note, vel.unwrap_or(0))?;
                let status = 0x80 | c;
                this.leds
                    .lock()
                    .unwrap()
                    .insert((status, n), [status, n, v]);
                Ok(())
            },
        );
        methods.add_method("sysex", |_, this, bytes: Vec<i64>| {
            if bytes.len() < 2 || bytes.first() != Some(&0xF0) || bytes.last() != Some(&0xF7) {
                return Err(mlua::Error::RuntimeError(
                    "MidiOut: sysex must start with 0xF0 and end with 0xF7".into(),
                ));
            }
            let mut out = Vec::with_capacity(bytes.len());
            for (i, &b) in bytes.iter().enumerate() {
                if i > 0 && i + 1 < bytes.len() && !(0..=0x7F).contains(&b) {
                    return Err(mlua::Error::RuntimeError(
                        "MidiOut: sysex body bytes must be 7-bit".into(),
                    ));
                }
                out.push(b as u8);
            }
            this.sysex.lock().unwrap().push(out);
            Ok(())
        });
    }
}

#[derive(Debug, Default)]
pub struct LedReconciler {
    projected: Option<BTreeMap<(u8, u8), [u8; 3]>>,
    projected_sysex: Option<Vec<Vec<u8>>>,
}

impl LedReconciler {
    pub fn reset(&mut self) {
        self.projected = None;
        self.projected_sysex = None;
    }

    pub fn reconcile(
        &mut self,
        declared: BTreeMap<(u8, u8), [u8; 3]>,
        sysex: Vec<Vec<u8>>,
    ) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        match &self.projected {
            None => {
                for bytes in declared.values() {
                    out.push(bytes.to_vec());
                }
            }
            Some(prev) => {
                for (key, bytes) in &declared {
                    if prev.get(key) != Some(bytes) {
                        out.push(bytes.to_vec());
                    }
                }
            }
        }
        if self.projected_sysex.as_ref() != Some(&sysex) {
            out.extend(sysex.iter().cloned());
        }
        self.projected = Some(declared);
        self.projected_sysex = Some(sysex);
        out
    }
}

struct CompiledVm {
    lua: Lua,
    counter: Arc<AtomicUsize>,
    on_midi: Option<RegistryKey>,
    render_leds: Option<RegistryKey>,
}

impl CompiledVm {
    fn compile(name: &str, source: &str) -> Result<Self, String> {
        let lua = Lua::new();
        lua.set_memory_limit(DEFAULT_MEMORY_LIMIT)
            .map_err(|e| e.to_string())?;
        lua.sandbox(true).map_err(|e| e.to_string())?;

        let counter = Arc::new(AtomicUsize::new(0));
        let counter_hook = Arc::clone(&counter);
        lua.set_interrupt(move |_| {
            let steps = counter_hook.fetch_add(1, Ordering::Relaxed) + 1;
            if steps > INSTRUCTION_LIMIT {
                Err(mlua::Error::RuntimeError(format!(
                    "Luau instruction limit ({INSTRUCTION_LIMIT}) exceeded"
                )))
            } else {
                Ok(VmState::Continue)
            }
        });

        let ret: Value = lua
            .load(source)
            .set_name(name)
            .eval()
            .map_err(|e| e.to_string())?;
        let ret_table = match ret {
            Value::Table(t) => Some(t),
            _ => None,
        };
        let globals = lua.globals();
        let on_midi = extract_fn(&lua, &globals, ret_table.as_ref(), "on_midi")?;
        let render_leds = extract_fn(&lua, &globals, ret_table.as_ref(), "render_leds")?;

        Ok(Self {
            lua,
            counter,
            on_midi,
            render_leds,
        })
    }
}

fn extract_fn(
    lua: &Lua,
    globals: &Table,
    ret_table: Option<&Table>,
    name: &str,
) -> Result<Option<RegistryKey>, String> {
    let val = if let Some(t) = ret_table {
        let v: Value = t.get(name).map_err(|e| e.to_string())?;
        if matches!(v, Value::Nil) {
            globals.get(name).map_err(|e| e.to_string())?
        } else {
            v
        }
    } else {
        globals.get(name).map_err(|e| e.to_string())?
    };

    match val {
        Value::Nil => Ok(None),
        Value::Function(f) => lua
            .create_registry_value(f)
            .map(Some)
            .map_err(|e| e.to_string()),
        _ => Err(format!("'{name}' must be a function")),
    }
}

fn midi_to_lua(lua: &Lua, msg: &MidiMsg) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    match msg {
        MidiMsg::Cc { channel, cc, value } => {
            t.set("kind", "cc")?;
            t.set("channel", *channel)?;
            t.set("cc", *cc)?;
            t.set("value", *value)?;
        }
        MidiMsg::NoteOn {
            channel,
            note,
            velocity,
        } => {
            t.set("kind", "note_on")?;
            t.set("channel", *channel)?;
            t.set("note", *note)?;
            t.set("velocity", *velocity)?;
        }
        MidiMsg::NoteOff {
            channel,
            note,
            velocity,
        } => {
            t.set("kind", "note_off")?;
            t.set("channel", *channel)?;
            t.set("note", *note)?;
            t.set("velocity", *velocity)?;
        }
        MidiMsg::Aftertouch { channel, pressure } => {
            t.set("kind", "aftertouch")?;
            t.set("channel", *channel)?;
            t.set("pressure", *pressure)?;
        }
        MidiMsg::PolyAftertouch {
            channel,
            note,
            pressure,
        } => {
            t.set("kind", "poly_aftertouch")?;
            t.set("channel", *channel)?;
            t.set("note", *note)?;
            t.set("pressure", *pressure)?;
        }
        MidiMsg::PitchBend { channel, bend } => {
            t.set("kind", "pitch_bend")?;
            t.set("channel", *channel)?;
            t.set("bend", *bend)?;
        }
        MidiMsg::SysEx { bytes } => {
            t.set("kind", "sysex")?;
            let arr = lua.create_table()?;
            for (i, &b) in bytes.iter().enumerate() {
                arr.set(i + 1, b)?;
            }
            arr.set_readonly(true);
            t.set("bytes", arr)?;
        }
    }
    t.set_readonly(true);
    Ok(t)
}

fn state_to_lua(lua: &Lua, editor: &ScriptEditorState) -> mlua::Result<Table> {
    let root = lua.create_table()?;
    let pins = lua.create_table()?;
    pins.set_readonly(true);
    let lanes = lua.create_table()?;
    lanes.set_readonly(true);

    let ed = lua.create_table()?;
    ed.set("open", editor.open)?;
    ed.set("picking", editor.picking)?;
    if let Some(sec) = &editor.section {
        ed.set("section", sec.as_str())?;
    }
    ed.set("bank_index", editor.bank_index)?;
    ed.set("bank_count", editor.bank_count)?;
    ed.set("has_prev_bank", editor.has_prev_bank)?;
    ed.set("has_next_bank", editor.has_next_bank)?;
    ed.set("change_count", editor.change_count)?;
    let armed = lua.create_table()?;
    for (i, &is_armed) in editor.armed_slots.iter().enumerate() {
        armed.set(i + 1, is_armed)?;
    }
    armed.set_readonly(true);
    ed.set("armed_slots", armed)?;

    let rgbs_tbl = lua.create_table()?;
    for (i, &[r, g, b]) in editor.slot_rgbs.iter().enumerate() {
        let c = lua.create_table()?;
        c.set(1, r)?;
        c.set(2, g)?;
        c.set(3, b)?;
        c.set_readonly(true);
        rgbs_tbl.set(i + 1, c)?;
    }
    rgbs_tbl.set_readonly(true);
    ed.set("slot_rgbs", rgbs_tbl)?;

    let active_tbl = lua.create_table()?;
    for (i, &is_act) in editor.slot_active.iter().enumerate() {
        active_tbl.set(i + 1, is_act)?;
    }
    active_tbl.set_readonly(true);
    ed.set("slot_active", active_tbl)?;

    let touches_tbl = lua.create_table()?;
    for (i, &t_val) in editor.slot_touches.iter().enumerate() {
        let safe = if t_val.is_finite() {
            t_val.clamp(0.0, 1.0)
        } else {
            0.0
        };
        touches_tbl.set(i + 1, f64::from(safe))?;
    }
    touches_tbl.set_readonly(true);
    ed.set("slot_touches", touches_tbl)?;

    let touch_act_tbl = lua.create_table()?;
    for (i, &t_act) in editor.slot_touch_active.iter().enumerate() {
        touch_act_tbl.set(i + 1, t_act)?;
    }
    touch_act_tbl.set_readonly(true);
    ed.set("slot_touch_active", touch_act_tbl)?;

    ed.set_readonly(true);

    root.set("pins", pins)?;
    root.set("lanes", lanes)?;
    root.set("editor", ed)?;
    root.set_readonly(true);
    Ok(root)
}

fn sanitize_gear_filename(gear_id: &str) -> Option<String> {
    if gear_id.is_empty()
        || gear_id.contains("..")
        || gear_id.contains('\0')
        || gear_id.starts_with('.')
    {
        return None;
    }
    Some(
        gear_id
            .chars()
            .map(|c| match c {
                ':' | ' ' | '/' | '\\' => '_',
                other => other,
            })
            .collect(),
    )
}

fn candidate_script_paths(gear_id: &str, custom_dir: Option<&Path>) -> Vec<PathBuf> {
    let Some(clean) = sanitize_gear_filename(gear_id) else {
        return Vec::new();
    };
    let mut dirs = Vec::new();
    if let Some(d) = custom_dir {
        dirs.push(d.to_path_buf());
    } else if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        dirs.push(home.join(".config/creo/midi"));
        // ROTO uses app-specific setup slots (`SETUP 09` = VP Ch16 vs `SETUP 10` = Creo Ch15),
        // so never fall back to `~/.config/vp/midi/roto.luau`.
        if clean != "roto" {
            dirs.push(home.join(".config/vp/midi"));
        }
    }
    let names = if clean == "nanokontrol" || clean == "nanokontrol2" {
        vec![
            "nanokontrol2.luau".to_string(),
            "nanokontrol.luau".to_string(),
        ]
    } else {
        vec![format!("{clean}.luau")]
    };
    let mut out = Vec::new();
    for dir in dirs {
        for name in &names {
            out.push(dir.join(name));
        }
    }
    out
}

fn builtin_script_for(gear_id: &str) -> Option<(&'static str, &'static str)> {
    let lower = gear_id.to_ascii_lowercase();
    if lower == "nanokontrol" || lower == "nanokontrol2" || lower.starts_with("nanokontrol") {
        Some(("builtin/nanokontrol2.luau", BUILTIN_NANOKONTROL2_LUAU))
    } else if lower == "roto" || lower.starts_with("roto-") || lower.starts_with("roto_") {
        Some(("builtin/roto.luau", BUILTIN_ROTO_LUAU))
    } else if lower == "lpd8"
        || lower == "lpd8_mk2"
        || lower == "lpd8mk2"
        || lower.starts_with("lpd8")
    {
        Some(("builtin/lpd8.luau", BUILTIN_LPD8_LUAU))
    } else {
        None
    }
}

pub struct LuauScriptHost {
    gear_id: String,
    custom_dir: Option<PathBuf>,
    vm: CompiledVm,
    watch_path: Option<PathBuf>,
    stamp: Option<(SystemTime, u64)>,
    last_error: Option<String>,
}

impl LuauScriptHost {
    pub fn from_source(name: &str, source: &str) -> Result<Self, String> {
        let vm = CompiledVm::compile(name, source)?;
        Ok(Self {
            gear_id: name.to_string(),
            custom_dir: None,
            vm,
            watch_path: None,
            stamp: None,
            last_error: None,
        })
    }

    pub fn has_custom_script(gear_id: &str, custom_dir: Option<&Path>) -> bool {
        candidate_script_paths(gear_id, custom_dir)
            .into_iter()
            .any(|p| std::fs::metadata(&p).is_ok_and(|m| m.is_file()))
    }

    pub fn has_script_for_gear(gear_id: &str, profile_id: &str, custom_dir: Option<&Path>) -> bool {
        builtin_script_for(gear_id).is_some()
            || builtin_script_for(profile_id).is_some()
            || Self::has_custom_script(gear_id, custom_dir)
            || (!profile_id.is_empty() && Self::has_custom_script(profile_id, custom_dir))
    }

    pub fn load_for_gear(gear_id: &str, custom_dir: Option<&Path>) -> Result<Self, String> {
        for path in candidate_script_paths(gear_id, custom_dir) {
            if let Ok(meta) = std::fs::metadata(&path)
                && meta.is_file()
            {
                let src = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
                let name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("script.luau");
                let vm = CompiledVm::compile(name, &src)?;
                let stamp = Some((
                    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    meta.len(),
                ));
                return Ok(Self {
                    gear_id: gear_id.to_string(),
                    custom_dir: custom_dir.map(Path::to_path_buf),
                    vm,
                    watch_path: Some(path),
                    stamp,
                    last_error: None,
                });
            }
        }
        if let Some((builtin_name, builtin_src)) = builtin_script_for(gear_id) {
            let vm = CompiledVm::compile(builtin_name, builtin_src)?;
            return Ok(Self {
                gear_id: gear_id.to_string(),
                custom_dir: custom_dir.map(Path::to_path_buf),
                vm,
                watch_path: None,
                stamp: None,
                last_error: None,
            });
        }
        Err(format!("no Luau script found for gear '{gear_id}'"))
    }

    /// Hot-reloads if disk file appeared, disappeared, or changed `(mtime, len)`.
    /// Keeps the previous working VM alive on compile error and records `last_error`.
    pub fn reload_if_changed(&mut self) -> bool {
        let active_disk = candidate_script_paths(&self.gear_id, self.custom_dir.as_deref())
            .into_iter()
            .find_map(|p| {
                let meta = std::fs::metadata(&p).ok()?;
                if !meta.is_file() {
                    return None;
                }
                let stamp = (
                    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                    meta.len(),
                );
                Some((p, stamp))
            });

        match (&self.watch_path, active_disk) {
            (Some(cur_path), Some((next_path, next_stamp)))
                if cur_path == &next_path && self.stamp == Some(next_stamp) =>
            {
                false
            }
            (None, None) => false,
            (_, Some((next_path, next_stamp))) => {
                match std::fs::read_to_string(&next_path)
                    .map_err(|e| e.to_string())
                    .and_then(|src| {
                        let name = next_path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("script.luau");
                        CompiledVm::compile(name, &src)
                    }) {
                    Ok(new_vm) => {
                        self.vm = new_vm;
                        self.watch_path = Some(next_path);
                        self.stamp = Some(next_stamp);
                        self.last_error = None;
                        true
                    }
                    Err(err) => {
                        self.watch_path = Some(next_path);
                        self.stamp = Some(next_stamp);
                        self.last_error = Some(err);
                        false
                    }
                }
            }
            (Some(_), None) => {
                if let Some((builtin_name, builtin_src)) = builtin_script_for(&self.gear_id)
                    && let Ok(new_vm) = CompiledVm::compile(builtin_name, builtin_src)
                {
                    self.vm = new_vm;
                    self.watch_path = None;
                    self.stamp = None;
                    self.last_error = None;
                    true
                } else {
                    false
                }
            }
        }
    }

    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    #[must_use]
    pub fn watch_path(&self) -> Option<&Path> {
        self.watch_path.as_deref()
    }

    pub fn on_midi(
        &mut self,
        msg: &MidiMsg,
        editor: &ScriptEditorState,
    ) -> Result<Vec<ScriptAction>, String> {
        let Some(key) = &self.vm.on_midi else {
            return Ok(Vec::new());
        };
        self.vm.counter.store(0, Ordering::Relaxed);
        let func: Function = self.vm.lua.registry_value(key).map_err(|e| e.to_string())?;
        let lua_msg = midi_to_lua(&self.vm.lua, msg).map_err(|e| e.to_string())?;
        let lua_state = state_to_lua(&self.vm.lua, editor).map_err(|e| e.to_string())?;
        let sink = ActionSink::default();
        if let Err(err) = func.call::<()>((lua_msg, lua_state, sink.clone())) {
            let msg = err.to_string();
            self.last_error = Some(msg.clone());
            return Err(msg);
        }
        let actions = sink.actions.lock().unwrap().clone();
        Ok(actions)
    }

    pub fn render_leds(
        &mut self,
        editor: &ScriptEditorState,
        reconciler: &mut LedReconciler,
    ) -> Result<Vec<Vec<u8>>, String> {
        let Some(key) = &self.vm.render_leds else {
            return Ok(Vec::new());
        };
        self.vm.counter.store(0, Ordering::Relaxed);
        let func: Function = self.vm.lua.registry_value(key).map_err(|e| e.to_string())?;
        let lua_state = state_to_lua(&self.vm.lua, editor).map_err(|e| e.to_string())?;
        let sink = MidiOutSink::default();
        if let Err(err) = func.call::<()>((lua_state, sink.clone())) {
            let msg = err.to_string();
            self.last_error = Some(msg.clone());
            return Err(msg);
        }
        let declared = sink.leds.lock().unwrap().clone();
        let sysex = sink.sysex.lock().unwrap().clone();
        Ok(reconciler.reconcile(declared, sysex))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_nanokontrol2_maps_buttons_knobs_and_reconciles_leds_differentially() {
        let mut host = LuauScriptHost::from_source("nanokontrol2.luau", BUILTIN_NANOKONTROL2_LUAU)
            .expect("compile builtin");
        let state = ScriptEditorState {
            open: true,
            picking: false,
            section: Some("Component".into()),
            bank_index: 1,
            bank_count: 2,
            has_prev_bank: false,
            has_next_bank: true,
            change_count: 3,
            armed_slots: [true, false, false, false, false, false, false, false],
            ..ScriptEditorState::default()
        };

        let acts = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 1,
                    cc: 16,
                    value: 127,
                },
                &state,
            )
            .expect("on_midi knob");
        assert_eq!(
            acts,
            vec![ScriptAction::SetEditorKnob {
                slot: 1,
                value: 1.0
            }]
        );

        let rec1 = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 1,
                    cc: 45,
                    value: 127,
                },
                &state,
            )
            .unwrap();
        let rec2 = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 1,
                    cc: 45,
                    value: 127,
                },
                &state,
            )
            .unwrap();
        assert_eq!(rec1, vec![ScriptAction::SendEditorReview]);
        assert!(rec2.is_empty());

        let mut rec = LedReconciler::default();
        let first = host.render_leds(&state, &mut rec).expect("first leds");
        assert!(!first.is_empty());
        let second = host.render_leds(&state, &mut rec).expect("second leds");
        assert!(second.is_empty());
    }

    #[test]
    fn sandbox_interrupts_infinite_loops_without_hanging() {
        let bad = "function on_midi(msg, state, act) while true do end end";
        let mut host = LuauScriptHost::from_source("loop.luau", bad).expect("compile");
        let err = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 1,
                    cc: 16,
                    value: 64,
                },
                &ScriptEditorState::default(),
            )
            .expect_err("must interrupt");
        assert!(
            err.contains("instruction") || err.contains("interrupt"),
            "err={err}"
        );
    }

    #[test]
    fn hot_reload_preserves_working_vm_when_edited_script_has_syntax_error() {
        let tmp = std::env::temp_dir().join(format!("creo-luau-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let script_path = tmp.join("nanokontrol2.luau");
        std::fs::write(&script_path, BUILTIN_NANOKONTROL2_LUAU).unwrap();

        let mut host = LuauScriptHost::load_for_gear("nanokontrol", Some(&tmp)).unwrap();
        assert_eq!(host.watch_path(), Some(script_path.as_path()));

        // Write broken syntax (different length so stamp changes immediately)
        std::fs::write(&script_path, "function on_midi( broken syntax !!!").unwrap();
        assert!(!host.reload_if_changed());
        assert!(host.last_error().is_some());

        // Previous VM still responds normally!
        let acts = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 1,
                    cc: 46,
                    value: 127,
                },
                &ScriptEditorState::default(),
            )
            .expect("previous VM stays alive");
        assert_eq!(acts, vec![ScriptAction::ToggleEditor]);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn generic_midi_and_roto_override_script_detection_tracks_disk_files() {
        let tmp =
            std::env::temp_dir().join(format!("creo-luau-detect-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        // Builtin nanoKONTROL is always supported even without disk override
        assert!(LuauScriptHost::has_script_for_gear(
            "nanokontrol",
            "nanokontrol",
            Some(&tmp)
        ));
        assert!(!LuauScriptHost::has_custom_script("roto", Some(&tmp)));

        // Generic MIDI device (`generic:Arturia MiniLab`) appears as soon as user drops `.luau`
        let generic_id = "generic:Arturia MiniLab";
        assert!(!LuauScriptHost::has_script_for_gear(
            generic_id,
            "generic",
            Some(&tmp)
        ));
        std::fs::write(
            tmp.join("generic_Arturia_MiniLab.luau"),
            "function on_midi(msg, state, act) end",
        )
        .unwrap();
        assert!(LuauScriptHost::has_script_for_gear(
            generic_id,
            "generic",
            Some(&tmp)
        ));
        assert!(LuauScriptHost::load_for_gear(generic_id, Some(&tmp)).is_ok());

        // `roto.luau` custom override is detected explicitly
        std::fs::write(
            tmp.join("roto.luau"),
            "function on_midi(msg, state, act) end",
        )
        .unwrap();
        assert!(LuauScriptHost::has_custom_script("roto", Some(&tmp)));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn builtin_roto_maps_32_knobs_8_switches_and_recovers_on_override_delete() {
        let tmp = std::env::temp_dir().join(format!("creo-roto-luau-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let mut host =
            LuauScriptHost::load_for_gear("roto", Some(&tmp)).expect("compile builtin roto");
        assert!(host.watch_path().is_none());
        let state = ScriptEditorState {
            open: true,
            picking: true,
            has_prev_bank: false,
            has_next_bank: true,
            change_count: 3,
            ..ScriptEditorState::default()
        };

        // Page 2 Knob 1 (seat 9 = 14-bit CC MSB 8 + LSB 40 on Ch 15)
        let msb_act = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 15,
                    cc: 8,
                    value: 127,
                },
                &state,
            )
            .unwrap();
        assert!(msb_act.is_empty());
        let knob_act = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 15,
                    cc: 40,
                    value: 127,
                },
                &state,
            )
            .unwrap();
        assert_eq!(
            knob_act,
            vec![ScriptAction::SetRotoKnob {
                seat: 9,
                value: 1.0
            }]
        );

        // Fine 1-LSB increment (MSB=0, LSB=1 -> 1 / 16383)
        let _ = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 15,
                    cc: 8,
                    value: 0,
                },
                &state,
            )
            .unwrap();
        let fine_act = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 15,
                    cc: 40,
                    value: 1,
                },
                &state,
            )
            .unwrap();
        assert_eq!(
            fine_act,
            vec![ScriptAction::SetRotoKnob {
                seat: 9,
                value: 1.0 / 16383.0
            }]
        );

        // Switch 8 (CC 71 on Ch 15 = SEND) triggers on rising edge only
        let send1 = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 15,
                    cc: 71,
                    value: 127,
                },
                &state,
            )
            .unwrap();
        let send2 = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 15,
                    cc: 71,
                    value: 127,
                },
                &state,
            )
            .unwrap();
        assert_eq!(send1, vec![ScriptAction::SendEditorReview]);
        assert!(send2.is_empty());

        let mut rec = LedReconciler::default();
        let leds = host.render_leds(&state, &mut rec).expect("roto leds");
        assert!(!leds.is_empty());
        assert!(host.render_leds(&state, &mut rec).unwrap().is_empty());

        // Hot-reload custom `roto.luau` override, then delete and verify fallback to builtin!
        let override_path = tmp.join("roto.luau");
        std::fs::write(
            &override_path,
            "function on_midi(msg, _s, act) if msg.kind == 'cc' and msg.cc == 71 and msg.value >= 64 then act:reset_all() end end",
        )
        .unwrap();
        assert!(host.reload_if_changed());
        assert_eq!(host.watch_path(), Some(override_path.as_path()));
        let overridden = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 15,
                    cc: 71,
                    value: 127,
                },
                &state,
            )
            .unwrap();
        assert_eq!(overridden, vec![ScriptAction::ResetAll]);

        std::fs::remove_file(&override_path).unwrap();
        assert!(host.reload_if_changed());
        assert!(host.watch_path().is_none());
        let restored = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 15,
                    cc: 71,
                    value: 127,
                },
                &state,
            )
            .unwrap();
        assert_eq!(restored, vec![ScriptAction::SendEditorReview]);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn builtin_lpd8_maps_qlink_knobs_pads_and_emits_56_byte_rgb_sysex() {
        let mut host =
            LuauScriptHost::from_source("lpd8.luau", BUILTIN_LPD8_LUAU).expect("compile lpd8");
        let mut state = ScriptEditorState {
            open: true,
            ..ScriptEditorState::default()
        };
        state.slot_rgbs[0] = [255, 128, 0];
        state.slot_active[0] = true;
        state.slot_rgbs[1] = [0, 200, 100];
        state.slot_active[1] = false;

        // Factory Q-Link knob 1 (CC 70) -> slot 1
        let knob_act = host
            .on_midi(
                &MidiMsg::Cc {
                    channel: 1,
                    cc: 70,
                    value: 127,
                },
                &state,
            )
            .expect("lpd8 knob");
        assert_eq!(
            knob_act,
            vec![ScriptAction::SetEditorKnob {
                slot: 1,
                value: 1.0,
            }]
        );

        // RGB Pad 3 (Note 38) -> SetEditorSlotTouch (velocity 100/127) + PressEditorSlotButton { slot: 3 }
        let pad_act = host
            .on_midi(
                &MidiMsg::NoteOn {
                    channel: 10,
                    note: 38,
                    velocity: 100,
                },
                &state,
            )
            .expect("lpd8 pad");
        assert_eq!(
            pad_act,
            vec![
                ScriptAction::SetEditorSlotTouch {
                    slot: 3,
                    value: 100.0 / 127.0,
                    active: true,
                },
                ScriptAction::PressEditorSlotButton { slot: 3 },
            ]
        );

        // 2-byte Monophonic Channel Pressure (`0xD9 0x60` -> ch 10, pressure 96) modulates held Pad 3!
        let mono_at = MidiMsg::from_raw(&[0xD9, 96]).expect("2-byte channel aftertouch");
        assert_eq!(
            mono_at,
            MidiMsg::Aftertouch {
                channel: 10,
                pressure: 96,
            }
        );
        let at_act = host.on_midi(&mono_at, &state).expect("lpd8 aftertouch");
        assert_eq!(
            at_act,
            vec![ScriptAction::SetEditorSlotTouch {
                slot: 3,
                value: 96.0 / 127.0,
                active: true,
            }]
        );

        // 3-byte Polyphonic Key Pressure (`0xA9 37 127` -> Pad 2 full pressure)
        let poly_at = MidiMsg::from_raw(&[0xA9, 37, 127]).expect("3-byte poly aftertouch");
        assert_eq!(
            poly_at,
            MidiMsg::PolyAftertouch {
                channel: 10,
                note: 37,
                pressure: 127,
            }
        );
        let poly_act = host
            .on_midi(&poly_at, &state)
            .expect("lpd8 poly aftertouch");
        assert_eq!(
            poly_act,
            vec![ScriptAction::SetEditorSlotTouch {
                slot: 2,
                value: 1.0,
                active: true,
            }]
        );

        // NoteOff on Pad 3 releases touch (`0.0, false`)
        let rel_act = host
            .on_midi(
                &MidiMsg::NoteOff {
                    channel: 10,
                    note: 38,
                    velocity: 0,
                },
                &state,
            )
            .expect("lpd8 pad release");
        assert_eq!(
            rel_act,
            vec![ScriptAction::SetEditorSlotTouch {
                slot: 3,
                value: 0.0,
                active: false,
            }]
        );

        // 56-byte AKAI LPD8 mk2 RGB pad LED SysEx (`F0 47 7F 4C 06 00 30 <48B> F7`)
        let mut rec = LedReconciler::default();
        let sysex_msgs = host.render_leds(&state, &mut rec).expect("lpd8 leds");
        assert_eq!(sysex_msgs.len(), 1);
        let msg = &sysex_msgs[0];
        assert_eq!(msg.len(), 56);
        assert_eq!(&msg[0..7], &[0xF0, 0x47, 0x7F, 0x4C, 0x06, 0x00, 0x30]);
        assert_eq!(msg[55], 0xF7);
        // Pad 1 (255, 128, 0, active=true -> 100%): 255=(1,127), 128=(1,0), 0=(0,0)
        assert_eq!(&msg[7..13], &[1, 127, 1, 0, 0, 0]);
        // Pad 2 (0, 200, 100, active=false, touch=0.0 -> 25% dim idle = 0, 50, 25)
        assert_eq!(&msg[13..19], &[0, 0, 0, 50, 0, 25]);
        // Pad 3 (unoccupied `[0, 0, 0]`) stays dark `[0; 6]`
        assert_eq!(&msg[19..25], &[0, 0, 0, 0, 0, 0]);
        // Differential reconciler skips duplicate SysEx when state is unchanged
        assert!(host.render_leds(&state, &mut rec).unwrap().is_empty());

        // Continuous touch pressure on Pad 2 (`touch = 1.0`) swells RGB LED gain from 25% -> 100% (0, 200, 100)!
        state.slot_touches[1] = 1.0;
        state.slot_touch_active[1] = true;
        let touched_msgs = host
            .render_leds(&state, &mut rec)
            .expect("lpd8 touched leds");
        assert_eq!(touched_msgs.len(), 1);
        // 200 = (1, 72), 100 = (0, 100)
        assert_eq!(&touched_msgs[0][13..19], &[0, 0, 1, 72, 0, 100]);

        // Even in Standby (`open = false`), occupied slots still illuminate physical LPD8 pads!
        state.open = false;
        let mut rec_standby = LedReconciler::default();
        let standby_msgs = host
            .render_leds(&state, &mut rec_standby)
            .expect("lpd8 standby leds");
        assert_eq!(&standby_msgs[0][7..13], &[1, 127, 1, 0, 0, 0]);
        assert_eq!(&standby_msgs[0][19..25], &[0, 0, 0, 0, 0, 0]);
    }
}
