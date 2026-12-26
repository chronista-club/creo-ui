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
    bank::{BANK_SIZE, ParallelScopeTab, ParallelScopeTabTarget, ROTO_HOLD_DURATION, parse_hex_rgb},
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
/// `LOWER` (`Pages` / tabs) simultaneously; physical ROTO has a single 8-column OLED strip in
/// MIX mode and can flip between `Controls` (default), `Pages` (32+ page directory), and `Apps`
/// (`/link` connected surfaces) in ~50ms with zero Flash writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VcmLevel {
    /// Active page's 8 motorized knobs + slot actions (`◀/▶` steps active page directly).
    #[default]
    Controls,
    /// 8-tab window over arbitrary `1..=32+` pages (`Tap` selects page and returns to `Controls`).
    Pages,
    /// 8-item window over connected `/link` apps (`Tap` selects app and returns to `Controls`).
    Apps,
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
        self.slots
            .get(slot)
            .is_some_and(|s| s.pressed_at.is_some())
    }

    /// Feed a raw `pressed` (`true` = down, `false` = up) edge for `slot` (`0..8`) at `now`.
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
    pub upper: [UpperKnobSlot; BANK_SIZE],
    pub lower: [LowerPadSlot; BANK_SIZE],
    pub lower_window_index: usize,
    pub lower_window_count: usize,
    pub active_page_index: Option<usize>,
    pub total_pages: usize,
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
            upper: std::array::from_fn(|i| UpperKnobSlot {
                inspect_slot: InspectSlotSpec::empty((i + 1) as u8),
                roto83: ROTO_COLOR_OFF_INDEX,
            }),
            lower: std::array::from_fn(|i| LowerPadSlot::empty((i + 1) as u8)),
            lower_window_index: 0,
            lower_window_count: 1,
            active_page_index: None,
            total_pages: 1,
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

/// Pure Virtual Control Machine managing 3-level navigation (`Apps` → `Pages 32+` → `8 Knobs`),
/// 8-slot lower tab windowing (`◀/▶`), and `Tap / DoubleTap / Hold` gestures.
#[derive(Debug, Clone, Default)]
pub struct VirtualControlMachine {
    level: VcmLevel,
    page_window_index: usize,
    app_window_index: usize,
    last_followed_item: Option<usize>,
    last_surface_id: Option<String>,
    pub gestures: PadGestureTracker,
}

impl VirtualControlMachine {
    #[must_use]
    pub const fn level(&self) -> VcmLevel {
        self.level
    }

    pub fn set_level(&mut self, level: VcmLevel) {
        self.level = level;
    }

    /// Toggle between `target` (`Pages` or `Apps`) and `Controls`.
    pub fn toggle_level(&mut self, target: VcmLevel) {
        self.level = if self.level == target {
            VcmLevel::Controls
        } else {
            target
        };
    }

