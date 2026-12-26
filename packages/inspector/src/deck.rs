//! KDL Deck Modeling (`*.kdl`) × Sandboxed Luau Binding (`*.luau`) for Creo Inspector.
//!
//! ## Three-Layer Architecture (`mem_1Ci5ujLH9DS5B1FLSvhXzf`)
//! 1. **Layer 1 — App View (`.controls()` / Web CSS)**: Exposes raw typed capabilities (`id`,
//!    `min..max`, `initial`, and `Live + Pick` hitboxes).
//! 2. **Layer 2 — Deck Layer (`~/.config/creo/decks/<app>.kdl` + optional `<app>.luau`, or App-bundled)**:
//!    Models 8-slot Pages/Banks, physical `ControlShape` (`knob` / `fader` / `toggle` / `trigger`),
//!    12-char Mini LCD names, LED accent colors, and `1:1` `bind="<field_id>"` mappings in KDL,
//!    with optional sandboxed Luau `apply(control_id, val, app)` hooks for `1 -> many` macro knobs
//!    and custom tapers (`nil` falls back to declarative `bind`).
//! 3. **Layer 3 — Gear Driver (`~/.config/creo/midi/*.luau` + `lnx`)**: Handles MIDI CC14, motor
//!    following, Soft-Takeover Pickup, and differential LED output.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::time::SystemTime;

use creo_ui_gpui::{ControlShape, derive_mini_lcd_label};
use mlua::{
    Function, Lua, RegistryKey, Table, UserData, UserDataMethods, Value as LuaValue, VmState,
};
use serde_json::{Map, Value, json};

use crate::{
    bank::{BANK_SIZE, is_hardware_bindable_field, parse_hex_rgb, slider_spec_for},
    protocol::{
        LinkDeckPayload, LinkField, LinkFieldConstraints, MAX_DECK_PAYLOAD_BYTES, SurfaceInbound,
        SurfaceSnapshot,
    },
};

const DEFAULT_LUAU_MEMORY_LIMIT: usize = 4 * 1024 * 1024;
const LUAU_INSTRUCTION_LIMIT: usize = 100_000;
const MAX_MACRO_MUTATIONS_PER_APPLY: usize = 64;

/// Active source tier of a surface's Deck model (`UserFile` > `AppBundled` > `AutoDerived`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeckSourceKind {
    /// Loaded (and hot-reloaded) from `~/.config/creo/decks/<stem>.kdl` (+ optional `<stem>.luau`).
    UserFile {
        kdl_path: PathBuf,
        luau_path: Option<PathBuf>,
    },
    /// Delivered by the inspected App via Editor Link (`SurfaceOutbound::Deck`) or `InspectorPane` host config.
    AppBundled { has_luau: bool },
    /// No KDL Deck configured yet; Inspector projects raw `.controls()` directly (ready to `Eject`).
    AutoDerived,
}

/// Diagnostic & provenance summary for the active surface's Deck.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckSourceInfo {
    pub stem: String,
    pub kind: DeckSourceKind,
    /// Last hot-reload / KDL / Luau runtime error (when set, last-known-good Deck stays active).
    pub error: Option<String>,
}

/// Default initial value declared on a KDL `DeckControl`.
#[derive(Debug, Clone, PartialEq)]
pub enum DeckDefaultValue {
    Number(f64),
    Bool(bool),
    Text(String),
}

impl DeckDefaultValue {
    #[must_use]
    pub fn to_json(&self) -> Value {
        match self {
            Self::Number(n) => json!(*n),
            Self::Bool(b) => json!(*b),
            Self::Text(s) => json!(s),
        }
    }
}

/// Single control declaration inside a KDL `page` block.
#[derive(Debug, Clone, PartialEq)]
pub struct DeckControlSpec {
    pub id: String,
    pub shape: ControlShape,
    /// Explicit raw App field ID (`bind="..."`). When `None`, binds to `id` if present on raw surface,
    /// otherwise acts as a virtual/macro control stored in Inspector's per-surface `macro_values`.
    pub bind: Option<String>,
    pub label: Option<String>,
    pub lcd: Option<String>,
    /// Canonical `#RRGGBB` hex resolved from named accent or hex literal.
    pub accent: Option<String>,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub unit: Option<String>,
    pub default: Option<DeckDefaultValue>,
    pub detent: Option<bool>,
    pub options: Option<Vec<String>>,
}

/// Single 8-slot-aligned page (`page "<id>" label="..." [lcd="..."] [accent="..."] [node="..."]`) inside a [`DeckSpec`].
#[derive(Debug, Clone, PartialEq)]
pub struct DeckPageSpec {
    pub id: String,
    pub label: String,
    /// Optional 12-char ASCII label dedicated to physical ROTO-CONTROL LCDs (`lcd="..."`).
    /// When omitted, automatically derived from `label` / `id` via `normalize_short_ascii_12`.
    pub lcd: Option<String>,
    /// Optional canonical `#RRGGBB` accent color for this page tab & ROTO MIX track header (`accent="..."`).
    pub accent: Option<String>,
    /// When `None`, this page curates `Global` (`InspectorTab::Global`).
    /// When `Some(node_id)`, it curates that component node when selected in `Component` scope.
    pub node: Option<String>,
    pub controls: Vec<DeckControlSpec>,
}

/// Declarative Inspector Deck model parsed from `*.kdl`.
#[derive(Debug, Clone, PartialEq)]
pub struct DeckSpec {
    pub id: String,
    pub title: Option<String>,
    pub pages: Vec<DeckPageSpec>,
}

/// Resolve named accent aliases or `#RRGGBB` / `#RGB` strings into canonical `#RRGGBB`.
#[must_use]
pub fn resolve_deck_accent_hex(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some((r, g, b)) = parse_hex_rgb(trimmed) {
        return Some(format!("#{r:02X}{g:02X}{b:02X}"));
    }
    let hex = match trimmed.to_ascii_lowercase().as_str() {
        "mint" | "brand" => "#44C2B5",
        "cyan" | "info" => "#5AB2FF",
        "blue" => "#3B82F6",
        "amber" | "warning" => "#F5B041",
        "emerald" | "green" | "success" => "#10B981",
        "rose" | "pink" => "#F43F5E",
        "coral" | "red" | "error" => "#FF6B6B",
        "violet" | "purple" => "#A78BFA",
        "slate" | "neutral" => "#8C98A5",
        _ => return None,
    };
    Some(hex.to_owned())
}

/// Validate a safe single-component deck stem (rejecting path traversal, slashes, leading dots, whitespace).
#[must_use]
pub fn is_safe_deck_stem(stem: &str) -> bool {
    !stem.is_empty()
        && !stem.starts_with('.')
        && !stem.starts_with('-')
        && !stem.ends_with('.')
        && !stem.contains("..")
        && stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Convert an arbitrary `app` or `surface` identifier into a safe kebab-case deck stem.
#[must_use]
pub fn sanitize_deck_stem(raw: &str) -> Option<String> {
    let base = raw.split('#').next().unwrap_or(raw).trim();
    if base.is_empty() || base.contains("..") || base.contains('/') || base.contains('\\') {
        return None;
    }
    let mut out = String::new();
    let mut prev_sep = false;
    for ch in base.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_sep = false;
        } else if matches!(lower, '-' | '_' | ' ' | '.') && !out.is_empty() && !prev_sep {
            out.push('-');
            prev_sep = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    is_safe_deck_stem(&out).then_some(out)
}

/// Ordered candidate deck stems for a connected surface (e.g. `("Vantage Point", "vp-app#0")` -> `["vp-app", "vantage-point"]`).
#[must_use]
pub fn candidate_deck_stems(app: &str, surface: &str) -> Vec<String> {
    let mut out = Vec::new();
    let surf_prefix = surface.split('#').next().unwrap_or(surface);
    if let Some(s) = sanitize_deck_stem(surf_prefix) {
        out.push(s);
    }
    if let Some(a) = sanitize_deck_stem(app)
        && !out.contains(&a)
    {
        out.push(a);
    }
    if out.is_empty() {
        out.push("app".to_owned());
    }
    out
}

/// Default local decks directory (`$CREO_DECKS_DIR`, `$XDG_CONFIG_HOME/creo/decks`, or `~/.config/creo/decks`).
#[must_use]
pub fn default_decks_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("CREO_DECKS_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        let trimmed = xdg.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed).join("creo").join("decks");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed)
                .join(".config")
                .join("creo")
                .join("decks");
        }
    }
    PathBuf::from(".creo-decks")
}

fn kdl_num(v: &kdl::KdlValue) -> Option<f64> {
    v.as_float()
        .or_else(|| v.as_integer().map(|i| i as f64))
        .filter(|n| n.is_finite())
}

fn kdl_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let code = ch as u32;
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            _ if code <= 0x1F || code == 0x7F => {
                let _ = write!(out, "\\u{{{code:x}}}");
            }
            c => out.push(c),
        }
    }
    out
}

fn parse_shape_str(s: &str) -> Result<ControlShape, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "knob" | "select" | "selector" => Ok(ControlShape::Knob),
        "fader" | "slider" => Ok(ControlShape::Fader),
        "toggle" | "switch" | "bool" | "boolean" => Ok(ControlShape::Toggle),
        "trigger" | "button" | "action" => Ok(ControlShape::Trigger),
        other => Err(format!("unknown control shape `{other}`")),
    }
}

fn shape_kdl_node_name(shape: ControlShape) -> &'static str {
    match shape {
        ControlShape::Knob => "knob",
        ControlShape::Fader => "fader",
        ControlShape::Toggle => "toggle",
        ControlShape::Trigger => "trigger",
    }
}

