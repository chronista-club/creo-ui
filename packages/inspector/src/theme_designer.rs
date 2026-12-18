//! 2-Step ThemeDesigner state (`1. Palette` → `2. Roles & Tune`), ROTO 8-knob projection,
//! and Creo Theme Protocol v1 (`protocol/themes/*.kdl`) SSOT reader/writer.
// Action: mem_1Ci1355vHzDtGNKipfss9j

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use creo_ui::designer::{
    DerivedTheme, Oklch, PaletteHarmony, RoleBindings, SlotOverrides, ThemeMode, ThemeProtocolSpec,
    ThemeRole, ThemeSlot, ThemeSlotCategory, derive_from_protocol, is_valid_theme_slug,
    normalize_hue, sanitize_theme_id, shuffle_unlocked_palette,
};
use lnx_gear::roto_palette::closest_index;

use crate::bank::{ROTO_SEAT_COUNT, RotoSeatHaptics, RotoSeatSpec};

/// 2-stage authoring flow inside the `Theme` tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeStudioStep {
    /// Step 1: Focus purely on crafting a harmonious 5-color palette (`C1..C5`).
    #[default]
    Palette,
    /// Step 2: Bind `C1..C5` to UI roles (`Canvas`/`Ink`/`Primary`/`Secondary`/`Tertiary`), fine-tune, and save KDL SSOT.
    RolesAndTune,
}

/// Interactive state for the 2-step `Theme` parallel tab in `creo-inspector`.
#[derive(Debug, Clone)]
pub struct ThemeDesignerState {
    pub active: bool,
    pub step: ThemeStudioStep,
    pub spec: ThemeProtocolSpec,
    pub mode: ThemeMode,
    pub harmony: PaletteHarmony,
    pub locked_swatches: [bool; 5],
    pub selected_swatch: usize,
    pub shuffle_seq: u64,
    pub palette_dirty_for_recommend: bool,
    pub live_preview: bool,
    pub active_category: ThemeSlotCategory,
    pub selected_slot: Option<ThemeSlot>,
    pub protocol_dir: PathBuf,
    pub status_notice: Option<(bool, String)>,
}

impl Default for ThemeDesignerState {
    fn default() -> Self {
        let protocol_dir = resolve_default_protocol_dir();
        let mut spec = ThemeProtocolSpec::mint();
        let mint_kdl = protocol_dir.join("mint.kdl");
        if let Ok(raw) = std::fs::read_to_string(&mint_kdl)
            && let Ok(parsed) = ThemeProtocolSpec::parse_kdl(&raw)
        {
            spec = parsed;
        }
        let harmony = PaletteHarmony::from_palette(&spec.palette);
        Self {
            active: false,
            step: ThemeStudioStep::Palette,
            spec,
            mode: ThemeMode::Dark,
            harmony,
            locked_swatches: [false; 5],
            selected_swatch: 2,
            shuffle_seq: 0,
            palette_dirty_for_recommend: false,
            live_preview: true,
            active_category: ThemeSlotCategory::Brand,
            selected_slot: None,
            protocol_dir,
            status_notice: None,
        }
    }
}

impl ThemeDesignerState {
    #[must_use]
    pub fn current_overrides(&self) -> &SlotOverrides {
        match self.mode {
            ThemeMode::Dark => &self.spec.dark_overrides,
            ThemeMode::Light => &self.spec.light_overrides,
        }
    }

    pub fn current_overrides_mut(&mut self) -> &mut SlotOverrides {
        match self.mode {
            ThemeMode::Dark => &mut self.spec.dark_overrides,
            ThemeMode::Light => &mut self.spec.light_overrides,
        }
    }

    #[must_use]
    pub fn derive_current(&self) -> DerivedTheme {
        derive_from_protocol(&self.spec, self.mode)
    }

    #[must_use]
    pub fn family_base_slug(&self) -> String {
        let base = sanitize_theme_id(&self.spec.id);
        base.strip_suffix("-dark")
            .or_else(|| base.strip_suffix("-light"))
            .filter(|s| !s.is_empty())
            .unwrap_or(&base)
            .to_string()
    }

