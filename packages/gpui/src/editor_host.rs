//! Editor Link (`role: "surface"`) client & pure state machine for GPUI native apps (`CreoEditorHost`).
// Action: mem_1ChsrL7vTo7pbEJCWeys2D

use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, RecvTimeoutError, TryRecvError},
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use creo_ui::{
    CreoTheme,
    tokens::{self, Rgb},
};
use gpui::{App, Context, Div, Entity, Global, Rgba, Styled};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tungstenite::Message;

use crate::controls::{ControlDef, ControlShape, ControlSpec, ControlValue};
use crate::primitives::color_swatch::parse_css_color_preview;
use crate::primitives::slider::{decimals_of, round_to_decimals};
use crate::theme::to_rgba;

pub const DEFAULT_EDITOR_LINK_PORT: u16 = 32000;
pub const DEFAULT_EDITOR_LINK_URL: &str = "ws://127.0.0.1:32000/link";
pub const FALLBACK_EDITOR_LINK_PORT: u16 = 32010;
pub const FALLBACK_EDITOR_LINK_URL: &str = "ws://127.0.0.1:32010/link";
pub const EDITOR_LINK_VERSION: u64 = 1;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(400);
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(2);
const READ_TIMEOUT: Duration = Duration::from_millis(20);
const WRITE_TIMEOUT: Duration = Duration::from_secs(2);
const RECONNECT_DELAY: Duration = Duration::from_secs(2);

/// Editor Mode visibility state (`"on"` | `"off"`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum EditorMode {
    On,
    #[default]
    Off,
}

/// Optional validation / UI constraints attached to an [`EditorFieldSpec`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct EditorFieldConstraints {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
}

/// Declarative field specification compatible with `LinkField` in `editor-host` and `creo-inspector`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EditorFieldSpec {
    pub id: String,
    pub label: String,
    #[serde(rename = "type")]
    pub field_type: String,
    pub semantic: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub persistence: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub constraints: Option<EditorFieldConstraints>,
    pub initial: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub css_var: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_shape: Option<ControlShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub center_detent: Option<bool>,
}

impl EditorFieldSpec {
    fn base(
        id: impl Into<String>,
        label: impl Into<String>,
        field_type: &str,
        initial: Value,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            field_type: field_type.to_string(),
            semantic: "global".to_string(),
            scope: None,
            group: None,
            order: None,
            role: None,
            persistence: None,
            constraints: None,
            initial,
            css_var: None,
            short: None,
            accent: None,
            control_shape: None,
            center_detent: None,
        }
    }

    #[must_use]
    pub fn number(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: f64,
        min: f64,
        max: f64,
        step: f64,
    ) -> Self {
        let mut spec = Self::base(id, label, "number", json!(initial));
        spec.constraints = Some(EditorFieldConstraints {
            min: min.is_finite().then_some(min),
            max: max.is_finite().then_some(max),
            step: (step.is_finite() && step > 0.0).then_some(step),
            unit: None,
            options: None,
        });
        spec
    }

    #[must_use]
    pub fn color(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: impl Into<String>,
    ) -> Self {
        Self::base(id, label, "color", Value::String(initial.into()))
    }

    #[must_use]
    pub fn boolean(id: impl Into<String>, label: impl Into<String>, initial: bool) -> Self {
        Self::base(id, label, "boolean", Value::Bool(initial))
    }

    #[must_use]
    pub fn trigger(id: impl Into<String>, label: impl Into<String>) -> Self {
        let mut spec = Self::base(id, label, "trigger", json!(0_u64));
        spec.control_shape = Some(ControlShape::Trigger);
        spec
    }

    #[must_use]
    pub fn select(
        id: impl Into<String>,
        label: impl Into<String>,
        options: Vec<String>,
        initial: impl Into<String>,
    ) -> Self {
        let mut spec = Self::base(id, label, "select", Value::String(initial.into()));
        spec.constraints = Some(EditorFieldConstraints {
            options: Some(options),
            ..Default::default()
        });
        spec
    }

    #[must_use]
    pub fn text(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: impl Into<String>,
    ) -> Self {
        Self::base(id, label, "string", Value::String(initial.into()))
    }

    #[must_use]
    pub fn readonly_text(
        id: impl Into<String>,
        label: impl Into<String>,
        initial: impl Into<String>,
    ) -> Self {
        Self::base(id, label, "readonly-text", Value::String(initial.into()))
    }

    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        let c = self
            .constraints
            .get_or_insert_with(EditorFieldConstraints::default);
        c.unit = Some(unit.into());
        self
    }

    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    #[must_use]
    pub fn semantic(mut self, semantic: impl Into<String>) -> Self {
        self.semantic = semantic.into();
        self
    }

    #[must_use]
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
        self
    }

    #[must_use]
    pub fn css_var(mut self, css_var: impl Into<String>) -> Self {
        self.css_var = Some(css_var.into());
        self
    }

    /// Set a `1..=12` printable-ASCII key shared 1:1 between ROTO track LCD and Inspector Ground UI.
    #[must_use]
    pub fn short(mut self, short: impl Into<String>) -> Self {
        self.short = Some(short.into());
        self
    }

    /// Set an optional `#RRGGBB` group/hardware accent color hint.
    #[must_use]
    pub fn accent(mut self, accent: impl Into<String>) -> Self {
        self.accent = Some(accent.into());
        self
    }

    /// Set the explicit physical control shape hint (`Knob`, `Fader`, `Toggle`, `Trigger`).
    #[must_use]
    pub fn control_shape(mut self, shape: ControlShape) -> Self {
        self.control_shape = Some(shape);
        self
    }

    /// Mark a rotary knob as having a bipolar center-detent click.
    #[must_use]
    pub fn center_detent(mut self, enabled: bool) -> Self {
        self.center_detent = Some(enabled);
        self
    }

    #[must_use]
    pub fn order(mut self, order: i64) -> Self {
        self.order = Some(order);
        self
    }

    #[must_use]
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }

    #[must_use]
    pub fn persistence(mut self, persistence: impl Into<String>) -> Self {
        self.persistence = Some(persistence.into());
        self
    }
}

/// Wire selection payload (`LinkSelection`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EditorSelection {
    pub target_id: String,
    pub field_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_id: Option<String>,
}

impl EditorSelection {
    #[must_use]
    pub fn new(target_id: impl Into<String>, field_ids: Vec<String>) -> Self {
        Self {
            target_id: target_id.into(),
            field_ids,
            component_id: None,
        }
    }

    #[must_use]
    pub fn component_id(mut self, component_id: impl Into<String>) -> Self {
        self.component_id = Some(component_id.into());
        self
    }
}

/// Wire component tree node (`LinkTreeNode`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EditorTreeNode {
    pub id: String,
    pub component_id: String,
    pub label: String,
    pub count: usize,
    pub knob_count: usize,
    #[serde(default)]
    pub children: Vec<EditorTreeNode>,
}

impl EditorTreeNode {
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        component_id: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            component_id: component_id.into(),
            label: label.into(),
            count: 1,
            knob_count: 0,
            children: Vec::new(),
        }
    }

    #[must_use]
    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    #[must_use]
    pub fn knob_count(mut self, knob_count: usize) -> Self {
        self.knob_count = knob_count;
        self
    }

    #[must_use]
    pub fn children(mut self, children: Vec<EditorTreeNode>) -> Self {
        self.children = children;
        self
    }
}

/// Optional App-bundled KDL Deck + Luau binding script delivered over Editor Link (`SurfaceOutbound::Deck`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EditorDeckPayload {
    pub kdl: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub luau: Option<String>,
}

/// Outbound wire message from Surface to Hub (`LinkOutbound`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum SurfaceOutbound {
    Hello {
        v: u64,
        app: String,
        surface: String,
    },
    Mode {
        mode: EditorMode,
    },
    Picking {
        active: bool,
    },
    Fields {
        fields: Vec<EditorFieldSpec>,
    },
    Selection {
        selection: Option<EditorSelection>,
    },
    Values {
        values: Map<String, Value>,
    },
    Set {
        id: String,
        value: Value,
    },
    Tree {
        nodes: Vec<EditorTreeNode>,
    },
    Deck {
        kdl: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        luau: Option<String>,
    },
}

/// Inbound wire command from Hub / Inspector to Surface (`LinkInbound`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum SurfaceInbound {
    Set {
        id: String,
        value: Value,
    },
    Mode {
        mode: EditorMode,
    },
    Get,
    Pick {
        active: bool,
    },
    Reset {
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<String>,
    },
    SelectNode {
        id: String,
    },
}

/// Result of applying a remote [`SurfaceInbound`] message to [`EditorHostCore`].
#[derive(Debug, Clone, PartialEq)]
pub struct InboundOutcome {
    pub outbound: Vec<SurfaceOutbound>,
    pub changed_values: Vec<(String, Value)>,
    pub state_changed: bool,
}

fn validate_and_coerce_value(field: &EditorFieldSpec, raw: Value) -> Result<Value, String> {
    match field.field_type.as_str() {
        "readonly-text" => Err(format!("field '{}' is readonly-text", field.id)),
        "number" => {
            let num = match &raw {
                Value::Number(n) => n.as_f64(),
                Value::String(s) => s.trim().parse::<f64>().ok(),
                _ => None,
            }
            .filter(|v| v.is_finite())
            .ok_or_else(|| format!("field '{}' expects a finite number", field.id))?;

            let mut clamped = num;

            if let Some(c) = &field.constraints {
                let min_bound = c.min.filter(|m| m.is_finite());
                let max_bound = c.max.filter(|m| m.is_finite());
                let step_val = c.step.filter(|s| s.is_finite() && *s > 0.0);

                if let (Some(min), Some(max)) = (min_bound, max_bound)
                    && min > max
                {
                    return Ok(json!(min));
                }
                if let Some(min) = min_bound {
                    clamped = clamped.max(min);
                }
                if let Some(max) = max_bound {
                    clamped = clamped.min(max);
                }
                if let Some(step) = step_val {
                    let base = min_bound.unwrap_or(0.0);
                    let mut snapped = base + ((clamped - base) / step).round() * step;
                    if let Some(min) = min_bound {
                        snapped = snapped.max(min);
                    }
                    if let Some(max) = max_bound {
                        snapped = snapped.min(max);
                    }
                    clamped = round_to_decimals(snapped, decimals_of(step));
                }
            }
            if clamped == 0.0 {
                clamped = 0.0;
            }
            Ok(json!(clamped))
        }
        "boolean" => match raw {
            Value::Bool(b) => Ok(Value::Bool(b)),
            _ => Err(format!("field '{}' expects a boolean", field.id)),
        },
        "trigger" => match raw {
            Value::Number(n) if n.as_u64().is_some() => Ok(Value::Number(n)),
            Value::Bool(true) => Ok(Value::Bool(true)),
            _ => Err(format!(
                "field '{}' expects a trigger count or true",
                field.id
            )),
        },
        "select" => {
            let Value::String(s) = raw else {
                return Err(format!("field '{}' expects a string option", field.id));
            };
            if let Some(options) = field.constraints.as_ref().and_then(|c| c.options.as_ref())
                && !options.iter().any(|opt| opt == &s)
            {
                return Err(format!("field '{}' option '{s}' is not allowed", field.id));
            }
            Ok(Value::String(s))
        }
        "color" | "string" | "text" => match raw {
            Value::String(s) => Ok(Value::String(s)),
            _ => Err(format!("field '{}' expects a string", field.id)),
        },
        _ => Ok(raw),
    }
}