impl DeckSpec {
    /// Parse a KDL Deck manifest (`deck "<id>" { page "<id>" { knob ... } }`).
    pub fn parse_kdl(source: &str) -> Result<Self, String> {
        let doc: kdl::KdlDocument = source
            .parse()
            .map_err(|e| format!("Deck KDL parse error: {e}"))?;
        let deck_node = doc
            .get("deck")
            .ok_or_else(|| "Deck KDL missing root `deck` node".to_owned())?;
        let id = deck_node
            .get(0)
            .and_then(kdl::KdlValue::as_string)
            .map(str::trim)
            .filter(|s| is_safe_deck_stem(s))
            .ok_or_else(|| {
                "`deck` id must be a safe stem (`[A-Za-z0-9][A-Za-z0-9_-]*`)".to_owned()
            })?
            .to_owned();
        let title = deck_node
            .get("title")
            .and_then(kdl::KdlValue::as_string)
            .map(str::to_owned);

        let children = deck_node
            .children()
            .ok_or_else(|| format!("deck `{id}` missing body block"))?;

        let mut pages = Vec::new();
        let mut seen_controls = HashSet::new();
        let mut seen_pages = HashSet::new();

        for p_node in children.nodes() {
            if p_node.name().value() != "page" {
                return Err(format!(
                    "unexpected node `{}` inside `deck` (expected `page`)",
                    p_node.name().value()
                ));
            }
            let page_id = p_node
                .get(0)
                .and_then(kdl::KdlValue::as_string)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`page` requires a non-empty string id".to_owned())?
                .to_owned();
            if !seen_pages.insert(page_id.clone()) {
                return Err(format!("duplicate page id `{page_id}` in deck `{id}`"));
            }
            let page_label = p_node
                .get("label")
                .and_then(kdl::KdlValue::as_string)
                .map_or_else(|| page_id.clone(), str::to_owned);
            let page_lcd = p_node
                .get("lcd")
                .or_else(|| p_node.get("short"))
                .and_then(kdl::KdlValue::as_string)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let page_accent = match p_node.get("accent").and_then(kdl::KdlValue::as_string) {
                Some(raw_acc) => Some(
                    resolve_deck_accent_hex(raw_acc)
                        .ok_or_else(|| format!("page `{page_id}` has invalid accent `{raw_acc}`"))?,
                ),
                None => None,
            };
            let node_target = p_node
                .get("node")
                .and_then(kdl::KdlValue::as_string)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);

            let mut controls = Vec::new();
            if let Some(p_children) = p_node.children() {
                for c_node in p_children.nodes() {
                    let tag = c_node.name().value();
                    let shape = match tag {
                        "knob" => ControlShape::Knob,
                        "fader" => ControlShape::Fader,
                        "toggle" => ControlShape::Toggle,
                        "trigger" => ControlShape::Trigger,
                        "control" => {
                            let raw_shape = c_node
                                .get("shape")
                                .or_else(|| c_node.get("kind"))
                                .and_then(kdl::KdlValue::as_string)
                                .unwrap_or("knob");
                            parse_shape_str(raw_shape)?
                        }
                        other => {
                            return Err(format!(
                                "unexpected node `{other}` in page `{page_id}` (expected `knob`, `fader`, `toggle`, `trigger`, or `control`)"
                            ));
                        }
                    };

                    let cid = c_node
                        .get(0)
                        .and_then(kdl::KdlValue::as_string)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .ok_or_else(|| {
                            format!("`{tag}` in page `{page_id}` requires a non-empty control id")
                        })?
                        .to_owned();
                    if !seen_controls.insert(cid.clone()) {
                        return Err(format!("duplicate control id `{cid}` in deck `{id}`"));
                    }

                    let bind = c_node
                        .get("bind")
                        .and_then(kdl::KdlValue::as_string)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let label = c_node
                        .get("label")
                        .and_then(kdl::KdlValue::as_string)
                        .map(str::to_owned);
                    let lcd = c_node
                        .get("lcd")
                        .or_else(|| c_node.get("short"))
                        .and_then(kdl::KdlValue::as_string)
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);
                    let accent = match c_node.get("accent").and_then(kdl::KdlValue::as_string) {
                        Some(raw_acc) => {
                            Some(resolve_deck_accent_hex(raw_acc).ok_or_else(|| {
                                format!("control `{cid}` has invalid accent `{raw_acc}`")
                            })?)
                        }
                        None => None,
                    };

                    let min = match c_node.get("min") {
                        Some(v) => Some(
                            kdl_num(v)
                                .ok_or_else(|| format!("control `{cid}` `min` must be finite"))?,
                        ),
                        None => None,
                    };
                    let max = match c_node.get("max") {
                        Some(v) => Some(
                            kdl_num(v)
                                .ok_or_else(|| format!("control `{cid}` `max` must be finite"))?,
                        ),
                        None => None,
                    };
                    if let (Some(lo), Some(hi)) = (min, max)
                        && lo > hi
                    {
                        return Err(format!("control `{cid}` has `min` ({lo}) > `max` ({hi})"));
                    }
                    let step = match c_node.get("step") {
                        Some(v) => {
                            let s = kdl_num(v)
                                .ok_or_else(|| format!("control `{cid}` `step` must be finite"))?;
                            if s <= 0.0 {
                                return Err(format!("control `{cid}` `step` must be > 0"));
                            }
                            Some(s)
                        }
                        None => None,
                    };
                    let unit = c_node
                        .get("unit")
                        .and_then(kdl::KdlValue::as_string)
                        .map(str::to_owned);

                    let default = match c_node.get("default") {
                        Some(v) => {
                            if let Some(b) = v.as_bool() {
                                Some(DeckDefaultValue::Bool(b))
                            } else if let Some(n) = kdl_num(v) {
                                Some(DeckDefaultValue::Number(n))
                            } else if let Some(s) = v.as_string() {
                                Some(DeckDefaultValue::Text(s.to_owned()))
                            } else {
                                return Err(format!(
                                    "control `{cid}` `default` must be number, bool, or string"
                                ));
                            }
                        }
                        None => None,
                    };

                    let detent = match c_node.get("detent") {
                        Some(v) => Some(v.as_bool().ok_or_else(|| {
                            format!("control `{cid}` `detent` must be `#true` or `#false`")
                        })?),
                        None => None,
                    };

                    let options = match c_node.get("options") {
                        Some(v) => {
                            let raw_opts = v.as_string().ok_or_else(|| {
                                format!(
                                    "control `{cid}` `options` must be a comma-separated string"
                                )
                            })?;
                            let parsed: Vec<String> = raw_opts
                                .split(',')
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(str::to_owned)
                                .collect();
                            if parsed.len() < 2 {
                                return Err(format!(
                                    "control `{cid}` `options` requires at least 2 items"
                                ));
                            }
                            Some(parsed)
                        }
                        None => None,
                    };

                    controls.push(DeckControlSpec {
                        id: cid,
                        shape,
                        bind,
                        label,
                        lcd,
                        accent,
                        min,
                        max,
                        step,
                        unit,
                        default,
                        detent,
                        options,
                    });
                }
            }

            pages.push(DeckPageSpec {
                id: page_id,
                label: page_label,
                lcd: page_lcd,
                accent: page_accent,
                node: node_target,
                controls,
            });
        }

        Ok(Self { id, title, pages })
    }

    /// Format this [`DeckSpec`] as canonical, human-editable KDL v2 text.
    #[must_use]
    pub fn to_kdl_string(&self) -> String {
        let mut out = String::new();
        let _ = write!(out, "deck \"{}\"", kdl_escape(&self.id));
        if let Some(title) = &self.title {
            let _ = write!(out, " title=\"{}\"", kdl_escape(title));
        }
        out.push_str(" {\n");

        for page in &self.pages {
            let _ = write!(out, "    page \"{}\"", kdl_escape(&page.id));
            if page.label != page.id {
                let _ = write!(out, " label=\"{}\"", kdl_escape(&page.label));
            }
            if let Some(lcd) = &page.lcd {
                let _ = write!(out, " lcd=\"{}\"", kdl_escape(lcd));
            }
            if let Some(accent) = &page.accent {
                let _ = write!(out, " accent=\"{}\"", kdl_escape(accent));
            }
            if let Some(node) = &page.node {
                let _ = write!(out, " node=\"{}\"", kdl_escape(node));
            }
            out.push_str(" {\n");

            for c in &page.controls {
                let tag = shape_kdl_node_name(c.shape);
                let _ = write!(out, "        {tag} \"{}\"", kdl_escape(&c.id));
                if let Some(bind) = &c.bind {
                    let _ = write!(out, " bind=\"{}\"", kdl_escape(bind));
                }
                if let Some(label) = &c.label {
                    let _ = write!(out, " label=\"{}\"", kdl_escape(label));
                }
                if let Some(lcd) = &c.lcd {
                    let _ = write!(out, " lcd=\"{}\"", kdl_escape(lcd));
                }
                if let Some(accent) = &c.accent {
                    let _ = write!(out, " accent=\"{}\"", kdl_escape(accent));
                }
                if let Some(min) = c.min
                    && min.is_finite()
                {
                    let _ = write!(out, " min={}", fmt_kdl_float(min));
                }
                if let Some(max) = c.max
                    && max.is_finite()
                {
                    let _ = write!(out, " max={}", fmt_kdl_float(max));
                }
                if let Some(step) = c.step
                    && step.is_finite()
                {
                    let _ = write!(out, " step={}", fmt_kdl_float(step));
                }
                if let Some(unit) = &c.unit {
                    let _ = write!(out, " unit=\"{}\"", kdl_escape(unit));
                }
                if let Some(def) = &c.default {
                    match def {
                        DeckDefaultValue::Number(n) if n.is_finite() => {
                            let _ = write!(out, " default={}", fmt_kdl_float(*n));
                        }
                        DeckDefaultValue::Number(_) => {}
                        DeckDefaultValue::Bool(b) => {
                            let _ = write!(out, " default={}", if *b { "#true" } else { "#false" });
                        }
                        DeckDefaultValue::Text(s) => {
                            let _ = write!(out, " default=\"{}\"", kdl_escape(s));
                        }
                    }
                }
                if let Some(det) = c.detent {
                    let _ = write!(out, " detent={}", if det { "#true" } else { "#false" });
                }
                if let Some(opts) = &c.options {
                    let joined = opts.join(",");
                    let _ = write!(out, " options=\"{}\"", kdl_escape(&joined));
                }
                out.push('\n');
            }
            out.push_str("    }\n");
        }
        out.push_str("}\n");
        out
    }

    #[must_use]
    pub fn find_control(&self, control_id: &str) -> Option<&DeckControlSpec> {
        self.pages
            .iter()
            .flat_map(|p| p.controls.iter())
            .find(|c| c.id == control_id)
    }
}

fn fmt_kdl_float(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{v:.1}")
    } else {
        let s = format!("{v:.6}");
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed.contains('.') {
            trimmed.to_owned()
        } else {
            format!("{trimmed}.0")
        }
    }
}

