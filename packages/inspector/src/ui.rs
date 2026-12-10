//! GPUI native Inspector window view (`InspectorView`) built on `creo-ui-gpui` 12 primitives.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::collections::HashMap;
use std::time::Duration;

use creo_ui_gpui::{
    CreoAppThemeExt, CreoButton, CreoButtonSize, CreoButtonVariant, CreoColorSwatch, CreoInput,
    CreoKnobBadge, CreoListGap, CreoPill, CreoPillSize, CreoPillVariant, CreoScrollList,
    CreoSegmented, CreoSegmentedSize, CreoSelect, CreoSlider, CreoSurface, CreoSwitch,
    CreoSwitchSize, PresenceDot, PresenceState, SurfaceElevation, SurfacePadding, logical_px,
    to_rgba, tokens,
};
use gpui::{
    AnyElement, AppContext, ClipboardItem, Context, Entity, Focusable, IntoElement, ParentElement,
    Render, ScrollHandle, SharedString, Styled, Window, div,
};
use serde_json::{Value, json};

use crate::{
    bank::{
        BankController, InspectorTab, collect_review_changes, field_number_value, slider_spec_for,
    },
    hub::{HubConnectionMode, HubHandle, HubStateSnapshot},
    protocol::{
        ControllerInbound, EditorMode, LinkField, LinkTreeNode, SurfaceInbound, SurfaceSnapshot,
        format_review_markdown,
    },
};

#[cfg(feature = "midi-io")]
use crate::{
    bank::{BANK_SIZE, to_roto_param_spec},
    gear_bridge::{GearBridgeHandle, GearBridgeSnapshot, GearHardwareEvent, GearUiCommand},
    luau::{ScriptAction, ScriptEditorState},
};

pub struct InspectorView {
    hub: HubHandle,
    hub_snap: HubStateSnapshot,
    #[cfg(feature = "midi-io")]
    gear: GearBridgeHandle,
    #[cfg(feature = "midi-io")]
    gear_snap: GearBridgeSnapshot,
    bank: BankController,
    selected_surface_idx: usize,
    selected_lane_idx: usize,
    scroll: ScrollHandle,
    review_note_input: Entity<CreoInput>,
    field_inputs: HashMap<String, Entity<CreoInput>>,
    local_banner: Option<String>,
}

impl InspectorView {
    pub fn new(
        hub: HubHandle,
        #[cfg(feature = "midi-io")] gear: GearBridgeHandle,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hub_snap = hub.state_rx.borrow().clone();
        #[cfg(feature = "midi-io")]
        let gear_snap = gear.state_rx.borrow().clone();

        let weak = cx.weak_entity();
        let review_note_input = cx.new(|cx| {
            CreoInput::new(
                "1 行メモを添えて Agent へ送信（例: 余白を token に反映して）…",
                cx,
            )
            .on_submit(move |_text, window, cx| {
                let _ = weak.update(cx, |this, cx| {
                    this.submit_review(window, cx);
                });
            })
        });

        // Background reactive poller syncing Hub watch & LNX/MIDI hardware events into GPUI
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

        Self {
            hub,
            hub_snap,
            #[cfg(feature = "midi-io")]
            gear,
            #[cfg(feature = "midi-io")]
            gear_snap,
            bank: BankController::default(),
            selected_surface_idx: 0,
            selected_lane_idx: 0,
            scroll: ScrollHandle::new(),
            review_note_input,
            field_inputs: HashMap::new(),
            local_banner: None,
        }
    }

    fn current_surface(&self) -> Option<&SurfaceSnapshot> {
        if self.hub_snap.surfaces.is_empty() {
            return None;
        }
        if let Some(active_id) = &self.hub_snap.active_surface
            && let Some(pos) = self
                .hub_snap
                .surfaces
                .iter()
                .position(|s| &s.surface == active_id)
        {
            return self.hub_snap.surfaces.get(pos);
        }
        let idx = self
            .selected_surface_idx
            .min(self.hub_snap.surfaces.len() - 1);
        self.hub_snap.surfaces.get(idx)
    }