fn dedup_controls_by_id(controls: &[ControlDef]) -> Vec<&ControlDef> {
    let mut seen = std::collections::HashSet::with_capacity(controls.len());
    let mut out = Vec::with_capacity(controls.len());
    for c in controls {
        if seen.insert(c.id.as_str()) {
            out.push(c);
        }
    }
    out
}

fn find_tree_node<'a>(nodes: &'a [EditorTreeNode], id: &str) -> Option<&'a EditorTreeNode> {
    for node in nodes {
        if node.id == id {
            return Some(node);
        }
        if let Some(found) = find_tree_node(&node.children, id) {
            return Some(found);
        }
    }
    None
}

fn find_tree_node_mut<'a>(
    nodes: &'a mut [EditorTreeNode],
    id: &str,
) -> Option<&'a mut EditorTreeNode> {
    for node in nodes {
        if node.id == id {
            return Some(node);
        }
        if let Some(found) = find_tree_node_mut(&mut node.children, id) {
            return Some(found);
        }
    }
    None
}

/// Pure, window-independent Editor Mode surface state machine.
#[derive(Debug, Clone, Default)]
pub struct EditorHostCore {
    mode: EditorMode,
    picking: bool,
    fields: Vec<EditorFieldSpec>,
    field_indices: HashMap<String, usize>,
    values: Map<String, Value>,
    selection: Option<EditorSelection>,
    tree: Vec<EditorTreeNode>,
    deck: Option<EditorDeckPayload>,
    node_fields: HashMap<String, Vec<String>>,
    component_fields: HashMap<String, Vec<String>>,
    standalone_fields: std::collections::HashSet<String>,
}

impl EditorHostCore {
    #[must_use]
    pub fn new(fields: Vec<EditorFieldSpec>) -> Self {
        let mut core = Self::default();
        core.register_fields(fields);
        core
    }