/// Auto-derive a clean, ready-to-edit [`DeckSpec`] from a connected [`SurfaceSnapshot`]'s `.controls()`.
#[must_use]
pub fn derive_default_deck_spec(surface: &SurfaceSnapshot) -> DeckSpec {
    let stem = candidate_deck_stems(&surface.app, &surface.surface)
        .into_iter()
        .next()
        .unwrap_or_else(|| "app".to_owned());

    let mut ordered_fields: Vec<&LinkField> = surface
        .fields
        .iter()
        .filter(|f| is_hardware_bindable_field(f))
        .collect();
    ordered_fields.sort_by_key(|f| f.order.unwrap_or(0));

    let mut group_order: Vec<String> = Vec::new();
    let mut by_group: HashMap<String, Vec<&LinkField>> = HashMap::new();
    for field in ordered_fields {
        let grp = field
            .group
            .as_deref()
            .map(str::trim)
            .filter(|g| !g.is_empty())
            .unwrap_or("Main")
            .to_owned();
        if !by_group.contains_key(&grp) {
            group_order.push(grp.clone());
        }
        by_group.entry(grp).or_default().push(field);
    }

    let mut pages = Vec::new();
    let mut used_page_ids = HashSet::new();
    let mut seat_counter = 1usize;

    for grp in group_order {
        let fields = by_group.remove(&grp).unwrap_or_default();
        let base_pid =
            sanitize_deck_stem(&grp).unwrap_or_else(|| format!("page-{}", pages.len() + 1));
        let mut pid = base_pid.clone();
        let mut suffix = 2usize;
        while !used_page_ids.insert(pid.clone()) {
            pid = format!("{base_pid}-{suffix}");
            suffix += 1;
        }

        let mut controls = Vec::new();
        for f in fields {
            let lcd = derive_mini_lcd_label(
                f.short.as_deref(),
                &f.label,
                &f.id,
                f.css_var.as_deref(),
                seat_counter,
            );
            seat_counter += 1;
            let accent = f.accent.as_deref().and_then(resolve_deck_accent_hex);
            controls.push(DeckControlSpec {
                id: f.id.clone(),
                shape: f.resolved_shape(),
                bind: Some(f.id.clone()),
                label: Some(f.label.clone()),
                lcd: Some(lcd),
                accent,
                min: None,
                max: None,
                step: None,
                unit: None,
                default: None,
                detent: f.center_detent,
                options: None,
            });
        }
        pages.push(DeckPageSpec {
            id: pid,
            label: grp,
            lcd: None,
            accent: None,
            node: None,
            controls,
        });
    }

    if pages.is_empty() {
        pages.push(DeckPageSpec {
            id: "main".to_owned(),
            label: "Main".to_owned(),
            lcd: None,
            accent: None,
            node: None,
            controls: Vec::new(),
        });
    }

    DeckSpec {
        id: stem,
        title: (!surface.app.trim().is_empty()).then(|| surface.app.clone()),
        pages,
    }
}

/// Format an auto-derived KDL Deck manifest with header comments for `Eject`.
#[must_use]
pub fn derive_default_deck_kdl(surface: &SurfaceSnapshot) -> String {
    let spec = derive_default_deck_spec(surface);
    let safe_app: String = surface
        .app
        .chars()
        .map(|c| if matches!(c, '\r' | '\n') { ' ' } else { c })
        .collect();
    let safe_surf: String = surface
        .surface
        .chars()
        .map(|c| if matches!(c, '\r' | '\n') { ' ' } else { c })
        .collect();
    let mut out = format!(
        "// Creo Inspector Deck — {safe_app} ({safe_surf})\n// 保存すると再ビルドなしで Inspector 画面と ROTO 8連バンクへ即時ホットリロードされます。\n"
    );
    out.push_str(&spec.to_kdl_string());
    out
}

#[derive(Debug, Clone, PartialEq)]
enum DeckOutboundMutation {
    Set { id: String, value: Value },
    Reset { id: Option<String> },
}

#[derive(Clone)]
struct LuauAppHandle {
    snapshot_values: Arc<HashMap<String, Value>>,
    mutations: Arc<Mutex<Vec<DeckOutboundMutation>>>,
}

impl UserData for LuauAppHandle {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("set", |_, this, (field_id, val): (String, LuaValue)| {
            let trimmed = field_id.trim();
            if trimmed.is_empty() {
                return Err(mlua::Error::RuntimeError(
                    "app:set requires a non-empty field_id".into(),
                ));
            }
            let json_val = lua_scalar_to_json(val)?;
            let mut guard = this.mutations.lock().unwrap();
            if guard.len() >= MAX_MACRO_MUTATIONS_PER_APPLY {
                return Err(mlua::Error::RuntimeError(format!(
                    "app:set exceeded {MAX_MACRO_MUTATIONS_PER_APPLY} mutations in one apply()"
                )));
            }
            guard.push(DeckOutboundMutation::Set {
                id: trimmed.to_owned(),
                value: json_val,
            });
            Ok(())
        });

        methods.add_method("get", |lua, this, field_id: String| {
            let Some(v) = this.snapshot_values.get(field_id.trim()) else {
                return Ok(LuaValue::Nil);
            };
            json_scalar_to_lua(lua, v)
        });

        methods.add_method("reset", |_, this, field_id: Option<String>| {
            let id = field_id
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty());
            let mut guard = this.mutations.lock().unwrap();
            if guard.len() >= MAX_MACRO_MUTATIONS_PER_APPLY {
                return Err(mlua::Error::RuntimeError(format!(
                    "app:reset exceeded {MAX_MACRO_MUTATIONS_PER_APPLY} mutations in one apply()"
                )));
            }
            guard.push(DeckOutboundMutation::Reset { id });
            Ok(())
        });
    }
}

fn lua_scalar_to_json(val: LuaValue) -> mlua::Result<Value> {
    match val {
        LuaValue::Boolean(b) => Ok(Value::Bool(b)),
        LuaValue::Integer(i) => Ok(json!(i as f64)),
        LuaValue::Number(n) => {
            if !n.is_finite() {
                return Err(mlua::Error::RuntimeError(
                    "app:set value must be a finite number".into(),
                ));
            }
            Ok(json!(n))
        }
        LuaValue::String(s) => {
            let text = s
                .to_str()
                .map_err(|e| mlua::Error::RuntimeError(e.to_string()))?;
            Ok(Value::String(text.to_owned()))
        }
        other => Err(mlua::Error::RuntimeError(format!(
            "app:set expects number, boolean, or string (got {})",
            other.type_name()
        ))),
    }
}

fn json_scalar_to_lua(lua: &Lua, val: &Value) -> mlua::Result<LuaValue> {
    match val {
        Value::Null => Ok(LuaValue::Nil),
        Value::Bool(b) => Ok(LuaValue::Boolean(*b)),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(LuaValue::Integer(i))
            } else if let Some(f) = n.as_f64() {
                Ok(LuaValue::Number(f))
            } else {
                Ok(LuaValue::Nil)
            }
        }
        Value::String(s) => Ok(LuaValue::String(lua.create_string(s)?)),
        _ => Ok(LuaValue::Nil),
    }
}

fn build_deck_lua_table(lua: &Lua, spec: &DeckSpec) -> mlua::Result<Table> {
    let root = lua.create_table()?;
    root.set("id", spec.id.as_str())?;
    if let Some(title) = &spec.title {
        root.set("title", title.as_str())?;
    }
    let pages_tbl = lua.create_table()?;
    let controls_tbl = lua.create_table()?;

    for (p_idx, page) in spec.pages.iter().enumerate() {
        let p_tbl = lua.create_table()?;
        p_tbl.set("id", page.id.as_str())?;
        p_tbl.set("label", page.label.as_str())?;
        if let Some(lcd) = &page.lcd {
            p_tbl.set("lcd", lcd.as_str())?;
        }
        if let Some(accent) = &page.accent {
            p_tbl.set("accent", accent.as_str())?;
        }
        if let Some(node) = &page.node {
            p_tbl.set("node", node.as_str())?;
        }
        let ids_tbl = lua.create_table()?;
        for (c_idx, ctrl) in page.controls.iter().enumerate() {
            ids_tbl.set(c_idx + 1, ctrl.id.as_str())?;
            let c_tbl = lua.create_table()?;
            c_tbl.set("id", ctrl.id.as_str())?;
            c_tbl.set("shape", shape_kdl_node_name(ctrl.shape))?;
            if let Some(bind) = &ctrl.bind {
                c_tbl.set("bind", bind.as_str())?;
            }
            if let Some(lcd) = &ctrl.lcd {
                c_tbl.set("lcd", lcd.as_str())?;
            }
            if let Some(accent) = &ctrl.accent {
                c_tbl.set("accent", accent.as_str())?;
            }
            if let Some(min) = ctrl.min {
                c_tbl.set("min", min)?;
            }
            if let Some(max) = ctrl.max {
                c_tbl.set("max", max)?;
            }
            if let Some(step) = ctrl.step {
                c_tbl.set("step", step)?;
            }
            c_tbl.set_readonly(true);
            controls_tbl.set(ctrl.id.as_str(), c_tbl)?;
        }
        ids_tbl.set_readonly(true);
        p_tbl.set("controls", ids_tbl)?;
        p_tbl.set_readonly(true);
        pages_tbl.set(p_idx + 1, p_tbl)?;
    }

    pages_tbl.set_readonly(true);
    controls_tbl.set_readonly(true);
    root.set("pages", pages_tbl)?;
    root.set("controls", controls_tbl)?;
    root.set_readonly(true);
    Ok(root)
}

/// Sandboxed `mlua` (Luau) VM executing optional `apply(control_id, val, app)` bindings for a [`DeckSpec`].
struct DeckLuauVm {
    lua: Lua,
    counter: Arc<AtomicUsize>,
    apply_fn: Option<RegistryKey>,
}

