//! ThemeDesigner state, ROTO 8-knob projection, and DTCG JSON pair exporter.
// Action: mem_1ChzRhBpp7JjVAnbgHgpBu

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use creo_ui::designer::{
    DerivedTheme, Oklch, SeedParamSpec, SlotOverrides, ThemeMode, ThemeSeed, ThemeSlot,
    ThemeSlotCategory, derive_theme, derive_theme_pair, sanitize_theme_id,
};
use lnx_gear::roto_palette::closest_index;

use crate::bank::{ROTO_SEAT_COUNT, RotoSeatHaptics, RotoSeatSpec};

/// Built-in family presets available as starting points in the `Theme` tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePresetFamily {
    Mint,
    Sora,
    Contrast,
    Oldschool,
}

impl ThemePresetFamily {
    pub const ALL: [Self; 4] = [Self::Mint, Self::Sora, Self::Contrast, Self::Oldschool];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mint => "Mint",
            Self::Sora => "Sora",
            Self::Contrast => "Paradox",
            Self::Oldschool => "Oldschool",
        }
    }

    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Mint => "mint",
            Self::Sora => "sora",
            Self::Contrast => "contrast",
            Self::Oldschool => "oldschool",
        }
    }

    #[must_use]
    pub const fn seed(self, mode: ThemeMode) -> ThemeSeed {
        match self {
            Self::Mint => ThemeSeed::mint(mode),
            Self::Sora => ThemeSeed::sora(mode),
            Self::Contrast => ThemeSeed::contrast(mode),
            Self::Oldschool => ThemeSeed::oldschool(mode),
        }
    }
}

/// Interactive state for the `Theme` parallel tab in `creo-inspector`.
#[derive(Debug, Clone)]
pub struct ThemeDesignerState {
    pub active: bool,
    pub theme_id: String,
    pub seed: ThemeSeed,
    pub dark_overrides: SlotOverrides,
    pub light_overrides: SlotOverrides,
    pub live_preview: bool,
    pub active_category: ThemeSlotCategory,
    pub selected_slot: Option<ThemeSlot>,
    pub export_dir: PathBuf,
    pub status_notice: Option<(bool, String)>,
}

impl Default for ThemeDesignerState {
    fn default() -> Self {
        Self {
            active: false,
            theme_id: "custom".to_string(),
            seed: ThemeSeed::mint(ThemeMode::Dark),
            dark_overrides: SlotOverrides::new(),
            light_overrides: SlotOverrides::new(),
            live_preview: true,
            active_category: ThemeSlotCategory::Brand,
            selected_slot: None,
            export_dir: resolve_default_export_dir(),
            status_notice: None,
        }
    }
}

impl ThemeDesignerState {
    #[must_use]
    pub fn current_overrides(&self) -> &SlotOverrides {
        match self.seed.mode {
            ThemeMode::Dark => &self.dark_overrides,
            ThemeMode::Light => &self.light_overrides,
        }
    }

    pub fn current_overrides_mut(&mut self) -> &mut SlotOverrides {
        match self.seed.mode {
            ThemeMode::Dark => &mut self.dark_overrides,
            ThemeMode::Light => &mut self.light_overrides,
        }
    }

    #[must_use]
    pub fn derive_current(&self) -> DerivedTheme {
        derive_theme(&self.seed, self.current_overrides())
    }

    #[must_use]
    pub fn derive_pair(&self) -> (DerivedTheme, DerivedTheme) {
        derive_theme_pair(&self.seed, &self.dark_overrides, &self.light_overrides)
    }

    #[must_use]
    pub fn current_theme_slug(&self) -> String {
        let base = sanitize_theme_id(&self.theme_id);
        let suffix = self.seed.mode.suffix();
        if base.ends_with("-dark") || base.ends_with("-light") {
            base
        } else {
            format!("{base}-{suffix}")
        }
    }

    #[must_use]
    pub fn family_base_slug(&self) -> String {
        let base = sanitize_theme_id(&self.theme_id);
        base.strip_suffix("-dark")
            .or_else(|| base.strip_suffix("-light"))
            .filter(|s| !s.is_empty())
            .unwrap_or(&base)
            .to_string()
    }

    pub fn apply_preset(&mut self, family: ThemePresetFamily) {
        self.seed = family.seed(self.seed.mode);
        self.current_overrides_mut().clear_all();
        self.status_notice = Some((
            true,
            format!("{} ({}) プリセットを読み込みました", family.label(), self.seed.mode.label()),
        ));
    }

    pub fn toggle_mode(&mut self) {
        self.seed.mode = self.seed.mode.toggle();
    }