    #[must_use]
    pub const fn mode(&self) -> EditorMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: EditorMode) {
        self.mode = mode;
        if mode == EditorMode::Off {
            self.picking = false;
            self.selection = None;
        }
    }

    #[must_use]
    pub const fn picking(&self) -> bool {
        self.picking
    }

    pub fn set_picking(&mut self, active: bool) {
        self.picking = active;
    }

    #[must_use]
    pub fn fields(&self) -> &[EditorFieldSpec] {
        &self.fields
    }

    #[must_use]
    pub fn field(&self, id: &str) -> Option<&EditorFieldSpec> {
        self.field_indices
            .get(id)
            .and_then(|&idx| self.fields.get(idx))
    }

    #[must_use]
    pub fn values(&self) -> &Map<String, Value> {
        &self.values
    }

    #[must_use]
    pub fn selection(&self) -> Option<&EditorSelection> {
        self.selection.as_ref()
    }

    pub fn set_selection(&mut self, selection: Option<EditorSelection>) {
        self.selection = selection;
    }

    #[must_use]
    pub fn tree(&self) -> &[EditorTreeNode] {
        &self.tree
    }

    pub fn set_tree(&mut self, nodes: Vec<EditorTreeNode>) {
        self.tree = nodes;
    }

    /// Associate a tree node ID with explicit field IDs for `select_node`.
    pub fn bind_node_fields(&mut self, node_id: impl Into<String>, field_ids: Vec<String>) {
        self.node_fields.insert(node_id.into(), field_ids);
    }

    /// Associate a `component_id` with field IDs for `select_node`.
    pub fn bind_component_fields(
        &mut self,
        component_id: impl Into<String>,
        field_ids: Vec<String>,
    ) {
        self.component_fields.insert(component_id.into(), field_ids);
    }

    /// Replace the registered standalone field list while preserving `.controls()` node-owned
    /// fields and valid existing values when IDs remain.
    pub fn register_fields(&mut self, fields: Vec<EditorFieldSpec>) {
        let prev_values = std::mem::take(&mut self.values);
        let prev_fields = std::mem::take(&mut self.fields);
        self.field_indices.clear();
        self.standalone_fields.clear();

        let node_owned_ids: HashSet<String> = self
            .node_fields
            .values()
            .flat_map(|ids| ids.iter().cloned())
            .collect();

        for field in fields {
            self.standalone_fields.insert(field.id.clone());
            if let Some(&existing_idx) = self.field_indices.get(&field.id) {
                self.fields[existing_idx] = field;
            } else {
                let idx = self.fields.len();
                self.field_indices.insert(field.id.clone(), idx);
                self.fields.push(field);
            }
        }

        // Preserve `.controls()` node-owned fields that are not overridden by standalone `fields`.
        for prev in prev_fields {
            if node_owned_ids.contains(&prev.id) && !self.field_indices.contains_key(&prev.id) {
                let idx = self.fields.len();
                self.field_indices.insert(prev.id.clone(), idx);
                self.fields.push(prev);
            }
        }

        for field in &self.fields {
            let chosen = prev_values
                .get(&field.id)
                .filter(|v| {
                    if field.field_type == "readonly-text" {
                        false
                    } else {
                        validate_and_coerce_value(field, (*v).clone()).is_ok()
                    }
                })
                .cloned()
                .unwrap_or_else(|| field.initial.clone());
            self.values.insert(field.id.clone(), chosen);
        }
    }

    /// Insert or update a single standalone field definition.
    pub fn upsert_field(&mut self, field: EditorFieldSpec) {
        self.standalone_fields.insert(field.id.clone());
        self.upsert_field_inner(field);
    }

    fn upsert_field_inner(&mut self, field: EditorFieldSpec) {
        let id = field.id.clone();
        if let Some(&idx) = self.field_indices.get(&id) {
            self.fields[idx] = field;
            let field_ref = &self.fields[idx];
            let keep = self.values.get(&id).and_then(|v| {
                if field_ref.field_type == "readonly-text" {
                    None
                } else {
                    validate_and_coerce_value(field_ref, v.clone()).ok()
                }
            });
            let next_val = keep.unwrap_or_else(|| field_ref.initial.clone());
            self.values.insert(id, next_val);
        } else {
            let idx = self.fields.len();
            self.values.insert(id.clone(), field.initial.clone());
            self.field_indices.insert(id, idx);
            self.fields.push(field);
        }
    }

    /// Remove a field by ID and prune it from `values` and active `selection`.
    pub fn remove_field(&mut self, id: &str) -> bool {
        let Some(idx) = self.field_indices.remove(id) else {
            return false;
        };
        self.standalone_fields.remove(id);
        self.fields.remove(idx);
        self.values.remove(id);
        for (new_idx, f) in self.fields.iter().enumerate() {
            self.field_indices.insert(f.id.clone(), new_idx);
        }
        if let Some(sel) = &mut self.selection {
            sel.field_ids.retain(|fid| fid != id);
        }
        true
    }

    /// Validate, coerce/clamp, and store a field value. Rejects `readonly-text` and invalid types.
    pub fn set_value(&mut self, id: &str, value: Value) -> Result<Value, String> {
        let Some(field) = self.field(id).cloned() else {
            return Err(format!("unknown field '{id}'"));
        };
        let mut validated = validate_and_coerce_value(&field, value)?;
        if field.field_type == "trigger" && validated == Value::Bool(true) {
            let prev = self.values.get(id).and_then(Value::as_u64).unwrap_or(0);
            let next_count = match prev.wrapping_add(1) {
                0 => 1,
                n => n,
            };
            validated = json!(next_count);
        }
        self.values.insert(id.to_string(), validated.clone());
        Ok(validated)
    }

    fn is_owned_elsewhere(&self, node_id: &str, field_id: &str) -> bool {
        self.standalone_fields.contains(field_id)
            || self
                .node_fields
                .iter()
                .any(|(other, ids)| other != node_id && ids.contains(&field_id.to_owned()))
    }

    /// Return `true` when `(node_id, label, controls)` is already registered with identical specs.
    #[must_use]
    pub fn is_control_node_registered(
        &self,
        node_id: &str,
        label: &str,
        controls: &[ControlDef],
        theme: Option<&CreoTheme>,
    ) -> bool {
        let Some(existing_node) = find_tree_node(&self.tree, node_id) else {
            return false;
        };
        if existing_node.label != label {
            return false;
        }
        let deduped = dedup_controls_by_id(controls);
        let expected_ids: Vec<&str> = deduped.iter().map(|c| c.id.as_str()).collect();
        let Some(bound) = self.node_fields.get(node_id) else {
            return false;
        };
        if bound.len() != expected_ids.len()
            || !bound
                .iter()
                .zip(expected_ids.iter())
                .all(|(a, b)| a.as_str() == *b)
        {
            return false;
        }
        for (idx, def) in deduped.iter().enumerate() {
            if self.is_owned_elsewhere(node_id, &def.id) {
                if self.field(&def.id).is_none() {
                    return false;
                }
                continue;
            }
            let expected = def.to_editor_field_spec(Some(node_id), idx as i64, theme);
            if self.field(&def.id) != Some(&expected) {
                return false;
            }
        }
        true
    }

    /// Idempotently register or update a component tree node and its declarative [`ControlDef`]s.
    ///
    /// Returns `true` only when fields, tree structure, or bindings actually changed.
    pub fn register_control_node(
        &mut self,
        node_id: &str,
        label: &str,
        controls: &[ControlDef],
        theme: Option<&CreoTheme>,
    ) -> bool {
        if self.is_control_node_registered(node_id, label, controls, theme) {
            return false;
        }

        let deduped = dedup_controls_by_id(controls);
        let mut field_ids = Vec::with_capacity(deduped.len());
        let mut knob_count = 0usize;
        for (idx, def) in deduped.iter().enumerate() {
            if def.kind.is_hardware_bindable() {
                knob_count += 1;
            }
            field_ids.push(def.id.clone());
            if self.is_owned_elsewhere(node_id, &def.id) && self.field(&def.id).is_some() {
                continue;
            }
            let spec = def.to_editor_field_spec(Some(node_id), idx as i64, theme);
            self.upsert_field_inner(spec);
        }

        let prev_ids = self.node_fields.get(node_id).cloned().unwrap_or_default();
        self.bind_node_fields(node_id.to_owned(), field_ids.clone());
        self.bind_component_fields(node_id.to_owned(), field_ids.clone());

        // Remove stale fields previously bound to this node ONLY when neither standalone nor referenced elsewhere.
        for old_id in prev_ids {
            if !field_ids.iter().any(|id| id == &old_id)
                && !self.is_owned_elsewhere(node_id, &old_id)
            {
                self.remove_field(&old_id);
            }
        }

        if let Some(existing) = find_tree_node_mut(&mut self.tree, node_id) {
            existing.label = label.to_owned();
            existing.knob_count = knob_count;
        } else {
            self.tree.push(
                EditorTreeNode::new(node_id, node_id, label)
                    .count(1)
                    .knob_count(knob_count),
            );
        }
        true
    }

    /// Read a strongly typed, clamped live control value directly from this core.
    #[must_use]
    pub fn control<T: ControlValue>(&self, spec: &ControlSpec<T>) -> T {
        T::read_from_core(self, spec.as_def())
    }

    /// Reset a single field (excluding `readonly-text` and `trigger`) to its `initial` value.
    pub fn reset_field(&mut self, id: &str) -> Option<Value> {
        let field = self.field(id)?.clone();
        if matches!(field.field_type.as_str(), "readonly-text" | "trigger") {
            return None;
        }
        self.values.insert(id.to_string(), field.initial.clone());
        Some(field.initial)
    }

    /// Reset all mutable fields (excluding `readonly-text` and `trigger`) to their `initial` values.
    pub fn reset_all(&mut self) -> Vec<(String, Value)> {
        let mut changed = Vec::new();
        for field in &self.fields {
            if matches!(field.field_type.as_str(), "readonly-text" | "trigger") {
                continue;
            }
            let prev = self.values.get(&field.id);
            if prev != Some(&field.initial) {
                changed.push((field.id.clone(), field.initial.clone()));
            }
            self.values.insert(field.id.clone(), field.initial.clone());
        }
        changed
    }

    /// Set or clear an App-bundled KDL Deck (and optional Luau binding script) advertised to Inspector.
    pub fn set_deck(&mut self, kdl: impl Into<String>, luau: Option<String>) {
        let kdl_str = kdl.into();
        if kdl_str.trim().is_empty() {
            self.deck = None;
        } else {
            self.deck = Some(EditorDeckPayload {
                kdl: kdl_str,
                luau: luau.filter(|s| !s.trim().is_empty()),
            });
        }
    }

    #[must_use]
    pub fn deck(&self) -> Option<&EditorDeckPayload> {
        self.deck.as_ref()
    }

    /// Produce the full outbound snapshot sequence (`Mode`, `Picking`, `Fields`, `Selection`, `Values`, `Tree`, and optional `Deck`).
    #[must_use]
    pub fn snapshot_outbound(&self) -> Vec<SurfaceOutbound> {
        let mut out = vec![
            SurfaceOutbound::Mode { mode: self.mode },
            SurfaceOutbound::Picking {
                active: self.picking,
            },
            SurfaceOutbound::Fields {
                fields: self.fields.clone(),
            },
            SurfaceOutbound::Selection {
                selection: self.selection.clone(),
            },
            SurfaceOutbound::Values {
                values: self.values.clone(),
            },
            SurfaceOutbound::Tree {
                nodes: self.tree.clone(),
            },
        ];
        if let Some(deck) = &self.deck {
            out.push(SurfaceOutbound::Deck {
                kdl: deck.kdl.clone(),
                luau: deck.luau.clone(),
            });
        }
        out
    }

    fn resolve_field_ids_for_node(&self, node: &EditorTreeNode) -> Vec<String> {
        if let Some(ids) = self.node_fields.get(&node.id) {
            return ids.clone();
        }
        if let Some(ids) = self.component_fields.get(&node.component_id) {
            return ids.clone();
        }
        let prefix = format!("{}.", node.component_id);
        self.fields
            .iter()
            .filter(|f| {
                f.group.as_deref() == Some(node.component_id.as_str()) || f.id.starts_with(&prefix)
            })
            .map(|f| f.id.clone())
            .collect()
    }

    /// Apply a remote inbound command and return outbound replies + change summary.
    pub fn apply_inbound_tracking(&mut self, msg: SurfaceInbound) -> InboundOutcome {
        match msg {
            SurfaceInbound::Get => InboundOutcome {
                outbound: self.snapshot_outbound(),
                changed_values: Vec::new(),
                state_changed: false,
            },
            SurfaceInbound::Set { id, value } => {
                let prev = self.values.get(&id).cloned();
                match self.set_value(&id, value) {
                    Ok(next) => {
                        let changed = prev.as_ref() != Some(&next);
                        InboundOutcome {
                            outbound: Vec::new(),
                            changed_values: if changed {
                                vec![(id, next)]
                            } else {
                                Vec::new()
                            },
                            state_changed: changed,
                        }
                    }
                    Err(_) => InboundOutcome {
                        outbound: Vec::new(),
                        changed_values: Vec::new(),
                        state_changed: false,
                    },
                }
            }
            SurfaceInbound::Mode { mode } => {
                let prev_mode = self.mode;
                let prev_picking = self.picking;
                let had_selection = self.selection.is_some();
                self.set_mode(mode);

                let mut outbound = Vec::new();
                if mode == EditorMode::Off {
                    if prev_picking {
                        outbound.push(SurfaceOutbound::Picking { active: false });
                    }
                    if had_selection {
                        outbound.push(SurfaceOutbound::Selection { selection: None });
                    }
                } else if prev_mode == EditorMode::Off && !self.tree.is_empty() {
                    outbound.push(SurfaceOutbound::Tree {
                        nodes: self.tree.clone(),
                    });
                }

                InboundOutcome {
                    outbound,
                    changed_values: Vec::new(),
                    state_changed: prev_mode != mode
                        || prev_picking != self.picking
                        || had_selection,
                }
            }
            SurfaceInbound::Pick { active } => {
                let mut outbound = Vec::new();
                let mut changed = self.picking != active;
                if active && self.mode == EditorMode::Off {
                    self.mode = EditorMode::On;
                    outbound.push(SurfaceOutbound::Mode {
                        mode: EditorMode::On,
                    });
                    changed = true;
                }
                self.picking = active;
                outbound.push(SurfaceOutbound::Picking { active });
                InboundOutcome {
                    outbound,
                    changed_values: Vec::new(),
                    state_changed: changed,
                }
            }
            SurfaceInbound::Reset { id: Some(fid) } => {
                let prev = self.values.get(&fid).cloned();
                if let Some(initial) = self.reset_field(&fid) {
                    let changed = prev.as_ref() != Some(&initial);
                    InboundOutcome {
                        outbound: vec![SurfaceOutbound::Set {
                            id: fid.clone(),
                            value: initial.clone(),
                        }],
                        changed_values: if changed {
                            vec![(fid, initial)]
                        } else {
                            Vec::new()
                        },
                        state_changed: changed,
                    }
                } else {
                    InboundOutcome {
                        outbound: Vec::new(),
                        changed_values: Vec::new(),
                        state_changed: false,
                    }
                }
            }
            SurfaceInbound::Reset { id: None } => {
                let changed_values = self.reset_all();
                InboundOutcome {
                    outbound: vec![SurfaceOutbound::Values {
                        values: self.values.clone(),
                    }],
                    state_changed: !changed_values.is_empty(),
                    changed_values,
                }
            }
            SurfaceInbound::SelectNode { id } => {
                let Some(node) = find_tree_node(&self.tree, &id).cloned() else {
                    return InboundOutcome {
                        outbound: Vec::new(),
                        changed_values: Vec::new(),
                        state_changed: false,
                    };
                };
                let mut outbound = Vec::new();
                if self.mode == EditorMode::Off {
                    self.mode = EditorMode::On;
                    outbound.push(SurfaceOutbound::Mode {
                        mode: EditorMode::On,
                    });
                }
                let field_ids = self.resolve_field_ids_for_node(&node);
                let sel = EditorSelection {
                    target_id: node.id,
                    field_ids,
                    component_id: Some(node.component_id),
                };
                self.picking = false;
                self.selection = Some(sel.clone());
                outbound.push(SurfaceOutbound::Picking { active: false });
                outbound.push(SurfaceOutbound::Selection {
                    selection: Some(sel),
                });
                InboundOutcome {
                    outbound,
                    changed_values: Vec::new(),
                    state_changed: true,
                }
            }
        }
    }

    /// Apply a remote inbound command and return outbound messages to emit.
    pub fn apply_inbound(&mut self, msg: SurfaceInbound) -> Vec<SurfaceOutbound> {
        self.apply_inbound_tracking(msg).outbound
    }

    // --- Typed fast readers for GPUI render() ---

    #[must_use]
    pub fn get_value(&self, id: &str) -> Option<&Value> {
        self.values.get(id)
    }

    #[must_use]
    pub fn get_number(&self, id: &str, fallback: f64) -> f64 {
        match self.values.get(id) {
            Some(Value::Number(n)) => n.as_f64().filter(|v| v.is_finite()).unwrap_or(fallback),
            Some(Value::String(s)) => s
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .unwrap_or(fallback),
            _ => fallback,
        }
    }

    #[must_use]
    pub fn get_f32(&self, id: &str, fallback: f32) -> f32 {
        let v = self.get_number(id, f64::from(fallback));
        if v.is_finite() { v as f32 } else { fallback }
    }

    #[must_use]
    pub fn get_bool(&self, id: &str, fallback: bool) -> bool {
        self.values
            .get(id)
            .and_then(Value::as_bool)
            .unwrap_or(fallback)
    }

    #[must_use]
    pub fn get_string(&self, id: &str, fallback: &str) -> String {
        self.values
            .get(id)
            .and_then(Value::as_str)
            .map_or_else(|| fallback.to_string(), str::to_string)
    }

    #[must_use]
    pub fn get_color_rgb(&self, id: &str, fallback: Rgb) -> Rgb {
        self.values
            .get(id)
            .and_then(Value::as_str)
            .and_then(parse_css_color_preview)
            .unwrap_or(fallback)
    }

    #[must_use]
    pub fn get_color_rgba(&self, id: &str, fallback: Rgba) -> Rgba {
        self.values
            .get(id)
            .and_then(Value::as_str)
            .and_then(parse_css_color_preview)
            .map_or(fallback, to_rgba)
    }
}