impl DeckLuauVm {
    fn compile(name: &str, deck_kdl: &str, luau_source: &str) -> Result<Self, String> {
        let lua = Lua::new();
        lua.set_memory_limit(DEFAULT_LUAU_MEMORY_LIMIT)
            .map_err(|e| e.to_string())?;

        // Install globals (`DECK_KDL` and `kdl.deck(...)`) before locking down the sandbox.
        {
            let globals = lua.globals();
            globals
                .set("DECK_KDL", deck_kdl)
                .map_err(|e| e.to_string())?;
            let kdl_mod = lua.create_table().map_err(|e| e.to_string())?;
            let deck_fn = lua
                .create_function(|lua, src: String| {
                    let parsed = DeckSpec::parse_kdl(&src).map_err(mlua::Error::RuntimeError)?;
                    build_deck_lua_table(lua, &parsed)
                })
                .map_err(|e| e.to_string())?;
            kdl_mod.set("deck", deck_fn).map_err(|e| e.to_string())?;
            kdl_mod.set_readonly(true);
            globals.set("kdl", kdl_mod).map_err(|e| e.to_string())?;

            // Remove C pattern-matching / bulk-repetition helpers whose single-call backtracking
            // does not yield to Luau's bytecode `set_interrupt` hook (preventing UI-thread stalls
            // from untrusted App-bundled Deck scripts).
            if let Ok(string_tbl) = globals.get::<Table>("string") {
                for fn_name in ["find", "match", "gmatch", "gsub", "rep"] {
                    string_tbl
                        .set(fn_name, LuaValue::Nil)
                        .map_err(|e| e.to_string())?;
                }
            }
        }

        lua.sandbox(true).map_err(|e| e.to_string())?;

        let counter = Arc::new(AtomicUsize::new(0));
        let counter_hook = Arc::clone(&counter);
        lua.set_interrupt(move |_| {
            let steps = counter_hook.fetch_add(1, Ordering::Relaxed) + 1;
            if steps > LUAU_INSTRUCTION_LIMIT {
                Err(mlua::Error::RuntimeError(format!(
                    "Deck Luau instruction limit ({LUAU_INSTRUCTION_LIMIT}) exceeded"
                )))
            } else {
                Ok(VmState::Continue)
            }
        });

        let ret: LuaValue = lua
            .load(luau_source)
            .set_name(name)
            .eval()
            .map_err(|e| e.to_string())?;
        let ret_table = match ret {
            LuaValue::Table(t) => Some(t),
            _ => None,
        };
        let globals = lua.globals();
        let apply_fn = extract_luau_fn(&lua, &globals, ret_table.as_ref(), "apply")?;

        Ok(Self {
            lua,
            counter,
            apply_fn,
        })
    }

    /// Run `apply(control_id, next_val, app)`.
    /// Returns `Ok(Some(mutations))` when consumed by Luau, or `Ok(None)` when Luau returned `nil`/`false`
    /// without queuing any `app:set` / `app:reset` calls (falling back to declarative KDL `bind`).
    fn invoke_apply(
        &self,
        control_id: &str,
        next_val: &Value,
        current_values: HashMap<String, Value>,
    ) -> Result<Option<Vec<DeckOutboundMutation>>, String> {
        let Some(key) = &self.apply_fn else {
            return Ok(None);
        };
        self.counter.store(0, Ordering::Relaxed);
        let func: Function = self.lua.registry_value(key).map_err(|e| e.to_string())?;
        let lua_val = json_scalar_to_lua(&self.lua, next_val).map_err(|e| e.to_string())?;
        let mutations = Arc::new(Mutex::new(Vec::new()));
        let handle = LuauAppHandle {
            snapshot_values: Arc::new(current_values),
            mutations: Arc::clone(&mutations),
        };
        let ret: LuaValue = func
            .call((control_id, lua_val, handle))
            .map_err(|e| e.to_string())?;
        let queued = mutations.lock().unwrap().clone();
        let handled = match ret {
            LuaValue::Nil | LuaValue::Boolean(false) => !queued.is_empty(),
            _ => true,
        };
        if handled { Ok(Some(queued)) } else { Ok(None) }
    }
}

fn extract_luau_fn(
    lua: &Lua,
    globals: &Table,
    ret_table: Option<&Table>,
    name: &str,
) -> Result<Option<RegistryKey>, String> {
    let val = if let Some(t) = ret_table {
        let v: LuaValue = t.get(name).map_err(|e| e.to_string())?;
        if matches!(v, LuaValue::Nil) {
            globals.get(name).map_err(|e| e.to_string())?
        } else {
            v
        }
    } else {
        globals.get(name).map_err(|e| e.to_string())?
    };
    match val {
        LuaValue::Nil => Ok(None),
        LuaValue::Function(f) => lua
            .create_registry_value(f)
            .map(Some)
            .map_err(|e| e.to_string()),
        other => Err(format!(
            "Deck Luau `{name}` must be a function (got {})",
            other.type_name()
        )),
    }
}

struct CompiledDeckEntry {
    source_signature: DeckReloadSignature,
    spec: DeckSpec,
    luau: Option<DeckLuauVm>,
    source_kind: DeckSourceKind,
    oversize_error: Option<String>,
    reload_error: Option<String>,
    runtime_error: Option<String>,
}

