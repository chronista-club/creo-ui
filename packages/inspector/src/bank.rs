//! 8-knob banking, nanoKONTROL2 soft-takeover Pickup, ROTO `ParamSpec` & Touch arbitration.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use creo_ui_gpui::SliderSpec;
use lnx_gear::gear_profile::ParamSpec;
use serde_json::{Value, json};

use crate::protocol::{LinkField, ReviewChange, SurfaceSnapshot};

pub const BANK_SIZE: usize = 8;
pub const PICKUP_EPS: f64 = 1.5 / 127.0;
const SAME_VALUE_EPS: f64 = 1e-6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Global,
    Component,
    Changes,
}

impl InspectorTab {
    pub const ALL: [Self; 3] = [Self::Global, Self::Component, Self::Changes];

    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Global => 0,
            Self::Component => 1,
            Self::Changes => 2,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Global => "全体",
            Self::Component => "部品",
            Self::Changes => "変更・送信",
        }
    }

    #[must_use]
    pub const fn from_index(idx: usize) -> Self {
        match idx % 3 {
            0 => Self::Global,
            1 => Self::Component,
            _ => Self::Changes,
        }
    }

    #[must_use]
    pub const fn step(self, delta: i32) -> Self {
        let next = (self.index() as i32 + delta).rem_euclid(3);
        Self::from_index(next as usize)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickupSlot {
    pub field_id: Option<String>,
    pub armed: bool,
    pub last_knob_norm: Option<f64>,
    pub last_applied_value: Option<f64>,
}

pub fn slider_spec_for(field: &LinkField) -> SliderSpec {
    let (min, max) = field.constraints.as_ref().map_or((0.0, 100.0), |c| {
        (c.min.unwrap_or(0.0), c.max.unwrap_or(100.0))
    });
    let mut spec = SliderSpec::new(min, max);
    if let Some(c) = &field.constraints {
        if let Some(step) = c.step {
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

#[must_use]
pub fn collect_review_changes(surface: &SurfaceSnapshot) -> Vec<ReviewChange> {
    let mut out = Vec::new();
    for field in &surface.fields {
        if field.field_type == "readonly-text" {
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

#[derive(Debug, Clone)]
pub struct BankController {
    pub tab: InspectorTab,
    pub bank_index: usize,
    pub pickup: [PickupSlot; BANK_SIZE],
    pub roto_touched: [bool; BANK_SIZE],
}

impl Default for BankController {
    fn default() -> Self {
        Self {
            tab: InspectorTab::Global,
            bank_index: 0,
            pickup: std::array::from_fn(|_| PickupSlot::default()),
            roto_touched: [false; BANK_SIZE],
        }
    }
}

impl BankController {
    pub fn reset_pickup(&mut self) {
        self.pickup = std::array::from_fn(|_| PickupSlot::default());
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
            InspectorTab::Changes => surface
                .fields
                .iter()
                .filter(|f| {
                    f.field_type != "readonly-text"
                        && surface
                            .values
                            .get(&f.id)
                            .is_some_and(|v| values_differ(v, &f.initial))
                })
                .collect(),
        };
        fields.sort_by_key(|f| f.order.unwrap_or(0));
        fields
    }

    #[must_use]
    pub fn knob_fields<'a>(
        &self,
        surface: &'a SurfaceSnapshot,
        include_discrete: bool,
    ) -> Vec<&'a LinkField> {
        self.visible_fields(surface)
            .into_iter()
            .filter(|f| match f.field_type.as_str() {
                "number" => true,
                "boolean" if include_discrete => true,
                "select" if include_discrete => f
                    .constraints
                    .as_ref()
                    .and_then(|c| c.options.as_ref())
                    .is_some_and(|opts| (2..=16).contains(&opts.len())),
                _ => false,
            })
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

    pub fn sync_bank_slots(&mut self, bank_fields: &[&LinkField], surface: &SurfaceSnapshot) {
        for (slot_idx, slot) in self.pickup.iter_mut().enumerate().take(BANK_SIZE) {
            let expected_id = bank_fields.get(slot_idx).map(|f| f.id.as_str());
            if slot.field_id.as_deref() != expected_id {
                *slot = PickupSlot {
                    field_id: expected_id.map(str::to_owned),
                    armed: false,
                    last_knob_norm: None,
                    last_applied_value: None,
                };
                continue;
            }
            if let Some(field) = bank_fields.get(slot_idx)
                && slot.armed
                && let Some(applied) = slot.last_applied_value
            {
                let cur = field_number_value(field, surface.values.get(&field.id));
                if (cur - applied).abs() > SAME_VALUE_EPS {
                    *slot = PickupSlot {
                        field_id: Some(field.id.clone()),
                        armed: false,
                        last_knob_norm: None,
                        last_applied_value: None,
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
                armed: false,
                last_knob_norm: None,
                last_applied_value: None,
            };
        }

        if self.pickup[slot].armed
            && let Some(last_applied) = self.pickup[slot].last_applied_value
            && (cur_num - last_applied).abs() > SAME_VALUE_EPS
        {
            self.pickup[slot] = PickupSlot {
                field_id: Some(field.id.clone()),
                armed: false,
                last_knob_norm: None,
                last_applied_value: None,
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
        } else {
            self.pickup[slot].last_knob_norm = Some(norm);
        }

        let snapped = spec.denormalize_and_snap(norm);
        self.pickup[slot].last_applied_value = Some(snapped);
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
                    last_applied_value: Some(snapped),
                };
                Some(json!(snapped))
            }
            "boolean" => Some(json!(norm >= 0.5)),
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

    pub fn set_roto_touch(&mut self, slot: usize, pressed: bool) {
        if slot < BANK_SIZE {
            self.roto_touched[slot] = pressed;
        }
    }

    #[must_use]
    pub fn should_drive_roto_motor(&self, slot: usize) -> bool {
        slot < BANK_SIZE && !self.roto_touched[slot]
    }
}

#[must_use]
pub fn to_roto_param_spec(field: &LinkField, current_val: Option<&Value>) -> Option<ParamSpec> {
    match field.field_type.as_str() {
        "number" => {
            let spec = slider_spec_for(field);
            let cur = field_number_value(field, current_val);
            let norm = spec.normalize(cur) as f32;
            let bipolar = spec.min < 0.0 && (spec.min + spec.max).abs() < 1e-6;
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
                },
            ],
            selection: None,
            values,
            tree: Vec::new(),
        };

        let changes = collect_review_changes(&snap);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].id, "a");
    }
}