    /// Normalize Seed parameter `index` (`0..8`) into `0.0..=1.0` for ROTO / Slider.
    #[must_use]
    pub fn seed_param_norm(&self, index: usize) -> f64 {
        let Some(spec) = ThemeSeed::PARAMS.get(index) else {
            return 0.0;
        };
        let span = spec.max - spec.min;
        if span <= 0.0 {
            return 0.0;
        }
        ((self.seed.param(index) - spec.min) / span).clamp(0.0, 1.0)
    }

    /// Apply a normalized `0.0..=1.0` knob value to Seed parameter `index` (`0..8`).
    pub fn set_seed_param_norm(&mut self, index: usize, norm: f64) -> bool {
        let Some(spec) = ThemeSeed::PARAMS.get(index) else {
            return false;
        };
        if !norm.is_finite() {
            return false;
        }
        let raw = spec.min + norm.clamp(0.0, 1.0) * (spec.max - spec.min);
        let stepped = if spec.step > 0.0 {
            ((raw - spec.min) / spec.step).round() * spec.step + spec.min
        } else {
            raw
        };
        let prev = self.seed.param(index);
        self.seed.set_param(index, stepped);
        (self.seed.param(index) - prev).abs() > 1e-6
    }

    /// Apply an explicit value to Seed parameter `index` (`0..8`).
    pub fn set_seed_param_value(&mut self, index: usize, value: f64) {
        self.seed.set_param(index, value);
    }

    /// Update a single channel (`0=L`, `1=C`, `2=H`, `3=A`) of an overridden slot.
    pub fn set_slot_channel(&mut self, slot: ThemeSlot, channel: u8, value: f64) {
        if !value.is_finite() {
            return;
        }
        let mut cur = self.derive_current().slot(slot);
        match channel {
            0 => cur.l = value.clamp(0.0, 1.0),
            1 => cur.c = value.clamp(0.0, 0.35),
            2 => cur.h = value.rem_euclid(360.0),
            3 => cur.a = value.clamp(0.0, 1.0),
            _ => return,
        }
        self.current_overrides_mut().set(slot, cur);
    }

    /// Build the 8-knob ROTO-Control Bank 1 projection for ThemeDesigner.
    #[must_use]
    pub fn build_roto_seat_specs(&self) -> Vec<RotoSeatSpec> {
        let derived = self.derive_current();
        let pri = derived.creo_theme.brand_primary;
        let sec = derived.creo_theme.brand_secondary;
        let neu = derived.creo_theme.text_secondary;
        let pri_idx = closest_index(pri.r, pri.g, pri.b);
        let sec_idx = closest_index(sec.r, sec.g, sec.b);
        let neu_idx = closest_index(neu.r, neu.g, neu.b);
        let amber_idx = closest_index(245, 176, 65);

        ThemeSeed::PARAMS
            .iter()
            .enumerate()
            .map(|(idx, spec)| {
                let color = match idx {
                    0 | 1 => pri_idx,
                    2 | 3 => sec_idx,
                    4 | 5 => neu_idx,
                    _ => amber_idx,
                };
                let haptics = if idx == 6 || idx == 7 {
                    RotoSeatHaptics::CentreIndent
                } else {
                    RotoSeatHaptics::Smooth
                };
                RotoSeatSpec {
                    seat: idx as u8,
                    name: spec.short.to_string(),
                    color,
                    haptics,
                }
            })
            .collect()
    }

    /// Build ROTO motor target norms for the 8 Seed knobs.
    #[must_use]
    pub fn build_roto_target_norms(&self) -> [Option<f64>; ROTO_SEAT_COUNT] {
        let mut out = [None; ROTO_SEAT_COUNT];
        for idx in 0..ThemeSeed::PARAM_COUNT {
            out[idx] = Some(self.seed_param_norm(idx));
        }
        out
    }

    /// All 44 `--color-*` CSS custom properties for `SurfaceInbound::ThemeVars`.
    #[must_use]
    pub fn active_theme_vars(&self) -> BTreeMap<String, String> {
        self.derive_current()
            .css_vars()
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect()
    }

    /// Format a human-readable Seed parameter readout.
    #[must_use]
    pub fn format_seed_value(spec: SeedParamSpec, value: f64) -> String {
        if spec.unit == "°" {
            format!("{}°", value.round() as i64)
        } else if spec.unit == "x" {
            format!("{value:.2}x")
        } else {
            format!("{value:.3}")
        }
    }

    /// Export `{base}-dark.json` and `{base}-light.json` into `dir`.
    pub fn export_dtcg_pair_to_dir(&self, dir: &Path) -> Result<(PathBuf, PathBuf), String> {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("書き出し先ディレクトリの作成に失敗しました: {e}"))?;
        let base = self.family_base_slug();
        let (dark, light) = self.derive_pair();
        let dark_id = format!("{base}-dark");
        let light_id = format!("{base}-light");
        let dark_path = dir.join(format!("{dark_id}.json"));
        let light_path = dir.join(format!("{light_id}.json"));