impl CompiledDeckEntry {
    fn current_error(&self) -> Option<String> {
        self.oversize_error
            .clone()
            .or_else(|| self.reload_error.clone())
            .or_else(|| self.runtime_error.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum DeckReloadSignature {
    UserFiles {
        kdl_path: PathBuf,
        kdl_mtime: Option<SystemTime>,
        kdl_len: Option<u64>,
        luau_path: Option<PathBuf>,
        luau_mtime: Option<SystemTime>,
        luau_len: Option<u64>,
    },
    Bundled {
        kdl: String,
        luau: Option<String>,
    },
    Oversized(String),
}

/// Descriptor for a single Global KDL Deck page and its 8-slot-aligned hardware bank range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedDeckPage {
    pub id: String,
    pub label: String,
    /// Guaranteed 1..=12 printable ASCII label for ROTO-CONTROL hardware OLEDs.
    pub lcd: String,
    /// Optional canonical `#RRGGBB` accent color for this page tab & ROTO MIX track column.
    pub accent: Option<String>,
    /// Starting 0-based hardware bank index (`0..`) inside `global_bank_slots`.
    pub bank_start: usize,
    /// Number of 8-slot banks spanned by this page (always `>= 1` for Global pages).
    pub bank_count: usize,
    /// Ordered materialized field IDs belonging to this page.
    pub field_ids: Vec<String>,
}

/// Result of projecting a raw [`SurfaceSnapshot`] through an active [`DeckSpec`].
#[derive(Debug, Clone)]
pub struct ProjectedSurface {
    /// Projected snapshot whose `Global` (and optional curated `node`) fields reflect the KDL Deck.
    pub snapshot: SurfaceSnapshot,
    /// When `Some`, 8-slot page-aligned control IDs (`Some(id)` or `None` padding) for `Global` banks & ROTO seats.
    pub global_bank_slots: Option<Vec<Option<String>>>,
    /// Ordered Global Deck pages (`page.node.is_none()`) with their aligned hardware bank ranges.
    /// Empty when no KDL Deck is active or when the Deck has no Global pages.
    pub global_pages: Vec<ProjectedDeckPage>,
    /// Optional 8-slot page-aligned control IDs per curated component `node` ID.
    pub node_bank_slots: HashMap<String, Vec<Option<String>>>,
    /// Provenance & hot-reload status of the Deck.
    pub source: DeckSourceInfo,
}

/// Stateful 3-tier Deck resolver, hot-reloader, projector, and Luau command router.
pub struct DeckManager {
    decks_dir: PathBuf,
    host_bundled: BTreeMap<String, LinkDeckPayload>,
    host_bundled_errors: BTreeMap<String, String>,
    compiled_by_surface: HashMap<String, CompiledDeckEntry>,
    failed_by_surface: HashMap<String, (DeckReloadSignature, DeckSourceKind, String)>,
    macro_values_by_surface: HashMap<String, Map<String, Value>>,
}

impl Default for DeckManager {
    fn default() -> Self {
        Self::new(default_decks_dir())
    }
}

impl DeckManager {
    #[must_use]
    pub fn new(decks_dir: PathBuf) -> Self {
        Self {
            decks_dir,
            host_bundled: BTreeMap::new(),
            host_bundled_errors: BTreeMap::new(),
            compiled_by_surface: HashMap::new(),
            failed_by_surface: HashMap::new(),
            macro_values_by_surface: HashMap::new(),
        }
    }

    #[must_use]
    pub fn decks_dir(&self) -> &Path {
        &self.decks_dir
    }

    /// Register or replace a host-provided bundled Deck (e.g. from `InspectorPaneConfig` or `set_bundled_deck`).
    pub fn set_host_bundled_deck(
        &mut self,
        app_or_stem: &str,
        kdl: impl Into<String>,
        luau: Option<String>,
    ) {
        if let Some(stem) = sanitize_deck_stem(app_or_stem) {
            let kdl_str = kdl.into();
            if kdl_str.trim().is_empty() {
                self.host_bundled.remove(&stem);
                self.host_bundled_errors.remove(&stem);
            } else {
                let kdl_len = kdl_str.len();
                let luau_len = luau.as_ref().map_or(0, String::len);
                if kdl_len <= MAX_DECK_PAYLOAD_BYTES && luau_len <= MAX_DECK_PAYLOAD_BYTES {
                    self.host_bundled_errors.remove(&stem);
                    self.host_bundled
                        .insert(stem, LinkDeckPayload { kdl: kdl_str, luau });
                } else {
                    self.host_bundled_errors.insert(
                        stem,
                        format!(
                            "Bundled Deck payload exceeds {MAX_DECK_PAYLOAD_BYTES} byte limit (kdl={kdl_len}B, luau={luau_len}B); keeping previous Deck"
                        ),
                    );
                }
            }
        }
    }

    /// Prune per-surface caches for disconnected `/link` surfaces.
    pub fn retain_surfaces(&mut self, live_ids: &HashSet<String>) {
        self.compiled_by_surface.retain(|k, _| live_ids.contains(k));
        self.failed_by_surface.retain(|k, _| live_ids.contains(k));
        self.macro_values_by_surface
            .retain(|k, _| live_ids.contains(k));
    }

    /// Return the last compile/runtime error (if any) recorded for `surface_id`.
    #[must_use]
    pub fn last_error(&self, surface_id: &str) -> Option<String> {
        self.compiled_by_surface
            .get(surface_id)
            .and_then(CompiledDeckEntry::current_error)
            .or_else(|| {
                self.failed_by_surface
                    .get(surface_id)
                    .map(|(_, _, err)| err.clone())
            })
    }

    fn resolve_desired_signature(
        &self,
        raw: &SurfaceSnapshot,
    ) -> (String, Option<(DeckReloadSignature, DeckSourceKind)>) {
        let stems = candidate_deck_stems(&raw.app, &raw.surface);
        let primary_stem = stems[0].clone();

        // Tier 1: `~/.config/creo/decks/<stem>.kdl` (+ optional `<stem>.luau`)
        // Check metadata only (`mtime` + `len`) so unchanged files incur zero file reads!
        for stem in &stems {
            let kdl_path = self.decks_dir.join(format!("{stem}.kdl"));
            if let Ok(kdl_meta) = std::fs::metadata(&kdl_path)
                && kdl_meta.is_file()
            {
                let kdl_mtime = kdl_meta.modified().ok();
                let kdl_len = Some(kdl_meta.len());
                let luau_candidate = self.decks_dir.join(format!("{stem}.luau"));
                let (luau_path, luau_mtime, luau_len) = if let Ok(lm) =
                    std::fs::metadata(&luau_candidate)
                    && lm.is_file()
                {
                    (Some(luau_candidate), lm.modified().ok(), Some(lm.len()))
                } else {
                    (None, None, None)
                };

                let sig = DeckReloadSignature::UserFiles {
                    kdl_path: kdl_path.clone(),
                    kdl_mtime,
                    kdl_len,
                    luau_path: luau_path.clone(),
                    luau_mtime,
                    luau_len,
                };
                let kind = DeckSourceKind::UserFile {
                    kdl_path,
                    luau_path,
                };
                return (stem.clone(), Some((sig, kind)));
            }
        }

        // Tier 2a: Surface-bundled Deck over Editor Link (`SurfaceOutbound::Deck`)
        if let Some(bundled) = &raw.deck
            && !bundled.kdl.trim().is_empty()
        {
            let sig = DeckReloadSignature::Bundled {
                kdl: bundled.kdl.clone(),
                luau: bundled.luau.clone(),
            };
            let kind = DeckSourceKind::AppBundled {
                has_luau: bundled.luau.as_ref().is_some_and(|s| !s.trim().is_empty()),
            };
            return (primary_stem, Some((sig, kind)));
        }

        // Tier 2b: Host-registered bundled Deck on `InspectorPane`
        for stem in &stems {
            if let Some(bundled) = self.host_bundled.get(stem) {
                let sig = DeckReloadSignature::Bundled {
                    kdl: bundled.kdl.clone(),
                    luau: bundled.luau.clone(),
                };
                let kind = DeckSourceKind::AppBundled {
                    has_luau: bundled.luau.as_ref().is_some_and(|s| !s.trim().is_empty()),
                };
                return (stem.clone(), Some((sig, kind)));
            }
        }

        // Tier 3: Auto-derived pass-through
        (primary_stem, None)
    }

    fn sync_surface_deck(&mut self, raw: &SurfaceSnapshot) -> DeckSourceInfo {
        let stems = candidate_deck_stems(&raw.app, &raw.surface);
        let bundled_oversize_err = raw.deck_error.clone().or_else(|| {
            stems
                .iter()
                .find_map(|s| self.host_bundled_errors.get(s).cloned())
        });

        let (stem, desired) = self.resolve_desired_signature(raw);
        let Some((sig, kind)) = desired else {
            self.compiled_by_surface.remove(&raw.surface);
            if let Some(err) = bundled_oversize_err {
                let err_kind = DeckSourceKind::AppBundled { has_luau: false };
                self.failed_by_surface.insert(
                    raw.surface.clone(),
                    (
                        DeckReloadSignature::Oversized(err.clone()),
                        err_kind.clone(),
                        err.clone(),
                    ),
                );
                return DeckSourceInfo {
                    stem,
                    kind: err_kind,
                    error: Some(err),
                };
            }
            self.failed_by_surface.remove(&raw.surface);
            return DeckSourceInfo {
                stem,
                kind: DeckSourceKind::AutoDerived,
                error: None,
            };
        };

        let active_oversize_err = if matches!(kind, DeckSourceKind::AppBundled { .. }) {
            bundled_oversize_err
        } else {
            None
        };

        if let Some(existing) = self.compiled_by_surface.get_mut(&raw.surface)
            && existing.source_signature == sig
        {
            existing.oversize_error = active_oversize_err;
            return DeckSourceInfo {
                stem,
                kind: existing.source_kind.clone(),
                error: existing.current_error(),
            };
        }
        if let Some((failed_sig, failed_kind, failed_err)) =
            self.failed_by_surface.get(&raw.surface)
            && *failed_sig == sig
        {
            return DeckSourceInfo {
                stem,
                kind: failed_kind.clone(),
                error: Some(failed_err.clone()),
            };
        }

        let load_res: Result<(String, Option<String>), String> = match &sig {
            DeckReloadSignature::UserFiles {
                kdl_path,
                luau_path,
                ..
            } => std::fs::read_to_string(kdl_path)
                .map_err(|e| format!("{}: {e}", kdl_path.display()))
                .and_then(|kdl_src| {
                    let luau_src = match luau_path {
                        Some(lp) => Some(
                            std::fs::read_to_string(lp)
                                .map_err(|e| format!("{}: {e}", lp.display()))?,
                        ),
                        None => None,
                    };
                    Ok((kdl_src, luau_src))
                }),
            DeckReloadSignature::Bundled { kdl, luau } => Ok((kdl.clone(), luau.clone())),
            DeckReloadSignature::Oversized(err) => Err(err.clone()),
        };

        let compile_attempt: Result<(DeckSpec, Option<DeckLuauVm>), String> =
            load_res.and_then(|(kdl_src, luau_opt)| {
                let spec = DeckSpec::parse_kdl(&kdl_src)?;
                let luau_vm = match luau_opt.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                    Some(luau_src) => Some(DeckLuauVm::compile(&stem, &kdl_src, luau_src)?),
                    None => None,
                };
                Ok((spec, luau_vm))
            });

        match compile_attempt {
            Ok((spec, luau)) => {
                self.failed_by_surface.remove(&raw.surface);
                let oversize_err = active_oversize_err;
                self.compiled_by_surface.insert(
                    raw.surface.clone(),
                    CompiledDeckEntry {
                        source_signature: sig,
                        spec,
                        luau,
                        source_kind: kind.clone(),
                        oversize_error: oversize_err.clone(),
                        reload_error: None,
                        runtime_error: None,
                    },
                );
                DeckSourceInfo {
                    stem,
                    kind,
                    error: oversize_err,
                }
            }
            Err(err) => {
                if let Some(existing) = self.compiled_by_surface.get_mut(&raw.surface) {
                    existing.source_signature = sig;
                    existing.oversize_error = active_oversize_err;
                    existing.reload_error = Some(err);
                    DeckSourceInfo {
                        stem,
                        kind: existing.source_kind.clone(),
                        error: existing.current_error(),
                    }
                } else {
                    self.failed_by_surface
                        .insert(raw.surface.clone(), (sig, kind.clone(), err.clone()));
                    DeckSourceInfo {
                        stem,
                        kind,
                        error: Some(err),
                    }
                }
            }
        }
    }

    /// Project a raw [`SurfaceSnapshot`] through its active KDL Deck (if any), preserving full
    /// `Component` / `Pick` inspection of raw App nodes while curating `Global` (and optional `node` pages)
    /// into 8-slot page-aligned banks.
    pub fn project_surface(&mut self, raw: &SurfaceSnapshot) -> ProjectedSurface {
        let source = self.sync_surface_deck(raw);
        let Some(entry) = self.compiled_by_surface.get(&raw.surface) else {
            return ProjectedSurface {
                snapshot: raw.clone(),
                global_bank_slots: None,
                global_pages: Vec::new(),
                node_bank_slots: HashMap::new(),
                source,
            };
        };

        let raw_by_id: HashMap<&str, &LinkField> =
            raw.fields.iter().map(|f| (f.id.as_str(), f)).collect();
        let macro_vals = self
            .macro_values_by_surface
            .entry(raw.surface.clone())
            .or_default();

        let mut projected_fields: Vec<LinkField> = Vec::new();
        let mut projected_values: Map<String, Value> = raw.values.clone();
        let mut global_bank_slots: Vec<Option<String>> = Vec::new();
        let mut global_pages: Vec<ProjectedDeckPage> = Vec::new();
        let mut node_bank_slots: HashMap<String, Vec<Option<String>>> = HashMap::new();
        let mut curated_nodes: HashMap<String, Vec<String>> = HashMap::new();
        let mut covered_raw_ids: HashSet<String> = HashSet::new();
        let mut raw_to_deck_id: HashMap<String, String> = HashMap::new();
        let mut order_counter: i64 = 0;

        let has_global_pages = entry.spec.pages.iter().any(|p| p.node.is_none());

        for page in &entry.spec.pages {
            let mut page_slot_ids: Vec<Option<String>> = Vec::new();
            let mut page_field_ids: Vec<String> = Vec::new();
            let bank_start = global_bank_slots.len() / BANK_SIZE;
            for ctrl in &page.controls {
                let bound_raw = resolve_bound_raw_field(ctrl, &raw_by_id);
                let field = materialize_deck_field(
                    ctrl,
                    bound_raw,
                    &page.label,
                    page.node.is_none(),
                    order_counter,
                );
                order_counter += 1;

                covered_raw_ids.insert(field.id.clone());
                let cur_val = if let Some(rf) = bound_raw {
                    covered_raw_ids.insert(rf.id.clone());
                    raw_to_deck_id
                        .entry(rf.id.clone())
                        .or_insert_with(|| field.id.clone());
                    raw.values
                        .get(&rf.id)
                        .cloned()
                        .unwrap_or_else(|| field.initial.clone())
                } else {
                    macro_vals
                        .entry(ctrl.id.clone())
                        .or_insert_with(|| field.initial.clone())
                        .clone()
                };
                projected_values.insert(field.id.clone(), cur_val);

                if is_hardware_bindable_field(&field) {
                    page_slot_ids.push(Some(field.id.clone()));
                }
                if let Some(node_id) = &page.node {
                    curated_nodes
                        .entry(node_id.clone())
                        .or_default()
                        .push(field.id.clone());
                } else {
                    page_field_ids.push(field.id.clone());
                }
                projected_fields.push(field);
            }

            // Pad each KDL `page` to an 8-slot hardware bank boundary so Page 2 never bleeds into Page 1's K6..K8.
            // Global pages always reserve at least 1 bank (`BANK_SIZE` slots) so every Global Deck page stays
            // 1:1 reachable via hardware banks and lower page tabs even if it only contains non-hardware fields.
            let mut page_bank_count = 0usize;
            if page.node.is_none() && page_slot_ids.is_empty() {
                page_slot_ids.resize(BANK_SIZE, None);
            }
            if !page_slot_ids.is_empty() {
                let rem = page_slot_ids.len() % BANK_SIZE;
                if rem != 0 {
                    page_slot_ids.resize(page_slot_ids.len() + (BANK_SIZE - rem), None);
                }
                page_bank_count = page_slot_ids.len() / BANK_SIZE;
                if let Some(node_id) = &page.node {
                    node_bank_slots
                        .entry(node_id.clone())
                        .or_default()
                        .extend(page_slot_ids);
                } else {
                    global_bank_slots.extend(page_slot_ids);
                }
            }

            if page.node.is_none() {
                let page_num = global_pages.len() + 1;
                let resolved_lcd = derive_mini_lcd_label(
                    page.lcd.as_deref(),
                    &page.label,
                    &page.id,
                    None,
                    page_num,
                );
                let resolved_accent = page
                    .accent
                    .clone()
                    .or_else(|| page.controls.iter().find_map(|c| c.accent.clone()));
                global_pages.push(ProjectedDeckPage {
                    id: page.id.clone(),
                    label: page.label.clone(),
                    lcd: resolved_lcd,
                    accent: resolved_accent,
                    bank_start,
                    bank_count: page_bank_count,
                    field_ids: page_field_ids,
                });
            }
        }

        // Preserve uncurated raw App fields for Component / Pick inspection without duplicating bound raw fields
        // (even when `ctrl.id != rf.id`, e.g. `knob "font" bind="terminal.fontSize"`).
        for rf in &raw.fields {
            if covered_raw_ids.contains(&rf.id) {
                continue;
            }
            let mut copy = rf.clone();
            if has_global_pages && copy.semantic == "global" {
                copy.semantic = "component".to_owned();
            }
            copy.order = Some(order_counter + copy.order.unwrap_or(0).max(0));
            projected_fields.push(copy);
        }

        let mut projected_selection = raw.selection.clone();
        if let Some(sel) = &mut projected_selection {
            if let Some(curated_ids) = curated_nodes.get(&sel.target_id) {
                sel.field_ids = curated_ids.clone();
            } else {
                let mut remapped = Vec::with_capacity(sel.field_ids.len());
                for fid in &sel.field_ids {
                    let mapped = raw_to_deck_id
                        .get(fid)
                        .cloned()
                        .unwrap_or_else(|| fid.clone());
                    if !remapped.contains(&mapped) {
                        remapped.push(mapped);
                    }
                }
                sel.field_ids = remapped;
            }
        }

        let snapshot = SurfaceSnapshot {
            surface: raw.surface.clone(),
            app: raw.app.clone(),
            mode: raw.mode,
            picking: raw.picking,
            fields: projected_fields,
            selection: projected_selection,
            values: projected_values,
            tree: raw.tree.clone(),
            deck: raw.deck.clone(),
            deck_error: raw.deck_error.clone(),
        };

        ProjectedSurface {
            snapshot,
            global_bank_slots: has_global_pages.then_some(global_bank_slots),
            global_pages,
            node_bank_slots,
            source,
        }
    }

    /// Route a UI or hardware `Set` on `control_id` through the active Deck's Luau `apply` hook or KDL `bind`.
    pub fn route_set(
        &mut self,
        raw: &SurfaceSnapshot,
        control_id: &str,
        value: Value,
    ) -> Vec<SurfaceInbound> {
        let _ = self.sync_surface_deck(raw);
        let Some(entry) = self.compiled_by_surface.get_mut(&raw.surface) else {
            return vec![SurfaceInbound::Set {
                id: control_id.to_owned(),
                value,
            }];
        };

        let Some(ctrl) = entry.spec.find_control(control_id).cloned() else {
            // Uncurated raw field edited from `Component` / `Pick` scope -> direct pass-through.
            return vec![SurfaceInbound::Set {
                id: control_id.to_owned(),
                value,
            }];
        };

        let raw_by_id: HashMap<&str, &LinkField> =
            raw.fields.iter().map(|f| (f.id.as_str(), f)).collect();
        let bound_target_id = resolve_bound_raw_field(&ctrl, &raw_by_id).map(|f| f.id.clone());

        // Clamp/snap against the materialized control constraints before passing to Luau or App.
        let mat_field = materialize_deck_field(
            &ctrl,
            bound_target_id
                .as_deref()
                .and_then(|id| raw_by_id.get(id).copied()),
            "Deck",
            true,
            0,
        );
        let sanitized_val = sanitize_control_value(&mat_field, value);

        // Build snapshot lookup map for `app:get(...)` inside Luau.
        let macro_vals = self
            .macro_values_by_surface
            .entry(raw.surface.clone())
            .or_default();
        if let Some(luau_vm) = &entry.luau {
            let mut env_vals: HashMap<String, Value> = HashMap::new();
            for rf in &raw.fields {
                let v = raw
                    .values
                    .get(&rf.id)
                    .cloned()
                    .unwrap_or_else(|| rf.initial.clone());
                env_vals.insert(rf.id.clone(), v);
            }
            for (k, v) in macro_vals.iter() {
                env_vals.insert(k.clone(), v.clone());
            }

            match luau_vm.invoke_apply(&ctrl.id, &sanitized_val, env_vals) {
                Ok(Some(mutations)) => {
                    entry.runtime_error = None;
                    if bound_target_id.is_none() {
                        macro_vals.insert(ctrl.id.clone(), sanitized_val);
                    }
                    return mutations
                        .into_iter()
                        .map(|m| match m {
                            DeckOutboundMutation::Set { id, value } => {
                                let clamped = match raw_by_id.get(id.as_str()) {
                                    Some(rf) => sanitize_control_value(rf, value),
                                    None => value,
                                };
                                SurfaceInbound::Set { id, value: clamped }
                            }
                            DeckOutboundMutation::Reset { id } => SurfaceInbound::Reset { id },
                        })
                        .collect();
                }
                Ok(None) => {
                    entry.runtime_error = None;
                }
                Err(err) => {
                    entry.runtime_error = Some(err);
                    return Vec::new();
                }
            }
        }

        if let Some(target_id) = bound_target_id {
            vec![SurfaceInbound::Set {
                id: target_id,
                value: sanitized_val,
            }]
        } else {
            macro_vals.insert(ctrl.id, sanitized_val);
            Vec::new()
        }
    }

    /// Route a per-control or full-surface `Reset` through the active Deck.
    pub fn route_reset(
        &mut self,
        raw: &SurfaceSnapshot,
        control_id: Option<&str>,
    ) -> Vec<SurfaceInbound> {
        let Some(cid) = control_id else {
            self.macro_values_by_surface.remove(&raw.surface);
            return vec![SurfaceInbound::Reset { id: None }];
        };

        let _ = self.sync_surface_deck(raw);
        let Some(entry) = self.compiled_by_surface.get(&raw.surface) else {
            return vec![SurfaceInbound::Reset {
                id: Some(cid.to_owned()),
            }];
        };
        let Some(ctrl) = entry.spec.find_control(cid).cloned() else {
            return vec![SurfaceInbound::Reset {
                id: Some(cid.to_owned()),
            }];
        };

        let raw_by_id: HashMap<&str, &LinkField> =
            raw.fields.iter().map(|f| (f.id.as_str(), f)).collect();
        if let Some(rf) = resolve_bound_raw_field(&ctrl, &raw_by_id) {
            vec![SurfaceInbound::Reset {
                id: Some(rf.id.clone()),
            }]
        } else {
            // Virtual macro control reset: restore default value and re-run Luau `apply` so bound downstream fields reset in sync!
            let mat_field = materialize_deck_field(&ctrl, None, "Deck", true, 0);
            let def_val = mat_field.initial.clone();
            if let Some(m) = self.macro_values_by_surface.get_mut(&raw.surface) {
                m.insert(ctrl.id.clone(), def_val.clone());
            }
            self.route_set(raw, cid, def_val)
        }
    }

    /// Eject a KDL Deck (and optional bundled Luau script) for `raw` into `self.decks_dir/<stem>.kdl`.
    pub fn eject_for_surface(
        &mut self,
        raw: &SurfaceSnapshot,
        overwrite: bool,
    ) -> Result<PathBuf, String> {
        let stems = candidate_deck_stems(&raw.app, &raw.surface);
        let stem = &stems[0];
        std::fs::create_dir_all(&self.decks_dir)
            .map_err(|e| format!("{}: {e}", self.decks_dir.display()))?;

        let kdl_path = self.decks_dir.join(format!("{stem}.kdl"));
        let luau_path = self.decks_dir.join(format!("{stem}.luau"));
        if !overwrite && (kdl_path.exists() || luau_path.exists()) {
            return Ok(kdl_path);
        }

        let bundled = raw
            .deck
            .as_ref()
            .filter(|d| !d.kdl.trim().is_empty())
            .or_else(|| stems.iter().find_map(|s| self.host_bundled.get(s)));

        let (kdl_content, luau_opt) = match bundled {
            Some(b) => (b.kdl.clone(), b.luau.clone()),
            None => (derive_default_deck_kdl(raw), None),
        };

        std::fs::write(&kdl_path, kdl_content)
            .map_err(|e| format!("{}: {e}", kdl_path.display()))?;

        if let Some(luau_src) = luau_opt.filter(|s| !s.trim().is_empty()) {
            std::fs::write(&luau_path, luau_src)
                .map_err(|e| format!("{}: {e}", luau_path.display()))?;
        }

        // Force immediate reload on next projection.
        self.compiled_by_surface.remove(&raw.surface);
        self.failed_by_surface.remove(&raw.surface);
        Ok(kdl_path)
    }
}

fn resolve_bound_raw_field<'a>(
    ctrl: &DeckControlSpec,
    raw_by_id: &HashMap<&str, &'a LinkField>,
) -> Option<&'a LinkField> {
    if let Some(bind_id) = &ctrl.bind {
        raw_by_id.get(bind_id.as_str()).copied()
    } else {
        raw_by_id.get(ctrl.id.as_str()).copied()
    }
}

