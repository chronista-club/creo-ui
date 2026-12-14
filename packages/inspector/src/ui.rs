//! GPUI native 1-Window Inspector (`InspectorView`) organized by Figure / Ground / Latent cognitive layers.
//!
//! ## Perceptual Architecture ("図と地")
//! - **Ground (`地`)**: Unified 34px `CreoTitlebar` hosting parallel process tabs, 1-row scope/context strip,
//!   and flat borderless parameter strips (8 items / 1 hardware bank visible in a single 760px viewport).
//!   Healthy infrastructure (`VP Hub :32000`, `LNX`) stays quiet in the background.
//! - **Figure (`図`)**: Modified parameters (`brand_primary` continuous bar + origin marker + emphasized value),
//!   currently active process tab & picked component, error/disconnect alerts, and the bottom Send Dock
//!   (`down_edge`) which surfaces **only** when unsent changes (`change_count >= 1`) or status feedback exist.
//! - **Latent (`裏`)**: LNX hardware gear lease controls (hiding unplugged gears by default) and Creo 8-theme
//!   switching tucked inside a collapsible top drawer opened from the trailing titlebar button.
// Action: mem_1ChsNosTLfPnoePjUn4KnC / mem_1ChwNCrP8fQJnFizoBuLa1

use std::collections::HashMap;
use std::time::{Duration, Instant};

use creo_ui::designer::{
    ThemeRole, ThemeSlot, ThemeSlotCategory, WcagLevel,
};
use creo_ui_gpui::{
    CreoAppThemeExt, CreoButton, CreoButtonSize, CreoButtonVariant, CreoColorSwatch, CreoEdgeShell,
    CreoIcon, CreoIconName, CreoIconSize, CreoInput, CreoKnobBadge, CreoListGap, CreoPill,
    CreoPillSize, CreoPillVariant, CreoScrollList, CreoSelect, CreoSlider, CreoSliderHardwareCue,
    CreoSliderTrackGradient, CreoSpatialExt, CreoSwitch, CreoSwitchSize, CreoThemeId, CreoTitlebar,
    CreoTitlebarButton, DeckDirection, PeekAxis, PresenceDot, PresenceState, SliderSpec,
    SurfacePadding, WindowFloatRestore, deck_direction, enter_window_mini_float,
    exit_window_mini_float, logical_px, readable_brand_text, set_window_always_on_top,
    supports_window_always_on_top, supports_window_mini_float, to_rgba, tokens,
};
use gpui::{
    AnyElement, AppContext, ClipboardItem, Context, Entity, Focusable, FontWeight,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Render, Rgba, Role, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, Window, WindowControlArea, div,
    prelude::FluentBuilder,
};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::{
    bank::{
        BreadcrumbAction, InspectorTab, ParallelScopeTabTarget, SurfaceTabDescriptor,
        SurfaceTabStore, SurfaceTabVisualTier, build_breadcrumbs, build_ground_key_map,
        build_parallel_scope_tabs, build_surface_tab_descriptors, can_submit_review,
        collect_review_changes, field_is_modified, field_number_value, parse_hex_rgb,
        slider_spec_for,
    },
    hub::{HubConnectionMode, HubHandle, HubStateSnapshot},
    protocol::{
        ControllerInbound, EditorMode, LinkField, LinkTreeNode, SurfaceInbound, SurfaceSnapshot,
        format_review_markdown,
    },
    singleton::ActivateCommand,
    theme_designer::{
        ThemeDesignerState, ThemeStudioStep, compact_oklch_label, repo_root_for_protocol_dir,
    },
};

const MINI_FLOAT_WIDTH_PX: f64 = 320.0;
const MINI_FLOAT_HEIGHT_PX: f64 = 118.0;
const MINI_FLOAT_MARGIN_PX: f64 = 14.0;

#[cfg(feature = "midi-io")]
use crate::{
    bank::{ROTO_SEAT_COUNT, build_roto_seat_specs, build_roto_target_norms},
    gear_bridge::{GearBridgeHandle, GearBridgeSnapshot, GearHardwareEvent, GearUiCommand},
    luau::{ScriptAction, ScriptEditorState},
};

/// Per-process tab GPUI entities (independent scroll offset, unsent review note draft, search input).
struct SurfaceUiHandles {
    scroll: ScrollHandle,
    review_note_input: Entity<CreoInput>,
    search_input: Entity<CreoInput>,
}

pub struct InspectorView {
    hub: HubHandle,
    hub_snap: HubStateSnapshot,
    #[cfg(feature = "midi-io")]
    gear: GearBridgeHandle,
    #[cfg(feature = "midi-io")]
    gear_snap: GearBridgeSnapshot,
    activate_rx: mpsc::UnboundedReceiver<ActivateCommand>,
    pending_window_activate: bool,
    tabs_core: SurfaceTabStore,
    tabs_ui: HashMap<String, SurfaceUiHandles>,
    field_inputs: HashMap<String, Entity<CreoInput>>,
    consumed_hub_review_status: Option<String>,
    last_review_surface_id: Option<String>,
    latent_drawer_open: bool,
    surface_picker_open: bool,
    always_on_top: bool,
    #[cfg(feature = "midi-io")]
    show_unplugged_gears: bool,
    prev_surface_order: Option<usize>,
    last_deck_dir: Option<DeckDirection>,
    deck_anim_seq: u64,
    theme_designer: ThemeDesignerState,
    theme_id_input: Entity<CreoInput>,
    theme_scroll: ScrollHandle,
    mini_float_saved_rect: Option<WindowFloatRestore>,
    last_live_readout: Option<(String, String)>,
    theme_build_in_flight: bool,
}