    #[must_use]
    pub fn current_theme_slug(&self) -> String {
        format!("{}-{}", self.family_base_slug(), self.mode.suffix())
    }

    pub fn set_theme_id(&mut self, raw: String) {
        let base = sanitize_theme_id(&raw);
        let clean = base
            .strip_suffix("-dark")
            .or_else(|| base.strip_suffix("-light"))
            .filter(|s| !s.is_empty())
            .unwrap_or(&base)
            .to_string();
        if clean == self.spec.id {
            return;
        }
        let prev_id = self.spec.id.clone();
        self.spec.id = clean.clone();
        if self.spec.name.trim().is_empty()
            || self.spec.name == prev_id
            || (prev_id == "mint" && self.spec.name == "Creo")
            || self.spec.name == "custom"
        {
            self.spec.name = clean;
        }
    }

    pub fn clear_all_overrides_and_heroes(&mut self) {
        self.spec.dark_overrides.clear_all();
        self.spec.light_overrides.clear_all();
        self.spec.dark_hero_override = None;
        self.spec.light_hero_override = None;
    }

    pub fn set_role(&mut self, role: ThemeRole, swatch_idx: usize) {
        self.spec.roles.set(role, swatch_idx);
        self.clear_all_overrides_and_heroes();
    }

    pub fn rotate_accents(&mut self) {
        self.spec.roles.rotate_accents();
        self.clear_all_overrides_and_heroes();
    }

    pub fn swap_primary_secondary(&mut self) {
        self.spec.roles.swap_primary_secondary();
        self.clear_all_overrides_and_heroes();
    }

    pub fn toggle_mode(&mut self) {
        self.mode = self.mode.toggle();
    }

    /// Transition between `1. Palette` and `2. Roles & Tune`.
    /// When entering Step 2 after modifying the palette, automatically recommends optimal roles.
    pub fn set_step(&mut self, next: ThemeStudioStep) {
        if next == ThemeStudioStep::RolesAndTune && self.palette_dirty_for_recommend {
            self.spec.roles = RoleBindings::recommend(&self.spec.palette);
            self.clear_all_overrides_and_heroes();
            self.palette_dirty_for_recommend = false;
        }
        self.step = next;
    }

    pub fn recommend_roles_now(&mut self) {
        self.spec.roles = RoleBindings::recommend(&self.spec.palette);
        self.clear_all_overrides_and_heroes();
        self.palette_dirty_for_recommend = false;
        self.status_notice = Some((
            true,
            "5 色の明度・彩度からおすすめ役割を割り当てました".into(),
        ));
    }

    pub fn shuffle_palette(&mut self) {
        self.shuffle_seq = self.shuffle_seq.wrapping_add(1);
        self.harmony = shuffle_unlocked_palette(
            &mut self.spec.palette,
            self.locked_swatches,
            self.shuffle_seq,
        );
        // Clear legacy preset overrides when exploring a fresh palette so the 5 colors drive 100% of the UI
        self.spec.dark_overrides.clear_all();
        self.spec.light_overrides.clear_all();
        self.spec.dark_hero_override = None;
        self.spec.light_hero_override = None;
        self.spec.roles = RoleBindings::recommend(&self.spec.palette);
        self.palette_dirty_for_recommend = false;
    }

    pub fn toggle_swatch_lock(&mut self, idx: usize) {
        if idx < 5 {
            self.locked_swatches[idx] = !self.locked_swatches[idx];
        }
    }

    pub fn set_harmony_field(&mut self, field_idx: usize, value: f64) {
        if !value.is_finite() {
            return;
        }
        match field_idx {
            0 => self.harmony.base_hue = normalize_hue(value),
            1 => self.harmony.hue_spread = value.clamp(15.0, 180.0),
            2 => self.harmony.chroma_balance = value.clamp(0.04, 0.24),
            3 => self.harmony.lightness_rhythm = value.clamp(0.60, 1.30),
            _ => return,
        }
        self.harmony
            .apply_to_palette(&mut self.spec.palette, self.locked_swatches);
        self.spec.dark_overrides.clear_all();
        self.spec.light_overrides.clear_all();
        self.spec.dark_hero_override = None;
        self.spec.light_hero_override = None;
        self.palette_dirty_for_recommend = true;
    }