    #[cfg(feature = "midi-io")]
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

    fn poll_external_updates(&mut self, cx: &mut Context<Self>) {
        let mut dirty = false;

        if self.hub.state_rx.has_changed().unwrap_or(false) {
            self.hub_snap = self.hub.state_rx.borrow_and_update().clone();
            if let Some(active_lane) = &self.hub_snap.active_lane
                && let Some(pos) = self.hub_snap.lanes.iter().position(|l| l == active_lane)
            {
                self.selected_lane_idx = pos;
            }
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
                        self.send_surface_cmd(
                            &s.surface.clone(),
                            SurfaceInbound::Mode { mode: next },
                        );
                    }
                }
                ScriptAction::TogglePick => {
                    if let Some(s) = self.current_surface() {
                        let next = !s.picking;
                        self.send_surface_cmd(
                            &s.surface.clone(),
                            SurfaceInbound::Pick { active: next },
                        );
                    }
                }
                ScriptAction::StepEditorTab(delta) => {
                    self.bank.step_tab(delta);
                }
                ScriptAction::StepEditorBank(delta) => {
                    let len = self
                        .current_surface()
                        .map_or(0, |s| self.bank.knob_fields(s, self.roto_is_held()).len());
                    self.bank.step_bank(delta, len);
                }
                ScriptAction::SetEditorKnob { slot, value } => {
                    let idx = (slot.saturating_sub(1)) as usize;
                    if let Some(surf) = self.current_surface().cloned() {
                        let kf = self.bank.knob_fields(&surf, false);
                        let slice = self.bank.active_bank_slice(&kf);
                        if let Some(field) = slice.get(idx) {
                            let cur = surf.values.get(&field.id);
                            if let Some(next_val) =
                                self.bank.apply_pickup_knob(idx, value, field, cur)
                            {
                                self.send_surface_cmd(
                                    &surf.surface,
                                    SurfaceInbound::Set {
                                        id: field.id.clone(),
                                        value: next_val,
                                    },
                                );
                            }
                        }
                    }
                }
                ScriptAction::SendEditorReview => {
                    self.dispatch_review_headless(cx);
                }
                ScriptAction::ResetAll => {
                    self.field_inputs.clear();
                    if let Some(s) = self.current_surface() {
                        self.send_surface_cmd(
                            &s.surface.clone(),
                            SurfaceInbound::Reset { id: None },
                        );
                    }
                }
                ScriptAction::StepSurface(delta) => {
                    let count = self.hub_snap.surfaces.len();
                    if count > 0 {
                        let next = (self.selected_surface_idx as i32 + delta)
                            .rem_euclid(count as i32) as usize;
                        self.selected_surface_idx = next;
                        if let Some(s) = self.hub_snap.surfaces.get(next) {
                            let _ = self.hub.cmd_tx.send(ControllerInbound::Focus {
                                surface: s.surface.clone(),
                            });
                        }
                    }
                }
                _ => {}
            },
            GearHardwareEvent::RotoTouch { slot, pressed } => {
                self.bank.set_roto_touch(slot as usize, pressed);
            }
            GearHardwareEvent::RotoBankStep(delta) => {
                let len = self
                    .current_surface()
                    .map_or(0, |s| self.bank.knob_fields(s, true).len());
                self.bank.step_bank(delta, len);
            }
            GearHardwareEvent::RotoKnob { slot, value } => {
                let idx = slot as usize;
                if let Some(surf) = self.current_surface().cloned() {
                    let kf = self.bank.knob_fields(&surf, true);
                    let slice = self.bank.active_bank_slice(&kf);
                    if let Some(field) = slice.get(idx)
                        && let Some(next_val) = self.bank.apply_roto_knob(idx, value, field)
                    {
                        self.send_surface_cmd(
                            &surf.surface,
                            SurfaceInbound::Set {
                                id: field.id.clone(),
                                value: next_val,
                            },
                        );
                    }
                }
            }
        }
    }

    #[cfg(feature = "midi-io")]
    fn push_hardware_projection(&mut self) {
        let roto_held = self.roto_is_held();
        let surface_opt = self.current_surface().cloned();
        let (editor_state, roto_bank) = if let Some(surf) = &surface_opt {
            let kf = self.bank.knob_fields(surf, roto_held);
            let slice = self.bank.active_bank_slice(&kf);
            self.bank.sync_bank_slots(&slice, surf);
            let count = self.bank.bank_count(kf.len());
            let idx = self.bank.clamped_bank_index(kf.len());
            let changes = collect_review_changes(surf);
            let mut armed_slots = [false; 8];
            for (i, slot) in self.bank.pickup.iter().enumerate() {
                armed_slots[i] = roto_held || slot.armed;
            }
            let mut specs = Vec::with_capacity(BANK_SIZE);
            for i in 0..BANK_SIZE {
                let spec = slice
                    .get(i)
                    .and_then(|f| to_roto_param_spec(f, surf.values.get(&f.id)));
                specs.push(spec);
            }
            (
                ScriptEditorState {
                    open: surf.mode == EditorMode::On,
                    picking: surf.picking,
                    section: Some(self.bank.tab.label().into()),
                    bank_index: if count == 0 { 0 } else { idx + 1 },
                    bank_count: count,
                    has_prev_bank: idx > 0,
                    has_next_bank: count > 0 && idx + 1 < count,
                    change_count: changes.len(),
                    armed_slots,
                },
                specs,
            )
        } else {
            (ScriptEditorState::default(), vec![None; 8])
        };

        let _ = self.gear.cmd_tx.send(GearUiCommand::SyncEditorState {
            editor: editor_state,
            roto_bank,
            roto_touched: self.bank.roto_touched,
        });
    }

    fn dispatch_review_headless(&mut self, cx: &mut Context<Self>) {
        let Some(surf) = self.current_surface().cloned() else {
            return;
        };
        let note = self.review_note_input.read(cx).text().to_string();
        let changes = collect_review_changes(&surf);
        if changes.is_empty() && note.trim().is_empty() {
            self.local_banner = Some("変更または 1 行メモを入力してから送信してください".into());
            return;
        }
        let target_lane = self
            .hub_snap
            .lanes
            .get(self.selected_lane_idx)
            .cloned()
            .or_else(|| self.hub_snap.active_lane.clone());
        let md = format_review_markdown(
            &surf.app,
            &surf.surface,
            &note,
            surf.selection.as_ref(),
            &changes,
        );
        cx.write_to_clipboard(ClipboardItem::new_string(md));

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
            self.local_banner =
                Some("VP wire へ送信しました（クリップボードにも控えコピー済）".into());
        } else {
            self.local_banner = Some("✓ Review Markdown をクリップボードへコピーしました".into());
        }
    }

    fn submit_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dispatch_review_headless(cx);
        self.review_note_input.update(cx, |input, cx| {
            input.set_text("", window, cx);
        });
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

    fn render_tree_nodes(
        &self,
        surface_id: &str,
        nodes: &[LinkTreeNode],
        depth: usize,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = cx.creo_theme();
        let mut out = Vec::new();
        for node in nodes {
            let nid = node.id.clone();
            let surf = surface_id.to_string();
            let label = if node.count > 1 {
                format!(
                    "{}{} ×{} ({} knobs)",
                    "  ".repeat(depth),
                    node.label,
                    node.count,
                    node.knob_count
                )
            } else {
                format!(
                    "{}{} ({} knobs)",
                    "  ".repeat(depth),
                    node.label,
                    node.knob_count
                )
            };
            let cmd_tx = self.hub.cmd_tx.clone();
            out.push(
                CreoButton::new(
                    SharedString::from(format!("tree-{surf}-{nid}")),
                    SharedString::from(label),
                )
                .variant(CreoButtonVariant::Secondary)
                .size(CreoButtonSize::S)
                .on_click(move |_ev, _window, _cx| {
                    let _ = cmd_tx.send(ControllerInbound::SurfaceCmd {
                        surface: surf.clone(),
                        cmd: SurfaceInbound::SelectNode { id: nid.clone() },
                    });
                })
                .into_any_element(),
            );
            if !node.children.is_empty() {
                out.extend(self.render_tree_nodes(surface_id, &node.children, depth + 1, cx));
            }
        }
        let _ = theme;
        out
    }

    fn render_field_row(
        &mut self,
        surface: &SurfaceSnapshot,
        field: &LinkField,
        badge: Option<CreoKnobBadge>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let surf_id = surface.surface.clone();
        let fid = field.id.clone();
        let current_val = surface.values.get(&fid);

        match field.field_type.as_str() {
            "number" => {
                let spec = slider_spec_for(field);
                let num = field_number_value(field, current_val);
                let init_num = field.initial.as_f64().unwrap_or(num);
                let modified = (num - init_num).abs() > 1e-6;
                let tx_set = self.hub.cmd_tx.clone();
                let tx_rst = self.hub.cmd_tx.clone();
                let surf_set = surf_id.clone();
                let fid_set = fid.clone();
                CreoSlider::new(
                    SharedString::from(format!("sl-{surf_id}-{fid}")),
                    SharedString::from(field.label.clone()),
                    num,
                    spec,
                )
                .knob_badge(badge)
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
                        surface: surf_id.clone(),
                        cmd: SurfaceInbound::Reset {
                            id: Some(fid.clone()),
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
                CreoSwitch::new(SharedString::from(format!("sw-{surf_id}-{fid}")), checked)
                    .label(SharedString::from(field.label.clone()))
                    .size(CreoSwitchSize::M)
                    .on_change(move |next, _win, _cx| {
                        let _ = tx.send(ControllerInbound::SurfaceCmd {
                            surface: surf_id.clone(),
                            cmd: SurfaceInbound::Set {
                                id: fid.clone(),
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
                CreoSelect::new(
                    SharedString::from(format!("sel-{surf_id}-{fid}")),
                    opts,
                    sel_idx,
                )
                .label(SharedString::from(field.label.clone()))
                .knob_badge(badge)
                .on_select(move |idx, _win, _cx| {
                    if let Some(chosen) = opts_for_cb.get(*idx) {
                        let _ = tx.send(ControllerInbound::SurfaceCmd {
                            surface: surf_id.clone(),
                            cmd: SurfaceInbound::Set {
                                id: fid.clone(),
                                value: json!(chosen),
                            },
                        });
                    }
                })
                .into_any_element()
            }
            "color" => {
                let cur_str = current_val
                    .and_then(Value::as_str)
                    .or_else(|| field.initial.as_str())
                    .unwrap_or("");
                let input = self.ensure_text_input(&surf_id, field, cur_str, window, cx);
                div()
                    .flex()
                    .flex_col()
                    .gap(logical_px(tokens::SPACING_XS))
                    .child(
                        CreoColorSwatch::new(
                            SharedString::from(format!("col-{surf_id}-{fid}")),
                            SharedString::from(cur_str.to_string()),
                        )
                        .label(SharedString::from(field.label.clone())),
                    )
                    .child(input)
                    .into_any_element()
            }
            _ => {
                let cur_str = current_val
                    .and_then(Value::as_str)
                    .or_else(|| field.initial.as_str())
                    .unwrap_or("");
                let theme = cx.creo_theme();
                if field.field_type == "readonly-text" {
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                                .text_color(to_rgba(theme.text_secondary))
                                .child(SharedString::from(field.label.clone())),
                        )
                        .child(
                            div()
                                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                                .text_color(to_rgba(theme.text_primary))
                                .child(SharedString::from(cur_str.to_string())),
                        )
                        .into_any_element()
                } else {
                    let input = self.ensure_text_input(&surf_id, field, cur_str, window, cx);
                    div()
                        .flex()
                        .flex_col()
                        .gap(logical_px(tokens::SPACING_XS))
                        .child(
                            div()
                                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                                .text_color(to_rgba(theme.text_primary))
                                .child(SharedString::from(field.label.clone())),
                        )
                        .child(input)
                        .into_any_element()
                }
            }
        }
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
        let theme = cx.creo_theme();
        let theme_id = cx.creo_theme_id();
        let roto_held = self.roto_is_held();

        let (conn_state, conn_label, conn_variant) = match &self.hub_snap.mode {
            HubConnectionMode::VpControllerPeer { port } => (
                PresenceState::Online,
                format!("VP Hub :{port}"),
                CreoPillVariant::Success,
            ),
            HubConnectionMode::StandaloneServer { port } => (
                PresenceState::Online,
                format!("単体 Hub :{port}"),
                CreoPillVariant::Brand,
            ),
            HubConnectionMode::Connecting => (
                PresenceState::Reconnecting,
                "接続中…".into(),
                CreoPillVariant::Neutral,
            ),
            HubConnectionMode::Disconnected { reason } => (
                PresenceState::Offline,
                reason.clone(),
                CreoPillVariant::Warning,
            ),
        };

        // Top Bar: Status + Theme switcher + LNX Gear lease toggles
        let header_top = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(tokens::SPACING_S))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(logical_px(tokens::SPACING_XS))
                    .child(PresenceDot::new("hub-dot", conn_state))
                    .child(
                        div()
                            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_M))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(to_rgba(theme.text_primary))
                            .child("Creo Inspector"),
                    )
                    .child(
                        CreoPill::new(SharedString::from(conn_label))
                            .variant(conn_variant)
                            .size(CreoPillSize::S),
                    ),
            )
            .child(
                CreoButton::new(
                    "cycle-theme",
                    SharedString::from(format!("Theme: {}", theme_id.as_str())),
                )
                .variant(CreoButtonVariant::Ghost)
                .size(CreoButtonSize::S)
                .on_click(|_ev, _win, cx| {
                    cx.cycle_creo_theme();
                }),
            );

        #[cfg(feature = "midi-io")]
        let gear_bar = {
            let mut row = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(logical_px(tokens::SPACING_XS))
                .child(
                    CreoPill::new(SharedString::from(self.gear_snap.lnx_status.clone()))
                        .variant(if self.gear_snap.lnx_connected {
                            CreoPillVariant::Info
                        } else {
                            CreoPillVariant::Neutral
                        })
                        .size(CreoPillSize::S),
                );
            for g in &self.gear_snap.gears {
                let gid = g.gear_id.clone();
                let next_enable = !g.held_by_us && !g.assigned_to_us;
                let tx = self.gear.cmd_tx.clone();
                let btn_label = format!("{} · {}", g.name, g.phase_label);
                row = row.child(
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
                    row = row.child(
                        CreoPill::new(SharedString::from(format!("Luau err: {err}")))
                            .variant(CreoPillVariant::Error)
                            .size(CreoPillSize::S),
                    );
                }
            }
            row
        };
        #[cfg(not(feature = "midi-io"))]
        let gear_bar = div();

        let surface_clone = self.current_surface().cloned();

        // Surface Switcher + Mode ON/OFF + Pick toggle
        let surface_bar = if self.hub_snap.surfaces.is_empty() {
            div()
                .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                .text_color(to_rgba(theme.text_secondary))
                .child("接続中のアプリ（Surface）待機中 — DEV アプリまたは VP を開くと自動接続されます")
        } else {
            let labels: Vec<SharedString> = self
                .hub_snap
                .surfaces
                .iter()
                .map(|s| SharedString::from(format!("{} ({})", s.app, s.surface)))
                .collect();
            let active_idx = surface_clone
                .as_ref()
                .and_then(|cur| {
                    self.hub_snap
                        .surfaces
                        .iter()
                        .position(|s| s.surface == cur.surface)
                })
                .unwrap_or(0);
            let surfaces_for_cb = self.hub_snap.surfaces.clone();
            let hub_tx = self.hub.cmd_tx.clone();

            let mut controls_row = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(tokens::SPACING_S));
            if let Some(cur) = &surface_clone {
                let surf_id_mode = cur.surface.clone();
                let surf_id_pick = cur.surface.clone();
                let surf_id_clear = cur.surface.clone();
                let tx_mode = self.hub.cmd_tx.clone();
                let tx_pick = self.hub.cmd_tx.clone();
                let tx_clear = self.hub.cmd_tx.clone();
                let is_on = cur.mode == EditorMode::On;
                let is_picking = cur.picking;

                controls_row = controls_row
                    .child(
                        CreoSwitch::new("surface-mode-switch", is_on)
                            .label("Editor Mode")
                            .size(CreoSwitchSize::S)
                            .on_change(move |next, _win, _cx| {
                                let _ = tx_mode.send(ControllerInbound::SurfaceCmd {
                                    surface: surf_id_mode.clone(),
                                    cmd: SurfaceInbound::Mode {
                                        mode: if *next {
                                            EditorMode::On
                                        } else {
                                            EditorMode::Off
                                        },
                                    },
                                });
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(tokens::SPACING_XS))
                            .child(
                                CreoButton::new(
                                    "pick-toggle",
                                    if is_picking {
                                        "選択中… (Esc 解除)"
                                    } else {
                                        "画面から選ぶ"
                                    },
                                )
                                .variant(if is_picking {
                                    CreoButtonVariant::Primary
                                } else {
                                    CreoButtonVariant::Secondary
                                })
                                .size(CreoButtonSize::S)
                                .selected(is_picking)
                                .on_click(cx.listener(
                                    move |this, _ev, _win, cx| {
                                        let _ = tx_pick.send(ControllerInbound::SurfaceCmd {
                                            surface: surf_id_pick.clone(),
                                            cmd: SurfaceInbound::Pick {
                                                active: !is_picking,
                                            },
                                        });
                                        this.bank.set_tab(InspectorTab::Component);
                                        cx.notify();
                                    },
                                )),
                            )
                            .child(
                                CreoButton::new("reset-all-top", "全リセット")
                                    .variant(CreoButtonVariant::Ghost)
                                    .size(CreoButtonSize::S)
                                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                                        this.field_inputs.clear();
                                        let _ = tx_clear.send(ControllerInbound::SurfaceCmd {
                                            surface: surf_id_clear.clone(),
                                            cmd: SurfaceInbound::Reset { id: None },
                                        });
                                        cx.notify();
                                    })),
                            ),
                    );
            }

            div()
                .flex()
                .flex_col()
                .gap(logical_px(tokens::SPACING_S))
                .child(
                    CreoSelect::new("surface-selector", labels, active_idx).on_select(cx.listener(
                        move |this, idx: &usize, _win, cx| {
                            this.selected_surface_idx = *idx;
                            this.bank.reset_pickup();
                            if let Some(chosen) = surfaces_for_cb.get(*idx) {
                                let _ = hub_tx.send(ControllerInbound::Focus {
                                    surface: chosen.surface.clone(),
                                });
                            }
                            cx.notify();
                        },
                    )),
                )
                .child(controls_row)
        };

        // Main Tabs + Bank Bar + Body List
        let change_count = surface_clone
            .as_ref()
            .map_or(0, |s| collect_review_changes(s).len());
        let tab_labels = [
            SharedString::from("全体"),
            SharedString::from("部品"),
            SharedString::from(format!("変更・送信 ({change_count})")),
        ];

        let tabs_bar = CreoSegmented::new("inspector-tabs", tab_labels, self.bank.tab.index())
            .size(CreoSegmentedSize::S)
            .full_width(true)
            .on_select(cx.listener(|this, idx: &usize, _win, cx| {
                this.bank.set_tab(InspectorTab::from_index(*idx));
                cx.notify();
            }));

        let mut list_items: Vec<AnyElement> = Vec::new();
        let mut bank_bar_el = div();

        if let Some(surf) = &surface_clone {
            let kf = self.bank.knob_fields(surf, roto_held);
            let slice = self.bank.active_bank_slice(&kf);
            self.bank.sync_bank_slots(&slice, surf);
            let bank_count = self.bank.bank_count(kf.len());
            let bank_idx = self.bank.clamped_bank_index(kf.len());

            let mut badge_by_id: HashMap<String, CreoKnobBadge> = HashMap::new();
            for (slot_i, f) in slice.iter().enumerate() {
                let armed = roto_held || self.bank.pickup[slot_i].armed;
                if let Some(b) = CreoKnobBadge::new((slot_i + 1) as u8, armed) {
                    badge_by_id.insert(f.id.clone(), b);
                }
            }

            if bank_count > 0 {
                let kf_len = kf.len();
                bank_bar_el = div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        CreoPill::new(SharedString::from(format!(
                            "KNOB 1–{} · バンク {}/{}",
                            slice.len(),
                            bank_idx + 1,
                            bank_count
                        )))
                        .variant(CreoPillVariant::Neutral)
                        .size(CreoPillSize::S),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(tokens::SPACING_XS))
                            .child(
                                CreoButton::new("bank-prev", "◀")
                                    .variant(CreoButtonVariant::Secondary)
                                    .size(CreoButtonSize::S)
                                    .disabled(bank_idx == 0)
                                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                                        this.bank.step_bank(-1, kf_len);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                CreoButton::new("bank-next", "▶")
                                    .variant(CreoButtonVariant::Secondary)
                                    .size(CreoButtonSize::S)
                                    .disabled(bank_idx + 1 >= bank_count)
                                    .on_click(cx.listener(move |this, _ev, _win, cx| {
                                        this.bank.step_bank(1, kf_len);
                                        cx.notify();
                                    })),
                            ),
                    );
            }

            if self.bank.tab == InspectorTab::Component {
                if let Some(sel) = &surf.selection {
                    let surf_clear = surf.surface.clone();
                    let tx = self.hub.cmd_tx.clone();
                    list_items.push(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                CreoPill::new(SharedString::from(format!(
                                    "選択中: {}",
                                    sel.target_id
                                )))
                                .variant(CreoPillVariant::Brand)
                                .size(CreoPillSize::M),
                            )
                            .child(
                                CreoButton::new("pick-another", "別の部品を選ぶ")
                                    .variant(CreoButtonVariant::Ghost)
                                    .size(CreoButtonSize::S)
                                    .on_click(move |_ev, _win, _cx| {
                                        let _ = tx.send(ControllerInbound::SurfaceCmd {
                                            surface: surf_clear.clone(),
                                            cmd: SurfaceInbound::Pick { active: true },
                                        });
                                    }),
                            )
                            .into_any_element(),
                    );
                } else if !surf.tree.is_empty() {
                    list_items.push(
                        div()
                            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                            .text_color(to_rgba(theme.text_tertiary))
                            .child("画面上の Creo コンポーネント一覧（クリックで選択・青枠表示）")
                            .into_any_element(),
                    );
                    list_items.extend(self.render_tree_nodes(&surf.surface, &surf.tree, 0, cx));
                }
            }

            let visible: Vec<LinkField> = self
                .bank
                .visible_fields(surf)
                .into_iter()
                .cloned()
                .collect();
            for field in &visible {
                let badge = badge_by_id.get(&field.id).copied();
                let row = self.render_field_row(surf, field, badge, window, cx);
                list_items.push(
                    CreoSurface::new()
                        .elevation(SurfaceElevation::Subtle)
                        .padding(SurfacePadding::S)
                        .child(row)
                        .into_any_element(),
                );
            }

            if self.bank.tab == InspectorTab::Changes {
                let is_vp_hub = matches!(
                    self.hub_snap.mode,
                    HubConnectionMode::VpControllerPeer { .. }
                );
                let mut review_card = CreoSurface::new()
                    .elevation(SurfaceElevation::Card)
                    .padding(SurfacePadding::M)
                    .map_div(|d| d.flex().flex_col().gap(logical_px(tokens::SPACING_S)))
                    .child(
                        div()
                            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(to_rgba(theme.text_primary))
                            .child("Agent へ差分 ＋ 1 行メモを送る"),
                    );

                if !self.hub_snap.lanes.is_empty() {
                    let lane_opts: Vec<SharedString> = self
                        .hub_snap
                        .lanes
                        .iter()
                        .cloned()
                        .map(SharedString::from)
                        .collect();
                    let lane_idx = self
                        .selected_lane_idx
                        .min(self.hub_snap.lanes.len().saturating_sub(1));
                    review_card = review_card.child(
                        CreoSelect::new("target-lane-select", lane_opts, lane_idx)
                            .label("送信先 VP Lane")
                            .on_select(cx.listener(|this, idx: &usize, _win, cx| {
                                this.selected_lane_idx = *idx;
                                cx.notify();
                            })),
                    );
                }

                review_card = review_card.child(self.review_note_input.clone()).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(logical_px(tokens::SPACING_S))
                        .child(
                            CreoButton::new(
                                "send-vp-wire",
                                if is_vp_hub {
                                    "VP wire へ送信"
                                } else {
                                    "Markdown をコピー"
                                },
                            )
                            .variant(CreoButtonVariant::Primary)
                            .size(CreoButtonSize::S)
                            .on_click(cx.listener(
                                |this, _ev, win, cx| {
                                    this.submit_review(win, cx);
                                },
                            )),
                        )
                        .child(
                            CreoButton::new("copy-md-explicit", "クリップボードへコピー")
                                .variant(CreoButtonVariant::Secondary)
                                .size(CreoButtonSize::S)
                                .on_click(cx.listener(|this, _ev, _win, cx| {
                                    if let Some(s) = this.current_surface().cloned() {
                                        let note =
                                            this.review_note_input.read(cx).text().to_string();
                                        let changes = collect_review_changes(&s);
                                        let md = format_review_markdown(
                                            &s.app,
                                            &s.surface,
                                            &note,
                                            s.selection.as_ref(),
                                            &changes,
                                        );
                                        cx.write_to_clipboard(ClipboardItem::new_string(md));
                                        this.local_banner = Some(
                                            "✓ Review Markdown をクリップボードへコピーしました"
                                                .into(),
                                        );
                                        cx.notify();
                                    }
                                })),
                        ),
                );

                if let Some(status) = self
                    .hub_snap
                    .last_review_status
                    .as_ref()
                    .or(self.local_banner.as_ref())
                {
                    review_card = review_card.child(
                        div()
                            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                            .text_color(to_rgba(theme.text_secondary))
                            .child(SharedString::from(status.clone())),
                    );
                }

                list_items.insert(0, review_card.into_any_element());
            }
        }

        CreoSurface::new()
            .elevation(SurfaceElevation::Base)
            .padding(SurfacePadding::M)
            .map_div(|d| {
                d.size_full()
                    .flex()
                    .flex_col()
                    .gap(logical_px(tokens::SPACING_S))
            })
            .child(
                CreoSurface::new()
                    .elevation(SurfaceElevation::Card)
                    .padding(SurfacePadding::S)
                    .map_div(|d| d.flex().flex_col().gap(logical_px(tokens::SPACING_S)))
                    .child(header_top)
                    .child(gear_bar)
                    .child(surface_bar),
            )
            .child(tabs_bar)
            .child(bank_bar_el)
            .child(
                CreoScrollList::new("inspector-fields-scroll")
                    .track_scroll(&self.scroll)
                    .gap(CreoListGap::S)
                    .empty_text("表示する調整項目がありません（部品を選ぶか Editor Mode を ON にしてください）")
                    .children(list_items),
            )
    }
}