fn materialize_deck_field(
    ctrl: &DeckControlSpec,
    bound_raw: Option<&LinkField>,
    page_label: &str,
    is_global_page: bool,
    order: i64,
) -> LinkField {
    let field_type =
        if ctrl.options.is_some() || bound_raw.is_some_and(|rf| rf.field_type == "select") {
            "select".to_owned()
        } else {
            match ctrl.shape {
                ControlShape::Toggle => "boolean".to_owned(),
                ControlShape::Trigger => "trigger".to_owned(),
                ControlShape::Knob | ControlShape::Fader => {
                    bound_raw.map_or_else(|| "number".to_owned(), |rf| rf.field_type.clone())
                }
            }
        };

    let base_c = bound_raw.and_then(|rf| rf.constraints.as_ref());
    let constraints = match field_type.as_str() {
        "number" => {
            let min = ctrl
                .min
                .or_else(|| base_c.and_then(|c| c.min))
                .or_else(|| bound_raw.is_none().then_some(0.0));
            let max = ctrl
                .max
                .or_else(|| base_c.and_then(|c| c.max))
                .or_else(|| bound_raw.is_none().then_some(1.0));
            let step = ctrl.step.or_else(|| base_c.and_then(|c| c.step));
            let unit = ctrl
                .unit
                .clone()
                .or_else(|| base_c.and_then(|c| c.unit.clone()));
            if min.is_some() || max.is_some() || step.is_some() || unit.is_some() {
                Some(LinkFieldConstraints {
                    min,
                    max,
                    step,
                    unit,
                    options: None,
                })
            } else {
                None
            }
        }
        "select" => {
            let options = ctrl
                .options
                .clone()
                .or_else(|| base_c.and_then(|c| c.options.clone()));
            Some(LinkFieldConstraints {
                min: None,
                max: None,
                step: None,
                unit: None,
                options,
            })
        }
        _ => None,
    };

    // Bound controls always inherit the raw App field's `initial` SSOT so `field_is_modified`
    // stays 100% consistent with `collect_review_changes(&raw_surface)`; `ctrl.default` applies
    // to unbound virtual/macro controls.
    let initial = if let Some(rf) = bound_raw {
        rf.initial.clone()
    } else if let Some(def) = &ctrl.default {
        def.to_json()
    } else {
        match field_type.as_str() {
            "boolean" => json!(false),
            "trigger" => json!(0),
            "select" => constraints
                .as_ref()
                .and_then(|c| c.options.as_ref())
                .and_then(|o| o.first())
                .map_or_else(|| json!(""), |s| json!(s)),
            _ => {
                let lo = constraints.as_ref().and_then(|c| c.min).unwrap_or(0.0);
                json!(lo)
            }
        }
    };

    LinkField {
        id: ctrl.id.clone(),
        label: ctrl
            .label
            .clone()
            .or_else(|| bound_raw.map(|rf| rf.label.clone()))
            .unwrap_or_else(|| ctrl.id.clone()),
        field_type,
        semantic: if is_global_page {
            "global".to_owned()
        } else {
            "component".to_owned()
        },
        scope: Some(if is_global_page {
            "token".to_owned()
        } else {
            "component".to_owned()
        }),
        group: Some(page_label.to_owned()),
        order: Some(order),
        role: bound_raw.and_then(|rf| rf.role.clone()),
        persistence: bound_raw.and_then(|rf| rf.persistence.clone()),
        constraints,
        initial,
        css_var: bound_raw.and_then(|rf| rf.css_var.clone()),
        short: ctrl
            .lcd
            .clone()
            .or_else(|| bound_raw.and_then(|rf| rf.short.clone())),
        accent: ctrl
            .accent
            .clone()
            .or_else(|| bound_raw.and_then(|rf| rf.accent.clone())),
        control_shape: Some(ctrl.shape),
        center_detent: ctrl
            .detent
            .or_else(|| bound_raw.and_then(|rf| rf.center_detent)),
    }
}