    pub fn set_swatch_channel(&mut self, swatch_idx: usize, channel: u8, value: f64) {
        if swatch_idx >= 5 || !value.is_finite() {
            return;
        }
        let mut c = self.spec.palette[swatch_idx];
        match channel {
            0 => c.l = value.clamp(0.0, 1.0),
            1 => c.c = value.clamp(0.0, 0.32),
            2 => c.h = normalize_hue(value),
            _ => return,
        }
        self.spec.palette[swatch_idx] = c;
        self.spec.dark_overrides.clear_all();
        self.spec.light_overrides.clear_all();
        self.spec.dark_hero_override = None;
        self.spec.light_hero_override = None;
        self.palette_dirty_for_recommend = true;
    }

    pub fn set_slot_channel(&mut self, slot: ThemeSlot, channel: u8, value: f64) {
        if !value.is_finite() {
            return;
        }
        let mut cur = self.derive_current().slot(slot);
        match channel {
            0 => cur.l = value.clamp(0.0, 1.0),
            1 => cur.c = value.clamp(0.0, 0.35),
            2 => cur.h = normalize_hue(value),
            3 => cur.a = value.clamp(0.0, 1.0),
            _ => return,
        }
        self.current_overrides_mut().set(slot, cur);
    }

    /// List available `*.kdl` theme IDs in `protocol_dir`.
    #[must_use]
    pub fn available_kdl_themes(&self) -> Vec<String> {
        let Ok(rd) = std::fs::read_dir(&self.protocol_dir) else {
            return vec![
                "mint".into(),
                "sora".into(),
                "contrast".into(),
                "oldschool".into(),
            ];
        };
        let mut ids: Vec<String> = rd
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().into_string().ok()?;
                name.strip_suffix(".kdl").map(str::to_string)
            })
            .collect();
        ids.sort();
        if ids.is_empty() {
            vec![
                "mint".into(),
                "sora".into(),
                "contrast".into(),
                "oldschool".into(),
            ]
        } else {
            ids
        }
    }

    /// Load a `protocol/themes/{id}.kdl` manifest losslessly into the studio.
    pub fn load_kdl_theme(&mut self, id: &str) -> Result<(), String> {
        let trimmed = id.trim();
        if !is_valid_theme_slug(trimmed) {
            return Err(format!("無効なテーマ ID です: {trimmed}"));
        }
        let path = self.protocol_dir.join(format!("{trimmed}.kdl"));
        if path.is_file() {
            let raw = std::fs::read_to_string(&path)
                .map_err(|e| format!("{} の読み込みに失敗: {e}", path.display()))?;
            let parsed = ThemeProtocolSpec::parse_kdl(&raw)?;
            self.harmony = PaletteHarmony::from_palette(&parsed.palette);
            self.spec = parsed;
        } else {
            self.spec = match trimmed {
                "mint" => ThemeProtocolSpec::mint(),
                "sora" => ThemeProtocolSpec::sora(),
                "contrast" => ThemeProtocolSpec::contrast(),
                "oldschool" => ThemeProtocolSpec::oldschool(),
                _ => return Err(format!("{}.kdl が見つかりません", trimmed)),
            };
            self.harmony = PaletteHarmony::from_palette(&self.spec.palette);
        }
        self.locked_swatches = [false; 5];
        self.palette_dirty_for_recommend = false;
        self.status_notice = Some((true, format!("{trimmed}.kdl を読み込みました")));
        Ok(())
    }

    /// Save the current specification to `protocol/themes/{slug}.kdl` (Creo Theme Protocol SSOT).
    pub fn save_protocol_kdl_to_dir(&self, dir: &Path) -> Result<PathBuf, String> {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("保存先ディレクトリの作成に失敗しました: {e}"))?;
        let slug = self.family_base_slug();
        let mut out_spec = self.spec.clone();
        out_spec.id = slug.clone();
        if out_spec.name.trim().is_empty() {
            out_spec.name = slug.clone();
        }
        let path = dir.join(format!("{slug}.kdl"));
        std::fs::write(&path, out_spec.to_kdl_string())
            .map_err(|e| format!("{} の保存に失敗しました: {e}", path.display()))?;
        Ok(path)
    }

    /// Build step-aware 8-knob ROTO-Control Bank 1 projection.
    #[must_use]
    pub fn build_roto_seat_specs(&self) -> Vec<RotoSeatSpec> {
        let derived = self.derive_current();
        let pri = derived.creo_theme.brand_primary;
        let sec = derived.creo_theme.brand_secondary;
        let pri_idx = closest_index(pri.r, pri.g, pri.b);
        let sec_idx = closest_index(sec.r, sec.g, sec.b);
        let amber_idx = closest_index(245, 176, 65);
        let cyan_idx = closest_index(90, 178, 255);

        match self.step {
            ThemeStudioStep::Palette => {
                let sw = (self.selected_swatch % 5) + 1;
                let sw_rgb = self.spec.palette[self.selected_swatch % 5].to_rgb();
                let sw_idx = closest_index(sw_rgb.r, sw_rgb.g, sw_rgb.b);
                vec![
                    RotoSeatSpec {
                        seat: 0,
                        name: "BASE H".into(),
                        color: pri_idx,
                        haptics: RotoSeatHaptics::Smooth,
                    },
                    RotoSeatSpec {
                        seat: 1,
                        name: "SPREAD".into(),
                        color: sec_idx,
                        haptics: RotoSeatHaptics::Smooth,
                    },
                    RotoSeatSpec {
                        seat: 2,
                        name: "CHROMA".into(),
                        color: pri_idx,
                        haptics: RotoSeatHaptics::Smooth,
                    },
                    RotoSeatSpec {
                        seat: 3,
                        name: "RHYTHM".into(),
                        color: amber_idx,
                        haptics: RotoSeatHaptics::CentreIndent,
                    },
                    RotoSeatSpec {
                        seat: 4,
                        name: format!("C{sw} L"),
                        color: sw_idx,
                        haptics: RotoSeatHaptics::Smooth,
                    },
                    RotoSeatSpec {
                        seat: 5,
                        name: format!("C{sw} C"),
                        color: sw_idx,
                        haptics: RotoSeatHaptics::Smooth,
                    },
                    RotoSeatSpec {
                        seat: 6,
                        name: format!("C{sw} H"),
                        color: sw_idx,
                        haptics: RotoSeatHaptics::Smooth,
                    },
                    RotoSeatSpec {
                        seat: 7,
                        name: "SWATCH".into(),
                        color: cyan_idx,
                        haptics: RotoSeatHaptics::Steps(vec![
                            "C1".into(),
                            "C2".into(),
                            "C3".into(),
                            "C4".into(),
                            "C5".into(),
                        ]),
                    },
                ]
            }
            ThemeStudioStep::RolesAndTune => {
                let c_steps = || {
                    RotoSeatHaptics::Steps(vec![
                        "C1".into(),
                        "C2".into(),
                        "C3".into(),
                        "C4".into(),
                        "C5".into(),
                    ])
                };
                let role_color = |role: ThemeRole| {
                    let rgb = self.spec.palette[self.spec.roles.get(role)].to_rgb();
                    closest_index(rgb.r, rgb.g, rgb.b)
                };
                vec![
                    RotoSeatSpec {
                        seat: 0,
                        name: "CANVAS".into(),
                        color: role_color(ThemeRole::Canvas),
                        haptics: c_steps(),
                    },
                    RotoSeatSpec {
                        seat: 1,
                        name: "INK".into(),
                        color: role_color(ThemeRole::Ink),
                        haptics: c_steps(),
                    },
                    RotoSeatSpec {
                        seat: 2,
                        name: "PRI".into(),
                        color: role_color(ThemeRole::Primary),
                        haptics: c_steps(),
                    },
                    RotoSeatSpec {
                        seat: 3,
                        name: "SEC".into(),
                        color: role_color(ThemeRole::Secondary),
                        haptics: c_steps(),
                    },
                    RotoSeatSpec {
                        seat: 4,
                        name: "TER".into(),
                        color: role_color(ThemeRole::Tertiary),
                        haptics: c_steps(),
                    },
                    RotoSeatSpec {
                        seat: 5,
                        name: "CNTRST".into(),
                        color: amber_idx,
                        haptics: RotoSeatHaptics::CentreIndent,
                    },
                    RotoSeatSpec {
                        seat: 6,
                        name: "DEPTH".into(),
                        color: amber_idx,
                        haptics: RotoSeatHaptics::CentreIndent,
                    },
                    RotoSeatSpec {
                        seat: 7,
                        name: "MODE".into(),
                        color: cyan_idx,
                        haptics: RotoSeatHaptics::Steps(vec!["DARK".into(), "LIGHT".into()]),
                    },
                ]
            }
        }
    }

    /// Build ROTO motor target norms for the active step's 8 knobs.
    #[must_use]
    pub fn build_roto_target_norms(&self) -> [Option<f64>; ROTO_SEAT_COUNT] {
        let mut out = [None; ROTO_SEAT_COUNT];
        match self.step {
            ThemeStudioStep::Palette => {
                let sw = self.spec.palette[self.selected_swatch % 5];
                out[0] = Some((self.harmony.base_hue / 359.0).clamp(0.0, 1.0));
                out[1] = Some(((self.harmony.hue_spread - 15.0) / 165.0).clamp(0.0, 1.0));
                out[2] = Some(((self.harmony.chroma_balance - 0.04) / 0.20).clamp(0.0, 1.0));
                out[3] = Some(((self.harmony.lightness_rhythm - 0.60) / 0.70).clamp(0.0, 1.0));
                out[4] = Some(sw.l.clamp(0.0, 1.0));
                out[5] = Some((sw.c / 0.30).clamp(0.0, 1.0));
                out[6] = Some((sw.h / 359.0).clamp(0.0, 1.0));
                out[7] = Some((self.selected_swatch % 5) as f64 / 4.0);
            }
            ThemeStudioStep::RolesAndTune => {
                out[0] = Some(self.spec.roles.get(ThemeRole::Canvas) as f64 / 4.0);
                out[1] = Some(self.spec.roles.get(ThemeRole::Ink) as f64 / 4.0);
                out[2] = Some(self.spec.roles.get(ThemeRole::Primary) as f64 / 4.0);
                out[3] = Some(self.spec.roles.get(ThemeRole::Secondary) as f64 / 4.0);
                out[4] = Some(self.spec.roles.get(ThemeRole::Tertiary) as f64 / 4.0);
                out[5] = Some(((self.spec.contrast - 0.75) / 0.50).clamp(0.0, 1.0));
                out[6] = Some(((self.spec.surface_depth - 0.75) / 0.50).clamp(0.0, 1.0));
                out[7] = Some(match self.mode {
                    ThemeMode::Dark => 0.0,
                    ThemeMode::Light => 1.0,
                });
            }
        }
        out
    }

    /// Apply a normalized `0.0..=1.0` hardware knob input to seat `index` (`0..8`) for the active step.
    /// Returns `Some((label, value_text))` when state changed.
    pub fn apply_hardware_knob_norm(
        &mut self,
        index: usize,
        norm: f64,
    ) -> Option<(String, String)> {
        if !norm.is_finite() || index >= 8 {
            return None;
        }
        let n = norm.clamp(0.0, 1.0);
        match self.step {
            ThemeStudioStep::Palette => match index {
                0 => {
                    let v = (n * 359.0).round();
                    if (v - self.harmony.base_hue).abs() < 0.5 {
                        return None;
                    }
                    self.set_harmony_field(0, v);
                    Some(("Base Hue".into(), format!("{}°", v as i64)))
                }
                1 => {
                    let v = (15.0 + n * 165.0).round();
                    if (v - self.harmony.hue_spread).abs() < 0.5 {
                        return None;
                    }
                    self.set_harmony_field(1, v);
                    Some(("Hue Spread".into(), format!("{}°", v as i64)))
                }
                2 => {
                    let v = ((0.04 + n * 0.20) * 200.0).round() / 200.0;
                    if (v - self.harmony.chroma_balance).abs() < 1e-4 {
                        return None;
                    }
                    self.set_harmony_field(2, v);
                    Some(("Chroma Balance".into(), format!("{v:.3}")))
                }
                3 => {
                    let v = ((0.60 + n * 0.70) * 50.0).round() / 50.0;
                    if (v - self.harmony.lightness_rhythm).abs() < 1e-4 {
                        return None;
                    }
                    self.set_harmony_field(3, v);
                    Some(("Lightness Rhythm".into(), format!("{v:.2}x")))
                }
                4..=6 => {
                    let sw_idx = self.selected_swatch % 5;
                    let cur = self.spec.palette[sw_idx];
                    let ch = (index - 4) as u8;
                    let (v, lbl, txt) = match ch {
                        0 => {
                            let v = (n * 100.0).round() / 100.0;
                            if (v - cur.l).abs() < 1e-4 {
                                return None;
                            }
                            (v, format!("C{} L", sw_idx + 1), format!("{v:.2}"))
                        }
                        1 => {
                            let v = (n * 0.30 * 200.0).round() / 200.0;
                            if (v - cur.c).abs() < 1e-4 {
                                return None;
                            }
                            (v, format!("C{} C", sw_idx + 1), format!("{v:.3}"))
                        }
                        _ => {
                            let v = (n * 359.0).round();
                            if (v - cur.h).abs() < 0.5 {
                                return None;
                            }
                            (v, format!("C{} H", sw_idx + 1), format!("{}°", v as i64))
                        }
                    };
                    self.set_swatch_channel(sw_idx, ch, v);
                    Some((lbl, txt))
                }
                7 => {
                    let next_sw = ((n * 4.0).round() as usize).min(4);
                    if next_sw == self.selected_swatch {
                        return None;
                    }
                    self.selected_swatch = next_sw;
                    Some(("Active Swatch".into(), format!("C{}", next_sw + 1)))
                }
                _ => None,
            },
            ThemeStudioStep::RolesAndTune => match index {
                0..=4 => {
                    let role = ThemeRole::ALL[index];
                    let next_c = ((n * 4.0).round() as usize).min(4);
                    if self.spec.roles.get(role) == next_c {
                        return None;
                    }
                    self.set_role(role, next_c);
                    Some((role.label().into(), format!("C{}", next_c + 1)))
                }
                5 => {
                    let v = ((0.75 + n * 0.50) * 50.0).round() / 50.0;
                    if (v - self.spec.contrast).abs() < 1e-4 {
                        return None;
                    }
                    self.spec.contrast = v;
                    Some(("Contrast".into(), format!("{v:.2}x")))
                }
                6 => {
                    let v = ((0.75 + n * 0.50) * 50.0).round() / 50.0;
                    if (v - self.spec.surface_depth).abs() < 1e-4 {
                        return None;
                    }
                    self.spec.surface_depth = v;
                    Some(("Surface Depth".into(), format!("{v:.2}x")))
                }
                7 => {
                    let next_mode = if n < 0.5 {
                        ThemeMode::Dark
                    } else {
                        ThemeMode::Light
                    };
                    if next_mode == self.mode {
                        return None;
                    }
                    self.mode = next_mode;
                    Some(("Mode".into(), next_mode.label().into()))
                }
                _ => None,
            },
        }
    }

    /// All 53 `--color-*` CSS custom properties for `SurfaceInbound::ThemeVars`.
    #[must_use]
    pub fn active_theme_vars(&self) -> BTreeMap<String, String> {
        self.derive_current()
            .css_vars()
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    }
}