    #[must_use]
    pub const fn page_window_index(&self) -> usize {
        self.page_window_index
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
        let surf_changed = self.last_surface_id.as_deref() != active_surface_id;
        if surf_changed {
            self.last_surface_id = active_surface_id.map(str::to_owned);
            self.last_followed_item = None;
            self.page_window_index = 0;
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
                let is_active = !theme_active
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
        // Auto-follow into the window containing `active_item_idx` whenever the active page changes!
        if active_item_idx != self.last_followed_item {
            self.last_followed_item = active_item_idx;
            if let Some(act) = active_item_idx {
                self.page_window_index = act / BANK_SIZE;
            }
        }

        let win_start = self.page_window_index * BANK_SIZE;
        let lower: [LowerPadSlot; BANK_SIZE] = std::array::from_fn(|i| {
            let slot_num = (i + 1) as u8;
            if let Some(mut item) = all_lower_items.get(win_start + i).cloned() {
                item.slot = slot_num;
                item
            } else {
                LowerPadSlot::empty(slot_num)
            }
        });

        // 3. Project physical ROTO 8 MIX columns for the active `VcmLevel`
        let app_win_count = window_count(surfaces.len());
        if self.app_window_index >= app_win_count {
            self.app_window_index = app_win_count - 1;
        }

        let (hardware_columns, hardware_can_prev, hardware_can_next) = match self.level {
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
                let total_pages = if global_pages.len() > 1 {
                    global_pages.len()
                } else {
                    1
                };
                let cur_p = active_item_idx.unwrap_or(0);
                (
                    cols,
                    total_pages > 1 && cur_p > 0,
                    total_pages > 1 && cur_p + 1 < total_pages,
                )
            }
            VcmLevel::Pages => {
                let cols = std::array::from_fn(|i| {
                    let l = &lower[i];
                    if l.occupied {
                        RotoMixColumnSpec {
                            occupied: true,
                            lcd_ascii_12: l.lcd_ascii_12.clone(),
                            color_index: l.roto83,
                            motor_norm: Some(if l.active { 1.0 } else { 0.0 }),
                            button_lit: l.active || l.led_state == PadLedState::Alert,
                        }
                    } else {
                        RotoMixColumnSpec::empty()
                    }
                });
                (
                    cols,
                    self.page_window_index > 0,
                    self.page_window_index + 1 < lower_win_count,
                )
            }
            VcmLevel::Apps => {
                let app_start = self.app_window_index * BANK_SIZE;
                let cols = std::array::from_fn(|i| {
                    if let Some(surf) = surfaces.get(app_start + i) {
                        let is_act = active_surface_id == Some(surf.surface.as_str());
                        let (r, g, b) =
                            DEFAULT_PAGE_PALETTE[(app_start + i) % DEFAULT_PAGE_PALETTE.len()];
                        let lcd = derive_mini_lcd_label(
                            None,
                            &surf.app,
                            &surf.surface,
                            None,
                            app_start + i + 1,
                        );
                        RotoMixColumnSpec {
                            occupied: true,
                            lcd_ascii_12: lcd,
                            color_index: closest_index(r, g, b),
                            motor_norm: Some(if is_act { 1.0 } else { 0.0 }),
                            button_lit: is_act,
                        }
                    } else {
                        RotoMixColumnSpec::empty()
                    }
                });
                (
                    cols,
                    self.app_window_index > 0,
                    self.app_window_index + 1 < app_win_count,
                )
            }
        };

        RotoSurfaceSnapshot {
            level: self.level,
            upper,
            lower,
            lower_window_index: self.page_window_index,
            lower_window_count: lower_win_count,
            active_page_index: active_item_idx,
            total_pages: total_lower.max(1),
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
    let mut batch = Vec::with_capacity(BANK_SIZE + 3);
    // 04: track count = 8
    batch.push(vec![
        0xF0,
        0x00,
        0x22,
        0x03,
        0x02,
        0x0A,
        0x04,
        0x00,
        BANK_SIZE as u8,
        0xF7,
    ]);
    // 05: first track offset = 0
    batch.push(vec![
        0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x05, 0x00, 0x00, 0xF7,
    ]);
    // 07 × 8: `02 0A 07 <hi> <lo> <name13> <colorIdx> <isGroup> F7`
    for (idx, col) in cols.iter().enumerate() {
        let mut msg = Vec::with_capacity(25);
        msg.extend_from_slice(&[0xF0, 0x00, 0x22, 0x03, 0x02, 0x0A, 0x07, 0x00, idx as u8]);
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct TrackHeaderCache {
    occupied: bool,
    name13: [u8; 13],
    color_index: u8,
}

/// Stateful, 0-Flash-wear differential projector & handshake/keepalive state machine for ROTO DAW/MIX mode.
#[derive(Debug, Clone)]
pub struct RotoMixProjector {
    handshake_sent: bool,
    initialized: bool,
    last_headers: Option<[TrackHeaderCache; BANK_SIZE]>,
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
            initialized: false,
            last_headers: None,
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

    /// Forget cached display/motor/LED state (e.g. when virtual MIDI output ports reconnect or MIX mode re-enters).
    pub fn invalidate_projection_cache(&mut self) {
        self.last_headers = None;
        self.last_motor14 = [None; BANK_SIZE];
        self.last_track_leds = [None; BANK_SIZE];
        self.last_transport_leds = [None; BANK_SIZE];
        self.last_arrow_leds = [None; 2];
    }

    pub fn reset_connection(&mut self) {
        self.handshake_sent = false;
        self.initialized = false;
        self.touch_down = [false; BANK_SIZE];
        self.rx_msb = [None; BANK_SIZE];
        self.hold_until = [None; BANK_SIZE];
        self.invalidate_projection_cache();
    }

    /// Ensure `DAW_START (02 0A 01)` has been queued once on lease/port open.
    pub fn pending_handshake_start(&mut self) -> Option<Vec<u8>> {
        if !self.handshake_sent {
            self.handshake_sent = true;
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
                        // `02 0A 02`: ~1s keepalive hello -> MUST reply with PING + METER_THRESHOLD
                        (0x0A, 0x02) => {
                            return (
                                vec![
                                    ROTO_SYSEX_PING.to_vec(),
                                    ROTO_SYSEX_METER_THRESHOLD.to_vec(),
                                ],
                                Some(RotoMixInputEvent::ProtocolHandshake),
                            );
                        }
                        // `02 0A 0C`: device query -> reply `02 0A 0D`
                        (0x0A, 0x0C) => {
                            return (
                                vec![ROTO_SYSEX_QUERY_ACK.to_vec()],
                                Some(RotoMixInputEvent::ProtocolHandshake),
                            );
                        }
                        // `02 0A 0E` (FW version) / `02 0C 01` (mixer update) / `02 0C 02` (MIX button)
                        (0x0A, 0x0E) | (0x0C, 0x01) | (0x0C, 0x02) => {
                            self.initialized = true;
                            self.invalidate_projection_cache();
                            return (Vec::new(), Some(RotoMixInputEvent::ModeReady));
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
                    return (
                        Vec::new(),
                        Some(RotoMixInputEvent::StepArrow { delta: -1 }),
                    );
                }
                if c == ROTO_DAW_RIGHT_ARROW_CC && v >= 64 {
                    self.initialized = true;
                    return (
                        Vec::new(),
                        Some(RotoMixInputEvent::StepArrow { delta: 1 }),
                    );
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
        if let Some(start) = self.pending_handshake_start() {
            out.push(start);
        }
        if !self.initialized {
            return out;
        }

        // 1. Differential 8-column MIX OLED + color batch (`02 0A 04/05/07/08`)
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
        if self.last_headers.as_ref() != Some(&desired_headers) {
            out.extend(encode_roto_mix_track_batch(&snap.hardware_columns));
            self.last_headers = Some(desired_headers);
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

        // 4. Differential Ch16 transport LEDs (`CC 28..=35`: `[PAGES, APPS, PICK, LIVE, THEME, RESET, _, SEND]`)
        let desired_transport: [bool; BANK_SIZE] = [
            snap.level == VcmLevel::Pages,
            snap.level == VcmLevel::Apps,
            snap.picking_active,
            snap.live_active,
            snap.theme_active,
            false,
            false,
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
        assert!(tracker.poll_holds(t0 + Duration::from_millis(90)).is_empty());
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

        let upper_slots: [InspectSlotSpec; BANK_SIZE] =
            std::array::from_fn(|i| InspectSlotSpec::occupied((i + 1) as u8, "LANE GAP", "12px", 0.5));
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
        assert_eq!(snap_apps_lvl.hardware_columns[0].lcd_ascii_12, "Vantage Poin");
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
            vec![ROTO_SYSEX_PING.to_vec(), ROTO_SYSEX_METER_THRESHOLD.to_vec()]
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
        assert_eq!(
            motor_only,
            vec![vec![0xBF, 12, 0x7F], vec![0xBF, 44, 0x7F]]
        );
    }
}
