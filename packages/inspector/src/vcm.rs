//! Virtual Control Machine (`VcmLevel`, `RotoSurfaceSnapshot`, `PadGestureTracker`) and
//! pure byte-exact Melbourne Instruments ROTO-CONTROL DAW/MIX (`02 0A 07`) protocol engine.
//!
//! Design SSOT: `mem_1CiPvesGWoxA8a36wbaYPp`, `mem_1CiPxN4xEvia3fh9oijSZt`, `mem_1CiPynmu8UM5Tt1V8K589D`
//! Action: `mem_1CiPz2LCC9PBpau69t8L7U`

use std::time::{Duration, Instant};

use creo_ui_gpui::{
    InspectSlotSpec, PadLedState, RotoPadSlotSpec, derive_mini_lcd_label, tokens::Rgb,
};
use lnx_gear::roto_palette::closest_index;

use crate::{
    bank::{
        BANK_SIZE, ParallelScopeTab, ParallelScopeTabTarget, ROTO_HOLD_DURATION, parse_hex_rgb,
    },
    deck::ProjectedDeckPage,
    luau::MidiMsg,
    protocol::SurfaceSnapshot,
};

/// ROTO-CONTROL black / off palette entry (`ColorUtil.COLORS[70] == 0x000000`).
pub const ROTO_COLOR_OFF_INDEX: u8 = 70;
/// ROTO-CONTROL DAW/MIX MIDI channel (`0xBF` = Channel 16, 1-based `16`).
pub const ROTO_DAW_MIDI_CHANNEL: u8 = 16;
/// Ch16 CC base for 14-bit knob MSB (`CC 12..=19` = `0x0C..=0x13`).
pub const ROTO_DAW_KNOB_MSB_CC_BASE: u8 = 12;
/// Ch16 CC base for 14-bit knob LSB (`CC 44..=51` = `0x2C..=0x33`).
pub const ROTO_DAW_KNOB_LSB_CC_BASE: u8 = 44;
/// Ch16 CC base for capacitive knob touch (`CC 52..=59` = `0x34..=0x3B`).
pub const ROTO_DAW_TOUCH_CC_BASE: u8 = 52;
/// Ch16 CC base for the 8 main RGB track buttons (`CC 20..=27` = `0x14..=0x1B`).
pub const ROTO_DAW_BUTTON_CC_BASE: u8 = 20;
/// Ch16 CC base for the 8 transport buttons (`CC 28..=35` = `0x1C..=0x23`).
pub const ROTO_DAW_TRANSPORT_CC_BASE: u8 = 28;
/// Ch16 CC for `<` (left bank / page step, `CC 36` = `0x24`).
pub const ROTO_DAW_LEFT_ARROW_CC: u8 = 36;
/// Ch16 CC for `>` (right bank / page step, `CC 37` = `0x25`).
pub const ROTO_DAW_RIGHT_ARROW_CC: u8 = 37;

/// Default hold threshold (`300ms`) for [`PadGesture::Hold`].
pub const DEFAULT_PAD_HOLD_DURATION: Duration = Duration::from_millis(300);
/// Default inter-tap window (`260ms`) for [`PadGesture::DoubleTap`].
pub const DEFAULT_PAD_DOUBLE_TAP_WINDOW: Duration = Duration::from_millis(260);

/// Default accent palette cycled across pages / apps when no explicit `accent` is declared.
const DEFAULT_PAGE_PALETTE: [(u8, u8, u8); 8] = [
    (68, 194, 181),  // mint
    (90, 178, 255),  // cyan
    (167, 139, 250), // violet
    (245, 176, 65),  // amber
    (16, 185, 129),  // emerald
    (244, 63, 94),   // rose
    (59, 130, 246),  // blue
    (255, 107, 107), // coral
];

/// Active navigation level projected onto physical ROTO-CONTROL's 8 MIX columns.
///
/// On-screen GUI (`RotoKnobDeck` + `RotoPadStrip`) always displays `UPPER` (`Controls`) and
/// `LOWER` (active directory strip) simultaneously; physical ROTO has a single 8-column OLED strip
/// in MIX mode and cycles cleanly via `◀ + ▶` (`02 0C 05`) between `Controls`, `Scene` (Scene Tree
/// nodes / `Global` / `Theme`), `Pages` (32+ KDL Deck page directory), and `Apps` (`/link` surfaces)
/// in ~50ms with zero Flash writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VcmLevel {
    /// Active page's 8 motorized knobs + slot actions (`◀/▶` steps active bank/page directly).
    #[default]
    Controls,
    /// 8-item window over the Scene Tree (`Global`, `Theme`, and every component node in `surface.tree`).
    Scene,
    /// 8-tab window over arbitrary `1..=32+` KDL Deck pages (`Tap` selects page and returns to `Controls`).
    Pages,
    /// 8-item window over connected `/link` apps (`Tap` selects app and returns to `Controls`).
    Apps,
}

impl VcmLevel {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Controls => "Controls",
            Self::Scene => "Scene Tree",
            Self::Pages => "Pages",
            Self::Apps => "Apps",
        }
    }
}

/// Active display face reported by physical ROTO-CONTROL firmware (`FW 3.3.0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RotoHardwareFace {
    #[default]
    Waiting,
    /// `0C 01`: Normal MIX face displaying our 8-column `02 0A 07` VCM projection.
    MixAll,
    /// `0C 02`: `FUNC` single-track focus face (`VOLUME / PAN` overlay hides VCM labels).
    MixTrackFocus,
    /// `0A 0A`: `TRANSPORT` sub-mode (`PLAY / STOP` overlay hides VCM labels).
    Transport,
    /// `0B 01`: `PLUGIN` mode (hides MIX VCM labels until switched to `MIX`).
    Plugin,
}

impl RotoHardwareFace {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Waiting => "Handshake…",
            Self::MixAll => "MIX (0C 01)",
            Self::MixTrackFocus => "FUNC Focus (0C 02)",
            Self::Transport => "TRANSPORT (0A 0A)",
            Self::Plugin => "PLUGIN (0B 01)",
        }
    }

    #[must_use]
    pub const fn hides_vcm_projection(self) -> bool {
        matches!(self, Self::MixTrackFocus | Self::Transport | Self::Plugin)
    }

    #[must_use]
    pub const fn warning_message(self) -> Option<&'static str> {
        match self {
            Self::MixTrackFocus => Some(
                "ROTO 本体が FUNC Focus（VOLUME/PAN）表示中です — 実機の FUNC をもう 1 回押すと MIX 面に戻ります。",
            ),
            Self::Transport => {
                Some("ROTO 本体が TRANSPORT 表示中です — 実機の ▶■ ボタンで MIX 面に戻ります。")
            }
            Self::Plugin => {
                Some("ROTO 本体が PLUGIN モードです — 実機の MODE → MIX で VCM 表示に戻ります。")
            }
            Self::Waiting | Self::MixAll => None,
        }
    }
}

/// Gesture recognized by [`PadGestureTracker`] from raw button/pad `Press` & `Release` edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadGesture {
    /// Immediate short tap (`< hold_duration`), emitted with 0ms artificial delay on release.
    Tap,
    /// Second short tap on the same slot within `double_tap_window` (`260ms`).
    DoubleTap,
    /// Button held continuously for `>= hold_duration` (`300ms`); suppresses `Tap` on release.
    Hold,
}

#[derive(Debug, Clone, Copy, Default)]
struct PadSlotGestureState {
    pressed_at: Option<Instant>,
    hold_emitted: bool,
    last_tap_at: Option<Instant>,
}

/// Pure, `Instant`-driven `Tap / DoubleTap / Hold` gesture recognizer for 8 lower pads/buttons.
#[derive(Debug, Clone)]
pub struct PadGestureTracker {
    hold_duration: Duration,
    double_tap_window: Duration,
    slots: [PadSlotGestureState; BANK_SIZE],
}

impl Default for PadGestureTracker {
    fn default() -> Self {
        Self::new(DEFAULT_PAD_HOLD_DURATION, DEFAULT_PAD_DOUBLE_TAP_WINDOW)
    }
}

impl PadGestureTracker {
    #[must_use]
    pub const fn new(hold_duration: Duration, double_tap_window: Duration) -> Self {
        Self {
            hold_duration,
            double_tap_window,
            slots: [PadSlotGestureState {
                pressed_at: None,
                hold_emitted: false,
                last_tap_at: None,
            }; BANK_SIZE],
        }
    }

    pub fn reset(&mut self) {
        for s in &mut self.slots {
            *s = PadSlotGestureState::default();
        }
    }

    #[must_use]
    pub fn is_pressed(&self, slot: usize) -> bool {
        self.slots.get(slot).is_some_and(|s| s.pressed_at.is_some())
    }

    /// Feed a raw `pressed` (`true` = down, `false` = up) edge for `slot` (`0..8`) at `now` (GUI pads).
    pub fn on_button(&mut self, slot: usize, pressed: bool, now: Instant) -> Option<PadGesture> {
        let st = self.slots.get_mut(slot)?;
        if pressed {
            if st.pressed_at.is_none() {
                st.pressed_at = Some(now);
                st.hold_emitted = false;
            }
            None
        } else {
            let down_at = st.pressed_at.take()?;
            if st.hold_emitted {
                st.hold_emitted = false;
                st.last_tap_at = None;
                return None;
            }
            if now.saturating_duration_since(down_at) >= self.hold_duration {
                st.last_tap_at = None;
                return Some(PadGesture::Hold);
            }
            if let Some(prev_tap) = st.last_tap_at
                && now.saturating_duration_since(prev_tap) <= self.double_tap_window
            {
                st.last_tap_at = None;
                return Some(PadGesture::DoubleTap);
            }
            st.last_tap_at = Some(now);
            Some(PadGesture::Tap)
        }
    }

    /// Feed a physical ROTO-CONTROL FW 3.3.0 MIX button event (`BF 14..1B`).
    ///
    /// Hardware FW 3.3.0 (DAW Type 2) transmits `7F` once on press and **never transmits `00` on release**.
    /// Waiting for `00` or arming a hold timer stalls or misfires on the first press, so hardware presses
    /// fire `Tap` immediately on the rising edge and upgrade a second press within `260ms` to `DoubleTap`.
    pub fn on_hardware_button(
        &mut self,
        slot: usize,
        pressed: bool,
        now: Instant,
    ) -> Option<PadGesture> {
        if !pressed {
            return None;
        }
        let st = self.slots.get_mut(slot)?;
        st.pressed_at = None;
        st.hold_emitted = false;
        if let Some(prev_tap) = st.last_tap_at
            && now.saturating_duration_since(prev_tap) <= self.double_tap_window
        {
            st.last_tap_at = None;
            return Some(PadGesture::DoubleTap);
        }
        st.last_tap_at = Some(now);
        Some(PadGesture::Tap)
    }

    /// Poll active button holds against `now` so [`PadGesture::Hold`] fires as soon as `hold_duration`
    /// elapses while the user is still holding the button.
    pub fn poll_holds(&mut self, now: Instant) -> Vec<(usize, PadGesture)> {
        let mut out = Vec::new();
        for (idx, st) in self.slots.iter_mut().enumerate() {
            if let Some(down_at) = st.pressed_at
                && !st.hold_emitted
                && now.saturating_duration_since(down_at) >= self.hold_duration
            {
                st.hold_emitted = true;
                st.last_tap_at = None;
                out.push((idx, PadGesture::Hold));
            }
        }
        out
    }