fn sanitize_control_value(field: &LinkField, raw: Value) -> Value {
    if field.field_type == "number"
        && let Some(n) = raw
            .as_f64()
            .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
            .filter(|v| v.is_finite())
    {
        return json!(slider_spec_for(field).snap(n));
    }
    raw
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_vp_surface() -> SurfaceSnapshot {
        let mk_num =
            |id: &str, label: &str, group: &str, min: f64, max: f64, init: f64| LinkField {
                id: id.to_owned(),
                label: label.to_owned(),
                field_type: "number".to_owned(),
                semantic: "layout".to_owned(),
                scope: Some("component".to_owned()),
                group: Some(group.to_owned()),
                order: Some(0),
                role: None,
                persistence: None,
                constraints: Some(LinkFieldConstraints {
                    min: Some(min),
                    max: Some(max),
                    step: Some(1.0),
                    unit: None,
                    options: None,
                }),
                initial: json!(init),
                css_var: None,
                short: None,
                accent: None,
                control_shape: None,
                center_detent: None,
            };

        let mut snap = SurfaceSnapshot::new("vp-app#0".into(), "Vantage Point".into());
        snap.fields = vec![
            mk_num(
                "terminal.fontSize",
                "Terminal Font Size",
                "Typography",
                10.0,
                24.0,
                13.0,
            ),
            mk_num(
                "sidebar.width",
                "Sidebar Width",
                "Layout",
                180.0,
                420.0,
                240.0,
            ),
            mk_num(
                "sidebar.padding",
                "Sidebar Padding",
                "Spacing",
                4.0,
                24.0,
                10.0,
            ),
            mk_num("header.height", "Header Height", "Layout", 24.0, 52.0, 34.0),
            mk_num("card.gap", "Card Gap", "Spacing", 2.0, 20.0, 8.0),
            mk_num("rhythm.bpm", "Rhythm BPM", "Rhythm", 40.0, 140.0, 72.0),
            mk_num(
                "rhythm.amplitude",
                "Rhythm Amplitude",
                "Rhythm",
                0.0,
                1.0,
                0.4,
            ),
            mk_num(
                "rhythm.dirX",
                "Rhythm Direction X",
                "Rhythm",
                -1.0,
                1.0,
                0.0,
            ),
            LinkField {
                id: "rhythm.enabled".into(),
                label: "Rhythm Enabled".into(),
                field_type: "boolean".into(),
                semantic: "motion".into(),
                scope: Some("component".into()),
                group: Some("Rhythm".into()),
                order: Some(8),
                role: None,
                persistence: None,
                constraints: None,
                initial: json!(true),
                css_var: None,
                short: None,
                accent: None,
                control_shape: None,
                center_detent: None,
            },
        ];
        for f in &snap.fields {
            snap.values.insert(f.id.clone(), f.initial.clone());
        }
        snap
    }

    #[test]
    fn kdl_deck_roundtrips_and_rejects_invalid_slugs_or_duplicates() {
        let kdl_src = r##"
deck "vp-app" title="Vantage Point" {
    page "global" label="Main" {
        knob "font" bind="terminal.fontSize" lcd="TERM FONT" accent="amber"
        knob "density" label="UI Density" lcd="UI DENSITY" accent="cyan" min=0.0 max=1.0 step=0.05 default=0.5
        fader "sidebar" bind="sidebar.width" lcd="SIDEBAR W" accent="#3B82F6"
        toggle "breath" bind="rhythm.enabled" lcd="BREATH ON" accent="emerald"
    }
    page "rhythm" label="Rhythm" lcd="RHYTHM" accent="rose" {
        knob "amp" bind="rhythm.amplitude" lcd="BREATH AMP" accent="rose"
        knob "dir_x" bind="rhythm.dirX" lcd="DIR X" accent="violet" detent=#true
    }
    page "lane" label="レーン設定" lcd="LANE" accent="cyan" {
        knob "lane_pad" bind="sidebar.padding" lcd="LANE PAD"
    }
}
"##;
        let parsed = DeckSpec::parse_kdl(kdl_src).expect("parse valid deck");
        assert_eq!(parsed.id, "vp-app");
        assert_eq!(parsed.pages.len(), 3);
        assert_eq!(parsed.pages[0].controls.len(), 4);
        assert_eq!(
            parsed.pages[0].controls[0].accent.as_deref(),
            Some("#F5B041")
        );
        assert_eq!(parsed.pages[1].lcd.as_deref(), Some("RHYTHM"));
        assert_eq!(parsed.pages[1].accent.as_deref(), Some("#F43F5E"));
        assert_eq!(parsed.pages[2].label, "レーン設定");
        assert_eq!(parsed.pages[2].lcd.as_deref(), Some("LANE"));
        assert_eq!(parsed.pages[2].accent.as_deref(), Some("#5AB2FF"));
        assert_eq!(parsed.pages[1].controls[1].detent, Some(true));

        let reparsed = DeckSpec::parse_kdl(&parsed.to_kdl_string()).expect("roundtrip deck");
        assert_eq!(reparsed, parsed);

        // Path traversal and duplicate control IDs must be rejected.
        assert!(DeckSpec::parse_kdl(r#"deck "../evil" { page "m" {} }"#).is_err());
        assert!(
            DeckSpec::parse_kdl(
                r#"deck "vp" { page "a" { knob "dup" } page "b" { fader "dup" } }"#
            )
            .is_err()
        );
        assert!(
            DeckSpec::parse_kdl(r#"deck "vp" { page "a" { knob "bad" min=10.0 max=2.0 } }"#)
                .is_err()
        );
    }

    #[test]
    fn luau_deck_wires_macro_knobs_passes_through_nil_and_enforces_sandbox_limits() {
        let kdl_src = r##"
deck "vp-app" title="Vantage Point" {
    page "main" label="Main" {
        knob "font" bind="terminal.fontSize" lcd="TERM FONT" accent="amber"
        knob "density" label="UI Density" lcd="UI DENSITY" accent="cyan" min=0.0 max=1.0 step=0.1 default=0.5
    }
    page "rhythm" label="Rhythm" {
        knob "amp" bind="rhythm.amplitude" lcd="BREATH AMP" accent="rose"
        knob "dir_x" bind="rhythm.dirX" lcd="DIR X" accent="violet" detent=#true
    }
}
"##;
        let luau_src = r#"
local deck = kdl.deck(DECK_KDL)
assert(deck.id == "vp-app")
assert(deck.controls["density"].shape == "knob")

return {
    deck = deck,
    apply = function(control_id, val, app)
        if control_id == "density" then
            local base_font = app:get("terminal.fontSize") or 13
            app:set("sidebar.padding", 6 + val * 14)
            app:set("header.height", 28 + val * 16)
            app:set("card.gap", 4 + val * 12 + (base_font - 13) * 0)
            return true
        end
        return nil
    end,
}
"#;

        let temp_dir =
            std::env::temp_dir().join(format!("creo-deck-test-{}-{}", std::process::id(), 1));
        let _ = std::fs::remove_dir_all(&temp_dir);
        let mut mgr = DeckManager::new(temp_dir.clone());
        let mut raw = sample_vp_surface();
        raw.deck = Some(LinkDeckPayload {
            kdl: kdl_src.to_owned(),
            luau: Some(luau_src.to_owned()),
        });

        let proj = mgr.project_surface(&raw);
        assert_eq!(
            proj.source.kind,
            DeckSourceKind::AppBundled { has_luau: true }
        );
        assert_eq!(proj.source.error, None);

        // 8-slot page alignment: Page 1 (2 controls + 6 None) + Page 2 (2 controls + 6 None) = 16 slots (2 banks).
        let slots = proj.global_bank_slots.expect("curated global slots");
        assert_eq!(slots.len(), 16);
        assert_eq!(slots[0].as_deref(), Some("font"));
        assert_eq!(slots[1].as_deref(), Some("density"));
        assert!(slots[2..8].iter().all(Option::is_none));
        assert_eq!(slots[8].as_deref(), Some("amp"));
        assert_eq!(slots[9].as_deref(), Some("dir_x"));
        assert!(slots[10..16].iter().all(Option::is_none));

        // Bound raw fields (`id != bind`, e.g. `knob "font" bind="terminal.fontSize"`) must NOT be duplicated
        // into `projected.snapshot.fields`, and picked component `selection.field_ids` remap cleanly to `"font"`.
        assert!(
            !proj
                .snapshot
                .fields
                .iter()
                .any(|f| f.id == "terminal.fontSize"),
            "bound raw field must not leak as a duplicate entry when aliased by `bind`"
        );
        let mut with_sel = raw.clone();
        with_sel.selection = Some(crate::protocol::LinkSelection {
            target_id: "terminal-pane".into(),
            field_ids: vec!["terminal.fontSize".into()],
            component_id: Some("terminal".into()),
        });
        let sel_proj = mgr.project_surface(&with_sel);
        assert_eq!(
            sel_proj.snapshot.selection.unwrap().field_ids,
            vec!["font".to_owned()]
        );

        // 1:1 bound control (`apply` returns `nil`) -> routes straight to `terminal.fontSize`!
        let font_cmds = mgr.route_set(&raw, "font", json!(16.0));
        assert_eq!(
            font_cmds,
            vec![SurfaceInbound::Set {
                id: "terminal.fontSize".into(),
                value: json!(16.0),
            }]
        );

        // Macro control (`density = 1.0`) -> expands into 3 outbound `Set` commands!
        let macro_cmds = mgr.route_set(&raw, "density", json!(1.0));
        assert_eq!(
            macro_cmds,
            vec![
                SurfaceInbound::Set {
                    id: "sidebar.padding".into(),
                    value: json!(20.0),
                },
                SurfaceInbound::Set {
                    id: "header.height".into(),
                    value: json!(44.0),
                },
                SurfaceInbound::Set {
                    id: "card.gap".into(),
                    value: json!(16.0),
                },
            ]
        );

        // Infinite loop in Luau must abort cleanly without hanging.
        let runaway_vm = DeckLuauVm::compile(
            "runaway",
            kdl_src,
            "return { apply = function() while true do end end }",
        )
        .expect("compile runaway");
        let err = runaway_vm
            .invoke_apply("density", &json!(0.5), HashMap::new())
            .expect_err("instruction limit must abort");
        assert!(err.contains("instruction limit"));

        // `kdl.deck(DECK_KDL)` tables are readonly, and backtracking/unbounded C string pattern
        // functions (`find`, `match`, `gmatch`, `gsub`, `rep`) are stripped inside the sandbox.
        let sandbox_check_vm = DeckLuauVm::compile(
            "sandbox-check",
            kdl_src,
            r#"
            assert(string.find == nil and string.match == nil and string.gmatch == nil)
            assert(string.gsub == nil and string.rep == nil)
            assert(string.sub("creo", 1, 2) == "cr")
            local d = kdl.deck(DECK_KDL)
            return {
                apply = function()
                    d.id = "mutated"
                end
            }
            "#,
        )
        .expect("compile sandbox check");
        let ro_err = sandbox_check_vm
            .invoke_apply("density", &json!(0.5), HashMap::new())
            .expect_err("mutating readonly kdl.deck table must fail");
        assert!(
            ro_err.contains("readonly"),
            "expected readonly table error, got: {ro_err}"
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn user_file_overrides_app_bundled_hot_reloads_survives_syntax_error_and_ejects() {
        let temp_dir =
            std::env::temp_dir().join(format!("creo-deck-test-{}-{}", std::process::id(), 2));
        let _ = std::fs::remove_dir_all(&temp_dir);
        let mut mgr = DeckManager::new(temp_dir.clone());
        let mut raw = sample_vp_surface();

        // 1. Starts as `AutoDerived`; Eject writes valid auto-derived KDL to disk and promotes to `UserFile`.
        let initial_proj = mgr.project_surface(&raw);
        assert_eq!(initial_proj.source.kind, DeckSourceKind::AutoDerived);

        let ejected_path = mgr.eject_for_surface(&raw, false).expect("eject auto deck");
        assert!(ejected_path.is_file());
        let after_eject = mgr.project_surface(&raw);
        assert!(matches!(
            after_eject.source.kind,
            DeckSourceKind::UserFile { .. }
        ));
        assert_eq!(after_eject.source.error, None);

        // 2. Even if App also bundles a Deck, UserFile takes priority.
        raw.deck = Some(LinkDeckPayload {
            kdl: r#"deck "vp-app" { page "bundled" { knob "font" bind="terminal.fontSize" lcd="BUNDLED" } }"#
                .into(),
            luau: None,
        });
        std::thread::sleep(std::time::Duration::from_millis(15));
        std::fs::write(
            &ejected_path,
            r#"deck "vp-app" { page "user" { knob "font" bind="terminal.fontSize" lcd="USER OVER" } }"#,
        )
        .expect("write user override");
        let user_proj = mgr.project_surface(&raw);
        let font_field = user_proj
            .snapshot
            .fields
            .iter()
            .find(|f| f.id == "font")
            .expect("font field");
        assert_eq!(font_field.short.as_deref(), Some("USER OVER"));

        // 3. Broken user KDL edit preserves last-known-good `USER OVER` deck while reporting `error`.
        std::thread::sleep(std::time::Duration::from_millis(15));
        std::fs::write(&ejected_path, "deck \"vp-app\" { broken {{{ ").expect("write broken kdl");
        let err_proj = mgr.project_surface(&raw);
        assert!(err_proj.source.error.is_some());
        let preserved = err_proj
            .snapshot
            .fields
            .iter()
            .find(|f| f.id == "font")
            .expect("preserved font field");
        assert_eq!(preserved.short.as_deref(), Some("USER OVER"));

        // 4. Deleting user override falls back cleanly to `AppBundled` (`BUNDLED`).
        std::fs::remove_file(&ejected_path).expect("delete user kdl");
        let fallback_proj = mgr.project_surface(&raw);
        assert_eq!(
            fallback_proj.source.kind,
            DeckSourceKind::AppBundled { has_luau: false }
        );
        assert_eq!(fallback_proj.source.error, None);
        let bundled_field = fallback_proj
            .snapshot
            .fields
            .iter()
            .find(|f| f.id == "font")
            .expect("bundled font field");
        assert_eq!(bundled_field.short.as_deref(), Some("BUNDLED"));

        // 5. Unconstrained raw number field bound without min/max does NOT get clamped to 0..1,
        //    and an initial broken KDL caches `last_error` without losing the error banner!
        let mut uncons_raw = SurfaceSnapshot::new("web#0".into(), "WebApp".into());
        uncons_raw.fields.push(LinkField {
            id: "free.num".into(),
            label: "Free".into(),
            field_type: "number".into(),
            semantic: "global".into(),
            scope: None,
            group: None,
            order: None,
            role: None,
            persistence: None,
            constraints: None,
            initial: json!(13.0),
            css_var: None,
            short: None,
            accent: None,
            control_shape: None,
            center_detent: None,
        });
        uncons_raw.deck = Some(LinkDeckPayload {
            kdl: r#"deck "webapp" { page "m" { knob "free" bind="free.num" } }"#.into(),
            luau: None,
        });
        assert_eq!(
            mgr.route_set(&uncons_raw, "free", json!(42.0)),
            vec![SurfaceInbound::Set {
                id: "free.num".into(),
                value: json!(42.0),
            }]
        );

        let mut broken_init = SurfaceSnapshot::new("bad#0".into(), "BadApp".into());
        broken_init.deck = Some(LinkDeckPayload {
            kdl: "deck \"bad\" { broken {{{".into(),
            luau: None,
        });
        let bad_proj = mgr.project_surface(&broken_init);
        assert!(bad_proj.source.error.is_some());
        assert!(mgr.last_error("bad#0").is_some());

        // 6. Oversized `SurfaceOutbound::Deck` (> 256 KiB) preserves any previous valid Deck
        //    AND surfaces a diagnostic error in both `DeckSourceInfo.error` and `last_error`.
        let mut oversize_surf = SurfaceSnapshot::new("big#0".into(), "BigApp".into());
        oversize_surf.apply_event(crate::protocol::SurfaceOutbound::Deck {
            kdl: r#"deck "big" { page "m" { knob "k" min=0.0 max=1.0 initial=0.5 } }"#.into(),
            luau: None,
        });
        let valid_big = mgr.project_surface(&oversize_surf);
        assert_eq!(valid_big.source.error, None);
        assert_eq!(valid_big.snapshot.fields[0].id, "k");

        oversize_surf.apply_event(crate::protocol::SurfaceOutbound::Deck {
            kdl: "x".repeat(MAX_DECK_PAYLOAD_BYTES + 1),
            luau: None,
        });
        let rejected_big = mgr.project_surface(&oversize_surf);
        assert!(
            rejected_big
                .source
                .error
                .as_deref()
                .is_some_and(|e| e.contains("262144 byte limit")),
            "expected 256 KiB limit error in DeckSourceInfo.error"
        );
        assert!(
            mgr.last_error("big#0")
                .as_deref()
                .is_some_and(|e| e.contains("262144 byte limit")),
            "expected 256 KiB limit error in DeckManager::last_error"
        );
        assert_eq!(
            rejected_big.snapshot.fields[0].id, "k",
            "previous valid Deck must be preserved when oversized update is rejected"
        );

        // 7. Subsequent syntax-broken `AppBundled` update after a valid `AppBundled` Deck
        //    preserves v1 AND keeps `source.error` / `last_error` visible across repeated projections!
        oversize_surf.apply_event(crate::protocol::SurfaceOutbound::Deck {
            kdl: "deck \"big\" { syntax_error {{{".into(),
            luau: None,
        });
        let broken_p1 = mgr.project_surface(&oversize_surf);
        let broken_p2 = mgr.project_surface(&oversize_surf);
        assert!(broken_p1.source.error.is_some());
        assert!(
            broken_p2.source.error.is_some(),
            "AppBundled reload_error must persist across subsequent projections"
        );
        assert!(mgr.last_error("big#0").is_some());
        assert_eq!(broken_p2.snapshot.fields[0].id, "k");

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