/// Configuration for connecting a GPUI surface to Editor Link (`ws://127.0.0.1:32000/link`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorLinkConfig {
    pub app: String,
    pub surface: String,
    pub url: String,
    pub auto_reconnect: bool,
    pub initial_mode: EditorMode,
}

impl EditorLinkConfig {
    #[must_use]
    pub fn new(app: impl Into<String>, surface: impl Into<String>) -> Self {
        Self {
            app: app.into(),
            surface: surface.into(),
            url: DEFAULT_EDITOR_LINK_URL.to_string(),
            auto_reconnect: true,
            initial_mode: EditorMode::Off,
        }
    }

    #[must_use]
    pub fn with_port(mut self, port: u16) -> Self {
        self.url = format!("ws://127.0.0.1:{port}/link");
        self
    }

    #[must_use]
    pub fn with_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    #[must_use]
    pub const fn with_auto_reconnect(mut self, auto_reconnect: bool) -> Self {
        self.auto_reconnect = auto_reconnect;
        self
    }

    #[must_use]
    pub const fn with_initial_mode(mut self, initial_mode: EditorMode) -> Self {
        self.initial_mode = initial_mode;
        self
    }
}

/// Parsed and loopback-validated WebSocket target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopbackWsTarget {
    pub url: String,
    pub addrs: Vec<SocketAddr>,
    pub path: String,
}

/// Parse a `ws://` URL and reject non-loopback hosts to prevent CSWSH / remote leakage.
pub fn parse_loopback_ws_url(url: &str) -> Result<LoopbackWsTarget, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.bytes().any(|b| b.is_ascii_whitespace()) {
        return Err("WebSocket URL must not be empty or contain whitespace".into());
    }
    let Some(rest) = trimmed.strip_prefix("ws://") else {
        return Err(format!(
            "only plain loopback ws:// URLs are allowed (got '{trimmed}')"
        ));
    };
    let (authority, path) = match rest.find(['/', '?']) {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if authority.is_empty() || authority.contains('@') {
        return Err(format!("invalid WebSocket authority in '{trimmed}'"));
    }

    let (host, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        let Some(end) = bracketed.find(']') else {
            return Err(format!("unclosed IPv6 bracket in '{trimmed}'"));
        };
        let host = &bracketed[..end];
        let after = &bracketed[end + 1..];
        let port = if after.is_empty() {
            80
        } else if let Some(port_str) = after.strip_prefix(':') {
            parse_valid_port(port_str, trimmed)?
        } else {
            return Err(format!(
                "unexpected trailing host characters in '{trimmed}'"
            ));
        };
        (host, port)
    } else if let Some((h, port_str)) = authority.rsplit_once(':') {
        if h.contains(':') {
            return Err(format!("IPv6 host must be bracketed in '{trimmed}'"));
        }
        (h, parse_valid_port(port_str, trimmed)?)
    } else {
        (authority, 80)
    };

    if host.is_empty() {
        return Err(format!("empty host in '{trimmed}'"));
    }

    let addrs = resolve_loopback_addrs(host, port, trimmed)?;
    Ok(LoopbackWsTarget {
        url: trimmed.to_string(),
        addrs,
        path: if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        },
    })
}

fn parse_valid_port(raw: &str, full_url: &str) -> Result<u16, String> {
    let port = raw
        .parse::<u16>()
        .map_err(|_| format!("invalid port '{raw}' in '{full_url}'"))?;
    if port == 0 {
        return Err(format!("port 0 is not valid in '{full_url}'"));
    }
    Ok(port)
}

fn resolve_loopback_addrs(
    host: &str,
    port: u16,
    full_url: &str,
) -> Result<Vec<SocketAddr>, String> {
    if host.eq_ignore_ascii_case("localhost") {
        return Ok(vec![
            SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
            SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        ]);
    }
    let ip: IpAddr = host
        .parse()
        .map_err(|_| format!("non-loopback host '{host}' rejected in '{full_url}'"))?;
    match ip {
        IpAddr::V4(v4) if v4 == Ipv4Addr::LOCALHOST => Ok(vec![
            SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
            SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
        ]),
        IpAddr::V4(v4) if v4.is_loopback() => Ok(vec![SocketAddr::from((v4, port))]),
        IpAddr::V6(v6) if v6.is_loopback() => Ok(vec![SocketAddr::from((v6, port))]),
        _ => Err(format!("non-loopback IP '{ip}' rejected in '{full_url}'")),
    }
}

/// Event emitted from the background WebSocket thread to GPUI via `async_channel`.
#[derive(Debug, Clone, PartialEq)]
pub enum EditorLinkEvent {
    Connected,
    Disconnected { reason: String },
    Inbound(SurfaceInbound),
}

#[derive(Debug, Clone)]
enum WsControl {
    Send(SurfaceOutbound),
    SyncSnapshot(Vec<SurfaceOutbound>),
    Shutdown,
}

#[derive(Debug, Clone)]
struct WorkerSnapshot {
    app: String,
    surface: String,
    mode: EditorMode,
    picking: bool,
    fields: Vec<EditorFieldSpec>,
    selection: Option<EditorSelection>,
    values: Map<String, Value>,
    tree: Vec<EditorTreeNode>,
    deck: Option<EditorDeckPayload>,
}

impl WorkerSnapshot {
    fn from_core(app: String, surface: String, core: &EditorHostCore) -> Self {
        Self {
            app,
            surface,
            mode: core.mode(),
            picking: core.picking(),
            fields: core.fields().to_vec(),
            selection: core.selection().cloned(),
            values: core.values().clone(),
            tree: core.tree().to_vec(),
            deck: core.deck().cloned(),
        }
    }

    fn apply_outbound(&mut self, msg: &SurfaceOutbound) {
        match msg {
            SurfaceOutbound::Hello { app, surface, .. } => {
                self.app.clone_from(app);
                self.surface.clone_from(surface);
            }
            SurfaceOutbound::Mode { mode } => self.mode = *mode,
            SurfaceOutbound::Picking { active } => self.picking = *active,
            SurfaceOutbound::Fields { fields } => self.fields.clone_from(fields),
            SurfaceOutbound::Selection { selection } => self.selection.clone_from(selection),
            SurfaceOutbound::Values { values } => self.values.clone_from(values),
            SurfaceOutbound::Set { id, value } => {
                self.values.insert(id.clone(), value.clone());
            }
            SurfaceOutbound::Tree { nodes } => self.tree.clone_from(nodes),
            SurfaceOutbound::Deck { kdl, luau } => {
                if kdl.trim().is_empty() {
                    self.deck = None;
                } else {
                    self.deck = Some(EditorDeckPayload {
                        kdl: kdl.clone(),
                        luau: luau.clone(),
                    });
                }
            }
        }
    }

    fn initial_messages(&self) -> Vec<SurfaceOutbound> {
        let mut msgs = vec![
            SurfaceOutbound::Hello {
                v: EDITOR_LINK_VERSION,
                app: self.app.clone(),
                surface: self.surface.clone(),
            },
            SurfaceOutbound::Mode { mode: self.mode },
            SurfaceOutbound::Picking {
                active: self.picking,
            },
            SurfaceOutbound::Fields {
                fields: self.fields.clone(),
            },
            SurfaceOutbound::Selection {
                selection: self.selection.clone(),
            },
            SurfaceOutbound::Values {
                values: self.values.clone(),
            },
            SurfaceOutbound::Tree {
                nodes: self.tree.clone(),
            },
        ];
        if let Some(deck) = &self.deck {
            msgs.push(SurfaceOutbound::Deck {
                kdl: deck.kdl.clone(),
                luau: deck.luau.clone(),
            });
        }
        msgs
    }
}

/// Headless WebSocket client handle driven by `std::thread` + `tungstenite` + `async_channel`.
pub struct EditorLinkClient {
    ctrl_tx: mpsc::Sender<WsControl>,
    event_rx: async_channel::Receiver<EditorLinkEvent>,
    shutdown: Arc<AtomicBool>,
    worker_finished: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl EditorLinkClient {
    /// Spawn background WebSocket thread if `config.url` passes loopback validation.
    pub fn connect(
        config: EditorLinkConfig,
        initial_core: &EditorHostCore,
    ) -> Result<Self, String> {
        let primary = parse_loopback_ws_url(&config.url)?;
        let mut targets = vec![primary];
        if config.url.trim() == DEFAULT_EDITOR_LINK_URL
            && let Ok(fallback) = parse_loopback_ws_url(FALLBACK_EDITOR_LINK_URL)
        {
            targets.push(fallback);
        }
        let snapshot =
            WorkerSnapshot::from_core(config.app.clone(), config.surface.clone(), initial_core);
        let (ctrl_tx, ctrl_rx) = mpsc::channel::<WsControl>();
        let (event_tx, event_rx) = async_channel::unbounded::<EditorLinkEvent>();
        let shutdown = Arc::new(AtomicBool::new(false));
        let worker_finished = Arc::new(AtomicBool::new(false));

        let shutdown_bg = Arc::clone(&shutdown);
        let finished_bg = Arc::clone(&worker_finished);

        let worker = thread::Builder::new()
            .name(format!("creo-editor-link-{}", config.surface))
            .spawn(move || {
                run_ws_worker(
                    targets,
                    config.auto_reconnect,
                    snapshot,
                    ctrl_rx,
                    event_tx,
                    shutdown_bg,
                );
                finished_bg.store(true, Ordering::Release);
            })
            .map_err(|e| format!("failed to spawn editor-link worker: {e}"))?;

        Ok(Self {
            ctrl_tx,
            event_rx,
            shutdown,
            worker_finished,
            worker: Some(worker),
        })
    }

    #[must_use]
    pub fn events(&self) -> &async_channel::Receiver<EditorLinkEvent> {
        &self.event_rx
    }

    pub fn send(&self, msg: SurfaceOutbound) {
        let _ = self.ctrl_tx.send(WsControl::Send(msg));
    }

    pub fn send_all(&self, msgs: impl IntoIterator<Item = SurfaceOutbound>) {
        for msg in msgs {
            self.send(msg);
        }
    }

    pub fn sync_snapshot(&self, core: &EditorHostCore) {
        let _ = self
            .ctrl_tx
            .send(WsControl::SyncSnapshot(core.snapshot_outbound()));
    }

    #[must_use]
    pub fn is_worker_finished(&self) -> bool {
        self.worker_finished.load(Ordering::Acquire)
    }
}

impl Drop for EditorLinkClient {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Release);
        let _ = self.ctrl_tx.send(WsControl::Shutdown);
        self.event_rx.close();
        let _ = self.worker.take();
    }
}