    /// Earliest deadline at which an in-flight press will cross `hold_duration` (0 idle wakeups when `None`).
    #[must_use]
    pub fn next_hold_deadline(&self) -> Option<Instant> {
        self.slots
            .iter()
            .filter(|s| !s.hold_emitted)
            .filter_map(|s| s.pressed_at.map(|t| t + self.hold_duration))
            .min()
    }
}

/// Logical action target bound to a slot in [`RotoSurfaceSnapshot::lower`] (`RotoPadStrip`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LowerPadTarget {
    Empty,
    DeckPage {
        page_index: usize,
        bank_start: usize,
    },
    ScopeGlobal,
    ScopeTheme,
    AllComponents,
    ComponentNode {
        node_id: String,
    },
    AppSurface {
        surface_id: String,
    },
}

/// Single upper-area continuous/tactile knob slot (`1..=8`).
#[derive(Debug, Clone, PartialEq)]
pub struct UpperKnobSlot {
    pub inspect_slot: InspectSlotSpec,
    pub roto83: u8,
}

/// Single lower-area state/navigation pad slot (`1..=8`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowerPadSlot {
    pub slot: u8,
    pub occupied: bool,
    pub ui_label: String,
    pub lcd_ascii_12: String,
    pub accent: Rgb,
    pub roto83: u8,
    pub led_state: PadLedState,
    pub active: bool,
    pub target: LowerPadTarget,
}

impl LowerPadSlot {
    #[must_use]
    pub fn empty(slot: u8) -> Self {
        Self {
            slot: slot.clamp(1, 8),
            occupied: false,
            ui_label: String::new(),
            lcd_ascii_12: String::new(),
            accent: creo_ui_gpui::tokens::COLOR_TEXT_TERTIARY,
            roto83: ROTO_COLOR_OFF_INDEX,
            led_state: PadLedState::Off,
            active: false,
            target: LowerPadTarget::Empty,
        }
    }

    #[must_use]
    pub fn to_gpui_spec(&self) -> RotoPadSlotSpec {
        RotoPadSlotSpec {
            slot: self.slot,
            occupied: self.occupied,
            label: self.ui_label.clone().into(),
            lcd_label: self.lcd_ascii_12.clone().into(),
            accent: self.accent,
            led_state: self.led_state,
            active: self.active,
        }
    }
}

/// Single column projected onto physical ROTO-CONTROL's 8 MIX tracks (`02 0A 07` + Ch16 CC14 + button LED).
#[derive(Debug, Clone, PartialEq)]
pub struct RotoMixColumnSpec {
    pub occupied: bool,
    pub lcd_ascii_12: String,
    pub color_index: u8,
    pub motor_norm: Option<f64>,
    pub button_lit: bool,
}

impl RotoMixColumnSpec {
    #[must_use]
    pub fn empty() -> Self {
        Self {
            occupied: false,
            lcd_ascii_12: String::new(),
            color_index: ROTO_COLOR_OFF_INDEX,
            motor_norm: None,
            button_lit: false,
        }
    }
}

/// Unified 2-Area snapshot shared between GUI 2-Card (`RotoKnobDeck` + `RotoPadStrip`) and
/// physical ROTO-CONTROL DAW/MIX projection (`RotoMixProjector`).
#[derive(Debug, Clone, PartialEq)]
pub struct RotoSurfaceSnapshot {
    pub level: VcmLevel,
    /// `true` when `RotoPadStrip` (`A`) currently holds `◀ / ▶` cursor focus (`level != VcmLevel::Controls`).
    pub strip_focused: bool,
    /// Flat `0..N` target list of the active lower directory (`Scene`, `Pages`, or `Apps`).
    pub strip_targets: Vec<LowerPadTarget>,
    /// Current `0..N` active / cursor index into [`Self::strip_targets`].
    pub active_strip_index: Option<usize>,
    pub upper: [UpperKnobSlot; BANK_SIZE],
    pub lower: [LowerPadSlot; BANK_SIZE],
    pub lower_window_index: usize,
    pub lower_window_count: usize,
    pub active_page_index: Option<usize>,
    pub total_pages: usize,
    pub total_scene_items: usize,
    pub live_active: bool,
    pub picking_active: bool,
    pub theme_active: bool,
    pub has_review_changes: bool,
    /// Physical ROTO 8-column MIX projection for the currently selected [`VcmLevel`].
    pub hardware_columns: [RotoMixColumnSpec; BANK_SIZE],
    pub hardware_can_prev: bool,
    pub hardware_can_next: bool,
}

impl Default for RotoSurfaceSnapshot {
    fn default() -> Self {
        Self::empty()
    }
}

