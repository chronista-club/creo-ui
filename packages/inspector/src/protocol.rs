//! Editor Link wire protocol types, loopback/Origin guard, field clamping, and Review formatter.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::fmt::Write as _;
use std::net::{IpAddr, SocketAddr};

use creo_ui_gpui::ControlShape;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

pub const LINK_VERSION: u64 = 1;
pub const DEFAULT_LINK_PORT: u16 = 32000;
pub const FALLBACK_LINK_PORT: u16 = 32010;
pub const VP_APP_ORIGIN: &str = "vp-asset://app";
pub const MAX_DECK_PAYLOAD_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum EditorMode {
    On,
    #[default]
    Off,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct LinkFieldConstraints {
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkField {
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
    pub constraints: Option<LinkFieldConstraints>,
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

impl LinkField {
    /// Resolve the physical control shape, preferring explicit `control_shape` and falling back to `field_type`.
    #[must_use]
    pub fn resolved_shape(&self) -> ControlShape {
        if let Some(shape) = self.control_shape {
            return shape;
        }
        match self.field_type.as_str() {
            "boolean" => ControlShape::Toggle,
            "trigger" => ControlShape::Trigger,
            _ => ControlShape::Knob,
        }
    }

    /// Return `true` when this field declares an explicit bipolar center detent or symmetric negative..positive range.
    #[must_use]
    pub fn has_center_detent(&self) -> bool {
        if let Some(explicit) = self.center_detent {
            return explicit;
        }
        if self.field_type != "number" {
            return false;
        }
        self.constraints
            .as_ref()
            .is_some_and(|c| match (c.min, c.max) {
                (Some(min), Some(max)) => {
                    min.is_finite() && max.is_finite() && min < 0.0 && (min + max).abs() < 1e-6
                }
                _ => false,
            })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkSelection {
    pub target_id: String,
    pub field_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkTreeNode {
    pub id: String,
    pub component_id: String,
    pub label: String,
    pub count: usize,
    pub knob_count: usize,
    #[serde(default)]
    pub children: Vec<LinkTreeNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkDeckPayload {
    pub kdl: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub luau: Option<String>,
}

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
        fields: Vec<LinkField>,
    },
    Selection {
        selection: Option<LinkSelection>,
    },
    Values {
        values: Map<String, Value>,
    },
    Set {
        id: String,
        value: Value,
    },
    Tree {
        nodes: Vec<LinkTreeNode>,
    },
    Deck {
        kdl: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        luau: Option<String>,
    },
}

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
    ThemeVars {
        vars: std::collections::BTreeMap<String, String>,
    },
    ClearTheme,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceSnapshot {
    pub surface: String,
    pub app: String,
    pub mode: EditorMode,
    #[serde(default)]
    pub picking: bool,
    #[serde(default)]
    pub fields: Vec<LinkField>,
    #[serde(default)]
    pub selection: Option<LinkSelection>,
    #[serde(default)]
    pub values: Map<String, Value>,
    #[serde(default)]
    pub tree: Vec<LinkTreeNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<LinkDeckPayload>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_error: Option<String>,
}

impl SurfaceSnapshot {
    #[must_use]
    pub fn new(surface: String, app: String) -> Self {
        Self {
            surface,
            app,
            mode: EditorMode::Off,
            picking: false,
            fields: Vec::new(),
            selection: None,
            values: Map::new(),
            tree: Vec::new(),
            deck: None,
            deck_error: None,
        }
    }

    pub fn apply_event(&mut self, event: SurfaceOutbound) {
        match event {
            SurfaceOutbound::Hello { app, surface, .. } => {
                self.app = app;
                self.surface = surface;
            }
            SurfaceOutbound::Mode { mode } => self.mode = mode,
            SurfaceOutbound::Picking { active } => self.picking = active,
            SurfaceOutbound::Fields { fields } => self.fields = fields,
            SurfaceOutbound::Selection { selection } => self.selection = selection,
            SurfaceOutbound::Values { values } => self.values = values,
            SurfaceOutbound::Set { id, value } => {
                self.values.insert(id, value);
            }
            SurfaceOutbound::Tree { nodes } => self.tree = nodes,
            SurfaceOutbound::Deck { kdl, luau } => {
                if kdl.trim().is_empty() {
                    self.deck = None;
                    self.deck_error = None;
                } else {
                    let kdl_len = kdl.len();
                    let luau_len = luau.as_ref().map_or(0, String::len);
                    if kdl_len <= MAX_DECK_PAYLOAD_BYTES && luau_len <= MAX_DECK_PAYLOAD_BYTES {
                        self.deck = Some(LinkDeckPayload { kdl, luau });
                        self.deck_error = None;
                    } else {
                        // Reject oversized payloads without retaining them on SurfaceSnapshot;
                        // preserve any previous valid bundled Deck and surface a diagnostic error.
                        self.deck_error = Some(format!(
                            "Bundled Deck payload exceeds {MAX_DECK_PAYLOAD_BYTES} byte limit (kdl={kdl_len}B, luau={luau_len}B); keeping previous Deck"
                        ));
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReviewChange {
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub css_var: Option<String>,
    pub initial: Value,
    pub value: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ControllerInbound {
    Hello {
        v: u64,
        role: String,
        app: String,
        controller: String,
    },
    Get,
    Focus {
        surface: String,
    },
    SurfaceCmd {
        surface: String,
        cmd: SurfaceInbound,
    },
    #[serde(rename_all = "camelCase")]
    Review {
        surface: String,
        app: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        target_lane: Option<String>,
        note: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        selection: Option<LinkSelection>,
        changes: Vec<ReviewChange>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ControllerOutbound {
    #[serde(rename_all = "camelCase")]
    HubState {
        hub: String,
        active_surface: Option<String>,
        surfaces: Vec<SurfaceSnapshot>,
        #[serde(default)]
        lanes: Vec<String>,
        #[serde(default)]
        active_lane: Option<String>,
    },
    SurfaceEvent {
        surface: String,
        event: SurfaceOutbound,
    },
    #[serde(rename_all = "camelCase")]
    ReviewAck {
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        delivered_to: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        message_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OriginRejection {
    NotLoopback(IpAddr),
    OriginNotAllowed(String),
}

fn is_loopback_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback())
        }
    }
}

fn is_allowed_origin(origin: &str) -> bool {
    if origin == VP_APP_ORIGIN {
        return true;
    }
    let Some(host_port) = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
    else {
        return false;
    };
    if host_port.contains('/') {
        return false;
    }
    let host = if let Some(rest) = host_port.strip_prefix('[') {
        let Some(end) = rest.find(']') else {
            return false;
        };
        &rest[..end]
    } else {
        host_port.rsplit_once(':').map_or(host_port, |(h, _)| h)
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

pub fn admit_loopback_origin(
    peer: SocketAddr,
    origin: Option<&str>,
) -> Result<(), OriginRejection> {
    if !is_loopback_ip(peer.ip()) {
        return Err(OriginRejection::NotLoopback(peer.ip()));
    }
    match origin {
        None => Ok(()),
        Some(o) if is_allowed_origin(o) => Ok(()),
        Some(o) => Err(OriginRejection::OriginNotAllowed(o.to_string())),
    }
}

pub fn coerce_and_clamp_field_value(field: &LinkField, raw: Value) -> Result<Value, String> {
    if field.field_type == "number" {
        let num = match &raw {
            Value::Number(n) => n.as_f64(),
            Value::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        }
        .filter(|v| v.is_finite())
        .ok_or_else(|| format!("field '{}' expects a finite number", field.id))?;

        let mut clamped = num;
        if let Some(c) = &field.constraints {
            let min_opt = c.min.filter(|v| v.is_finite());
            let max_opt = c.max.filter(|v| v.is_finite());
            if let (Some(min), Some(max)) = (min_opt, max_opt)
                && min > max
            {
                return Ok(json!(min));
            }
            if let Some(min) = min_opt
                && clamped < min
            {
                clamped = min;
            }
            if let Some(max) = max_opt
                && clamped > max
            {
                clamped = max;
            }
        }
        return Ok(json!(clamped));
    }
    if field.field_type == "trigger" {
        return match raw {
            Value::Number(n) if n.as_u64().is_some() => Ok(Value::Number(n)),
            Value::Bool(true) => Ok(Value::Bool(true)),
            _ => Err(format!(
                "field '{}' expects a trigger count or true",
                field.id
            )),
        };
    }
    Ok(raw)
}

fn format_json_scalar(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

#[must_use]
pub fn format_review_markdown(
    app: &str,
    surface: &str,
    note: &str,
    selection: Option<&LinkSelection>,
    changes: &[ReviewChange],
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "## Creo Inspector UI Review (`{app}` · `{surface}`)");
    if !note.trim().is_empty() {
        let _ = writeln!(out, "\n> {}", note.trim());
    }
    if let Some(sel) = selection {
        if let Some(comp) = &sel.component_id {
            let _ = writeln!(
                out,
                "\n- **Target**: `{}` (component: `{comp}`)",
                sel.target_id
            );
        } else {
            let _ = writeln!(out, "\n- **Target**: `{}`", sel.target_id);
        }
    }
    if changes.is_empty() {
        let _ = writeln!(out, "\n_変更差分なし（コメントのみ）_");
    } else {
        let _ = writeln!(out, "\n| Field | CSS Variable | Default | New Value |");
        let _ = writeln!(out, "|---|---|---|---|");
        for c in changes {
            let var_cell = c
                .css_var
                .as_deref()
                .map_or_else(|| "—".to_string(), |v| format!("`{v}`"));
            let _ = writeln!(
                out,
                "| `{}` ({}) | {} | `{}` | **`{}`** |",
                c.id,
                c.label,
                var_cell,
                format_json_scalar(&c.initial),
                format_json_scalar(&c.value),
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn admit_allows_loopback_v4_v6_mapped_and_trusted_local_origins() {
        let v4: SocketAddr = "127.0.0.1:54321".parse().unwrap();
        let v6: SocketAddr = "[::1]:54321".parse().unwrap();
        let mapped: SocketAddr = "[::ffff:127.0.0.1]:54321".parse().unwrap();
        let lan: SocketAddr = "192.168.1.25:54321".parse().unwrap();

        assert_eq!(admit_loopback_origin(v4, None), Ok(()));
        assert_eq!(admit_loopback_origin(v6, Some("vp-asset://app")), Ok(()));
        assert_eq!(
            admit_loopback_origin(mapped, Some("https://localhost:13600")),
            Ok(())
        );
        assert_eq!(admit_loopback_origin(v4, Some("http://[::1]:5173")), Ok(()));
        assert!(matches!(
            admit_loopback_origin(lan, None),
            Err(OriginRejection::NotLoopback(_))
        ));
        assert!(matches!(
            admit_loopback_origin(v4, Some("null")),
            Err(OriginRejection::OriginNotAllowed(_))
        ));
        assert!(matches!(
            admit_loopback_origin(v4, Some("https://evil.example")),
            Err(OriginRejection::OriginNotAllowed(_))
        ));
    }

    #[test]
    fn coerce_and_clamp_converts_numeric_strings_and_clamps_bounds() {
        let field = LinkField {
            id: "pad".into(),
            label: "Pad".into(),
            field_type: "number".into(),
            semantic: "tool".into(),
            scope: Some("component".into()),
            group: Some("card".into()),
            order: None,
            role: None,
            persistence: None,
            constraints: Some(LinkFieldConstraints {
                min: Some(4.0),
                max: Some(24.0),
                step: Some(2.0),
                unit: Some("px".into()),
                options: None,
            }),
            initial: json!(12.0),
            css_var: Some("--_card__pad".into()),
            short: None,
            accent: None,
            control_shape: None,
            center_detent: None,
        };

        assert_eq!(
            coerce_and_clamp_field_value(&field, json!("99.5")),
            Ok(json!(24.0))
        );
        assert_eq!(
            coerce_and_clamp_field_value(&field, json!(-5)),
            Ok(json!(4.0))
        );
        assert!(coerce_and_clamp_field_value(&field, json!("not-a-number")).is_err());
    }

    #[test]
    fn format_review_markdown_includes_note_component_and_css_vars() {
        let sel = LinkSelection {
            target_id: "Card".into(),
            field_ids: vec!["card.pad".into()],
            component_id: Some("card".into()),
        };
        let changes = vec![ReviewChange {
            id: "card.pad".into(),
            label: "pad".into(),
            css_var: Some("--_card__pad".into()),
            initial: json!(16),
            value: json!(20),
        }];
        let md = format_review_markdown(
            "creo-ui",
            "site#1",
            "余白を少し広げたい",
            Some(&sel),
            &changes,
        );
        assert!(md.contains("余白を少し広げたい"));
        assert!(md.contains("`--_card__pad`"));
        assert!(md.contains("16"));
        assert!(md.contains("20"));
        assert!(md.contains("`card`"));
    }
}