fn connect_dual_stack(addrs: &[SocketAddr], shutdown: &AtomicBool) -> Result<TcpStream, String> {
    let mut last_err = None;
    for addr in addrs {
        if shutdown.load(Ordering::Acquire) {
            return Err("shutdown requested".into());
        }
        match TcpStream::connect_timeout(addr, CONNECT_TIMEOUT) {
            Ok(stream) => return Ok(stream),
            Err(err) => last_err = Some(format!("{addr}: {err}")),
        }
    }
    Err(last_err.unwrap_or_else(|| "no loopback address available".into()))
}

fn send_outbound_ws<S: std::io::Read + std::io::Write>(
    ws: &mut tungstenite::WebSocket<S>,
    msg: &SurfaceOutbound,
) -> Result<(), String> {
    let text = serde_json::to_string(msg).map_err(|e| e.to_string())?;
    ws.send(Message::Text(text.into()))
        .map_err(|e| e.to_string())
}

fn drain_controls(
    ctrl_rx: &mpsc::Receiver<WsControl>,
    snapshot: &mut WorkerSnapshot,
    pending_sends: &mut Vec<SurfaceOutbound>,
) -> bool {
    loop {
        match ctrl_rx.try_recv() {
            Ok(WsControl::Send(msg)) => {
                snapshot.apply_outbound(&msg);
                pending_sends.push(msg);
            }
            Ok(WsControl::SyncSnapshot(msgs)) => {
                for msg in &msgs {
                    snapshot.apply_outbound(msg);
                }
            }
            Ok(WsControl::Shutdown) | Err(TryRecvError::Disconnected) => return false,
            Err(TryRecvError::Empty) => return true,
        }
    }
}

fn wait_for_reconnect(
    ctrl_rx: &mpsc::Receiver<WsControl>,
    snapshot: &mut WorkerSnapshot,
    shutdown: &AtomicBool,
) -> bool {
    let deadline = Instant::now() + RECONNECT_DELAY;
    loop {
        if shutdown.load(Ordering::Acquire) {
            return false;
        }
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            return true;
        };
        match ctrl_rx.recv_timeout(remaining.min(Duration::from_millis(50))) {
            Ok(WsControl::Send(msg)) => snapshot.apply_outbound(&msg),
            Ok(WsControl::SyncSnapshot(msgs)) => {
                for msg in &msgs {
                    snapshot.apply_outbound(msg);
                }
            }
            Ok(WsControl::Shutdown) | Err(RecvTimeoutError::Disconnected) => return false,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

fn connect_candidates(
    targets: &[LoopbackWsTarget],
    shutdown: &AtomicBool,
) -> Result<(TcpStream, String), String> {
    let mut last_err = None;
    for target in targets {
        match connect_dual_stack(&target.addrs, shutdown) {
            Ok(stream) => return Ok((stream, target.url.clone())),
            Err(err) => last_err = Some(err),
        }
    }
    Err(last_err.unwrap_or_else(|| "no loopback target available".into()))
}

fn run_ws_worker(
    targets: Vec<LoopbackWsTarget>,
    auto_reconnect: bool,
    mut snapshot: WorkerSnapshot,
    ctrl_rx: mpsc::Receiver<WsControl>,
    event_tx: async_channel::Sender<EditorLinkEvent>,
    shutdown: Arc<AtomicBool>,
) {
    let mut pending = Vec::new();
    loop {
        if shutdown.load(Ordering::Acquire)
            || !drain_controls(&ctrl_rx, &mut snapshot, &mut pending)
        {
            break;
        }
        pending.clear();

        let (stream, connected_url) = match connect_candidates(&targets, &shutdown) {
            Ok(pair) => pair,
            Err(reason) => {
                let _ = event_tx.send_blocking(EditorLinkEvent::Disconnected { reason });
                if !auto_reconnect || !wait_for_reconnect(&ctrl_rx, &mut snapshot, &shutdown) {
                    break;
                }
                continue;
            }
        };

        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT));
        let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));

        let mut ws = match tungstenite::client(connected_url.as_str(), stream) {
            Ok((ws, _resp)) => ws,
            Err(err) => {
                let _ = event_tx.send_blocking(EditorLinkEvent::Disconnected {
                    reason: format!("ws handshake failed: {err}"),
                });
                if !auto_reconnect || !wait_for_reconnect(&ctrl_rx, &mut snapshot, &shutdown) {
                    break;
                }
                continue;
            }
        };

        let _ = ws.get_mut().set_read_timeout(Some(READ_TIMEOUT));

        let mut initial_ok = true;
        for msg in snapshot.initial_messages() {
            if send_outbound_ws(&mut ws, &msg).is_err() {
                initial_ok = false;
                break;
            }
        }
        if !initial_ok {
            let _ = ws.close(None);
            if !auto_reconnect || !wait_for_reconnect(&ctrl_rx, &mut snapshot, &shutdown) {
                break;
            }
            continue;
        }

        if event_tx.send_blocking(EditorLinkEvent::Connected).is_err() {
            let _ = ws.close(None);
            break;
        }

        let disconnect_reason: String;
        loop {
            if shutdown.load(Ordering::Acquire) {
                let _ = ws.close(None);
                return;
            }

            pending.clear();
            if !drain_controls(&ctrl_rx, &mut snapshot, &mut pending) {
                let _ = ws.close(None);
                return;
            }
            let mut send_err = None;
            for msg in &pending {
                if let Err(err) = send_outbound_ws(&mut ws, msg) {
                    send_err = Some(err);
                    break;
                }
            }
            if let Some(reason) = send_err {
                disconnect_reason = reason;
                break;
            }

            match ws.read() {
                Ok(Message::Text(txt)) => {
                    if let Ok(inbound) = serde_json::from_str::<SurfaceInbound>(&txt)
                        && event_tx
                            .send_blocking(EditorLinkEvent::Inbound(inbound))
                            .is_err()
                    {
                        let _ = ws.close(None);
                        return;
                    }
                }
                Ok(Message::Ping(payload)) => {
                    if let Err(err) = ws.send(Message::Pong(payload)) {
                        disconnect_reason = err.to_string();
                        break;
                    }
                }
                Ok(Message::Close(_)) => {
                    disconnect_reason = "peer closed WebSocket".into();
                    break;
                }
                Ok(_) => {}
                Err(tungstenite::Error::Io(ref err))
                    if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                Err(err) => {
                    disconnect_reason = err.to_string();
                    break;
                }
            }
        }

        let _ = ws.close(None);
        let _ = event_tx.send_blocking(EditorLinkEvent::Disconnected {
            reason: disconnect_reason,
        });

        if !auto_reconnect || !wait_for_reconnect(&ctrl_rx, &mut snapshot, &shutdown) {
            break;
        }
    }
}

type ChangeCallback = Box<dyn FnMut(&EditorHostCore) + 'static>;
type ValueChangeCallback = Box<dyn FnMut(&str, &Value) + 'static>;

/// GPUI `Entity` hosting [`EditorHostCore`] + zero-polling `async_channel` Editor Link event loop.
pub struct CreoEditorHost {
    core: EditorHostCore,
    client: Option<EditorLinkClient>,
    connected: bool,
    last_error: Option<String>,
    on_change_callbacks: Vec<ChangeCallback>,
    on_value_callbacks: Vec<ValueChangeCallback>,
}

impl CreoEditorHost {
    /// Create a live Editor Link surface host connecting to `config.url` in a background thread.
    pub fn new(
        config: EditorLinkConfig,
        fields: Vec<EditorFieldSpec>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut core = EditorHostCore::new(fields);
        core.set_mode(config.initial_mode);

        let (client, last_error) = match EditorLinkClient::connect(config, &core) {
            Ok(client) => (Some(client), None),
            Err(err) => (None, Some(err)),
        };

        if let Some(client) = &client {
            let rx = client.events().clone();
            cx.spawn(async move |this_weak, cx| {
                while let Ok(ev) = rx.recv().await {
                    let keep_going = this_weak
                        .update(cx, |this, cx| {
                            this.handle_link_event(ev, cx);
                        })
                        .is_ok();
                    if !keep_going {
                        break;
                    }
                }
            })
            .detach();
        }

        Self {
            core,
            client,
            connected: false,
            last_error,
            on_change_callbacks: Vec::new(),
            on_value_callbacks: Vec::new(),
        }
    }

    /// Create an offline [`CreoEditorHost`] with no WebSocket connection (useful in tests / prod).
    pub fn offline(fields: Vec<EditorFieldSpec>, _cx: &mut Context<Self>) -> Self {
        Self {
            core: EditorHostCore::new(fields),
            client: None,
            connected: false,
            last_error: None,
            on_change_callbacks: Vec::new(),
            on_value_callbacks: Vec::new(),
        }
    }

    #[must_use]
    pub fn core(&self) -> &EditorHostCore {
        &self.core
    }

    #[must_use]
    pub const fn is_connected(&self) -> bool {
        self.connected
    }

    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    #[must_use]
    pub const fn mode(&self) -> EditorMode {
        self.core.mode()
    }

    #[must_use]
    pub const fn picking(&self) -> bool {
        self.core.picking()
    }

    #[must_use]
    pub fn selection(&self) -> Option<&EditorSelection> {
        self.core.selection()
    }

    #[must_use]
    pub fn tree(&self) -> &[EditorTreeNode] {
        self.core.tree()
    }

    pub fn add_on_change(&mut self, cb: impl FnMut(&EditorHostCore) + 'static) {
        self.on_change_callbacks.push(Box::new(cb));
    }

    #[must_use]
    pub fn on_change(mut self, cb: impl FnMut(&EditorHostCore) + 'static) -> Self {
        self.add_on_change(cb);
        self
    }

    pub fn add_on_value_change(&mut self, cb: impl FnMut(&str, &Value) + 'static) {
        self.on_value_callbacks.push(Box::new(cb));
    }

    #[must_use]
    pub fn on_value_change(mut self, cb: impl FnMut(&str, &Value) + 'static) -> Self {
        self.add_on_value_change(cb);
        self
    }