impl InspectorView {
    pub fn new(
        hub: HubHandle,
        #[cfg(feature = "midi-io")] gear: GearBridgeHandle,
        initial_focus_surface: Option<String>,
        activate_rx: mpsc::UnboundedReceiver<ActivateCommand>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hub_snap = hub.state_rx.borrow().clone();
        #[cfg(feature = "midi-io")]
        let gear_snap = gear.state_rx.borrow().clone();

        let consumed_hub_review_status = hub_snap.last_review_status.clone();
        let mut tabs_core = SurfaceTabStore::default();
        if let Some(init_surf) = initial_focus_surface {
            let _ = hub.cmd_tx.send(ControllerInbound::Focus {
                surface: init_surf.clone(),
            });
            tabs_core.request_focus_surface(init_surf);
        }

        // Reactive background poller syncing LinkHub state, LNX/MIDI hardware events, and 1-window IPC activations.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(32))
                    .await;
                let keep_going = this
                    .update(cx, |view, cx| {
                        view.poll_external_updates(cx);
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        let initial_slug = ThemeDesignerState::default().family_base_slug();
        let theme_id_input = cx.new(|cx| {
            let mut input = CreoInput::new("テーマ名（例: amber）", cx);
            input.set_text(initial_slug, window, cx);
            input
        });
        cx.observe(&theme_id_input, |this, input, cx| {
            this.theme_designer.set_theme_id(input.read(cx).text().to_owned());
            cx.notify();
        })
        .detach();

        #[cfg_attr(not(feature = "midi-io"), allow(unused_mut))]
        let mut view = Self {
            hub,
            hub_snap,
            #[cfg(feature = "midi-io")]
            gear,
            #[cfg(feature = "midi-io")]
            gear_snap,
            activate_rx,
            pending_window_activate: false,
            tabs_core,
            tabs_ui: HashMap::new(),
            field_inputs: HashMap::new(),
            consumed_hub_review_status,
            last_review_surface_id: None,
            latent_drawer_open: false,
            surface_picker_open: false,
            always_on_top: false,
            #[cfg(feature = "midi-io")]
            show_unplugged_gears: false,
            prev_surface_order: None,
            last_deck_dir: None,
            deck_anim_seq: 0,
            theme_designer: ThemeDesignerState::default(),
            theme_id_input,
            theme_scroll: ScrollHandle::new(),
            mini_float_saved_rect: None,
            last_live_readout: None,
            theme_build_in_flight: false,
        };
        #[cfg(feature = "midi-io")]
        view.push_hardware_projection();
        view
    }

    fn clear_all_surfaces_theme(&self) {
        for s in &self.hub_snap.surfaces {
            self.send_surface_cmd(&s.surface, SurfaceInbound::ClearTheme);
        }
    }

    fn sync_theme_live_preview(&mut self, cx: &mut Context<Self>) {
        if self.theme_designer.live_preview {
            let derived = self.theme_designer.derive_current();
            cx.set_creo_custom_theme(derived.creo_theme);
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
            let preset_id = cx.creo_theme_id();
            cx.set_creo_theme_id(preset_id);
            self.clear_all_surfaces_theme();
        }
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
    }

    fn clear_theme_live_preview(&mut self, cx: &mut Context<Self>) {
        self.theme_designer.live_preview = false;
        let preset_id = cx.creo_theme_id();
        cx.set_creo_theme_id(preset_id);
        self.clear_all_surfaces_theme();
        self.theme_designer.status_notice = Some((true, "ライブ適用をリセットしました".into()));
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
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
            if exit_window_mini_float(saved, self.always_on_top) {
                self.mini_float_saved_rect = None;
                cx.notify();
            }
        } else if let Some(saved) = enter_window_mini_float(
            MINI_FLOAT_WIDTH_PX,
            MINI_FLOAT_HEIGHT_PX,
            MINI_FLOAT_MARGIN_PX,
        ) {
            self.latent_drawer_open = false;
            self.surface_picker_open = false;
            self.mini_float_saved_rect = Some(saved);
            cx.notify();
        }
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
                        self.theme_designer.status_notice = Some((
                            true,
                            format!("✓ {f_name} 保存（bun run build 実行中）"),
                        ));
                    } else {
                        self.theme_build_in_flight = true;
                        self.theme_designer.status_notice = Some((
                            true,
                            format!("✓ {f_name} 保存 — bun run build 実行中…"),
                        ));
                        let f_done = f_name.clone();
                        cx.spawn(async move |this, cx| {
                            let build_res = cx
                                .background_executor()
                                .spawn(async move {
                                    std::process::Command::new("bun")
                                        .args(["run", "build"])
                                        .current_dir(&repo_root)
                                        .output()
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
                    self.theme_designer.status_notice = Some((
                        true,
                        format!("✓ {f_name} を {} へ保存", dir.display()),
                    ));
                }
            }
            Err(err) => {
                self.theme_designer.status_notice = Some((false, err));
            }
        }
        cx.notify();
    }

    fn active_surface_id(&mut self) -> Option<String> {
        self.tabs_core.resolve_active_surface_id(
            &self.hub_snap.surfaces,
            self.hub_snap.active_surface.as_deref(),
        )
    }

    fn current_surface(&mut self) -> Option<SurfaceSnapshot> {
        let active_id = self.active_surface_id()?;
        self.hub_snap
            .surfaces
            .iter()
            .find(|s| s.surface == active_id)
            .cloned()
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
        self.tabs_core.select_surface(surface_id.clone());
        let _ = self.hub.cmd_tx.send(ControllerInbound::Focus {
            surface: surface_id,
        });
        if self.theme_designer.active && self.theme_designer.live_preview {
            self.sync_theme_live_preview(cx);
        } else {
            #[cfg(feature = "midi-io")]
            {
                let _ = self.gear.cmd_tx.send(GearUiCommand::ReclaimAutoGears);
                self.push_hardware_projection();
            }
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

    fn roto_is_held(&self) -> bool {
        #[cfg(feature = "midi-io")]
        {
            self.gear_snap
                .gears
                .iter()
                .any(|g| g.held_by_us && g.is_roto_native)
        }
        #[cfg(not(feature = "midi-io"))]
        {
            false
        }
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
    fn held_gear_short_summary(&self) -> Option<String> {
        let names: Vec<&str> = self
            .gear_snap
            .gears
            .iter()
            .filter(|g| g.held_by_us)
            .map(|g| {
                if g.is_roto_native {
                    "ROTO"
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
    fn titlebar_gear_pill(&self) -> Option<(String, bool)> {
        #[cfg(feature = "midi-io")]
        {
            if let Some(held) = self.held_gear_short_summary() {
                return Some((held, true));
            }
            // If ROTO or nanoKONTROL2 is physically connected on LNX (`present`) while configuring or yielded to a peer app,
            // surface a quiet muted status pill so the user can see & toggle/reclaim it with 1 click.
            let standby = self.gear_snap.gears.iter().find(|g| {
                g.present
                    && (g.is_roto_native
                        || g.gear_id.contains("nanokontrol")
                        || g.name.contains("nanoKONTROL"))
            })?;
            let short = if standby.is_roto_native {
                "ROTO"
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
    fn any_luau_error(&self) -> Option<String> {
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

    fn poll_external_updates(&mut self, cx: &mut Context<Self>) {
        let mut dirty = false;

        while let Ok(cmd) = self.activate_rx.try_recv() {
            self.pending_window_activate = true;
            if let Some(surf_id) = cmd.focus_surface {
                self.tabs_core.request_focus_surface(surf_id.clone());
                let _ = self
                    .hub
                    .cmd_tx
                    .send(ControllerInbound::Focus { surface: surf_id });
            }
            #[cfg(feature = "midi-io")]
            {
                let _ = self.gear.cmd_tx.send(GearUiCommand::ReclaimAutoGears);
            }
            cx.activate(true);
            dirty = true;
        }

        if self.hub.state_rx.has_changed().unwrap_or(false) {
            self.hub_snap = self.hub.state_rx.borrow_and_update().clone();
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
                }
            }
            dirty = true;
        }

        if self.tabs_core.expire_banners(Instant::now()) {
            dirty = true;
        }

        #[cfg(feature = "midi-io")]
        {
            if self.gear.state_rx.has_changed().unwrap_or(false) {
                self.gear_snap = self.gear.state_rx.borrow_and_update().clone();
                dirty = true;
            }

            let mut events = Vec::new();
            if let Ok(mut rx) = self.gear.event_rx.lock() {
                while let Ok(ev) = rx.try_recv() {
                    events.push(ev);
                }
            }
            if !events.is_empty() {
                for ev in events {
                    self.handle_hardware_event(ev, cx);
                }
                dirty = true;
            }

            if dirty {
                self.push_hardware_projection();
            }
        }

        if dirty {
            cx.notify();
        }
    }

    #[cfg(feature = "midi-io")]
    fn handle_hardware_event(&mut self, ev: GearHardwareEvent, cx: &mut Context<Self>) {
        match ev {
            GearHardwareEvent::Script(act) => match act {
                ScriptAction::ToggleEditor => {
                    if let Some(s) = self.current_surface() {
                        let next = if s.mode == EditorMode::On {
                            EditorMode::Off
                        } else {
                            EditorMode::On
                        };
                        self.send_surface_cmd(&s.surface, SurfaceInbound::Mode { mode: next });
                    }
                }
                ScriptAction::TogglePick => {
                    if let Some(s) = self.current_surface() {
                        self.send_surface_cmd(
                            &s.surface,
                            SurfaceInbound::Pick { active: !s.picking },
                        );
                    }
                }
                ScriptAction::StepEditorTab(delta) => {
                    self.theme_designer.active = false;
                    if let Some(id) = self.active_surface_id() {
                        self.tabs_core.state_mut(&id).step_tab(delta);
                        self.deck_anim_seq = self.deck_anim_seq.wrapping_add(1);
                        self.last_deck_dir = Some(if delta >= 0 {
                            DeckDirection::Down
                        } else {
                            DeckDirection::Up
                        });
                    }
                    self.push_hardware_projection();
                }
                ScriptAction::StepEditorBank(delta) => {
                    let roto_held = self.roto_is_held();
                    if let Some(s) = self.current_surface() {
                        let state = self.tabs_core.state_mut(&s.surface);
                        let len = state.knob_fields(&s, roto_held).len();
                        state.bank.step_bank(delta, len);
                    }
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
                    if let Some(surf) = self.current_surface() {
                        let next_cmd = {
                            let state = self.tabs_core.state_mut(&surf.surface);
                            let kf = state.knob_fields(&surf, false);
                            let slice = state.bank.active_bank_slice(&kf);
                            slice.get(idx).and_then(|field| {
                                let cur = surf.values.get(&field.id);
                                state
                                    .bank
                                    .apply_pickup_knob(idx, value, field, cur)
                                    .map(|v| ((*field).clone(), v))
                            })
                        };
                        if let Some((field, next_val)) = next_cmd {
                            let val_str = next_val
                                .as_f64()
                                .map(|n| slider_spec_for(&field).format_value(n))
                                .unwrap_or_else(|| next_val.to_string());
                            self.last_live_readout = Some((field.label.clone(), val_str));
                            self.send_surface_cmd(
                                &surf.surface,
                                SurfaceInbound::Set {
                                    id: field.id,
                                    value: next_val,
                                },
                            );
                        }
                    }
                }
                ScriptAction::SetRotoKnob { seat, value } => {
                    let seat_idx = (seat.saturating_sub(1)) as usize;
                    if self.theme_designer.active {
                        if let Some(readout) =
                            self.theme_designer.apply_hardware_knob_norm(seat_idx, value)
                        {
                            self.last_live_readout = Some(readout);
                            self.sync_theme_live_preview(cx);
                            cx.notify();
                        }
                        return;
                    }
                    if let Some(surf) = self.current_surface() {
                        let next_cmd = {
                            let state = self.tabs_core.state_mut(&surf.surface);
                            let kf = state.knob_fields(&surf, true);
                            state.bank.apply_roto_seat(seat_idx, value, &kf).map(|(fid, v)| {
                                let label = kf
                                    .iter()
                                    .find(|f| f.id == fid)
                                    .map(|f| (*f).clone());
                                (fid, label, v)
                            })
                        };
                        if let Some((fid, field_opt, next_val)) = next_cmd {
                            if let Some(field) = field_opt {
                                let val_str = next_val
                                    .as_f64()
                                    .map(|n| slider_spec_for(&field).format_value(n))
                                    .unwrap_or_else(|| next_val.to_string());
                                self.last_live_readout = Some((field.label, val_str));
                            }
                            self.send_surface_cmd(
                                &surf.surface,
                                SurfaceInbound::Set {
                                    id: fid,
                                    value: next_val,
                                },
                            );
                        }
                    }
                }
                ScriptAction::SendEditorReview => {
                    if let Some(id) = self.active_surface_id() {
                        let _ = self.dispatch_review_headless(&id, cx);
                    }
                }
                ScriptAction::ResetAll => {
                    if self.theme_designer.active {
                        self.theme_designer.current_overrides_mut().clear_all();
                        self.sync_theme_live_preview(cx);
                        cx.notify();
                        return;
                    }
                    if let Some(s) = self.current_surface() {
                        self.reset_surface_all(&s.surface);
                    }
                }
                ScriptAction::StepSurface(delta) => {
                    let next_opt = self.tabs_core.step_surface(
                        &self.hub_snap.surfaces,
                        self.hub_snap.active_surface.as_deref(),
                        delta,
                    );
                    if let Some(next_id) = next_opt {
                        let _ = self
                            .hub
                            .cmd_tx
                            .send(ControllerInbound::Focus { surface: next_id });
                    }
                }
                _ => {}
            },
        }
    }

    fn reset_surface_all(&mut self, surface_id: &str) {
        let prefix = format!("{surface_id}::");
        self.field_inputs.retain(|k, _| !k.starts_with(&prefix));
        self.tabs_core.state_mut(surface_id).modified_only = false;
        self.send_surface_cmd(surface_id, SurfaceInbound::Reset { id: None });
        #[cfg(feature = "midi-io")]
        self.push_hardware_projection();
    }

    #[cfg(feature = "midi-io")]
    fn push_hardware_projection(&mut self) {
        if self.theme_designer.active {
            let seats = self.theme_designer.build_roto_seat_specs();
            let targets = self.theme_designer.build_roto_target_norms();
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
            };
            let _ = self.gear.cmd_tx.send(GearUiCommand::SyncEditorState {
                editor: editor_state,
                roto_seats: seats,
                roto_targets: Box::new(targets),
            });
            return;
        }
        let roto_held = self.roto_is_held();
        let surface_opt = self.current_surface();
        let (editor_state, roto_seats, roto_targets) = if let Some(surf) = &surface_opt {
            let tab_state = self.tabs_core.state_mut(&surf.surface);
            let kf = tab_state.knob_fields(surf, roto_held);
            let slice = tab_state.bank.active_bank_slice(&kf);
            tab_state.bank.sync_bank_slots(&slice, surf);
            let count = tab_state.bank.bank_count(kf.len());
            let idx = tab_state.bank.clamped_bank_index(kf.len());
            let changes = collect_review_changes(surf);
            let mut armed_slots = [false; 8];
            for (i, slot) in tab_state.bank.pickup.iter().enumerate() {
                armed_slots[i] = roto_held || slot.armed;
            }
            let roto_kf = tab_state.knob_fields(surf, true);
            let seats = build_roto_seat_specs(&roto_kf);
            let targets = build_roto_target_norms(&roto_kf, surf);
            (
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
                },
                seats,
                Box::new(targets),
            )
        } else {
            (
                ScriptEditorState::default(),
                Vec::new(),
                Box::new([None; ROTO_SEAT_COUNT]),
            )
        };

        let _ = self.gear.cmd_tx.send(GearUiCommand::SyncEditorState {
            editor: editor_state,
            roto_seats,
            roto_targets,
        });
    }

    fn resolve_target_lane(&self, surface_id: &str) -> Option<String> {
        let preferred = self
            .tabs_core
            .state(surface_id)
            .and_then(|s| s.selected_lane.as_deref());
        if let Some(pref) = preferred
            && self.hub_snap.lanes.iter().any(|l| l == pref)
        {
            return Some(pref.to_owned());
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
        } else {
            self.tabs_core.state_mut(surface_id).set_banner(
                "✓ Review Markdown をクリップボードへコピーしました",
                Instant::now(),
            );
        }
        true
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
        let cmd_tx = self.hub.cmd_tx.clone();
        let entity = cx.new(|cx| {
            CreoInput::new(format!("{} (Enter で適用)", field.label), cx)
                .with_text(initial_text)
                .on_submit(move |txt, _win, _cx| {
                    let _ = cmd_tx.send(ControllerInbound::SurfaceCmd {
                        surface: surf.clone(),
                        cmd: SurfaceInbound::Set {
                            id: fid.clone(),
                            value: json!(txt.as_ref()),
                        },
                    });
                })
        });
        self.field_inputs.insert(key, entity.clone());
        entity
    }

    fn render_process_tab(
        &self,
        desc: &SurfaceTabDescriptor,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme();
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

    fn render_latent_drawer(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.creo_theme();
        let theme_id = cx.creo_theme_id();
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

        let theme_opts: Vec<SharedString> = CreoThemeId::ALL
            .iter()
            .map(|t| SharedString::from(t.as_str()))
            .collect();
        let theme_idx = CreoThemeId::ALL
            .iter()
            .position(|&t| t == theme_id)
            .unwrap_or(0);

        let mut drawer = div()
            .w_full()
            .px(logical_px(14.0))
            .py(logical_px(10.0))
            .bg(to_rgba(theme.surface_bg_subtle))
            .border_b_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .flex_col()
            .gap(logical_px(tokens::SPACING_S));

        // Row 1: Quiet Hub & LNX telemetry + Theme picker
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

        // Row 2: LNX Hardware Gears (Connected gears foregrounded; unplugged hidden unless toggled)
        #[cfg(feature = "midi-io")]
        {
            let present_gears: Vec<_> = self
                .gear_snap
                .gears
                .iter()
                .filter(|g| g.present || g.held_by_us || g.assigned_to_us)
                .collect();
            let unplugged_gears: Vec<_> = self
                .gear_snap
                .gears
                .iter()
                .filter(|g| !g.present && !g.held_by_us && !g.assigned_to_us)
                .collect();

            let mut gear_section = div().flex().flex_col().gap(logical_px(6.0));
            let mut header = div().flex().items_center().justify_between().child(
                div()
                    .text_size(logical_px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(to_rgba(theme.text_secondary))
                    .child("物理コントローラ (LNX Lease)"),
            );

            if !unplugged_gears.is_empty() {
                let show_unplugged = self.show_unplugged_gears;
                let toggle_label = if show_unplugged {
                    "未接続を隠す".to_owned()
                } else {
                    format!("未接続 ({})", unplugged_gears.len())
                };
                let hover_fg = to_rgba(theme.text_primary);
                header = header.child(
                    div()
                        .id("toggle-unplugged-gears")
                        .role(Role::Button)
                        .cursor_pointer()
                        .text_size(logical_px(11.0))
                        .text_color(to_rgba(theme.text_tertiary))
                        .hover(move |s| s.text_color(hover_fg))
                        .on_click(cx.listener(|this, _ev, _win, cx| {
                            this.show_unplugged_gears = !this.show_unplugged_gears;
                            cx.notify();
                        }))
                        .child(SharedString::from(toggle_label)),
                );
            }
            gear_section = gear_section.child(header);

            let mut chips = div().flex().flex_wrap().items_center().gap(logical_px(6.0));

            let visible_gears = present_gears.iter().copied().chain(
                unplugged_gears
                    .iter()
                    .copied()
                    .filter(|_| self.show_unplugged_gears),
            );

            let mut count_rendered = 0usize;
            for g in visible_gears {
                count_rendered += 1;
                let gid = g.gear_id.clone();
                let next_enable = !g.held_by_us && !g.assigned_to_us;
                let tx = self.gear.cmd_tx.clone();
                let btn_label = format!("{} · {}", g.name, g.phase_label);
                chips = chips.child(
                    CreoButton::new(
                        SharedString::from(format!("gear-{gid}")),
                        SharedString::from(btn_label),
                    )
                    .variant(CreoButtonVariant::Secondary)
                    .size(CreoButtonSize::S)
                    .selected(g.held_by_us)
                    .disabled(!g.present)
                    .on_click(move |_ev, _win, _cx| {
                        let _ = tx.send(GearUiCommand::SetGearEnabled {
                            gear_id: gid.clone(),
                            enabled: next_enable,
                        });
                    }),
                );
                if let Some(err) = &g.luau_error {
                    chips = chips.child(
                        CreoPill::new(SharedString::from(format!("Luau: {err}")))
                            .variant(CreoPillVariant::Error)
                            .size(CreoPillSize::S),
                    );
                }
            }

            if count_rendered == 0 {
                chips = chips.child(
                    div()
                        .text_size(logical_px(11.0))
                        .text_color(to_rgba(theme.text_tertiary))
                        .child("接続中の物理機材はありません（USB / MIDI 接続で自動認識します）"),
                );
            }

            gear_section = gear_section.child(chips);
            drawer = drawer.child(gear_section);
        }

        // Row 3: Compact Theme Switcher
        drawer = drawer.child(
            CreoSelect::new("inspector-theme-select", theme_opts, theme_idx)
                .label("Inspector テーマ")
                .on_select(|idx, _win, cx| {
                    if let Some(&chosen) = CreoThemeId::ALL.get(*idx) {
                        cx.set_creo_theme_id(chosen);
                    }
                }),
        );

        drawer.with_panel_reveal(
            "latent-gear-theme-drawer",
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
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = cx.creo_theme();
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
                        this.tabs_core.state_mut(&surf).browsing_tree = false;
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
                    cx,
                ));
            }
        }
        out
    }

    fn render_field_strip(
        &mut self,
        surface: &SurfaceSnapshot,
        field: &LinkField,
        badge: Option<CreoKnobBadge>,
        hardware_cue: CreoSliderHardwareCue,
        ground_key: Option<&str>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.creo_theme();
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
                let tx_set = self.hub.cmd_tx.clone();
                let tx_rst = self.hub.cmd_tx.clone();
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
                .on_change(move |next, _win, _cx| {
                    let _ = tx_set.send(ControllerInbound::SurfaceCmd {
                        surface: surf_set.clone(),
                        cmd: SurfaceInbound::Set {
                            id: fid_set.clone(),
                            value: json!(*next),
                        },
                    });
                })
                .on_reset(move |_win, _cx| {
                    let _ = tx_rst.send(ControllerInbound::SurfaceCmd {
                        surface: surf_rst.clone(),
                        cmd: SurfaceInbound::Reset {
                            id: Some(fid_rst.clone()),
                        },
                    });
                })
                .into_any_element()
            }
            "boolean" => {
                let checked = current_val
                    .and_then(Value::as_bool)
                    .or_else(|| field.initial.as_bool())
                    .unwrap_or(false);
                let tx = self.hub.cmd_tx.clone();
                let surf_sw = surf_id.clone();
                let fid_sw = fid.clone();
                CreoSwitch::new(SharedString::from(format!("sw-{surf_id}-{fid}")), checked)
                    .label(SharedString::from(field.label.clone()))
                    .knob_badge(badge)
                    .ground_key(ground_key_str)
                    .ground_accent(ground_accent)
                    .size(CreoSwitchSize::S)
                    .on_change(move |next, _win, _cx| {
                        let _ = tx.send(ControllerInbound::SurfaceCmd {
                            surface: surf_sw.clone(),
                            cmd: SurfaceInbound::Set {
                                id: fid_sw.clone(),
                                value: json!(*next),
                            },
                        });
                    })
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
                let tx = self.hub.cmd_tx.clone();
                let tx_rst = self.hub.cmd_tx.clone();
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
                .on_select(move |idx, _win, _cx| {
                    if let Some(chosen) = opts_for_cb.get(*idx) {
                        let _ = tx.send(ControllerInbound::SurfaceCmd {
                            surface: surf_sel.clone(),
                            cmd: SurfaceInbound::Set {
                                id: fid_sel.clone(),
                                value: json!(chosen),
                            },
                        });
                    }
                })
                .on_reset(move |_win, _cx| {
                    let _ = tx_rst.send(ControllerInbound::SurfaceCmd {
                        surface: surf_rst.clone(),
                        cmd: SurfaceInbound::Reset {
                            id: Some(fid_rst.clone()),
                        },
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

        // Flat Ground strip with Figure left-margin accent bar only when `modified == true`.
        let hover_bg = to_rgba(theme.surface_bg_subtle).alpha(0.6);
        let row_bg = if modified {
            to_rgba(theme.brand_primary_subtle).alpha(0.22)
        } else {
            to_rgba(theme.surface_bg_base).alpha(0.0)
        };
        let accent_bar = if modified {
            to_rgba(theme.brand_primary)
        } else {
            to_rgba(theme.surface_bg_base).alpha(0.0)
        };

        div()
            .w_full()
            .relative()
            .pl(logical_px(14.0))
            .pr(logical_px(14.0))
            .py(logical_px(7.0))
            .bg(row_bg)
            .border_b_1()
            .border_color(to_rgba(theme.surface_border_subtle).alpha(0.45))
            .hover(move |s| s.bg(hover_bg))
            .child(
                div()
                    .absolute()
                    .left(logical_px(0.0))
                    .top(logical_px(4.0))
                    .bottom(logical_px(4.0))
                    .w(logical_px(2.0))
                    .rounded(logical_px(2.0))
                    .bg(accent_bar),
            )
            .child(control_el)
            .into_any_element()
    }

    fn render_theme_designer_center(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.creo_theme();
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

            let mut swatch_columns = div()
                .w_full()
                .flex()
                .items_center()
                .gap(logical_px(5.0));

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
            let mut pills = div().flex().flex_shrink_0().items_center().gap(logical_px(2.5));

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
                    this.theme_designer.selected_slot = if this.theme_designer.selected_slot == Some(slot) {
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
                                        SharedString::from(format!("td-slot-rst-{}", slot.css_var())),
                                        "導出値に戻す",
                                    )
                                    .variant(CreoButtonVariant::Ghost)
                                    .size(CreoButtonSize::S)
                                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                                        this.theme_designer.current_overrides_mut().clear(slot);
                                        this.sync_theme_live_preview(cx);
                                        cx.notify();
                                    })),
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

    fn render_theme_designer_dock(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.creo_theme();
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
                            .child(SharedString::from(format!("protocol/themes/{base_slug}.kdl"))),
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
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    this.save_protocol_kdl_and_build(cx);
                                })),
                            )
                            .child(
                                CreoButton::new("td-copy-kdl", "KDL コピー")
                                    .variant(CreoButtonVariant::Secondary)
                                    .size(CreoButtonSize::S)
                                    .on_click(cx.listener(|this, _ev, _win, cx| {
                                        let slug = this.theme_designer.family_base_slug();
                                        let kdl = this.theme_designer.spec.to_kdl_string();
                                        cx.write_to_clipboard(ClipboardItem::new_string(kdl));
                                        this.theme_designer.status_notice = Some((
                                            true,
                                            format!("✓ {slug}.kdl をコピーしました"),
                                        ));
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

    fn render_mini_float_hud(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.creo_theme();
        let active_surface = self.current_surface();
        let theme_active = self.theme_designer.active;

        let (app_label, is_live, scope_label, change_count, bank_idx, bank_count, surf_opt) =
            if let Some(surf) = active_surface {
                let surf_id = surf.surface.clone();
                let changes = collect_review_changes(&surf).len();
                #[cfg(feature = "midi-io")]
                let roto_held = self.roto_is_held();
                #[cfg(not(feature = "midi-io"))]
                let roto_held = false;
                let (scope, b_idx, b_cnt) = {
                    let st = self.tabs_core.state_mut(&surf_id);
                    let kf = st.knob_fields(&surf, roto_held);
                    let b_cnt = st.bank.bank_count(kf.len());
                    let b_idx = st.bank.clamped_bank_index(kf.len());
                    let sc = if theme_active {
                        "Theme".to_string()
                    } else if st.bank.tab == InspectorTab::Global {
                        "Global".to_string()
                    } else {
                        surf.selection
                            .as_ref()
                            .map(|s| s.target_id.clone())
                            .unwrap_or_else(|| "部品".to_string())
                    };
                    (sc, b_idx, b_cnt)
                };
                (
                    surf.app.clone(),
                    surf.mode == EditorMode::On,
                    scope,
                    changes,
                    b_idx,
                    b_cnt,
                    Some(surf),
                )
            } else {
                (
                    if theme_active {
                        "ThemeDesigner".to_string()
                    } else {
                        "待機中".to_string()
                    },
                    theme_active && self.theme_designer.live_preview,
                    if theme_active {
                        self.theme_designer.mode.label().to_string()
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
            let next_mode = if is_live {
                EditorMode::Off
            } else {
                EditorMode::On
            };
            let tx_mode = self.hub.cmd_tx.clone();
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
                    .on_click(cx.listener(move |_this, _ev, _win, _cx| {
                        let _ = tx_mode.send(ControllerInbound::SurfaceCmd {
                            surface: surf_for_mode.clone(),
                            cmd: SurfaceInbound::Mode { mode: next_mode },
                        });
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
            .child(
                CreoTitlebarButton::new("mini-hud-expand", CreoIconName::ExternalLink)
                    .aria_label("通常サイズへ戻す")
                    .on_click(cx.listener(|this, _ev, _win, cx| {
                        this.toggle_mini_float(cx);
                    })),
            );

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
            let surf_prev = surf.surface.clone();
            let surf_next = surf.surface.clone();
            let surf_send = surf.surface.clone();
            let picking_now = surf.picking;
            let tx_pick = self.hub.cmd_tx.clone();
            let standalone = matches!(self.hub_snap.mode, HubConnectionMode::StandaloneServer { .. });

            let mut left_actions = div()
                .flex()
                .items_center()
                .gap(logical_px(4.0))
                .child(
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
                            .on_click(cx.listener(move |this, _ev, _win, cx| {
                                #[cfg(feature = "midi-io")]
                                let roto_held = this.roto_is_held();
                                #[cfg(not(feature = "midi-io"))]
                                let roto_held = false;
                                if let Some(s) = this
                                    .hub_snap
                                    .surfaces
                                    .iter()
                                    .find(|x| x.surface == surf_prev)
                                    .cloned()
                                {
                                    let st = this.tabs_core.state_mut(&surf_prev);
                                    let len = st.knob_fields(&s, roto_held).len();
                                    st.bank.step_bank(-1, len);
                                }
                                cx.notify();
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
                            .on_click(cx.listener(move |this, _ev, _win, cx| {
                                #[cfg(feature = "midi-io")]
                                let roto_held = this.roto_is_held();
                                #[cfg(not(feature = "midi-io"))]
                                let roto_held = false;
                                if let Some(s) = this
                                    .hub_snap
                                    .surfaces
                                    .iter()
                                    .find(|x| x.surface == surf_next)
                                    .cloned()
                                {
                                    let st = this.tabs_core.state_mut(&surf_next);
                                    let len = st.knob_fields(&s, roto_held).len();
                                    st.bank.step_bank(1, len);
                                }
                                cx.notify();
                            })),
                    );
            }

            let send_btn = CreoButton::new(
                "mini-hud-send",
                if standalone { "コピー" } else { "送信" },
            )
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
                .child(
                    CreoButton::new("mini-hud-restore-standby", "通常表示へ")
                        .variant(CreoButtonVariant::Ghost)
                        .size(CreoButtonSize::S)
                        .on_click(cx.listener(|this, _ev, _win, cx| {
                            this.toggle_mini_float(cx);
                        })),
                );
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
impl Drop for InspectorView {
    fn drop(&mut self) {
        let _ = self.gear.cmd_tx.send(GearUiCommand::Shutdown);
    }
}

impl Render for InspectorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.pending_window_activate {
            self.pending_window_activate = false;
            window.activate_window();
        }
        if self.mini_float_saved_rect.is_some() {
            return CreoEdgeShell::new()
                .id("creo-inspector-shell")
                .center(self.render_mini_float_hud(cx));
        }

        let theme = cx.creo_theme();
        let reduced_motion = cx.creo_reduced_motion();
        let roto_held = self.roto_is_held();
        let any_gear_held = self.any_gear_held();
        let active_id = self.active_surface_id();
        let active_surface = self.current_surface();

        // ──────────────────────────────────────────────────────────────────────
        // 1. UP EDGE: Unified CreoTitlebar (Parallel Process Tabs + Latent Gear Trigger)
        // ──────────────────────────────────────────────────────────────────────
        let tab_descriptors =
            build_surface_tab_descriptors(&self.hub_snap.surfaces, active_id.as_deref());

        if tab_descriptors.len() <= 1 {
            self.surface_picker_open = false;
        }

        let mut titlebar = CreoTitlebar::new().id("inspector-titlebar");
        if tab_descriptors.is_empty() {
            let conn_state = match &self.hub_snap.mode {
                HubConnectionMode::VpControllerPeer { .. }
                | HubConnectionMode::StandaloneServer { .. } => PresenceState::Online,
                HubConnectionMode::Connecting => PresenceState::Reconnecting,
                HubConnectionMode::Disconnected { .. } => PresenceState::Offline,
            };
            titlebar = titlebar
                .title("Creo Inspector")
                .left_child(PresenceDot::new("idle-hub-dot", conn_state).diameter(7.0));
        } else if let Some(active_desc) = tab_descriptors
            .iter()
            .find(|d| d.tier == SurfaceTabVisualTier::ActiveFigure)
            .or_else(|| tab_descriptors.first())
        {
            let has_multiple = tab_descriptors.len() > 1;
            let picker_open = self.surface_picker_open;
            let hover_bg = to_rgba(theme.surface_bg_emphasis);
            let dot_color = if active_desc.is_mode_on {
                to_rgba(theme.brand_primary)
            } else {
                to_rgba(theme.text_tertiary).alpha(0.5)
            };
            let mut switcher = div()
                .id("titlebar-surface-switcher")
                .aria_label(SharedString::from(format!(
                    "対象アプリ: {}",
                    active_desc.display_title
                )))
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
                        .child(SharedString::from(active_desc.display_title.clone())),
                );

            if has_multiple {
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
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        this.surface_picker_open = !picker_open;
                        if this.surface_picker_open {
                            this.latent_drawer_open = false;
                        }
                        cx.notify();
                    }));
            }

            titlebar = titlebar.left(switcher);
        }

        // Right Titlebar Cluster (strict 56px budget at 380px min width: 2 compact icons only)
        let alert_banner: Option<(CreoPillVariant, String)> =
            if let HubConnectionMode::Disconnected { reason } = &self.hub_snap.mode {
                Some((CreoPillVariant::Warning, reason.clone()))
            } else {
                self.any_luau_error()
                    .map(|luau_err| (CreoPillVariant::Error, format!("Luau Error: {luau_err}")))
            };

        {
            let drawer_open = self.latent_drawer_open;
            let gear_pill = self.titlebar_gear_pill();
            let gear_active = gear_pill.as_ref().is_some_and(|(_, active)| *active);
            let gear_aria = match &gear_pill {
                Some((summary, true)) => format!("物理機材・テーマ設定 ({summary} 連動中)"),
                Some((summary, false)) => format!("物理機材・テーマ設定 ({summary})"),
                None => "物理機材・テーマ設定".to_owned(),
            };
            let gear_btn = CreoTitlebarButton::new("toggle-latent-drawer", CreoIconName::Faders)
                .aria_label(gear_aria)
                .active(drawer_open || gear_active)
                .on_click(cx.listener(move |this, _ev, _win, cx| {
                    this.latent_drawer_open = !drawer_open;
                    if this.latent_drawer_open {
                        this.surface_picker_open = false;
                    }
                    cx.notify();
                }));
            titlebar = titlebar.right_child(gear_btn);
        }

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

        let mut up_stack = div().w_full().flex().flex_col().child(titlebar);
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
        if self.surface_picker_open && tab_descriptors.len() > 1 {
            up_stack = up_stack.child(
                div()
                    .w_full()
                    .px(logical_px(10.0))
                    .py(logical_px(6.0))
                    .bg(to_rgba(theme.surface_bg_subtle))
                    .border_b_1()
                    .border_color(to_rgba(theme.surface_border_subtle))
                    .flex()
                    .flex_col()
                    .gap(logical_px(4.0))
                    .children(
                        tab_descriptors
                            .iter()
                            .map(|d| self.render_process_tab(d, cx)),
                    ),
            );
        }
        if self.latent_drawer_open {
            up_stack = up_stack.child(self.render_latent_drawer(cx));
        }

        // ──────────────────────────────────────────────────────────────────────
        // 2. EMPTY WAITING STATE (When 0 target processes are connected)
        // ──────────────────────────────────────────────────────────────────────
        let Some(surf) = active_surface else {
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
                                this.theme_designer.active = false;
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
                let center = self.render_theme_designer_center(cx);
                let dock = self.render_theme_designer_dock(cx);
                return CreoEdgeShell::new()
                    .id("creo-inspector-shell")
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
                .id("creo-inspector-shell")
                .up_edge(up_stack)
                .center(empty_center);
        };

        // ──────────────────────────────────────────────────────────────────────
        // 3. ACTIVE PROCESS TAB: Context Strip + Flat Parameter List + Conditional Send Dock
        // ──────────────────────────────────────────────────────────────────────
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

        let change_count = collect_review_changes(&surf).len();
        if change_count == 0 {
            self.tabs_core.state_mut(&surf_id).modified_only = false;
        }

        let (
            current_scope,
            modified_only,
            search_open,
            bank_count,
            bank_idx,
            badge_by_id,
            cue_by_id,
            ground_key_by_id,
            visible_fields,
            collapsed_groups,
            local_banner,
        ) = {
            let tab_state = self.tabs_core.state_mut(&surf_id);
            tab_state.sync_remote_selection(
                surf.selection.as_ref().map(|s| s.target_id.as_str()),
                surf.picking,
            );
            let kf = tab_state.knob_fields(&surf, roto_held);
            let slice = tab_state.bank.active_bank_slice(&kf);
            tab_state.bank.sync_bank_slots(&slice, &surf);
            let b_count = tab_state.bank.bank_count(kf.len());
            let b_idx = tab_state.bank.clamped_bank_index(kf.len());

            // Canonical ROTO LCD / Ground UI key map derived from the exact same `roto_kf` slice as `build_roto_seat_specs`.
            let roto_kf = tab_state.knob_fields(&surf, true);
            let ground_keys = build_ground_key_map(&roto_kf, &surf.fields);

            let mut badges: HashMap<String, CreoKnobBadge> = HashMap::new();
            let mut cues: HashMap<String, CreoSliderHardwareCue> = HashMap::new();
            if any_gear_held {
                for (slot_i, f) in slice.iter().enumerate() {
                    let pickup_slot = &tab_state.bank.pickup[slot_i];
                    let armed = roto_held || pickup_slot.armed;
                    if let Some(b) = CreoKnobBadge::new((slot_i + 1) as u8, armed) {
                        badges.insert(f.id.clone(), b);
                    }
                    let cue = if roto_held {
                        let spec = slider_spec_for(f);
                        let centre_indent =
                            spec.min < 0.0 && (spec.min + spec.max).abs() < 1e-6;
                        CreoSliderHardwareCue::Motorized { centre_indent }
                    } else {
                        CreoSliderHardwareCue::Pickup {
                            armed: pickup_slot.armed,
                            physical_norm: pickup_slot.last_knob_norm,
                        }
                    };
                    cues.insert(f.id.clone(), cue);
                }
            }

            let filtered: Vec<LinkField> = tab_state
                .filtered_fields(&surf)
                .into_iter()
                .cloned()
                .collect();

            (
                tab_state.bank.tab,
                tab_state.modified_only,
                tab_state.search_open,
                b_count,
                b_idx,
                badges,
                cues,
                ground_keys,
                filtered,
                tab_state.collapsed_groups.clone(),
                tab_state.local_banner.clone(),
            )
        };

        // ──────────────────────────────────────────────────────────────────────
        // Narrow 1/3-Screen Header (2 fixed single-line strips, zero wrapping):
        //   Row 2 (28px): [● Live/Standby] + Breadcrumb + Right Tools (Pick / Bank / Search)
        //   Row 3 (30px): Full-width horizontal-scroll parallel tabs (Global + components)
        // ──────────────────────────────────────────────────────────────────────
        let browsing_tree = self.tabs_core.state_mut(&surf_id).browsing_tree;
        let is_live = surf.mode == EditorMode::On;
        let surf_for_mode = surf_id.clone();
        let tx_mode = self.hub.cmd_tx.clone();
        let status_bg = if is_live {
            to_rgba(theme.surface_bg_subtle)
        } else {
            to_rgba(theme.surface_bg_subtle).alpha(0.0)
        };
        let status_fg = if is_live {
            to_rgba(theme.text_secondary)
        } else {
            to_rgba(theme.text_tertiary)
        };
        let status_hover_bg = to_rgba(theme.surface_bg_emphasis);

        let status_chip = div()
            .id("inspector-status-toggle")
            .role(Role::Button)
            .aria_label(if is_live {
                "Creo Inspector 稼働中（クリックで待機へ切替）"
            } else {
                "Creo Inspector 待機中（クリックで起動）"
            })
            .cursor_pointer()
            .flex_shrink_0()
            .h(logical_px(22.0))
            .px(logical_px(6.0))
            .rounded(logical_px(5.0))
            .bg(status_bg)
            .border_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .hover(move |s| s.bg(status_hover_bg))
            .flex()
            .items_center()
            .gap(logical_px(4.0))
            .child(
                PresenceDot::new(
                    "inspector-status-dot",
                    if is_live {
                        PresenceState::Online
                    } else {
                        PresenceState::Offline
                    },
                )
                .diameter(6.0),
            )
            .child(
                div()
                    .font(cx.resolve_creo_mono_font())
                    .text_size(logical_px(10.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(status_fg)
                    .child(if is_live { "Live" } else { "Standby" }),
            )
            .on_click(cx.listener(move |_this, _ev, _win, _cx| {
                let _ = tx_mode.send(ControllerInbound::SurfaceCmd {
                    surface: surf_for_mode.clone(),
                    cmd: SurfaceInbound::Mode {
                        mode: if is_live {
                            EditorMode::Off
                        } else {
                            EditorMode::On
                        },
                    },
                });
            }));

        let breadcrumbs = build_breadcrumbs(&surf, current_scope, browsing_tree);
        let effective_sel = if current_scope == InspectorTab::Component && !browsing_tree {
            surf.selection.as_ref()
        } else {
            None
        };
        let mut crumb_trail = div()
            .flex()
            .items_center()
            .gap(logical_px(2.0))
            .flex_1()
            .min_w_0()
            .overflow_hidden();

        let crumb_hover_bg = to_rgba(theme.surface_bg_emphasis);
        let crumb_hover_fg = to_rgba(theme.text_primary);
        for (idx, item) in breadcrumbs.into_iter().enumerate() {
            if idx > 0 {
                crumb_trail = crumb_trail.child(
                    CreoIcon::new(CreoIconName::ChevronRight)
                        .size(CreoIconSize::Xs)
                        .color(to_rgba(theme.text_tertiary)),
                );
            }
            if let Some(action) = item.action {
                let surf_for_crumb = surf_id.clone();
                let tx_crumb = self.hub.cmd_tx.clone();
                let picking_now = surf.picking;
                crumb_trail = crumb_trail.child(
                    div()
                        .id(SharedString::from(format!("crumb-{surf_id}-{idx}")))
                        .role(Role::Button)
                        .cursor_pointer()
                        .px(logical_px(4.0))
                        .py(logical_px(1.0))
                        .rounded(logical_px(4.0))
                        .text_size(logical_px(11.0))
                        .text_color(to_rgba(theme.text_secondary))
                        .hover(move |s| s.bg(crumb_hover_bg).text_color(crumb_hover_fg))
                        .truncate()
                        .child(SharedString::from(item.label))
                        .on_click(cx.listener(move |this, _ev, _win, cx| {
                            this.theme_designer.active = false;
                            match &action {
                                BreadcrumbAction::SelectGlobal => {
                                    let st = this.tabs_core.state_mut(&surf_for_crumb);
                                    let prev_idx = st.bank.tab.index();
                                    st.set_tab(InspectorTab::Global);
                                    if prev_idx != 0 {
                                        this.last_deck_dir = deck_direction(Some(prev_idx), 0);
                                        this.deck_anim_seq = this.deck_anim_seq.wrapping_add(1);
                                    }
                                    #[cfg(feature = "midi-io")]
                                    this.push_hardware_projection();
                                }
                                BreadcrumbAction::ShowComponentTree => {
                                    let st = this.tabs_core.state_mut(&surf_for_crumb);
                                    st.set_tab(InspectorTab::Component);
                                    st.browsing_tree = true;
                                    if picking_now {
                                        st.pick_cancelled_locally = true;
                                        let _ = tx_crumb.send(ControllerInbound::SurfaceCmd {
                                            surface: surf_for_crumb.clone(),
                                            cmd: SurfaceInbound::Pick { active: false },
                                        });
                                    }
                                    #[cfg(feature = "midi-io")]
                                    this.push_hardware_projection();
                                }
                                BreadcrumbAction::SelectTreeNode(nid) => {
                                    let st = this.tabs_core.state_mut(&surf_for_crumb);
                                    st.set_tab(InspectorTab::Component);
                                    st.browsing_tree = false;
                                    let _ = tx_crumb.send(ControllerInbound::SurfaceCmd {
                                        surface: surf_for_crumb.clone(),
                                        cmd: SurfaceInbound::SelectNode { id: nid.clone() },
                                    });
                                }
                            }
                            cx.notify();
                        })),
                );
            } else {
                crumb_trail = crumb_trail.child(
                    div()
                        .px(logical_px(4.0))
                        .py(logical_px(1.0))
                        .text_size(logical_px(11.0))
                        .font_weight(if item.is_current {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if item.is_current {
                            to_rgba(theme.text_primary)
                        } else {
                            to_rgba(theme.text_secondary)
                        })
                        .truncate()
                        .child(SharedString::from(item.label)),
                );
            }
        }

        let is_picking = surf.picking;
        let surf_for_pick = surf_id.clone();
        let tx_pick = self.hub.cmd_tx.clone();
        let mut right_tools = div()
            .flex()
            .items_center()
            .gap(logical_px(2.0))
            .flex_shrink_0()
            .child(
                CreoTitlebarButton::new("ctx-pick-btn", CreoIconName::Crosshair)
                    .aria_label("画面から部品を選択 (Pick)")
                    .active(is_picking)
                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                        this.theme_designer.active = false;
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
            );

        if bank_count > 1 || any_gear_held {
            let surf_prev = surf_id.clone();
            let surf_next = surf_id.clone();
            right_tools = right_tools
                .child(
                    div()
                        .font(cx.resolve_creo_mono_font())
                        .text_size(logical_px(10.5))
                        .text_color(to_rgba(theme.text_tertiary))
                        .px(logical_px(3.0))
                        .child(SharedString::from(format!(
                            "{}/{}",
                            if bank_count == 0 { 0 } else { bank_idx + 1 },
                            bank_count
                        ))),
                )
                .child(
                    CreoTitlebarButton::new("ctx-bank-prev", CreoIconName::ChevronLeft)
                        .aria_label("前のバンク")
                        .disabled(bank_idx == 0)
                        .on_click(cx.listener(move |this, _ev, _win, cx| {
                            if let Some(s) = this.current_surface() {
                                let rh = this.roto_is_held();
                                let st = this.tabs_core.state_mut(&surf_prev);
                                let len = st.knob_fields(&s, rh).len();
                                st.bank.step_bank(-1, len);
                                #[cfg(feature = "midi-io")]
                                this.push_hardware_projection();
                                cx.notify();
                            }
                        })),
                )
                .child(
                    CreoTitlebarButton::new("ctx-bank-next", CreoIconName::ChevronRight)
                        .aria_label("次のバンク")
                        .disabled(bank_idx + 1 >= bank_count)
                        .on_click(cx.listener(move |this, _ev, _win, cx| {
                            if let Some(s) = this.current_surface() {
                                let rh = this.roto_is_held();
                                let st = this.tabs_core.state_mut(&surf_next);
                                let len = st.knob_fields(&s, rh).len();
                                st.bank.step_bank(1, len);
                                #[cfg(feature = "midi-io")]
                                this.push_hardware_projection();
                                cx.notify();
                            }
                        })),
                );
        }

        let surf_for_search_btn = surf_id.clone();
        let search_input_for_clear = search_input.clone();
        right_tools = right_tools.child(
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

        let status_crumb_bar = div()
            .w_full()
            .h(logical_px(28.0))
            .px(logical_px(10.0))
            .bg(to_rgba(theme.surface_bg_base))
            .border_b_1()
            .border_color(to_rgba(theme.surface_border_subtle))
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(logical_px(6.0))
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(status_chip)
                    .child(crumb_trail),
            )
            .child(right_tools);

        up_stack = up_stack.child(status_crumb_bar);

        // Row 3 (30px): Full-width single-row horizontal-scroll parallel tabs (`Global` + `Theme` + each component)
        let parallel_tabs = build_parallel_scope_tabs(
            &surf,
            current_scope,
            browsing_tree,
            self.theme_designer.active,
        );
        let tab_hover_bg = to_rgba(theme.surface_bg_emphasis);
        let tab_active_bg = to_rgba(theme.surface_surface);
        let tab_active_fg = readable_brand_text(&theme, theme.surface_surface);
        let tab_active_border = to_rgba(theme.surface_border_subtle);
        let tab_idle_fg = to_rgba(theme.text_secondary);

        let mut tabs_strip = div()
            .id(SharedString::from(format!("parallel-scope-tabs-{surf_id}")))
            .w_full()
            .h(logical_px(30.0))
            .px(logical_px(10.0))
            .bg(to_rgba(theme.surface_bg_subtle).alpha(0.35))
            .border_b_1()
            .border_color(to_rgba(theme.surface_border_subtle))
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

            tabs_strip =
                tabs_strip.child(pill.on_click(cx.listener(move |this, _ev, _win, cx| {
                    match &target {
                        ParallelScopeTabTarget::Theme => {
                            this.theme_designer.active = true;
                            this.sync_theme_live_preview(cx);
                        }
                        ParallelScopeTabTarget::Global => {
                            this.theme_designer.active = false;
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
                            this.push_hardware_projection();
                        }
                        ParallelScopeTabTarget::Node(nid) => {
                            this.theme_designer.active = false;
                            let st = this.tabs_core.state_mut(&surf_for_tab);
                            let prev_idx = st.bank.tab.index();
                            st.set_tab(InspectorTab::Component);
                            st.browsing_tree = false;
                            if prev_idx != 1 {
                                this.last_deck_dir = deck_direction(Some(prev_idx), 1);
                                this.deck_anim_seq = this.deck_anim_seq.wrapping_add(1);
                            }
                            let _ = tx_tab.send(ControllerInbound::SurfaceCmd {
                                surface: surf_for_tab.clone(),
                                cmd: SurfaceInbound::SelectNode { id: nid.clone() },
                            });
                            #[cfg(feature = "midi-io")]
                            this.push_hardware_projection();
                        }
                        ParallelScopeTabTarget::AllComponents => {
                            this.theme_designer.active = false;
                            let st = this.tabs_core.state_mut(&surf_for_tab);
                            let prev_idx = st.bank.tab.index();
                            st.set_tab(InspectorTab::Component);
                            st.browsing_tree = true;
                            if prev_idx != 1 {
                                this.last_deck_dir = deck_direction(Some(prev_idx), 1);
                                this.deck_anim_seq = this.deck_anim_seq.wrapping_add(1);
                            }
                            #[cfg(feature = "midi-io")]
                            this.push_hardware_projection();
                        }
                    }
                    cx.notify();
                })));
        }

        up_stack = up_stack.child(tabs_strip);

        if self.theme_designer.active {
            let center = self.render_theme_designer_center(cx);
            let dock = self.render_theme_designer_dock(cx);
            return CreoEdgeShell::new()
                .id("creo-inspector-shell")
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

        // Build Flat Center List Items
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
            let strip = self.render_field_strip(&surf, field, badge, cue, gkey, window, cx);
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

                if is_vp_hub && !self.hub_snap.lanes.is_empty() {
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
                        let lane_opts: Vec<SharedString> = self
                            .hub_snap
                            .lanes
                            .iter()
                            .cloned()
                            .map(SharedString::from)
                            .collect();
                        let lane_idx = resolved_lane
                            .as_deref()
                            .and_then(|cur| self.hub_snap.lanes.iter().position(|l| l == cur))
                            .unwrap_or(0);
                        let lanes_for_cb = self.hub_snap.lanes.clone();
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
            .id("creo-inspector-shell")
            .up_edge(up_stack)
            .center(center_stage)
            .down_edge_opt(down_dock_opt)
    }
}