        std::fs::write(&dark_path, dark.to_dtcg_json(&dark_id))
            .map_err(|e| format!("{} の書き込みに失敗しました: {e}", dark_path.display()))?;
        std::fs::write(&light_path, light.to_dtcg_json(&light_id))
            .map_err(|e| format!("{} の書き込みに失敗しました: {e}", light_path.display()))?;
        Ok((dark_path, light_path))
    }
}

fn resolve_default_export_dir() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir() {
        for anc in cwd.ancestors() {
            let candidate = anc.join("tokens/color/themes");
            if candidate.is_dir() {
                return candidate;
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let repo_themes = PathBuf::from(&home).join("repos/creo-ui/tokens/color/themes");
        if repo_themes.is_dir() {
            return repo_themes;
        }
        return PathBuf::from(home).join("Desktop/creo-themes");
    }
    PathBuf::from("creo-themes")
}

/// Resolve the `creo-ui` repository root when `dir` is `<repo>/tokens/color/themes`
/// and `<repo>/package.json` exists, so `bun run build` can be triggered automatically after export.
#[must_use]
pub fn repo_root_for_export_dir(dir: &Path) -> Option<PathBuf> {
    if !dir.ends_with(Path::new("tokens/color/themes")) {
        return None;
    }
    let root = dir.parent()?.parent()?.parent()?;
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
    fn roto_seat_specs_cover_all_8_seed_knobs_with_centre_indent_on_factors() {
        let state = ThemeDesignerState::default();
        let seats = state.build_roto_seat_specs();
        assert_eq!(seats.len(), 8);
        assert_eq!(seats[0].name, "PRI H");
        assert_eq!(seats[7].name, "DEPTH");
        assert!(matches!(seats[6].haptics, RotoSeatHaptics::CentreIndent));
        assert!(matches!(seats[7].haptics, RotoSeatHaptics::CentreIndent));

        let targets = state.build_roto_target_norms();
        for i in 0..8 {
            let norm = targets[i].expect("seed target");
            assert!((0.0..=1.0).contains(&norm), "seat {i} norm={norm}");
        }
        assert!(targets[8].is_none());
    }

    #[test]
    fn knob_norm_roundtrip_updates_seed_and_theme_vars() {
        let mut state = ThemeDesignerState::default();
        assert!(state.set_seed_param_norm(0, 0.25)); // 90 deg
        assert!((state.seed.primary_hue - 90.0).abs() < 1e-6);

        let vars = state.active_theme_vars();
        assert_eq!(vars.len(), 44);
        assert!(
            vars.get("--color-brand-primary")
                .is_some_and(|v| v.contains(" 90)"))
        );
    }

    #[test]
    fn export_dtcg_pair_writes_valid_json_files() {
        let mut state = ThemeDesignerState::default();
        state.theme_id = "Amber Glow".to_string();
        let dir = std::env::temp_dir().join(format!(
            "creo-theme-designer-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let (dark_p, light_p) = state.export_dtcg_pair_to_dir(&dir).expect("export pair");
        assert_eq!(dark_p.file_name().unwrap(), "amber-glow-dark.json");
        assert_eq!(light_p.file_name().unwrap(), "amber-glow-light.json");

        let dark_raw = std::fs::read_to_string(&dark_p).unwrap();
        let light_raw = std::fs::read_to_string(&light_p).unwrap();
        let dark_val: serde_json::Value = serde_json::from_str(&dark_raw).expect("valid dark json");
        let light_val: serde_json::Value = serde_json::from_str(&light_raw).expect("valid light json");
        assert!(dark_val["color"]["themes"]["amber-glow-dark"]["brand"]["primary"]["$value"].is_string());
        assert!(light_val["color"]["themes"]["amber-glow-light"]["surface"]["bg-base"]["$value"].is_string());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn repo_root_detection_matches_only_creo_ui_tokens_dir() {
        let tmp = std::env::temp_dir().join(format!("creo-repo-detect-{}", std::process::id()));
        let themes_dir = tmp.join("tokens/color/themes");
        std::fs::create_dir_all(&themes_dir).unwrap();
        assert_eq!(repo_root_for_export_dir(&themes_dir), None);

        std::fs::write(tmp.join("package.json"), "{}").unwrap();
        assert_eq!(repo_root_for_export_dir(&themes_dir), Some(tmp.clone()));
        assert_eq!(repo_root_for_export_dir(&tmp.join("other/dir")), None);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