fn resolve_default_protocol_dir() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors() {
            let candidate = anc.join("protocol/themes");
            if candidate.is_dir() {
                return candidate;
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let repo_proto = PathBuf::from(&home).join("repos/creo-ui/protocol/themes");
        if repo_proto.is_dir() {
            return repo_proto;
        }
        return PathBuf::from(home).join("Desktop/creo-themes");
    }
    PathBuf::from("creo-themes")
}

/// Resolve the `creo-ui` repository root when `dir` is `<repo>/protocol/themes`
/// and `<repo>/package.json` exists, so `bun run build` can compile KDL → DTCG → Web/Swift/Rust.
#[must_use]
pub fn repo_root_for_protocol_dir(dir: &Path) -> Option<PathBuf> {
    if !dir.ends_with(Path::new("protocol/themes")) {
        return None;
    }
    let root = dir.parent()?.parent()?;
    let resolved = if root.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        root.to_path_buf()
    };
    resolved.join("package.json").is_file().then_some(resolved)
}

/// Format an [`Oklch`] compactly for narrow Inspector slot rows.
#[must_use]
pub fn compact_oklch_label(c: Oklch) -> String {
    if c.a < 0.9995 {
        format!("L{:.2} C{:.2} H{:.0} A{:.2}", c.l, c.c, c.h, c.a)
    } else {
        format!("L{:.2} C{:.2} H{:.0}", c.l, c.c, c.h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_and_roles_steps_expose_8_roto_seats_each() {
        let mut state = ThemeDesignerState::default();
        assert_eq!(state.step, ThemeStudioStep::Palette);
        let p_seats = state.build_roto_seat_specs();
        assert_eq!(p_seats.len(), 8);
        assert_eq!(p_seats[0].name, "BASE H");
        assert_eq!(p_seats[7].name, "SWATCH");

        // Stepping swatch via knob 8 moves focus to C5
        assert!(state.apply_hardware_knob_norm(7, 1.0).is_some());
        assert_eq!(state.selected_swatch, 4);
        assert_eq!(state.build_roto_seat_specs()[4].name, "C5 L");

        // Step 2 ROTO seats expose 5 roles + contrast + depth + mode
        state.set_step(ThemeStudioStep::RolesAndTune);
        let r_seats = state.build_roto_seat_specs();
        assert_eq!(r_seats.len(), 8);
        assert_eq!(r_seats[0].name, "CANVAS");
        assert_eq!(r_seats[4].name, "TER");
        assert_eq!(r_seats[7].name, "MODE");
    }

    #[test]
    fn save_and_reload_protocol_kdl_is_lossless() {
        let mut state = ThemeDesignerState::default();
        state.set_theme_id("Amber Sunset".into());
        state.toggle_swatch_lock(0);
        state.shuffle_palette();

        let dir = std::env::temp_dir().join(format!("creo-kdl-studio-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let kdl_path = state.save_protocol_kdl_to_dir(&dir).expect("save kdl");
        assert_eq!(kdl_path.file_name().unwrap(), "amber-sunset.kdl");

        let raw = std::fs::read_to_string(&kdl_path).unwrap();
        let reparsed = ThemeProtocolSpec::parse_kdl(&raw).expect("parse saved kdl");
        assert_eq!(reparsed.id, "amber-sunset");
        assert_eq!(reparsed.palette, state.spec.palette);
        assert_eq!(reparsed.roles, state.spec.roles);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn repo_root_detection_matches_protocol_themes_dir() {
        let tmp = std::env::temp_dir().join(format!("creo-proto-detect-{}", std::process::id()));
        let proto_dir = tmp.join("protocol/themes");
        std::fs::create_dir_all(&proto_dir).unwrap();
        assert_eq!(repo_root_for_protocol_dir(&proto_dir), None);

        std::fs::write(tmp.join("package.json"), "{}").unwrap();
        assert_eq!(repo_root_for_protocol_dir(&proto_dir), Some(tmp.clone()));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn reload_mint_preserves_creo_display_name_and_rejects_bad_slugs() {
        let mut state = ThemeDesignerState::default();
        state.load_kdl_theme("mint").expect("load mint");
        assert_eq!(state.spec.name, "Creo");
        state.set_theme_id("mint".into());
        assert_eq!(state.spec.name, "Creo");

        assert!(state.load_kdl_theme("../evil").is_err());
        assert!(state.load_kdl_theme("nonexistent-theme").is_err());
    }
}