    fn emit_change_callbacks(&mut self, changed_values: &[(String, Value)]) {
        for (id, value) in changed_values {
            for cb in &mut self.on_value_callbacks {
                cb(id, value);
            }
        }
        for cb in &mut self.on_change_callbacks {
            cb(&self.core);
        }
    }

    fn handle_link_event(&mut self, ev: EditorLinkEvent, cx: &mut Context<Self>) {
        match ev {
            EditorLinkEvent::Connected => {
                self.connected = true;
                self.last_error = None;
                cx.notify();
                cx.refresh_windows();
            }
            EditorLinkEvent::Disconnected { reason } => {
                self.connected = false;
                self.last_error = Some(reason);
                cx.notify();
            }
            EditorLinkEvent::Inbound(inbound) => {
                let outcome = self.core.apply_inbound_tracking(inbound);
                if let Some(client) = &self.client {
                    client.send_all(outcome.outbound);
                    client.sync_snapshot(&self.core);
                }
                if outcome.state_changed {
                    self.emit_change_callbacks(&outcome.changed_values);
                    cx.notify();
                    cx.refresh_windows();
                }
            }
        }
    }

    pub fn set_value(
        &mut self,
        id: &str,
        value: Value,
        cx: &mut Context<Self>,
    ) -> Result<Value, String> {
        let prev = self.core.get_value(id).cloned();
        let next = self.core.set_value(id, value)?;
        if let Some(client) = &self.client {
            client.send(SurfaceOutbound::Set {
                id: id.to_string(),
                value: next.clone(),
            });
        }
        if prev.as_ref() != Some(&next) {
            self.emit_change_callbacks(&[(id.to_string(), next.clone())]);
            cx.notify();
            cx.refresh_windows();
        }
        Ok(next)
    }

    pub fn set_mode(&mut self, mode: EditorMode, cx: &mut Context<Self>) {
        let prev_mode = self.core.mode();
        let prev_picking = self.core.picking();
        let had_selection = self.core.selection().is_some();
        self.core.set_mode(mode);

        if let Some(client) = &self.client {
            if prev_mode != mode {
                client.send(SurfaceOutbound::Mode { mode });
            }
            if mode == EditorMode::Off {
                if prev_picking {
                    client.send(SurfaceOutbound::Picking { active: false });
                }
                if had_selection {
                    client.send(SurfaceOutbound::Selection { selection: None });
                }
            } else if prev_mode == EditorMode::Off && !self.core.tree().is_empty() {
                client.send(SurfaceOutbound::Tree {
                    nodes: self.core.tree().to_vec(),
                });
            }
        }
        if prev_mode != mode || prev_picking != self.core.picking() || had_selection {
            self.emit_change_callbacks(&[]);
            cx.notify();
            cx.refresh_windows();
        }
    }

    pub fn set_picking(&mut self, active: bool, cx: &mut Context<Self>) {
        let prev = self.core.picking();
        self.core.set_picking(active);
        if let Some(client) = &self.client {
            client.send(SurfaceOutbound::Picking { active });
        }
        if prev != active {
            self.emit_change_callbacks(&[]);
            cx.notify();
        }
    }

    pub fn set_selection(&mut self, selection: Option<EditorSelection>, cx: &mut Context<Self>) {
        self.core.set_selection(selection.clone());
        if let Some(client) = &self.client {
            client.send(SurfaceOutbound::Selection { selection });
        }
        self.emit_change_callbacks(&[]);
        cx.notify();
    }

    pub fn set_tree(&mut self, nodes: Vec<EditorTreeNode>, cx: &mut Context<Self>) {
        self.core.set_tree(nodes.clone());
        if let Some(client) = &self.client {
            client.send(SurfaceOutbound::Tree { nodes });
        }
        cx.notify();
    }

    pub fn bind_node_fields(&mut self, node_id: impl Into<String>, field_ids: Vec<String>) {
        self.core.bind_node_fields(node_id, field_ids);
    }

    pub fn bind_component_fields(
        &mut self,
        component_id: impl Into<String>,
        field_ids: Vec<String>,
    ) {
        self.core.bind_component_fields(component_id, field_ids);
    }

    pub fn register_fields(&mut self, fields: Vec<EditorFieldSpec>, cx: &mut Context<Self>) {
        self.core.register_fields(fields);
        if let Some(client) = &self.client {
            client.send(SurfaceOutbound::Fields {
                fields: self.core.fields().to_vec(),
            });
            client.send(SurfaceOutbound::Values {
                values: self.core.values().clone(),
            });
        }
        self.emit_change_callbacks(&[]);
        cx.notify();
        cx.refresh_windows();
    }

    /// Idempotently register a component node and its [`ControlDef`] slice, broadcasting only on diff.
    pub fn register_control_node(
        &mut self,
        node_id: &str,
        label: &str,
        controls: &[ControlDef],
        theme: Option<&CreoTheme>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self
            .core
            .register_control_node(node_id, label, controls, theme)
        {
            return false;
        }
        if let Some(client) = &self.client {
            client.send(SurfaceOutbound::Fields {
                fields: self.core.fields().to_vec(),
            });
            client.send(SurfaceOutbound::Values {
                values: self.core.values().clone(),
            });
            client.send(SurfaceOutbound::Tree {
                nodes: self.core.tree().to_vec(),
            });
            client.sync_snapshot(&self.core);
        }
        self.emit_change_callbacks(&[]);
        cx.notify();
        true
    }

    /// Trigger local component selection (e.g. from `.controls(...)` click during `Live + Pick`).
    pub fn select_node_local(&mut self, node_id: &str, cx: &mut Context<Self>) -> bool {
        let outcome = self
            .core
            .apply_inbound_tracking(SurfaceInbound::SelectNode {
                id: node_id.to_owned(),
            });
        if let Some(client) = &self.client {
            client.send_all(outcome.outbound);
            client.sync_snapshot(&self.core);
        }
        if outcome.state_changed {
            self.emit_change_callbacks(&outcome.changed_values);
            cx.notify();
            cx.refresh_windows();
        }
        outcome.state_changed
    }

    /// Read a strongly typed, clamped live control value directly from this host.
    #[must_use]
    pub fn control<T: ControlValue>(&self, spec: &ControlSpec<T>) -> T {
        self.core.control(spec)
    }

    /// Advertise an App-bundled KDL Deck (and optional Luau binding script) over Editor Link.
    /// Local `~/.config/creo/decks/<app>.kdl` overrides take precedence in `creo-ui-inspector`.
    pub fn set_deck(
        &mut self,
        kdl: impl Into<String>,
        luau: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.core.set_deck(kdl, luau);
        if let Some(client) = &self.client {
            let (kdl_out, luau_out) = match self.core.deck() {
                Some(d) => (d.kdl.clone(), d.luau.clone()),
                None => (String::new(), None),
            };
            client.send(SurfaceOutbound::Deck {
                kdl: kdl_out,
                luau: luau_out,
            });
            client.sync_snapshot(&self.core);
        }
        cx.notify();
    }

    pub fn reset_all(&mut self, cx: &mut Context<Self>) {
        let changed = self.core.reset_all();
        if let Some(client) = &self.client {
            client.send(SurfaceOutbound::Values {
                values: self.core.values().clone(),
            });
        }
        if !changed.is_empty() {
            self.emit_change_callbacks(&changed);
            cx.notify();
            cx.refresh_windows();
        }
    }

    pub fn reset_field(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let prev = self.core.get_value(id).cloned();
        let Some(initial) = self.core.reset_field(id) else {
            return false;
        };
        if let Some(client) = &self.client {
            client.send(SurfaceOutbound::Set {
                id: id.to_string(),
                value: initial.clone(),
            });
        }
        if prev.as_ref() != Some(&initial) {
            self.emit_change_callbacks(&[(id.to_string(), initial)]);
            cx.notify();
            cx.refresh_windows();
        }
        true
    }

    // --- Typed fast readers forwarded to EditorHostCore ---

    #[must_use]
    pub fn get_value(&self, id: &str) -> Option<&Value> {
        self.core.get_value(id)
    }

    #[must_use]
    pub fn get_number(&self, id: &str, fallback: f64) -> f64 {
        self.core.get_number(id, fallback)
    }

    #[must_use]
    pub fn get_f32(&self, id: &str, fallback: f32) -> f32 {
        self.core.get_f32(id, fallback)
    }

    #[must_use]
    pub fn get_bool(&self, id: &str, fallback: bool) -> bool {
        self.core.get_bool(id, fallback)
    }

    #[must_use]
    pub fn get_string(&self, id: &str, fallback: &str) -> String {
        self.core.get_string(id, fallback)
    }

    #[must_use]
    pub fn get_color_rgb(&self, id: &str, fallback: Rgb) -> Rgb {
        self.core.get_color_rgb(id, fallback)
    }

    #[must_use]
    pub fn get_color_rgba(&self, id: &str, fallback: Rgba) -> Rgba {
        self.core.get_color_rgba(id, fallback)
    }
}

/// Optional GPUI `Global` wrapper holding the primary [`CreoEditorHost`] entity handle.
#[derive(Clone)]
pub struct CreoEditorHostGlobal(pub Entity<CreoEditorHost>);

impl Global for CreoEditorHostGlobal {}

/// Convenience extension trait on `gpui::App` for storing/reading [`CreoEditorHostGlobal`].
pub trait CreoAppEditorExt {
    fn set_creo_editor_host(&mut self, host: Entity<CreoEditorHost>);
    fn creo_editor_host(&self) -> Option<Entity<CreoEditorHost>>;
}

impl CreoAppEditorExt for App {
    fn set_creo_editor_host(&mut self, host: Entity<CreoEditorHost>) {
        self.set_global(CreoEditorHostGlobal(host));
    }

    fn creo_editor_host(&self) -> Option<Entity<CreoEditorHost>> {
        self.try_global::<CreoEditorHostGlobal>()
            .map(|g| g.0.clone())
    }
}

/// Apply a 2px Editor Mode selection / hover outline to any GPUI [`Styled`] element (`Div` or `Stateful<Div>`).
#[must_use]
pub fn apply_editor_outline_styled<E: Styled>(
    el: E,
    selected: bool,
    hovered: bool,
    theme: &CreoTheme,
) -> E {
    let _outline_width = tokens::EDITOR_MODE_SELECTION_OUTLINE_WIDTH;
    if selected {
        el.border_2().border_color(to_rgba(theme.semantic_info))
    } else if hovered {
        let mut hover_color = to_rgba(theme.semantic_info_hover);
        hover_color.a *= 0.75;
        el.border_2().border_color(hover_color)
    } else {
        el
    }
}