impl RotoSurfaceSnapshot {
    #[must_use]
    pub fn empty() -> Self {
        Self {
            level: VcmLevel::Controls,
            strip_focused: false,
            strip_targets: Vec::new(),
            active_strip_index: None,
            upper: std::array::from_fn(|i| UpperKnobSlot {
                inspect_slot: InspectSlotSpec::empty((i + 1) as u8),
                roto83: ROTO_COLOR_OFF_INDEX,
            }),
            lower: std::array::from_fn(|i| LowerPadSlot::empty((i + 1) as u8)),
            lower_window_index: 0,
            lower_window_count: 1,
            active_page_index: None,
            total_pages: 1,
            total_scene_items: 1,
            live_active: false,
            picking_active: false,
            theme_active: false,
            has_review_changes: false,
            hardware_columns: std::array::from_fn(|_| RotoMixColumnSpec::empty()),
            hardware_can_prev: false,
            hardware_can_next: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GestureOwner {
    surface_id: Option<String>,
    active_scene_target: Option<ParallelScopeTabTarget>,
    active_page_idx: Option<usize>,
    theme_active: bool,
    bank_index: usize,
    level: VcmLevel,
}

/// Pure Virtual Control Machine managing 4-level navigation (`Controls` → `Scene` → `Pages 32+` → `Apps`),
/// 8-slot lower tab windowing (`◀/▶`), and `Tap / DoubleTap` gestures.
#[derive(Debug, Clone, Default)]
pub struct VirtualControlMachine {
    level: VcmLevel,
    scene_window_index: usize,
    page_window_index: usize,
    app_window_index: usize,
    focused_cursor: Option<usize>,
    last_followed_scene: Option<usize>,
    last_followed_item: Option<usize>,
    last_followed_app: Option<usize>,
    last_surface_id: Option<String>,
    gesture_owner: Option<GestureOwner>,
    pub gestures: PadGestureTracker,
}

impl VirtualControlMachine {
    #[must_use]
    pub const fn level(&self) -> VcmLevel {
        self.level
    }

    /// `true` when `RotoPadStrip` (`A`) currently holds `◀ / ▶` cursor focus.
    #[must_use]
    pub const fn is_strip_focused(&self) -> bool {
        !matches!(self.level, VcmLevel::Controls)
    }

    #[must_use]
    pub const fn focused_cursor(&self) -> Option<usize> {
        self.focused_cursor
    }

    /// Re-seed `focused_cursor` from external GUI / browser selection on the next projection.
    pub fn clear_pending_cursor(&mut self) {
        self.focused_cursor = None;
    }

    pub fn set_level(&mut self, level: VcmLevel) {
        if self.level != level {
            self.level = level;
            self.focused_cursor = None;
            self.gestures.reset();
            self.last_followed_scene = None;
            self.last_followed_item = None;
            self.last_followed_app = None;
        }
    }

    /// Toggle between `target` (`Scene`, `Pages`, or `Apps`) and `Controls`.
    pub fn toggle_level(&mut self, target: VcmLevel) {
        let next = if self.level == target {
            VcmLevel::Controls
        } else {
            target
        };
        self.set_level(next);
    }

    /// Toggle `RotoPadStrip` (`A`) focus on `◀ + ▶` simultaneous press (`02 0C 05`):
    /// - From `Controls` -> focuses `A` (`Pages` when a multi-page KDL Deck is active, else `Scene`).
    /// - From any focused strip level (`Scene`, `Pages`, or `Apps`) -> unfocuses back to `Controls`.
    pub fn toggle_strip_focus(&mut self, has_distinct_pages: bool) -> VcmLevel {
        let next = if self.level == VcmLevel::Controls {
            if has_distinct_pages {
                VcmLevel::Pages
            } else {
                VcmLevel::Scene
            }
        } else {
            VcmLevel::Controls
        };
        self.set_level(next);
        next
    }

    /// Step the `0..total_items` cursor across `RotoPadStrip` (`A`) by `delta` (`-1` or `+1`)
    /// while `A` is focused, automatically flipping the 8-slot page window when crossing page edges.
    pub fn step_focused_cursor(
        &mut self,
        delta: i32,
        current_active: Option<usize>,
        total_items: usize,
    ) -> Option<usize> {
        if !self.is_strip_focused() || total_items == 0 || delta == 0 {
            return None;
        }
        let max_idx = total_items - 1;
        let base = self
            .focused_cursor
            .or(current_active)
            .unwrap_or(0)
            .min(max_idx);
        let next = (base as i32 + delta).clamp(0, max_idx as i32) as usize;
        self.align_window_to_cursor(next);
        self.focused_cursor = Some(next);
        if next != base || current_active != Some(next) {
            Some(next)
        } else {
            None
        }
    }

    /// Jump the focused cursor directly to `index` (`0..total_items`) while keeping `A` focused.
    pub fn select_focused_cursor(&mut self, index: usize, total_items: usize) -> Option<usize> {
        if !self.is_strip_focused() || total_items == 0 || index >= total_items {
            return None;
        }
        self.align_window_to_cursor(index);
        self.focused_cursor = Some(index);
        Some(index)
    }

    fn align_window_to_cursor(&mut self, index: usize) {
        let win = index / BANK_SIZE;
        match self.level {
            VcmLevel::Controls => {}
            VcmLevel::Scene => self.scene_window_index = win,
            VcmLevel::Pages => self.page_window_index = win,
            VcmLevel::Apps => self.app_window_index = win,
        }
    }

    /// Cycle MIX projection level on `◀ + ▶` simultaneous press (`02 0C 05`):
    /// `Controls → Scene (Scene Tree) → [Pages if multi-page Deck] → [Apps if >1 surface] → Controls`.
    pub fn cycle_level(&mut self, has_distinct_pages: bool, app_count: usize) -> VcmLevel {
        let next = match self.level {
            VcmLevel::Controls => VcmLevel::Scene,
            VcmLevel::Scene => {
                if has_distinct_pages {
                    VcmLevel::Pages
                } else if app_count > 1 {
                    VcmLevel::Apps
                } else {
                    VcmLevel::Controls
                }
            }
            VcmLevel::Pages => {
                if app_count > 1 {
                    VcmLevel::Apps
                } else {
                    VcmLevel::Controls
                }
            }
            VcmLevel::Apps => VcmLevel::Controls,
        };
        self.set_level(next);
        next
    }

    #[must_use]
    pub const fn page_window_index(&self) -> usize {
        self.page_window_index
    }

    #[must_use]
    pub const fn scene_window_index(&self) -> usize {
        self.scene_window_index
    }

    /// Step the 8-node `VcmLevel::Scene` window (`◀` = `-1`, `▶` = `+1`).
    pub fn step_scene_window(&mut self, delta: i32, total_items: usize) -> bool {
        let count = window_count(total_items);
        let next = (self.scene_window_index as i32 + delta).clamp(0, (count as i32) - 1) as usize;
        if next != self.scene_window_index {
            self.scene_window_index = next;
            true
        } else {
            false
        }
    }

    /// Step the 8-tab lower `RotoPadStrip` window (`◀` = `-1`, `▶` = `+1`) across `total_items` (`1..=32+`).
    pub fn step_page_window(&mut self, delta: i32, total_items: usize) -> bool {
        let count = window_count(total_items);
        let next = (self.page_window_index as i32 + delta).clamp(0, (count as i32) - 1) as usize;
        if next != self.page_window_index {
            self.page_window_index = next;
            true
        } else {
            false
        }
    }

    /// Step the 8-app `VcmLevel::Apps` window (`◀` = `-1`, `▶` = `+1`).
    pub fn step_app_window(&mut self, delta: i32, total_apps: usize) -> bool {
        let count = window_count(total_apps);
        let next = (self.app_window_index as i32 + delta).clamp(0, (count as i32) - 1) as usize;
        if next != self.app_window_index {
            self.app_window_index = next;
            true
        } else {
            false
        }
    }

    /// Build the canonical 2-Area [`RotoSurfaceSnapshot`] from the active surface, its projected
    /// KDL Deck pages (or fallback parallel scope tabs), and connected `/link` surfaces.
    #[allow(clippy::too_many_arguments)]
    pub fn project_snapshot(
        &mut self,
        surfaces: &[SurfaceSnapshot],
        active_surface_id: Option<&str>,
        upper_slots: &[InspectSlotSpec; BANK_SIZE],
        global_pages: &[ProjectedDeckPage],
        fallback_tabs: &[ParallelScopeTab],
        active_bank_index: usize,
        modified_field_ids: &[String],
        live_active: bool,
        picking_active: bool,
        theme_active: bool,
        has_review_changes: bool,
    ) -> RotoSurfaceSnapshot {
        let total_banks = global_pages
            .iter()
            .map(|p| p.bank_start + p.bank_count.max(1))
            .max()
            .unwrap_or(1);
        self.project_snapshot_with_scene(
            surfaces,
            active_surface_id,
            upper_slots,
            global_pages,
            fallback_tabs,
            fallback_tabs,
            active_bank_index,
            total_banks,
            modified_field_ids,
            live_active,
            picking_active,
            theme_active,
            has_review_changes,
        )
    }

    /// Build the canonical 2-Area [`RotoSurfaceSnapshot`] with an explicit Scene Tree tab roster
    /// (`Global | Theme | <surface.tree component nodes>`) separate from KDL Deck `global_pages`.
    #[allow(clippy::too_many_arguments)]
    pub fn project_snapshot_with_scene(
        &mut self,
        surfaces: &[SurfaceSnapshot],
        active_surface_id: Option<&str>,
        upper_slots: &[InspectSlotSpec; BANK_SIZE],
        global_pages: &[ProjectedDeckPage],
        fallback_tabs: &[ParallelScopeTab],
        scene_tabs: &[ParallelScopeTab],
        active_bank_index: usize,
        total_banks: usize,
        modified_field_ids: &[String],
        live_active: bool,
        picking_active: bool,
        theme_active: bool,
        has_review_changes: bool,
    ) -> RotoSurfaceSnapshot {
        let surf_changed = self.last_surface_id.as_deref() != active_surface_id;
        if surf_changed {
            self.last_surface_id = active_surface_id.map(str::to_owned);
            self.last_followed_scene = None;
            self.last_followed_item = None;
            self.scene_window_index = 0;
            self.page_window_index = 0;
            if self.level != VcmLevel::Apps {
                self.focused_cursor = None;
            }
        }

        let active_scene_target = scene_tabs
            .iter()
            .find(|t| t.active)
            .map(|t| t.target.clone());
        let in_global_scope = !theme_active
            && active_scene_target.as_ref().is_none_or(|target| {
                matches!(
                    target,
                    ParallelScopeTabTarget::Global | ParallelScopeTabTarget::DeckPage(_)
                )
            });
        let active_page_hint = if global_pages.len() > 1 {
            global_pages.iter().position(|page| {
                in_global_scope
                    && active_bank_index >= page.bank_start
                    && active_bank_index < page.bank_start + page.bank_count.max(1)
            })
        } else {
            fallback_tabs.iter().position(|t| t.active)
        };
        let next_owner = GestureOwner {
            surface_id: active_surface_id.map(str::to_owned),
            active_scene_target,
            active_page_idx: active_page_hint,
            theme_active,
            bank_index: active_bank_index,
            level: self.level,
        };
        if self.gesture_owner.as_ref() != Some(&next_owner) {
            self.gesture_owner = Some(next_owner);
            self.gestures.reset();
        }

        // 1. Upper 8 continuous/tactile knob slots
        let upper: [UpperKnobSlot; BANK_SIZE] = std::array::from_fn(|i| {
            let spec = upper_slots[i].clone();
            let roto83 = if spec.occupied {
                closest_index(spec.accent.r, spec.accent.g, spec.accent.b)
            } else {
                ROTO_COLOR_OFF_INDEX
            };
            UpperKnobSlot {
                inspect_slot: spec,
                roto83,
            }
        });

        // 2. Build unbounded logical lower-pad items (Multi-page KDL Deck `2..=32+` pages, or fallback tabs)
        let mut all_lower_items: Vec<LowerPadSlot> = Vec::new();
        let mut active_item_idx: Option<usize> = None;

        if global_pages.len() > 1 {
            for (p_idx, page) in global_pages.iter().enumerate() {
                let is_active = in_global_scope
                    && active_bank_index >= page.bank_start
                    && active_bank_index < page.bank_start + page.bank_count.max(1);
                if is_active {
                    active_item_idx = Some(p_idx);
                }
                let has_mod = page
                    .field_ids
                    .iter()
                    .any(|fid| modified_field_ids.iter().any(|m| m == fid));
                let (r, g, b) = page
                    .accent
                    .as_deref()
                    .and_then(parse_hex_rgb)
                    .unwrap_or(DEFAULT_PAGE_PALETTE[p_idx % DEFAULT_PAGE_PALETTE.len()]);
                let led_state = if is_active {
                    PadLedState::Lit
                } else if has_mod {
                    PadLedState::Alert
                } else {
                    PadLedState::Dim
                };
                all_lower_items.push(LowerPadSlot {
                    slot: 1,
                    occupied: true,
                    ui_label: page.label.clone(),
                    lcd_ascii_12: page.lcd.clone(),
                    accent: Rgb::new(r, g, b),
                    roto83: closest_index(r, g, b),
                    led_state,
                    active: is_active,
                    target: LowerPadTarget::DeckPage {
                        page_index: p_idx,
                        bank_start: page.bank_start,
                    },
                });
            }
        } else {
            for (t_idx, tab) in fallback_tabs.iter().enumerate() {
                if tab.active {
                    active_item_idx = Some(t_idx);
                }
                let (r, g, b) = DEFAULT_PAGE_PALETTE[t_idx % DEFAULT_PAGE_PALETTE.len()];
                let lcd = derive_mini_lcd_label(None, &tab.label, &tab.label, None, t_idx + 1);
                let target = match &tab.target {
                    ParallelScopeTabTarget::DeckPage(p_idx) => LowerPadTarget::DeckPage {
                        page_index: *p_idx,
                        bank_start: global_pages.get(*p_idx).map_or(*p_idx, |p| p.bank_start),
                    },
                    ParallelScopeTabTarget::Global => LowerPadTarget::ScopeGlobal,
                    ParallelScopeTabTarget::Theme => LowerPadTarget::ScopeTheme,
                    ParallelScopeTabTarget::AllComponents => LowerPadTarget::AllComponents,
                    ParallelScopeTabTarget::Node(nid) => LowerPadTarget::ComponentNode {
                        node_id: nid.clone(),
                    },
                };
                all_lower_items.push(LowerPadSlot {
                    slot: 1,
                    occupied: true,
                    ui_label: tab.label.clone(),
                    lcd_ascii_12: lcd,
                    accent: Rgb::new(r, g, b),
                    roto83: closest_index(r, g, b),
                    led_state: if tab.active {
                        PadLedState::Lit
                    } else {
                        PadLedState::Dim
                    },
                    active: tab.active,
                    target,
                });
            }
        }

        let total_lower = all_lower_items.len();
        let lower_win_count = window_count(total_lower);
        if self.page_window_index >= lower_win_count {
            self.page_window_index = lower_win_count - 1;
        }
        if self.level == VcmLevel::Pages {
            self.last_followed_item = active_item_idx;
            if total_lower > 0 {
                let was_unseeded = self.focused_cursor.is_none();
                let c = self
                    .focused_cursor
                    .or(active_item_idx)
                    .unwrap_or(0)
                    .min(total_lower - 1);
                if was_unseeded {
                    self.page_window_index = c / BANK_SIZE;
                }
                self.focused_cursor = Some(c);
                active_item_idx = Some(c);
                for (idx, item) in all_lower_items.iter_mut().enumerate() {
                    let is_cur = idx == c;
                    item.active = is_cur;
                    item.led_state = if is_cur {
                        PadLedState::Lit
                    } else if item.led_state == PadLedState::Alert {
                        PadLedState::Alert
                    } else {
                        PadLedState::Dim
                    };
                }
            }
        } else if active_item_idx != self.last_followed_item {
            // Auto-follow into the window containing `active_item_idx` whenever the active page changes!
            self.last_followed_item = active_item_idx;
            if let Some(act) = active_item_idx {
                self.page_window_index = act / BANK_SIZE;
            }
        }

        let lower_targets: Vec<LowerPadTarget> =
            all_lower_items.iter().map(|i| i.target.clone()).collect();
        let win_start = self.page_window_index * BANK_SIZE;
        let page_lower: [LowerPadSlot; BANK_SIZE] = std::array::from_fn(|i| {
            let slot_num = (i + 1) as u8;
            if let Some(mut item) = all_lower_items.get(win_start + i).cloned() {
                item.slot = slot_num;
                item
            } else {
                LowerPadSlot::empty(slot_num)
            }
        });

        // 2b. Build Scene Tree items (`Global | Theme | <surface.tree component nodes>`)
        let mut all_scene_items: Vec<LowerPadSlot> = Vec::with_capacity(scene_tabs.len());
        let mut active_scene_idx: Option<usize> = None;
        for (t_idx, tab) in scene_tabs.iter().enumerate() {
            if tab.active {
                active_scene_idx = Some(t_idx);
            }
            let (r, g, b) = DEFAULT_PAGE_PALETTE[t_idx % DEFAULT_PAGE_PALETTE.len()];
            let lcd = derive_mini_lcd_label(None, &tab.label, &tab.label, None, t_idx + 1);
            let target = match &tab.target {
                ParallelScopeTabTarget::DeckPage(p_idx) => LowerPadTarget::DeckPage {
                    page_index: *p_idx,
                    bank_start: global_pages.get(*p_idx).map_or(*p_idx, |p| p.bank_start),
                },
                ParallelScopeTabTarget::Global => LowerPadTarget::ScopeGlobal,
                ParallelScopeTabTarget::Theme => LowerPadTarget::ScopeTheme,
                ParallelScopeTabTarget::AllComponents => LowerPadTarget::AllComponents,
                ParallelScopeTabTarget::Node(nid) => LowerPadTarget::ComponentNode {
                    node_id: nid.clone(),
                },
            };
            all_scene_items.push(LowerPadSlot {
                slot: 1,
                occupied: true,
                ui_label: tab.label.clone(),
                lcd_ascii_12: lcd,
                accent: Rgb::new(r, g, b),
                roto83: closest_index(r, g, b),
                led_state: if tab.active {
                    PadLedState::Lit
                } else {
                    PadLedState::Dim
                },
                active: tab.active,
                target,
            });
        }
        let total_scene = all_scene_items.len();
        let scene_win_count = window_count(total_scene);
        if self.scene_window_index >= scene_win_count {
            self.scene_window_index = scene_win_count - 1;
        }
        if self.level == VcmLevel::Scene {
            self.last_followed_scene = active_scene_idx;
            if total_scene > 0 {
                let was_unseeded = self.focused_cursor.is_none();
                let c = self
                    .focused_cursor
                    .or(active_scene_idx)
                    .unwrap_or(0)
                    .min(total_scene - 1);
                if was_unseeded {
                    self.scene_window_index = c / BANK_SIZE;
                }
                self.focused_cursor = Some(c);
                active_scene_idx = Some(c);
                for (idx, item) in all_scene_items.iter_mut().enumerate() {
                    let is_cur = idx == c;
                    item.active = is_cur;
                    item.led_state = if is_cur {
                        PadLedState::Lit
                    } else {
                        PadLedState::Dim
                    };
                }
            }
        } else if active_scene_idx != self.last_followed_scene {
            self.last_followed_scene = active_scene_idx;
            if let Some(act) = active_scene_idx {
                self.scene_window_index = act / BANK_SIZE;
            }
        }
        let scene_targets: Vec<LowerPadTarget> =
            all_scene_items.iter().map(|i| i.target.clone()).collect();
        let scene_start = self.scene_window_index * BANK_SIZE;
        let scene_lower: [LowerPadSlot; BANK_SIZE] = std::array::from_fn(|i| {
            let slot_num = (i + 1) as u8;
            if let Some(mut item) = all_scene_items.get(scene_start + i).cloned() {
                item.slot = slot_num;
                item
            } else {
                LowerPadSlot::empty(slot_num)
            }
        });

        // 3. Project physical ROTO 8 MIX columns (and synchronize GUI lower pad strip) for the active `VcmLevel`
        let total_apps = surfaces.len();
        let app_win_count = window_count(total_apps);
        if self.app_window_index >= app_win_count {
            self.app_window_index = app_win_count - 1;
        }
        let mut active_app_idx = active_surface_id
            .and_then(|aid| surfaces.iter().position(|s| s.surface.as_str() == aid));
        if self.level == VcmLevel::Apps {
            self.last_followed_app = active_app_idx;
            if total_apps > 0 {
                let was_unseeded = self.focused_cursor.is_none();
                let c = self
                    .focused_cursor
                    .or(active_app_idx)
                    .unwrap_or(0)
                    .min(total_apps - 1);
                if was_unseeded {
                    self.app_window_index = c / BANK_SIZE;
                }
                self.focused_cursor = Some(c);
                active_app_idx = Some(c);
            }
        } else if active_app_idx != self.last_followed_app {
            self.last_followed_app = active_app_idx;
            if let Some(act) = active_app_idx {
                self.app_window_index = act / BANK_SIZE;
            }
        }
        let app_targets: Vec<LowerPadTarget> = surfaces
            .iter()
            .map(|s| LowerPadTarget::AppSurface {
                surface_id: s.surface.clone(),
            })
            .collect();
        let app_start = self.app_window_index * BANK_SIZE;
        let app_lower: [LowerPadSlot; BANK_SIZE] = std::array::from_fn(|i| {
            let slot_num = (i + 1) as u8;
            let abs_idx = app_start + i;
            if let Some(surf) = surfaces.get(abs_idx) {
                let is_act = active_app_idx == Some(abs_idx);
                let (r, g, b) = DEFAULT_PAGE_PALETTE[abs_idx % DEFAULT_PAGE_PALETTE.len()];
                let lcd = derive_mini_lcd_label(None, &surf.app, &surf.surface, None, abs_idx + 1);
                LowerPadSlot {
                    slot: slot_num,
                    occupied: true,
                    ui_label: surf.app.clone(),
                    lcd_ascii_12: lcd,
                    accent: Rgb::new(r, g, b),
                    roto83: closest_index(r, g, b),
                    led_state: if is_act {
                        PadLedState::Lit
                    } else {
                        PadLedState::Dim
                    },
                    active: is_act,
                    target: LowerPadTarget::AppSurface {
                        surface_id: surf.surface.clone(),
                    },
                }
            } else {
                LowerPadSlot::empty(slot_num)
            }
        });

        let (
            lower,
            lower_win_idx,
            lower_win_total,
            strip_targets,
            active_strip_index,
            hardware_columns,
            hardware_can_prev,
            hardware_can_next,
        ) = match self.level {
            VcmLevel::Controls => {
                let cols = std::array::from_fn(|i| {
                    let u = &upper[i];
                    if u.inspect_slot.occupied {
                        RotoMixColumnSpec {
                            occupied: true,
                            lcd_ascii_12: u.inspect_slot.lcd_label.to_string(),
                            color_index: u.roto83,
                            motor_norm: Some(u.inspect_slot.norm),
                            button_lit: u.inspect_slot.button_active || u.inspect_slot.modified,
                        }
                    } else {
                        RotoMixColumnSpec::empty()
                    }
                });
                let eff_banks = total_banks.max(1);
                (
                    page_lower,
                    self.page_window_index,
                    lower_win_count,
                    lower_targets,
                    active_item_idx,
                    cols,
                    eff_banks > 1 && active_bank_index > 0,
                    eff_banks > 1 && active_bank_index + 1 < eff_banks,
                )
            }
            VcmLevel::Scene => {
                let cols = std::array::from_fn(|i| {
                    let l = &scene_lower[i];
                    if l.occupied {
                        RotoMixColumnSpec {
                            occupied: true,
                            lcd_ascii_12: l.lcd_ascii_12.clone(),
                            color_index: l.roto83,
                            motor_norm: Some(if l.active { 1.0 } else { 0.0 }),
                            button_lit: l.active,
                        }
                    } else {
                        RotoMixColumnSpec::empty()
                    }
                });
                (
                    scene_lower,
                    self.scene_window_index,
                    scene_win_count,
                    scene_targets,
                    active_scene_idx,
                    cols,
                    active_scene_idx.is_some_and(|c| c > 0),
                    active_scene_idx.is_some_and(|c| c + 1 < total_scene),
                )
            }
            VcmLevel::Pages => {
                let cols = std::array::from_fn(|i| {
                    let l = &page_lower[i];
                    if l.occupied {
                        RotoMixColumnSpec {
                            occupied: true,
                            lcd_ascii_12: l.lcd_ascii_12.clone(),
                            color_index: l.roto83,
                            motor_norm: Some(if l.active { 1.0 } else { 0.0 }),
                            button_lit: l.active,
                        }
                    } else {
                        RotoMixColumnSpec::empty()
                    }
                });
                (
                    page_lower,
                    self.page_window_index,
                    lower_win_count,
                    lower_targets,
                    active_item_idx,
                    cols,
                    active_item_idx.is_some_and(|c| c > 0),
                    active_item_idx.is_some_and(|c| c + 1 < total_lower),
                )
            }
            VcmLevel::Apps => {
                let cols = std::array::from_fn(|i| {
                    let l = &app_lower[i];
                    if l.occupied {
                        RotoMixColumnSpec {
                            occupied: true,
                            lcd_ascii_12: l.lcd_ascii_12.clone(),
                            color_index: l.roto83,
                            motor_norm: Some(if l.active { 1.0 } else { 0.0 }),
                            button_lit: l.active,
                        }
                    } else {
                        RotoMixColumnSpec::empty()
                    }
                });
                (
                    app_lower,
                    self.app_window_index,
                    app_win_count,
                    app_targets,
                    active_app_idx,
                    cols,
                    active_app_idx.is_some_and(|c| c > 0),
                    active_app_idx.is_some_and(|c| c + 1 < total_apps),
                )
            }
        };

        RotoSurfaceSnapshot {
            level: self.level,
            strip_focused: self.is_strip_focused(),
            strip_targets,
            active_strip_index,
            upper,
            lower,
            lower_window_index: lower_win_idx,
            lower_window_count: lower_win_total,
            active_page_index: active_item_idx,
            total_pages: total_lower.max(1),
            total_scene_items: total_scene.max(1),
            live_active,
            picking_active,
            theme_active,
            has_review_changes,
            hardware_columns,
            hardware_can_prev,
            hardware_can_next,
        }
    }

    /// Resolve which `/link` surface ID sits at `slot` (`0..8`) in [`VcmLevel::Apps`].
    #[must_use]
    pub fn app_surface_at<'a>(
        &self,
        surfaces: &'a [SurfaceSnapshot],
        slot: usize,
    ) -> Option<&'a str> {
        if slot >= BANK_SIZE {
            return None;
        }
        surfaces
            .get(self.app_window_index * BANK_SIZE + slot)
            .map(|s| s.surface.as_str())
    }
}

#[inline]
const fn window_count(total_items: usize) -> usize {
    if total_items == 0 {
        1
    } else {
        total_items.div_ceil(BANK_SIZE)
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// Melbourne Instruments ROTO-CONTROL DAW/MIX (`02 0A 07`) Pure Protocol Engine
// ──────────────────────────────────────────────────────────────────────────────

/// `DAW_START` handshake initiator (`F0 00 22 03 02 0A 01 F7`).
pub const ROTO_SYSEX_DAW_START: [u8; 8] = [0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x01, 0xF7];
/// Keepalive `ping` reply to `02 0A 02` (`F0 00 22 03 02 0A 03 02 F7`).
pub const ROTO_SYSEX_PING: [u8; 9] = [0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x03, 0x02, 0xF7];
/// Companion `METER_THRESHOLD` reply to `02 0A 02` (`F0 00 22 03 02 0C 0B 2F 73 F7`).
pub const ROTO_SYSEX_METER_THRESHOLD: [u8; 10] =
    [0xF0, 0x00, 0x22, 0x03, 0x02, 0x0C, 0x0B, 0x2F, 0x73, 0xF7];
/// Fixed ack to `02 0A 0C` inquiry (`F0 00 22 03 02 0A 0D F7`).
pub const ROTO_SYSEX_QUERY_ACK: [u8; 8] = [0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x0D, 0xF7];
/// Fixed 8-byte idle reply to `02 0A 0A` TRANSPORT status inquiry (`F0 00 22 03 02 0A 0B 00×8 F7`);
/// prevents FW 3.3.0 from stalling while waiting for a transport status response.
pub const ROTO_SYSEX_TRANSPORT_IDLE: [u8; 16] = [
    0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x0B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF7,
];
/// Safety timeout (`1.5s`) after `DAW_START` so an already-in-MIX-mode ROTO handed over via LNX
/// starts receiving `02 0A 07` projections even if it does not emit a fresh `02 0C 01` notice.
pub const ROTO_HANDSHAKE_SILENT_FALLBACK: Duration = Duration::from_millis(1500);

/// Encode a 12-char printable ASCII string into ROTO's 13-byte null-terminated `name13` field.
#[must_use]
pub fn encode_roto_name13(label: &str) -> [u8; 13] {
    let mut out = [0u8; 13];
    for (idx, b) in label
        .bytes()
        .filter(|b| (0x20..=0x7E).contains(b))
        .take(12)
        .enumerate()
    {
        out[idx] = b & 0x7F;
    }
    out[12] = 0x00;
    out
}

/// Encode a framed 8-track MIX display batch (`02 0A 04` → `02 0A 05` → `02 0A 07 × 8` → `02 0A 08`).
#[must_use]
pub fn encode_roto_mix_track_batch(cols: &[RotoMixColumnSpec; BANK_SIZE]) -> Vec<Vec<u8>> {
    encode_roto_mix_track_batch_windowed(cols, false, false)
}

/// Encode a framed 8-track MIX display batch with virtual 8-track padding before/after the active
/// window when `can_prev` / `can_next` are true.
///
/// Physical ROTO-CONTROL FW 3.3.0 silences its `◀ / ▶` buttons on the MIX (`0C 01`) face when
/// `NUM_TRACKS == 8`. Declaring 8 virtual tracks before/after (`first_track = can_prev ? 8 : 0`,
/// `num_tracks = first_track + 8 + (can_next ? 8 : 0)`) enables physical `◀ / ▶` (`02 0A 06`)
/// right on the MIX face while keeping knob/button CCs pinned to physical columns `0..8`.
#[must_use]
pub fn encode_roto_mix_track_batch_windowed(
    cols: &[RotoMixColumnSpec; BANK_SIZE],
    can_prev: bool,
    can_next: bool,
) -> Vec<Vec<u8>> {
    let first_track: u8 = if can_prev { BANK_SIZE as u8 } else { 0 };
    let num_tracks: u8 =
        first_track + (BANK_SIZE as u8) + if can_next { BANK_SIZE as u8 } else { 0 };
    let mut batch = Vec::with_capacity(BANK_SIZE + 3);
    // 04: virtual track count
    batch.push(vec![
        0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x04, 0x00, num_tracks, 0xF7,
    ]);
    // 05: virtual first track offset
    batch.push(vec![
        0xF0,
        0x00,
        0x22,
        0x03,
        0x02,
        0x0A,
        0x05,
        0x00,
        first_track,
        0xF7,
    ]);
    // 07 × 8: `02 0A 07 <hi> <lo> <name13> <colorIdx> <isGroup> F7`
    for (idx, col) in cols.iter().enumerate() {
        let mut msg = Vec::with_capacity(25);
        msg.extend_from_slice(&[
            0xF0,
            0x00,
            0x22,
            0x03,
            0x02,
            0x0A,
            0x07,
            0x00,
            first_track + (idx as u8),
        ]);
        let name13 = if col.occupied {
            encode_roto_name13(&col.lcd_ascii_12)
        } else {
            [0u8; 13]
        };
        msg.extend_from_slice(&name13);
        let color_idx = if col.occupied {
            col.color_index.min(82)
        } else {
            ROTO_COLOR_OFF_INDEX
        };
        msg.push(color_idx & 0x7F);
        msg.push(0x00); // isGroup = false
        msg.push(0xF7);
        batch.push(msg);
    }
    // 08: commit display
    batch.push(vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x08, 0xF7]);
    batch
}

/// High-level semantic input decoded from ROTO-CONTROL in DAW/MIX mode (`0xBF` + Melbourne SysEx).
#[derive(Debug, Clone, PartialEq)]
pub enum RotoMixInputEvent {
    /// Device sent `hello` (`02 0A 02`) or `02 0A 0C`; projector already queued immediate SysEx replies.
    ProtocolHandshake,
    /// Device entered or re-entered DAW/MIX mode (`02 0A 0E` / `02 0C 01` / `02 0C 02`); full resync armed.
    ModeReady,
    /// Device reported a non-MIX hardware face (`02 0A 0A` Transport or `02 0B 01` Plugin).
    FaceChanged(RotoHardwareFace),
    /// Simultaneous `◀ + ▶` press (`02 0C 05`) — cycle VCM hierarchy (`Controls → Scene → Pages → Controls`) on MIX face.
    CycleLevel,
    /// 14-bit motorized knob turn (`slot` `0..8`, normalized `0.0..=1.0`).
    KnobTurn { slot: usize, norm: f64 },
    /// Capacitive knob touch (`slot` `0..8`, `pressed`).
    KnobTouch { slot: usize, pressed: bool },
    /// Main RGB track button press/release (`slot` `0..8`, `pressed`).
    TrackButton { slot: usize, pressed: bool },
    /// Transport button press (`index` `0..8`, `CC 28..=35`, rising edge).
    TransportPress { index: usize },
    /// Left / Right bank or page arrow press (`delta` = `-1` for `CC 36`, `+1` for `CC 37`).
    StepArrow { delta: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TrackHeaderCache {
    occupied: bool,
    name13: [u8; 13],
    color_index: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BatchCacheKey {
    headers: [TrackHeaderCache; BANK_SIZE],
    can_prev: bool,
    can_next: bool,
}

/// Stateful, 0-Flash-wear differential projector & handshake/keepalive state machine for ROTO DAW/MIX mode.
#[derive(Debug, Clone)]
pub struct RotoMixProjector {
    handshake_sent: bool,
    handshake_sent_at: Option<Instant>,
    initialized: bool,
    hardware_face: RotoHardwareFace,
    last_batch: Option<BatchCacheKey>,
    last_first_track: u8,
    last_motor14: [Option<u16>; BANK_SIZE],
    rx_msb: [Option<u8>; BANK_SIZE],
    touch_down: [bool; BANK_SIZE],
    hold_until: [Option<Instant>; BANK_SIZE],
    last_track_leds: [Option<bool>; BANK_SIZE],
    last_transport_leds: [Option<bool>; BANK_SIZE],
    last_arrow_leds: [Option<bool>; 2],
}

impl Default for RotoMixProjector {
    fn default() -> Self {
        Self::new()
    }
}

impl RotoMixProjector {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            handshake_sent: false,
            handshake_sent_at: None,
            initialized: false,
            hardware_face: RotoHardwareFace::Waiting,
            last_batch: None,
            last_first_track: 0,
            last_motor14: [None; BANK_SIZE],
            rx_msb: [None; BANK_SIZE],
            touch_down: [false; BANK_SIZE],
            hold_until: [None; BANK_SIZE],
            last_track_leds: [None; BANK_SIZE],
            last_transport_leds: [None; BANK_SIZE],
            last_arrow_leds: [None; 2],
        }
    }

    #[must_use]
    pub const fn is_initialized(&self) -> bool {
        self.initialized
    }

    #[must_use]
    pub const fn hardware_face(&self) -> RotoHardwareFace {
        self.hardware_face
    }

    /// Forget cached display/motor/LED state (e.g. when virtual MIDI output ports reconnect or MIX mode re-enters).
    pub fn invalidate_projection_cache(&mut self) {
        self.last_batch = None;
        self.last_motor14 = [None; BANK_SIZE];
        self.last_track_leds = [None; BANK_SIZE];
        self.last_transport_leds = [None; BANK_SIZE];
        self.last_arrow_leds = [None; 2];
    }

    /// Safety valve matching Ladyland's `assumeReady()`: marks MIX projection ready and invalidates caches.
    pub fn assume_ready(&mut self) {
        self.initialized = true;
        self.invalidate_projection_cache();
    }

    pub fn reset_connection(&mut self) {
        self.handshake_sent = false;
        self.handshake_sent_at = None;
        self.initialized = false;
        self.hardware_face = RotoHardwareFace::Waiting;
        self.last_first_track = 0;
        self.touch_down = [false; BANK_SIZE];
        self.rx_msb = [None; BANK_SIZE];
        self.hold_until = [None; BANK_SIZE];
        self.invalidate_projection_cache();
    }

    /// Ensure `DAW_START (02 0A 01)` has been queued once on lease/port open.
    pub fn pending_handshake_start(&mut self) -> Option<Vec<u8>> {
        self.pending_handshake_start_at(Instant::now())
    }

    pub fn pending_handshake_start_at(&mut self, now: Instant) -> Option<Vec<u8>> {
        if !self.handshake_sent {
            self.handshake_sent = true;
            self.handshake_sent_at = Some(now);
            Some(ROTO_SYSEX_DAW_START.to_vec())
        } else {
            None
        }
    }

    /// Process an inbound [`MidiMsg`] from ROTO-CONTROL, returning `(immediate_outbound_replies, optional_semantic_event)`.
    pub fn handle_inbound(
        &mut self,
        msg: &MidiMsg,
        now: Instant,
    ) -> (Vec<Vec<u8>>, Option<RotoMixInputEvent>) {
        match msg {
            MidiMsg::SysEx { bytes } => {
                // Melbourne Instruments frame: `F0 00 22 03 02 <type> <id> ... F7`
                if bytes.len() >= 8
                    && bytes[0] == 0xF0
                    && bytes[1..5] == [0x00, 0x22, 0x03, 0x02]
                    && bytes.last() == Some(&0xF7)
                {
                    let cmd_type = bytes[5];
                    let cmd_id = bytes[6];
                    match (cmd_type, cmd_id) {
                        // `02 0A 02`: ~1s keepalive hello -> MUST reply with PING + METER_THRESHOLD.
                        // If ROTO was already in MIX mode before LNX handed the lease over and 1.5s elapsed
                        // since `DAW_START` without a fresh `02 0C 01`, promote to `ModeReady` automatically.
                        (0x0A, 0x02) => {
                            let replies = vec![
                                ROTO_SYSEX_PING.to_vec(),
                                ROTO_SYSEX_METER_THRESHOLD.to_vec(),
                            ];
                            if !self.initialized
                                && self.handshake_sent_at.is_some_and(|t| {
                                    now.saturating_duration_since(t)
                                        >= ROTO_HANDSHAKE_SILENT_FALLBACK
                                })
                            {
                                if self.hardware_face == RotoHardwareFace::Waiting {
                                    self.hardware_face = RotoHardwareFace::MixAll;
                                }
                                self.assume_ready();
                                return (replies, Some(RotoMixInputEvent::ModeReady));
                            }
                            return (replies, Some(RotoMixInputEvent::ProtocolHandshake));
                        }
                        // `02 0A 0C`: device query -> reply `02 0A 0D`
                        (0x0A, 0x0C) => {
                            return (
                                vec![ROTO_SYSEX_QUERY_ACK.to_vec()],
                                Some(RotoMixInputEvent::ProtocolHandshake),
                            );
                        }
                        // `02 0A 0A`: TRANSPORT status inquiry -> MUST reply 8-byte idle `02 0A 0B` so FW doesn't stall
                        (0x0A, 0x0A) => {
                            self.hardware_face = RotoHardwareFace::Transport;
                            return (
                                vec![ROTO_SYSEX_TRANSPORT_IDLE.to_vec()],
                                Some(RotoMixInputEvent::FaceChanged(RotoHardwareFace::Transport)),
                            );
                        }
                        // `02 0A 0E`: FW version ack
                        (0x0A, 0x0E) => {
                            self.assume_ready();
                            return (Vec::new(), Some(RotoMixInputEvent::ModeReady));
                        }
                        // `02 0C 01`: normal MIX face ready
                        (0x0C, 0x01) => {
                            self.hardware_face = RotoHardwareFace::MixAll;
                            self.assume_ready();
                            return (Vec::new(), Some(RotoMixInputEvent::ModeReady));
                        }
                        // `02 0C 02`: FUNC Track Focus face (`VOLUME / PAN` hides VCM labels)
                        (0x0C, 0x02) => {
                            self.hardware_face = RotoHardwareFace::MixTrackFocus;
                            self.assume_ready();
                            return (Vec::new(), Some(RotoMixInputEvent::ModeReady));
                        }
                        // `02 0B 01`: PLUGIN face
                        (0x0B, 0x01) => {
                            self.hardware_face = RotoHardwareFace::Plugin;
                            return (
                                Vec::new(),
                                Some(RotoMixInputEvent::FaceChanged(RotoHardwareFace::Plugin)),
                            );
                        }
                        // `02 0A 06`: `SET_FIRST_TRACK` emitted by physical `◀ / ▶` on MIX (`0C 01`) face
                        (0x0A, 0x06) if bytes.len() >= 10 => {
                            let requested =
                                (((bytes[7] & 0x7F) as usize) << 7) | ((bytes[8] & 0x7F) as usize);
                            let previous = self.last_first_track as usize;
                            self.hardware_face = RotoHardwareFace::MixAll;
                            self.assume_ready();
                            self.last_first_track = requested.min(u8::MAX as usize) as u8;
                            if requested == previous {
                                return (Vec::new(), Some(RotoMixInputEvent::ModeReady));
                            }
                            let delta = if requested > previous { 1 } else { -1 };
                            return (Vec::new(), Some(RotoMixInputEvent::StepArrow { delta }));
                        }
                        // `02 0A 14 / 15`: direct step left / right SysEx
                        (0x0A, 0x14) => {
                            return (Vec::new(), Some(RotoMixInputEvent::StepArrow { delta: -1 }));
                        }
                        (0x0A, 0x15) => {
                            return (Vec::new(), Some(RotoMixInputEvent::StepArrow { delta: 1 }));
                        }
                        // `02 0C 05`: `◀ + ▶` simultaneous press -> cycle VCM hierarchy (`Controls → Scene → Pages → Controls`)
                        (0x0C, 0x05) => {
                            self.hardware_face = RotoHardwareFace::MixAll;
                            self.assume_ready();
                            return (Vec::new(), Some(RotoMixInputEvent::CycleLevel));
                        }
                        _ => {}
                    }
                }
                (Vec::new(), None)
            }
            MidiMsg::Cc { channel, cc, value } if *channel == ROTO_DAW_MIDI_CHANNEL => {
                let c = *cc;
                let v = value & 0x7F;
                if (ROTO_DAW_KNOB_MSB_CC_BASE..ROTO_DAW_KNOB_MSB_CC_BASE + 8).contains(&c) {
                    let slot = (c - ROTO_DAW_KNOB_MSB_CC_BASE) as usize;
                    self.initialized = true;
                    self.rx_msb[slot] = Some(v);
                    self.hold_until[slot] = Some(now + ROTO_HOLD_DURATION);
                    return (Vec::new(), None);
                }
                if (ROTO_DAW_KNOB_LSB_CC_BASE..ROTO_DAW_KNOB_LSB_CC_BASE + 8).contains(&c) {
                    let slot = (c - ROTO_DAW_KNOB_LSB_CC_BASE) as usize;
                    self.initialized = true;
                    self.hold_until[slot] = Some(now + ROTO_HOLD_DURATION);
                    if let Some(msb) = self.rx_msb[slot] {
                        let val14 = (u16::from(msb) << 7) | u16::from(v);
                        self.last_motor14[slot] = Some(val14);
                        let norm = (f64::from(val14) / 16383.0).clamp(0.0, 1.0);
                        return (Vec::new(), Some(RotoMixInputEvent::KnobTurn { slot, norm }));
                    }
                    return (Vec::new(), None);
                }
                if (ROTO_DAW_TOUCH_CC_BASE..ROTO_DAW_TOUCH_CC_BASE + 8).contains(&c) {
                    let slot = (c - ROTO_DAW_TOUCH_CC_BASE) as usize;
                    let pressed = v >= 64;
                    self.touch_down[slot] = pressed;
                    if !pressed {
                        self.hold_until[slot] = Some(now + ROTO_HOLD_DURATION);
                    }
                    return (
                        Vec::new(),
                        Some(RotoMixInputEvent::KnobTouch { slot, pressed }),
                    );
                }
                if (ROTO_DAW_BUTTON_CC_BASE..ROTO_DAW_BUTTON_CC_BASE + 8).contains(&c) {
                    let slot = (c - ROTO_DAW_BUTTON_CC_BASE) as usize;
                    self.initialized = true;
                    return (
                        Vec::new(),
                        Some(RotoMixInputEvent::TrackButton {
                            slot,
                            pressed: v >= 64,
                        }),
                    );
                }
                if (ROTO_DAW_TRANSPORT_CC_BASE..ROTO_DAW_TRANSPORT_CC_BASE + 8).contains(&c) {
                    if v >= 64 {
                        let index = (c - ROTO_DAW_TRANSPORT_CC_BASE) as usize;
                        self.initialized = true;
                        return (
                            Vec::new(),
                            Some(RotoMixInputEvent::TransportPress { index }),
                        );
                    }
                    return (Vec::new(), None);
                }
                if c == ROTO_DAW_LEFT_ARROW_CC && v >= 64 {
                    self.initialized = true;
                    return (Vec::new(), Some(RotoMixInputEvent::StepArrow { delta: -1 }));
                }
                if c == ROTO_DAW_RIGHT_ARROW_CC && v >= 64 {
                    self.initialized = true;
                    return (Vec::new(), Some(RotoMixInputEvent::StepArrow { delta: 1 }));
                }
                (Vec::new(), None)
            }
            _ => (Vec::new(), None),
        }
    }

    /// Compute differential SysEx (`04→05→07×8→08`) + Ch16 14-bit motor CC + button LED messages
    /// needed to bring physical ROTO-CONTROL in sync with `snap`.
    pub fn pending_projection(&mut self, snap: &RotoSurfaceSnapshot, now: Instant) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        if let Some(start) = self.pending_handshake_start_at(now) {
            out.push(start);
        }
        if !self.initialized {
            if self
                .handshake_sent_at
                .is_some_and(|t| now.saturating_duration_since(t) >= ROTO_HANDSHAKE_SILENT_FALLBACK)
            {
                if self.hardware_face == RotoHardwareFace::Waiting {
                    self.hardware_face = RotoHardwareFace::MixAll;
                }
                self.assume_ready();
            } else {
                return out;
            }
        }

        // 1. Differential 8-column MIX OLED + color + virtual-track-window batch (`02 0A 04/05/07/08`)
        let desired_headers: [TrackHeaderCache; BANK_SIZE] = std::array::from_fn(|i| {
            let col = &snap.hardware_columns[i];
            if col.occupied {
                TrackHeaderCache {
                    occupied: true,
                    name13: encode_roto_name13(&col.lcd_ascii_12),
                    color_index: col.color_index.min(82),
                }
            } else {
                TrackHeaderCache {
                    occupied: false,
                    name13: [0u8; 13],
                    color_index: ROTO_COLOR_OFF_INDEX,
                }
            }
        });
        let batch_key = BatchCacheKey {
            headers: desired_headers,
            can_prev: snap.hardware_can_prev,
            can_next: snap.hardware_can_next,
        };
        if self.last_batch.as_ref() != Some(&batch_key) {
            out.extend(encode_roto_mix_track_batch_windowed(
                &snap.hardware_columns,
                snap.hardware_can_prev,
                snap.hardware_can_next,
            ));
            self.last_batch = Some(batch_key);
            self.last_first_track = if snap.hardware_can_prev {
                BANK_SIZE as u8
            } else {
                0
            };
            // Force motor & button LED refresh whenever column assignments change!
            self.last_motor14 = [None; BANK_SIZE];
            self.last_track_leds = [None; BANK_SIZE];
        }

        // 2. Differential Ch16 14-bit motorized knob targets (`BF <12+i> <hi>`, `BF <44+i> <lo>`)
        for (i, col) in snap.hardware_columns.iter().enumerate() {
            if self.touch_down[i] || self.hold_until[i].is_some_and(|until| until > now) {
                continue;
            }
            let norm = col.motor_norm.unwrap_or(0.0).clamp(0.0, 1.0);
            let val14 = (norm * 16383.0).round() as u16;
            if self.last_motor14[i] != Some(val14) {
                self.last_motor14[i] = Some(val14);
                let hi = ((val14 >> 7) & 0x7F) as u8;
                let lo = (val14 & 0x7F) as u8;
                out.push(vec![0xBF, ROTO_DAW_KNOB_MSB_CC_BASE + (i as u8), hi]);
                out.push(vec![0xBF, ROTO_DAW_KNOB_LSB_CC_BASE + (i as u8), lo]);
            }
        }

        // 3. Differential Ch16 main 8 button LEDs (`BF <20+i> <0|127>`)
        for (i, col) in snap.hardware_columns.iter().enumerate() {
            let lit = col.occupied && col.button_lit;
            if self.last_track_leds[i] != Some(lit) {
                self.last_track_leds[i] = Some(lit);
                out.push(vec![
                    0xBF,
                    ROTO_DAW_BUTTON_CC_BASE + (i as u8),
                    if lit { 0x7F } else { 0x00 },
                ]);
            }
        }

        // 4. Differential Ch16 transport LEDs (`CC 28..=35`: `[PAGES, SCENE, PICK, LIVE, THEME, RESET, APPS, SEND]`)
        let desired_transport: [bool; BANK_SIZE] = [
            snap.level == VcmLevel::Pages,
            snap.level == VcmLevel::Scene,
            snap.picking_active,
            snap.live_active,
            snap.theme_active,
            false,
            snap.level == VcmLevel::Apps,
            snap.has_review_changes,
        ];
        for (i, &lit) in desired_transport.iter().enumerate() {
            if self.last_transport_leds[i] != Some(lit) {
                self.last_transport_leds[i] = Some(lit);
                out.push(vec![
                    0xBF,
                    ROTO_DAW_TRANSPORT_CC_BASE + (i as u8),
                    if lit { 0x7F } else { 0x00 },
                ]);
            }
        }

        // 5. Differential Ch16 `< / >` arrow LEDs (`CC 36 / 37`)
        let desired_arrows = [snap.hardware_can_prev, snap.hardware_can_next];
        for (i, &lit) in desired_arrows.iter().enumerate() {
            if self.last_arrow_leds[i] != Some(lit) {
                self.last_arrow_leds[i] = Some(lit);
                let cc = if i == 0 {
                    ROTO_DAW_LEFT_ARROW_CC
                } else {
                    ROTO_DAW_RIGHT_ARROW_CC
                };
                out.push(vec![0xBF, cc, if lit { 0x7F } else { 0x00 }]);
            }
        }

        out
    }

    /// Build clean LED-off teardown messages on lease release / shutdown.
    #[must_use]
    pub fn release_led_off_batch() -> Vec<Vec<u8>> {
        let mut out = Vec::with_capacity(18);
        for cc in ROTO_DAW_BUTTON_CC_BASE..=ROTO_DAW_RIGHT_ARROW_CC {
            out.push(vec![0xBF, cc, 0x00]);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_gesture_tracker_recognizes_instant_tap_double_tap_and_hold() {
        let mut tracker = PadGestureTracker::default();
        let t0 = Instant::now();

        // 1. Short tap (< 300ms) emits Tap immediately on release
        assert_eq!(tracker.on_button(2, true, t0), None);
        assert!(
            tracker
                .poll_holds(t0 + Duration::from_millis(90))
                .is_empty()
        );
        assert_eq!(
            tracker.on_button(2, false, t0 + Duration::from_millis(90)),
            Some(PadGesture::Tap)
        );

        // 2. Second short tap within 260ms emits DoubleTap
        assert_eq!(
            tracker.on_button(2, true, t0 + Duration::from_millis(180)),
            None
        );
        assert_eq!(
            tracker.on_button(2, false, t0 + Duration::from_millis(240)),
            Some(PadGesture::DoubleTap)
        );

        // 3. Long press (>= 300ms) emits Hold via `poll_holds` and suppresses Tap on release
        let t1 = t0 + Duration::from_secs(1);
        assert_eq!(tracker.on_button(4, true, t1), None);
        assert_eq!(
            tracker.next_hold_deadline(),
            Some(t1 + DEFAULT_PAD_HOLD_DURATION)
        );
        assert_eq!(
            tracker.poll_holds(t1 + Duration::from_millis(305)),
            vec![(4, PadGesture::Hold)]
        );
        assert_eq!(
            tracker.on_button(4, false, t1 + Duration::from_millis(450)),
            None
        );
    }

    #[test]
    fn virtual_control_machine_supports_32_plus_pages_windowing_and_3_levels() {
        let mut vcm = VirtualControlMachine::default();
        let pages: Vec<ProjectedDeckPage> = (0..11)
            .map(|i| ProjectedDeckPage {
                id: format!("p{}", i + 1),
                label: if i == 4 {
                    "Lane".into()
                } else {
                    format!("Page {}", i + 1)
                },
                lcd: if i == 4 {
                    "LANE".into()
                } else {
                    format!("PAGE {}", i + 1)
                },
                accent: (i == 4).then(|| "#5AB2FF".into()),
                bank_start: i,
                bank_count: 1,
                field_ids: vec![format!("f{i}")],
            })
            .collect();

        let upper_slots: [InspectSlotSpec; BANK_SIZE] = std::array::from_fn(|i| {
            InspectSlotSpec::occupied((i + 1) as u8, "LANE GAP", "12px", 0.5)
        });
        let surfaces = vec![
            SurfaceSnapshot::new("vp-app#0".into(), "Vantage Point".into()),
            SurfaceSnapshot::new("site#1".into(), "Creo Site".into()),
        ];

        // Page 5 (`Lane`, index 4) fits in window 0 (`0..8`)
        let snap_lane = vcm.project_snapshot(
            &surfaces,
            Some("vp-app#0"),
            &upper_slots,
            &pages,
            &[],
            4,
            &["f0".into()],
            true,
            false,
            false,
            true,
        );
        assert_eq!(snap_lane.lower_window_index, 0);
        assert_eq!(snap_lane.lower_window_count, 2);
        assert_eq!(snap_lane.active_page_index, Some(4));
        assert_eq!(snap_lane.lower[4].ui_label, "Lane");
        assert_eq!(snap_lane.lower[4].lcd_ascii_12, "LANE");
        assert!(snap_lane.lower[4].active);
        assert_eq!(snap_lane.lower[4].led_state, PadLedState::Lit);
        // Modified inactive page 0 gets `PadLedState::Alert`
        assert_eq!(snap_lane.lower[0].led_state, PadLedState::Alert);

        // Jumping to page 10 (index 9) auto-follows `lower_window_index` to window 1 (`8..16`)!
        let snap_p10 = vcm.project_snapshot(
            &surfaces,
            Some("vp-app#0"),
            &upper_slots,
            &pages,
            &[],
            9,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(snap_p10.lower_window_index, 1);
        assert_eq!(snap_p10.lower[1].lcd_ascii_12, "PAGE 10");
        assert!(snap_p10.lower[1].active);
        assert!(!snap_p10.lower[3].occupied);

        // Switching to `VcmLevel::Pages` projects the 8-tab page directory onto ROTO MIX columns,
        // and `VcmLevel::Apps` projects connected `/link` apps!
        vcm.set_level(VcmLevel::Pages);
        let snap_pages_lvl = vcm.project_snapshot(
            &surfaces,
            Some("vp-app#0"),
            &upper_slots,
            &pages,
            &[],
            9,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(snap_pages_lvl.hardware_columns[1].lcd_ascii_12, "PAGE 10");
        assert!(snap_pages_lvl.hardware_columns[1].button_lit);
        assert_eq!(
            snap_pages_lvl.hardware_columns[3].color_index,
            ROTO_COLOR_OFF_INDEX
        );

        vcm.set_level(VcmLevel::Apps);
        let snap_apps_lvl = vcm.project_snapshot(
            &surfaces,
            Some("vp-app#0"),
            &upper_slots,
            &pages,
            &[],
            9,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(
            snap_apps_lvl.hardware_columns[0].lcd_ascii_12,
            "Vantage Poin"
        );
        assert!(snap_apps_lvl.hardware_columns[0].button_lit);
        assert_eq!(snap_apps_lvl.hardware_columns[1].lcd_ascii_12, "Creo Site");
        assert!(!snap_apps_lvl.hardware_columns[1].button_lit);
    }

    #[test]
    fn roto_mix_projector_handles_handshake_keepalive_differential_sysex_and_touch_holdback() {
        let mut proj = RotoMixProjector::new();
        let t0 = Instant::now();

        let mut vcm = VirtualControlMachine::default();
        let pages = vec![
            ProjectedDeckPage {
                id: "layout".into(),
                label: "Layout".into(),
                lcd: "LAYOUT".into(),
                accent: Some("#44C2B5".into()),
                bank_start: 0,
                bank_count: 1,
                field_ids: vec![],
            },
            ProjectedDeckPage {
                id: "lane".into(),
                label: "Lane".into(),
                lcd: "LANE".into(),
                accent: Some("#5AB2FF".into()),
                bank_start: 1,
                bank_count: 1,
                field_ids: vec![],
            },
        ];
        let mut slots: [InspectSlotSpec; BANK_SIZE] =
            std::array::from_fn(|i| InspectSlotSpec::empty((i + 1) as u8));
        slots[0] = InspectSlotSpec::occupied(1, "SIDEBAR W", "240px", 0.5);
        let snap = vcm.project_snapshot(
            &[],
            None,
            &slots,
            &pages,
            &[],
            0,
            &[],
            true,
            false,
            false,
            false,
        );

        // 1. Before MIX mode is ready, only `DAW_START (02 0A 01)` is sent once
        let first = proj.pending_projection(&snap, t0);
        assert_eq!(first, vec![ROTO_SYSEX_DAW_START.to_vec()]);
        assert!(proj.pending_projection(&snap, t0).is_empty());

        // 2. Keepalive `hello (02 0A 02)` replies with `PING + METER_THRESHOLD`
        let (replies, ev) = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x02, 0xF7],
            },
            t0,
        );
        assert_eq!(
            replies,
            vec![
                ROTO_SYSEX_PING.to_vec(),
                ROTO_SYSEX_METER_THRESHOLD.to_vec()
            ]
        );
        assert_eq!(ev, Some(RotoMixInputEvent::ProtocolHandshake));

        // 3. `02 0C 01` marks MIX mode ready -> next projection sends `04 -> 05 -> 07×8 -> 08` + motors + LEDs
        let (_, ready_ev) = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0C, 0x01, 0x00, 0xF7],
            },
            t0,
        );
        assert_eq!(ready_ev, Some(RotoMixInputEvent::ModeReady));
        let burst = proj.pending_projection(&snap, t0);
        // Must contain `02 0A 04`, `02 0A 05`, 8 × `02 0A 07`, `02 0A 08`
        assert_eq!(
            burst
                .iter()
                .filter(|m| m.starts_with(&[0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x07]))
                .count(),
            8
        );
        // Steady-state re-projection sends 0 bytes!
        assert!(proj.pending_projection(&snap, t0).is_empty());

        // 4. Value-only change sends ONLY 6 bytes of Ch16 14-bit CC (zero SysEx!) unless touched!
        slots[0].norm = 1.0;
        let snap_moved = vcm.project_snapshot(
            &[],
            None,
            &slots,
            &pages,
            &[],
            0,
            &[],
            true,
            false,
            false,
            false,
        );
        // Touch knob 0 (`CC 52 = 127`) -> motor drive suppressed while finger is on knob!
        let (_, touch_ev) = proj.handle_inbound(
            &MidiMsg::Cc {
                channel: 16,
                cc: 52,
                value: 127,
            },
            t0,
        );
        assert_eq!(
            touch_ev,
            Some(RotoMixInputEvent::KnobTouch {
                slot: 0,
                pressed: true
            })
        );
        assert!(proj.pending_projection(&snap_moved, t0).is_empty());

        // Release touch (`CC 52 = 0`) and advance past 300ms holdback -> 2 CC messages (MSB+LSB) sent, 0 SysEx!
        let _ = proj.handle_inbound(
            &MidiMsg::Cc {
                channel: 16,
                cc: 52,
                value: 0,
            },
            t0,
        );
        let motor_only = proj.pending_projection(&snap_moved, t0 + Duration::from_millis(350));
        assert_eq!(motor_only, vec![vec![0xBF, 12, 0x7F], vec![0xBF, 44, 0x7F]]);
    }

    #[test]
    fn ladyland_fw330_parity_cycle_level_virtual_track_window_transport_idle_and_press_only_buttons()
     {
        // 1. FW 3.3.0 press-only MIX buttons (`7F` without `00` release) fire immediate Tap & 260ms DoubleTap
        let mut tracker = PadGestureTracker::default();
        let t0 = Instant::now();
        assert_eq!(
            tracker.on_hardware_button(0, true, t0),
            Some(PadGesture::Tap)
        );
        assert_eq!(
            tracker.on_hardware_button(0, false, t0 + Duration::from_millis(40)),
            None
        );
        assert_eq!(
            tracker.on_hardware_button(0, true, t0 + Duration::from_millis(180)),
            Some(PadGesture::DoubleTap)
        );
        assert_eq!(
            tracker.on_hardware_button(0, true, t0 + Duration::from_millis(300)),
            Some(PadGesture::Tap)
        );

        // 2. `cycle_level` (`◀ + ▶` `02 0C 05`) visits Scene Tree -> Pages -> Apps -> Controls and resets gestures
        let mut vcm = VirtualControlMachine::default();
        assert_eq!(vcm.level(), VcmLevel::Controls);
        assert_eq!(vcm.cycle_level(true, 2), VcmLevel::Scene);
        assert_eq!(vcm.cycle_level(true, 2), VcmLevel::Pages);
        assert_eq!(vcm.cycle_level(true, 2), VcmLevel::Apps);
        assert_eq!(vcm.cycle_level(true, 2), VcmLevel::Controls);
        // Single app + no multi-page Deck toggles cleanly `Controls ⇄ Scene`
        assert_eq!(vcm.cycle_level(false, 1), VcmLevel::Scene);
        assert_eq!(vcm.cycle_level(false, 1), VcmLevel::Controls);

        // 3. `02 0A 0A` replies with 8-byte `02 0A 0B` idle frame, `02 0C 05` emits `CycleLevel`,
        //    and virtual track window (`can_prev=true, can_next=true`) encodes `numTracks=24, firstTrack=8`
        //    so `02 0A 06 (SET_FIRST_TRACK)` decodes `StepArrow(±1)`.
        let mut proj = RotoMixProjector::new();
        let (transport_reply, face_ev) = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x0A, 0xF7],
            },
            t0,
        );
        assert_eq!(transport_reply, vec![ROTO_SYSEX_TRANSPORT_IDLE.to_vec()]);
        assert_eq!(
            face_ev,
            Some(RotoMixInputEvent::FaceChanged(RotoHardwareFace::Transport))
        );
        assert!(proj.hardware_face().hides_vcm_projection());

        let (_, cycle_ev) = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0C, 0x05, 0xF7],
            },
            t0,
        );
        assert_eq!(cycle_ev, Some(RotoMixInputEvent::CycleLevel));
        assert_eq!(proj.hardware_face(), RotoHardwareFace::MixAll);
        assert!(!proj.hardware_face().hides_vcm_projection());

        let mut snap = RotoSurfaceSnapshot::empty();
        snap.hardware_can_prev = true;
        snap.hardware_can_next = true;
        snap.hardware_columns[0] = RotoMixColumnSpec {
            occupied: true,
            lcd_ascii_12: "GLOBAL".into(),
            color_index: 12,
            motor_norm: Some(1.0),
            button_lit: true,
        };
        let batch = proj.pending_projection(&snap, t0);
        // `02 0A 04 00 18 F7` (`numTracks = 24`) and `02 0A 05 00 08 F7` (`firstTrack = 8`)
        assert!(batch.contains(&vec![
            0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x04, 0x00, 24, 0xF7
        ]));
        assert!(batch.contains(&vec![
            0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x05, 0x00, 8, 0xF7
        ]));

        let (_, step_next) = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x06, 0x00, 16, 0xF7],
            },
            t0,
        );
        assert_eq!(step_next, Some(RotoMixInputEvent::StepArrow { delta: 1 }));

        let (_, step_prev) = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x06, 0x00, 0, 0xF7],
            },
            t0,
        );
        assert_eq!(step_prev, Some(RotoMixInputEvent::StepArrow { delta: -1 }));

        // 4. Component scope with 1 bank (`total_banks = 1`) under a 3-page Global Deck neither inflates
        //    `hardware_can_next` nor falsely lights Global Page 0, and switching `Node("a") -> Node("b")`
        //    at the same tab index resets `PadGestureTracker` so fast taps never misfire `DoubleTap`!
        let global_pages: Vec<ProjectedDeckPage> = (0..3)
            .map(|i| ProjectedDeckPage {
                id: format!("g{i}"),
                label: format!("Global {i}"),
                lcd: format!("GLOBAL {i}"),
                accent: None,
                bank_start: i,
                bank_count: 1,
                field_ids: vec![],
            })
            .collect();
        let slots_empty: [InspectSlotSpec; BANK_SIZE] =
            std::array::from_fn(|i| InspectSlotSpec::empty((i + 1) as u8));
        let scene_a = vec![
            ParallelScopeTab {
                label: "Global".into(),
                target: ParallelScopeTabTarget::Global,
                active: false,
            },
            ParallelScopeTab {
                label: "Theme".into(),
                target: ParallelScopeTabTarget::Theme,
                active: false,
            },
            ParallelScopeTab {
                label: "node-a".into(),
                target: ParallelScopeTabTarget::Node("node-a".into()),
                active: true,
            },
        ];
        let snap_comp_a = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &slots_empty,
            &global_pages,
            &scene_a,
            &scene_a,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert!(!snap_comp_a.hardware_can_prev);
        assert!(!snap_comp_a.hardware_can_next);
        assert!(snap_comp_a.lower.iter().all(|p| !p.active));

        assert_eq!(
            vcm.gestures.on_hardware_button(0, true, t0),
            Some(PadGesture::Tap)
        );
        let scene_b = vec![
            scene_a[0].clone(),
            scene_a[1].clone(),
            ParallelScopeTab {
                label: "node-b".into(),
                target: ParallelScopeTabTarget::Node("node-b".into()),
                active: true,
            },
        ];
        let _ = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &slots_empty,
            &global_pages,
            &scene_b,
            &scene_b,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        // Must be a fresh `Tap` (NOT `DoubleTap`) on `node-b` even within 50ms!
        assert_eq!(
            vcm.gestures
                .on_hardware_button(0, true, t0 + Duration::from_millis(50)),
            Some(PadGesture::Tap)
        );
    }

    #[test]
    fn strip_focus_toggle_and_cursor_stepping_crosses_page_boundaries_and_resists_stale_echoes() {
        let mut vcm = VirtualControlMachine::default();
        let slots_empty: [InspectSlotSpec; BANK_SIZE] =
            std::array::from_fn(|i| InspectSlotSpec::empty((i + 1) as u8));

        // 13 Scene items across 2 pages (`0..=7` on 1/2, `8..=12` on 2/2 + 3 empty pads)
        let make_scene = |active_idx: usize| -> Vec<ParallelScopeTab> {
            (0..13)
                .map(|idx| ParallelScopeTab {
                    label: match idx {
                        0 => "Global".into(),
                        1 => "Theme".into(),
                        _ => format!("Node {idx}"),
                    },
                    target: match idx {
                        0 => ParallelScopeTabTarget::Global,
                        1 => ParallelScopeTabTarget::Theme,
                        _ => ParallelScopeTabTarget::Node(format!("node-{idx}")),
                    },
                    active: idx == active_idx,
                })
                .collect()
        };

        // 1. 1st `◀ + ▶` focuses `A` (`Scene` when no multi-page Deck), 2nd `◀ + ▶` unfocuses to `Controls`
        assert!(!vcm.is_strip_focused());
        assert_eq!(vcm.toggle_strip_focus(false), VcmLevel::Scene);
        assert!(vcm.is_strip_focused());
        assert_eq!(vcm.toggle_strip_focus(false), VcmLevel::Controls);
        assert!(!vcm.is_strip_focused());

        // With multi-page Deck (`has_distinct_pages == true`), 1st `◀ + ▶` focuses `Pages`, 2nd unfocuses
        assert_eq!(vcm.toggle_strip_focus(true), VcmLevel::Pages);
        assert_eq!(vcm.toggle_strip_focus(true), VcmLevel::Controls);

        // 2. Focus `A` starting at index 6 (`1/2`, slot 7)
        assert_eq!(vcm.toggle_strip_focus(false), VcmLevel::Scene);
        let scene_at_6 = make_scene(6);
        let snap6 = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &slots_empty,
            &[],
            &scene_at_6,
            &scene_at_6,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert!(snap6.strip_focused);
        assert_eq!(snap6.lower_window_index, 0);
        assert_eq!(snap6.active_strip_index, Some(6));
        assert!(snap6.hardware_can_prev);
        assert!(snap6.hardware_can_next);

        // Step `▶` (`+1`) to right edge of Page 1 (`index 7`, slot 8 on `1/2`)
        assert_eq!(
            vcm.step_focused_cursor(1, snap6.active_strip_index, snap6.strip_targets.len()),
            Some(7)
        );
        assert_eq!(vcm.scene_window_index(), 0);

        // Step `▶` (`+1`) at right edge (`7 -> 8`): flips automatically to Page `2/2` (`window = 1`, slot 1)!
        // Notice we pass stale `scene_at_6` (simulating in-flight async WebSocket `SelectNode` echo!)
        assert_eq!(
            vcm.step_focused_cursor(1, Some(6), snap6.strip_targets.len()),
            Some(8)
        );
        assert_eq!(vcm.scene_window_index(), 1);
        let snap8 = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &slots_empty,
            &[],
            &scene_at_6,
            &scene_at_6,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(snap8.lower_window_index, 1);
        assert_eq!(snap8.active_strip_index, Some(8));
        assert!(snap8.lower[0].active);

        // Even if stale echo for `7` arrives while `8` is in flight, cursor stays pinned at `8`!
        let scene_stale_7 = make_scene(7);
        let snap8_after_stale = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &slots_empty,
            &[],
            &scene_stale_7,
            &scene_stale_7,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(snap8_after_stale.active_strip_index, Some(8));
        assert_eq!(snap8_after_stale.lower_window_index, 1);

        // Step `◀` (`-1`) at left edge of Page 2 (`8 -> 7`): flips back to Page `1/2` (`window = 0`, slot 8)!
        assert_eq!(vcm.step_focused_cursor(-1, Some(8), 13), Some(7));
        assert_eq!(vcm.scene_window_index(), 0);

        // ABA round-trip regression (C2): `7 -> 8 -> 7` while remote is still at `7` (`scene_stale_7`),
        // followed by delayed echo `8` from the middle step, MUST NOT yank cursor back to `8`!
        assert_eq!(vcm.step_focused_cursor(1, Some(7), 13), Some(8));
        assert_eq!(vcm.step_focused_cursor(-1, Some(7), 13), Some(7));
        // Projection runs while remote snapshot is still at `7`:
        let snap_aba_still_7 = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &slots_empty,
            &[],
            &scene_stale_7,
            &scene_stale_7,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(snap_aba_still_7.active_strip_index, Some(7));
        // Now delayed echo `8` from the first step arrives: cursor MUST stay at `7` (window `0`)!
        let scene_delayed_8 = make_scene(8);
        let snap_after_delayed_8 = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &slots_empty,
            &[],
            &scene_delayed_8,
            &scene_delayed_8,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert_eq!(snap_after_delayed_8.active_strip_index, Some(7));
        assert_eq!(snap_after_delayed_8.lower_window_index, 0);
        // Next `▶` press steps cleanly from `7 -> 8` (not from stale `8 -> 9`)!
        assert_eq!(
            vcm.step_focused_cursor(
                1,
                snap_after_delayed_8.active_strip_index,
                snap_after_delayed_8.strip_targets.len(),
            ),
            Some(8)
        );

        // Jump to last occupied item (`12`, slot 5 on `2/2`, before 3 empty `·` pads) -> `can_next == false`
        assert_eq!(vcm.select_focused_cursor(12, 13), Some(12));
        let scene_at_12 = make_scene(12);
        let snap12 = vcm.project_snapshot_with_scene(
            &[],
            Some("vp#0"),
            &slots_empty,
            &[],
            &scene_at_12,
            &scene_at_12,
            0,
            1,
            &[],
            true,
            false,
            false,
            false,
        );
        assert!(snap12.hardware_can_prev);
        assert!(!snap12.hardware_can_next);
        // Pressing `▶` at last occupied item returns `None` (never steps onto empty `·` pads 13..15)
        assert_eq!(vcm.step_focused_cursor(1, Some(12), 13), None);

        // 3. Hardware `RotoMixProjector` re-sends full `04->05->07×8->08` batch on same-page `02 0A 06`
        //    cursor step AND tracks `last_first_track` across back-to-back `▶` (`8->16`) then `◀` (`16->8`)!
        let mut proj = RotoMixProjector::new();
        let t0 = Instant::now();
        let _ = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0C, 0x01, 0xF7],
            },
            t0,
        );
        let _ = proj.pending_projection(&snap6, t0);
        // Back-to-back `▶` (`requested = 16`) then `◀` (`requested = 8`) before next projection flush:
        let (_, ev_r) = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x06, 0x00, 16, 0xF7],
            },
            t0,
        );
        let (_, ev_l) = proj.handle_inbound(
            &MidiMsg::SysEx {
                bytes: vec![0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x06, 0x00, 8, 0xF7],
            },
            t0,
        );
        assert_eq!(ev_r, Some(RotoMixInputEvent::StepArrow { delta: 1 }));
        assert_eq!(ev_l, Some(RotoMixInputEvent::StepArrow { delta: -1 }));
        // Same-page projection (`snap6` again) still re-emits `02 0A 05 00 08` to reset FW 3.3.0 window!
        let resync_msgs = proj.pending_projection(&snap6, t0);
        assert!(resync_msgs.contains(&vec![
            0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x05, 0x00, 8, 0xF7
        ]));
    }
}