/// Apply a 2px Editor Mode selection / hover outline to a GPUI [`Div`] using theme tokens.
#[must_use]
pub fn apply_editor_outline(div: Div, selected: bool, hovered: bool, theme: &CreoTheme) -> Div {
    apply_editor_outline_styled(div, selected, hovered, theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn sample_fields() -> Vec<EditorFieldSpec> {
        vec![
            EditorFieldSpec::number("card.pad", "余白", 16.0, 4.0, 32.0, 0.5)
                .unit("px")
                .group("card")
                .semantic("tool")
                .scope("component")
                .css_var("--_card__pad")
                .order(1),
            EditorFieldSpec::color("card.bg", "背景色 🎨", "#1a2b3c")
                .group("card")
                .css_var("--_card__bg"),
            EditorFieldSpec::boolean("card.shadow", "影", true).group("card"),
            EditorFieldSpec::select(
                "card.align",
                "配置",
                vec!["start".into(), "center".into(), "end".into()],
                "center",
            )
            .group("card"),
            EditorFieldSpec::text("card.title", "タイトル", "初期タイトル 🚀").group("card"),
            EditorFieldSpec::readonly_text("card.version", "バージョン", "v1.0.0").group("card"),
        ]
    }

    #[test]
    fn wire_json_matches_link_protocol_camel_case_and_tags() {
        let field = EditorFieldSpec::number("pad", "Pad", 12.0, 4.0, 24.0, 2.0)
            .unit("px")
            .css_var("--_card__pad");
        let json_val = serde_json::to_value(&field).expect("serialize field");
        assert_eq!(json_val["type"], json!("number"));
        assert_eq!(json_val["cssVar"], json!("--_card__pad"));
        assert!(json_val.get("fieldType").is_none());
        assert!(json_val.get("css_var").is_none());

        let hello = SurfaceOutbound::Hello {
            v: EDITOR_LINK_VERSION,
            app: "Vantage Point".into(),
            surface: "vp-app#0".into(),
        };
        assert_eq!(
            serde_json::to_value(&hello).expect("serialize hello"),
            json!({
                "t": "hello",
                "v": 1,
                "app": "Vantage Point",
                "surface": "vp-app#0"
            })
        );

        let inbound: SurfaceInbound = serde_json::from_str(r#"{"t":"select_node","id":"node-1"}"#)
            .expect("parse select_node");
        assert_eq!(
            inbound,
            SurfaceInbound::SelectNode {
                id: "node-1".into()
            }
        );
    }

    #[test]
    fn core_validates_clamps_quantizes_and_protects_readonly_text() {
        let mut core = EditorHostCore::new(sample_fields());

        // Numeric string coercion + clamp + step snap without floating drift
        assert_eq!(core.set_value("card.pad", json!("99.5")), Ok(json!(32.0)));
        assert_eq!(core.get_f32("card.pad", 0.0), 32.0);
        assert_eq!(core.set_value("card.pad", json!(-2)), Ok(json!(4.0)));
        assert_eq!(core.set_value("card.pad", json!(12.74)), Ok(json!(12.5)));
        assert!(core.set_value("card.pad", json!("NaN")).is_err());
        assert!(core.set_value("card.pad", json!(true)).is_err());

        // Boolean strict check
        assert_eq!(
            core.set_value("card.shadow", json!(false)),
            Ok(json!(false))
        );
        assert!(!core.get_bool("card.shadow", true));
        assert!(core.set_value("card.shadow", json!("false")).is_err());

        // Select options validation
        assert_eq!(core.set_value("card.align", json!("end")), Ok(json!("end")));
        assert!(core.set_value("card.align", json!("justify")).is_err());

        // Color & text accept strings only, supporting Japanese & surrogate emoji
        assert_eq!(
            core.set_value("card.title", json!("こんにちは 🌟 絵文字")),
            Ok(json!("こんにちは 🌟 絵文字"))
        );
        assert_eq!(core.get_string("card.title", ""), "こんにちは 🌟 絵文字");
        assert!(core.set_value("card.title", json!(123)).is_err());
        assert!(core.set_value("card.bg", json!(false)).is_err());

        // readonly-text rejects set and skips reset
        assert!(core.set_value("card.version", json!("v2.0.0")).is_err());
        assert_eq!(core.get_string("card.version", ""), "v1.0.0");
        assert!(core.reset_field("card.version").is_none());
    }

    #[test]
    fn core_handles_get_reset_and_select_node_descendants() {
        let mut core = EditorHostCore::new(sample_fields());
        core.set_tree(vec![
            EditorTreeNode::new("root-1", "panel", "メインパネル")
                .knob_count(1)
                .children(vec![
                    EditorTreeNode::new("child-card", "card", "カード 🎨")
                        .count(2)
                        .knob_count(5),
                ]),
        ]);
        core.bind_node_fields("child-card", vec!["card.pad".into(), "card.bg".into()]);

        // Get returns full 6-message snapshot
        let snapshot = core.apply_inbound(SurfaceInbound::Get);
        assert_eq!(snapshot.len(), 6);
        assert!(matches!(snapshot[0], SurfaceOutbound::Mode { .. }));
        assert!(matches!(snapshot[1], SurfaceOutbound::Picking { .. }));
        assert!(matches!(snapshot[2], SurfaceOutbound::Fields { .. }));
        assert!(matches!(snapshot[3], SurfaceOutbound::Selection { .. }));
        assert!(matches!(snapshot[4], SurfaceOutbound::Values { .. }));
        assert!(matches!(snapshot[5], SurfaceOutbound::Tree { .. }));

        // Turn mode Off, then verify SelectNode also auto-promotes Off -> On (matching link.ts)
        let _ = core.apply_inbound(SurfaceInbound::Mode {
            mode: EditorMode::Off,
        });
        assert_eq!(core.mode(), EditorMode::Off);
        assert!(core.selection().is_none());
        let from_off_out = core.apply_inbound(SurfaceInbound::SelectNode {
            id: "root-1".into(),
        });
        assert_eq!(core.mode(), EditorMode::On);
        assert_eq!(
            from_off_out.first(),
            Some(&SurfaceOutbound::Mode {
                mode: EditorMode::On
            })
        );

        // Pick activates picking (and enables mode if off)
        let _ = core.apply_inbound(SurfaceInbound::Mode {
            mode: EditorMode::Off,
        });
        let pick_out = core.apply_inbound(SurfaceInbound::Pick { active: true });
        assert_eq!(
            pick_out,
            vec![
                SurfaceOutbound::Mode {
                    mode: EditorMode::On
                },
                SurfaceOutbound::Picking { active: true },
            ]
        );
        assert!(core.picking());

        // SelectNode finds nested descendant, clears picking, updates selection
        let sel_out = core.apply_inbound(SurfaceInbound::SelectNode {
            id: "child-card".into(),
        });
        assert!(!core.picking());
        assert_eq!(
            sel_out,
            vec![
                SurfaceOutbound::Picking { active: false },
                SurfaceOutbound::Selection {
                    selection: Some(EditorSelection {
                        target_id: "child-card".into(),
                        field_ids: vec!["card.pad".into(), "card.bg".into()],
                        component_id: Some("card".into()),
                    }),
                },
            ]
        );

        // Unknown node is ignored
        assert!(
            core.apply_inbound(SurfaceInbound::SelectNode {
                id: "missing-node".into(),
            })
            .is_empty()
        );

        // Single reset & full reset skip readonly-text
        let _ = core.set_value("card.pad", json!(28.0));
        let _ = core.set_value("card.shadow", json!(false));
        let single_reset = core.apply_inbound(SurfaceInbound::Reset {
            id: Some("card.pad".into()),
        });
        assert_eq!(
            single_reset,
            vec![SurfaceOutbound::Set {
                id: "card.pad".into(),
                value: json!(16.0),
            }]
        );
        assert_eq!(core.get_f32("card.pad", 0.0), 16.0);
        assert!(!core.get_bool("card.shadow", true));

        assert!(
            core.apply_inbound(SurfaceInbound::Reset {
                id: Some("card.version".into()),
            })
            .is_empty()
        );

        let all_reset = core.apply_inbound(SurfaceInbound::Reset { id: None });
        assert_eq!(all_reset.len(), 1);
        assert!(matches!(all_reset[0], SurfaceOutbound::Values { .. }));
        assert!(core.get_bool("card.shadow", false));
    }

    #[test]
    fn core_resolves_oklch_and_hex_colors() {
        let mut core = EditorHostCore::new(sample_fields());
        let fallback = Rgb::new(10, 20, 30);

        let hex_rgb = core.get_color_rgb("card.bg", fallback);
        assert_eq!(hex_rgb, Rgb::new(0x1a, 0x2b, 0x3c));

        core.set_value("card.bg", json!("oklch(0.75 0.12 160)"))
            .expect("oklch string accepted");
        let oklch_rgb = core.get_color_rgb("card.bg", fallback);
        assert!(oklch_rgb.g > oklch_rgb.r && oklch_rgb.g > 150);

        let rgba = core.get_color_rgba("card.bg", to_rgba(fallback));
        assert!((rgba.g - f32::from(oklch_rgb.g) / 255.0).abs() < 0.01);

        core.set_value("card.bg", json!("not-a-color"))
            .expect("raw string allowed");
        assert_eq!(core.get_color_rgb("card.bg", fallback), fallback);
    }

    #[test]
    fn core_upsert_and_remove_field_maintains_consistency() {
        let mut core = EditorHostCore::new(vec![EditorFieldSpec::number(
            "a", "A", 10.0, 0.0, 20.0, 1.0,
        )]);
        core.set_selection(Some(EditorSelection::new("node", vec!["a".into()])));
        core.upsert_field(EditorFieldSpec::boolean("b", "B", true));
        assert!(core.get_bool("b", false));
        assert!(core.remove_field("a"));
        assert!(!core.remove_field("a"));
        assert!(core.get_value("a").is_none());
        assert!(
            core.selection()
                .expect("selection kept")
                .field_ids
                .is_empty()
        );
    }

    #[test]
    fn loopback_url_parser_allows_only_local_ws_and_rejects_remote_hosts() {
        let v4 = parse_loopback_ws_url("ws://127.0.0.1:32000/link").expect("v4 loopback");
        assert_eq!(v4.addrs[0], "[::1]:32000".parse().unwrap());
        assert_eq!(v4.addrs[1], "127.0.0.1:32000".parse().unwrap());

        let lh = parse_loopback_ws_url("ws://localhost:32010/link").expect("localhost");
        assert_eq!(lh.addrs.len(), 2);

        let v6 = parse_loopback_ws_url("ws://[::1]:32000/link").expect("v6 loopback");
        assert_eq!(v6.addrs, vec!["[::1]:32000".parse().unwrap()]);

        assert!(parse_loopback_ws_url("ws://example.com:32000/link").is_err());
        assert!(parse_loopback_ws_url("ws://192.168.1.50:32000/link").is_err());
        assert!(parse_loopback_ws_url("ws://0.0.0.0:32000/link").is_err());
        assert!(parse_loopback_ws_url("ws://user@127.0.0.1:32000/link").is_err());
        assert!(parse_loopback_ws_url("wss://127.0.0.1:32000/link").is_err());
        assert!(parse_loopback_ws_url("http://127.0.0.1:32000/link").is_err());
    }

    fn recv_event_timeout(
        rx: &async_channel::Receiver<EditorLinkEvent>,
        timeout: Duration,
    ) -> EditorLinkEvent {
        let deadline = Instant::now() + timeout;
        loop {
            match rx.try_recv() {
                Ok(ev) => return ev,
                Err(async_channel::TryRecvError::Empty) => {
                    assert!(
                        Instant::now() < deadline,
                        "timed out waiting for EditorLinkEvent"
                    );
                    thread::sleep(Duration::from_millis(2));
                }
                Err(async_channel::TryRecvError::Closed) => {
                    panic!("EditorLinkEvent channel closed unexpectedly");
                }
            }
        }
    }

    fn recv_server_json_timeout(
        rx: &mpsc::Receiver<SurfaceOutbound>,
        timeout: Duration,
    ) -> SurfaceOutbound {
        rx.recv_timeout(timeout)
            .expect("timed out waiting for server outbound message")
    }

    fn run_e2e_roundtrip_on_addr(bind_addr: &str, url_host: &str) {
        let listener = TcpListener::bind(bind_addr).expect("bind test ws listener");
        let port = listener.local_addr().expect("local_addr").port();
        let url = format!("ws://{url_host}:{port}/link");

        let (server_outbound_tx, server_outbound_rx) = mpsc::channel::<SurfaceOutbound>();
        let (server_cmd_tx, server_cmd_rx) = mpsc::channel::<SurfaceInbound>();
        let (server_closed_tx, server_closed_rx) = mpsc::channel::<()>();

        let server_handle = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("accept client");
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut ws = tungstenite::accept(stream).expect("ws accept");
            let _ = ws
                .get_mut()
                .set_read_timeout(Some(Duration::from_millis(20)));

            let deadline = Instant::now() + Duration::from_secs(4);
            while Instant::now() < deadline {
                while let Ok(cmd) = server_cmd_rx.try_recv() {
                    let txt = serde_json::to_string(&cmd).unwrap();
                    ws.send(Message::Text(txt.into())).unwrap();
                }
                match ws.read() {
                    Ok(Message::Text(txt)) => {
                        if let Ok(msg) = serde_json::from_str::<SurfaceOutbound>(&txt) {
                            let _ = server_outbound_tx.send(msg);
                        }
                    }
                    Ok(Message::Close(_)) => {
                        let _ = server_closed_tx.send(());
                        return;
                    }
                    Ok(_) => {}
                    Err(tungstenite::Error::Io(ref err))
                        if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
                    Err(_) => {
                        let _ = server_closed_tx.send(());
                        return;
                    }
                }
            }
        });

        let mut core = EditorHostCore::new(sample_fields());
        let config = EditorLinkConfig::new("Vantage Point", "vp-app#0")
            .with_url(url)
            .with_auto_reconnect(false);
        let client = EditorLinkClient::connect(config, &core).expect("connect client");

        // 1. Receive initial hello + snapshot on server
        let mut got_hello = false;
        let mut got_fields = false;
        let mut got_values = false;
        for _ in 0..7 {
            match recv_server_json_timeout(&server_outbound_rx, Duration::from_secs(3)) {
                SurfaceOutbound::Hello { v, app, surface } => {
                    assert_eq!(v, 1);
                    assert_eq!(app, "Vantage Point");
                    assert_eq!(surface, "vp-app#0");
                    got_hello = true;
                }
                SurfaceOutbound::Fields { fields } => {
                    assert_eq!(fields.len(), 6);
                    got_fields = true;
                }
                SurfaceOutbound::Values { values } => {
                    assert_eq!(values.get("card.pad"), Some(&json!(16.0)));
                    got_values = true;
                }
                _ => {}
            }
        }
        assert!(got_hello && got_fields && got_values);

        // Wait for Connected event on async_channel
        assert_eq!(
            recv_event_timeout(client.events(), Duration::from_secs(3)),
            EditorLinkEvent::Connected
        );

        // 2. Hub sends { "t": "set" } out-of-range -> client receives via async_channel & clamps
        server_cmd_tx
            .send(SurfaceInbound::Set {
                id: "card.pad".into(),
                value: json!(99.0),
            })
            .unwrap();
        let ev = recv_event_timeout(client.events(), Duration::from_secs(3));
        match ev {
            EditorLinkEvent::Inbound(inbound) => {
                let out = core.apply_inbound(inbound);
                assert!(out.is_empty(), "inbound set must suppress echo");
                assert_eq!(core.get_f32("card.pad", 0.0), 32.0);
            }
            other => panic!("expected Inbound(Set), got {other:?}"),
        }

        // 3. Hub sends { "t": "reset" } -> client resets and replies Set back to Hub
        server_cmd_tx
            .send(SurfaceInbound::Reset {
                id: Some("card.pad".into()),
            })
            .unwrap();
        let ev = recv_event_timeout(client.events(), Duration::from_secs(3));
        match ev {
            EditorLinkEvent::Inbound(inbound) => {
                let out = core.apply_inbound(inbound);
                client.send_all(out);
            }
            other => panic!("expected Inbound(Reset), got {other:?}"),
        }
        let reply = recv_server_json_timeout(&server_outbound_rx, Duration::from_secs(3));
        assert_eq!(
            reply,
            SurfaceOutbound::Set {
                id: "card.pad".into(),
                value: json!(16.0),
            }
        );

        // 4. Drop cleanly closes WS and terminates background worker
        let finished_flag = Arc::clone(&client.worker_finished);
        drop(client);
        server_closed_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("server should observe clean WS close");
        let join_deadline = Instant::now() + Duration::from_secs(2);
        while !finished_flag.load(Ordering::Acquire) {
            assert!(
                Instant::now() < join_deadline,
                "worker thread did not terminate after Drop"
            );
            thread::sleep(Duration::from_millis(5));
        }
        server_handle.join().expect("server thread join");
    }

    #[test]
    fn e2e_loopback_ipv4_and_ipv6_websocket_roundtrip_and_clean_drop() {
        run_e2e_roundtrip_on_addr("127.0.0.1:0", "127.0.0.1");
        if TcpListener::bind("[::1]:0").is_ok() {
            run_e2e_roundtrip_on_addr("[::1]:0", "[::1]");
        }
    }

    #[test]
    fn drop_interrupts_auto_reconnect_backoff_without_hanging() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let core = EditorHostCore::new(sample_fields());
        let config = EditorLinkConfig::new("TestApp", "test#0")
            .with_port(port)
            .with_auto_reconnect(true);
        let client = EditorLinkClient::connect(config, &core).expect("spawn client");
        assert!(matches!(
            recv_event_timeout(client.events(), Duration::from_secs(2)),
            EditorLinkEvent::Disconnected { .. }
        ));

        let finished_flag = Arc::clone(&client.worker_finished);
        drop(client);
        let deadline = Instant::now() + Duration::from_millis(500);
        while !finished_flag.load(Ordering::Acquire) {
            assert!(
                Instant::now() < deadline,
                "auto_reconnect worker should exit promptly when dropped during 2s backoff"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn bundled_deck_kdl_and_luau_roundtrip_in_snapshot_outbound() {
        let mut core = EditorHostCore::new(sample_fields());
        assert!(core.deck().is_none());
        core.set_deck(
            "deck \"vp-app\" { page \"main\" { knob \"pad\" bind=\"card.pad\" } }",
            Some("return { apply = function() return nil end }".into()),
        );
        let snap = core.snapshot_outbound();
        assert!(snap.iter().any(|m| matches!(
            m,
            SurfaceOutbound::Deck { kdl, luau: Some(_) } if kdl.contains("vp-app")
        )));
        core.set_deck("   ", None);
        assert!(core.deck().is_none());

        // Non-global ControlDef shared across two sibling nodes (even with differing labels/bounds)
        // and duplicate IDs inside one slice stay idempotent without ping-pong, and standalone fields survive unbind!
        let shared_a = crate::controls::ControlSpec::fader("shared.gap", "Gap", 8.0, 0.0, 24.0);
        let shared_b =
            crate::controls::ControlSpec::fader("shared.gap", "Spacing", 12.0, 0.0, 32.0);
        assert!(core.register_control_node(
            "pane-a",
            "Pane A",
            &[shared_a.def(), shared_a.def()],
            None
        ));
        assert!(!core.register_control_node(
            "pane-a",
            "Pane A",
            &[shared_a.def(), shared_a.def()],
            None
        ));
        assert!(core.register_control_node("pane-b", "Pane B", &[shared_b.def()], None));
        assert!(!core.register_control_node("pane-a", "Pane A", &[shared_a.def()], None));
        assert!(!core.register_control_node("pane-b", "Pane B", &[shared_b.def()], None));

        // Standalone field (`card.pad` from `sample_fields()`) survives temporary node binding + removal!
        let card_pad_override =
            crate::controls::ControlSpec::fader("card.pad", "Override Pad", 10.0, 0.0, 40.0);
        assert!(core.register_control_node("temp-node", "Temp", &[card_pad_override.def()], None));
        assert!(core.register_control_node("temp-node", "Temp", &[], None));
        assert!(core.field("card.pad").is_some());

        // Calling `register_fields` AFTER `.controls()` preserves `.controls()` node fields and user-tuned values!
        core.set_value("shared.gap", json!(18.0))
            .expect("tune node control");
        core.register_fields(vec![EditorFieldSpec::number(
            "global.zoom",
            "Zoom",
            1.0,
            0.5,
            2.0,
            0.1,
        )]);
        assert!(core.field("global.zoom").is_some());
        assert!(core.field("shared.gap").is_some());
        assert_eq!(core.values().get("shared.gap"), Some(&json!(18.0)));
    }
}
