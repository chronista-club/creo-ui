//! Multi-pane layout model (`PaneLayout` / `PaneStructure` / `PaneColumn`) and GPUI components
//! (`CreoPane`, `CreoPaneContainer`, `PaneSplitter`) derived from `@creo-ui/layout`.
//!
//! ## Topology & Attention Model
//! - [`PaneStructure`] encodes 2D tiled topology (`"s1 | s2"` for horizontal columns, `"s1 | s2/s3"`
//!   for vertical stacks inside a column) without hardcoding pixel sizes.
//! - [`PaneLayout`] pairs `structure` with `attention: BTreeMap<String, f32>` weights (`0.0` hides
//!   a pane while keeping its topology slot; positive weights determine proportional column widths
//!   via column-max aggregation and within-column row heights via column-sum normalization).
//! - Both [`PaneStructure`] and [`PaneLayout`] derive `serde::{Serialize, Deserialize}` for
//!   per-lane / per-workspace persistence.
//!
//! ## Visual Hierarchy ("図と地")
//! - In single-pane mode (`multi_pane(false)`), [`CreoPane`] recedes into quiet Ground (`地`) with
//!   zero redundant outer frame.
//! - In multi-pane mode (`multi_pane(true)`), unfocused panes carry a subtle hairline border while
//!   the focused pane surfaces cleanly via `brand_primary` border + 2px top accent indicator.
// Action: mem_1Chxyw3DVYC56SoWZCy1Uw

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

use creo_ui::tokens;
use gpui::{
    AnyElement, App, CursorStyle, ElementId, InteractiveElement, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
};
use serde::{Deserialize, Serialize};

use crate::theme::{CreoAppThemeExt, apply_creo_ui_font, logical_px, to_rgba};

/// Default minimum column width (`240.0px`) enforced on [`CreoPaneContainer`].
pub const CREO_PANE_DEFAULT_MIN_COLUMN_WIDTH_PX: f32 = 240.0;

/// Default minimum row height (`140.0px`) enforced on vertically stacked panes in [`CreoPaneContainer`].
pub const CREO_PANE_DEFAULT_MIN_ROW_HEIGHT_PX: f32 = 140.0;

/// Default interactive hit thickness (`6.0px`) for column/row splitters in [`CreoPaneContainer`].
pub const CREO_PANE_DEFAULT_SPLITTER_THICKNESS_PX: f32 = 6.0;

/// Minimum normalized fraction floor used by [`PaneLayout::adjust_column_pair`] and [`PaneLayout::adjust_row_pair`].
const MIN_SPLIT_FRACTION_FLOOR: f64 = 0.05;

#[inline]
fn clamp_positive_f32(value: f64) -> f32 {
    if !value.is_finite() || value <= 0.0 {
        f32::MIN_POSITIVE
    } else {
        (value as f32).clamp(f32::MIN_POSITIVE, f32::MAX)
    }
}

#[inline]
fn clamp_pair_next(current: f64, pair_sum: f64, delta: f64, min_fraction: f64) -> (f64, f64) {
    let max_floor = pair_sum * 0.5;
    let min_floor = MIN_SPLIT_FRACTION_FLOOR.min(max_floor);
    let floor = if min_fraction.is_finite() {
        min_fraction.clamp(min_floor, max_floor)
    } else {
        min_floor
    };
    let upper = (pair_sum - floor).max(floor);
    let next_first = (current + delta).clamp(floor, upper);
    let next_second = (pair_sum - next_first).max(floor);
    (next_first, next_second)
}

/// Error returned by [`PaneStructure::parse`] and [`PaneLayout::from_notation_equal`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaneNotationError {
    /// Two `|` delimiters had no pane IDs between them (e.g. `"s1 | | s2"`).
    EmptyColumn,
    /// Two `/` delimiters had no pane ID between them (e.g. `"s1//s2"`).
    EmptyPane,
    /// A pane ID was empty or contained whitespace or reserved delimiter characters (`|`, `/`, `~`).
    InvalidId(String),
    /// A pane ID appeared more than once in the notation.
    DuplicateId(String),
}

impl fmt::Display for PaneNotationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyColumn => write!(f, "layout notation: empty column between `|` delimiters"),
            Self::EmptyPane => write!(f, "layout notation: empty pane between `/` delimiters"),
            Self::InvalidId(id) => {
                write!(
                    f,
                    "layout notation: invalid pane id {id:?} (whitespace and `|`, `/`, `~` are forbidden)"
                )
            }
            Self::DuplicateId(id) => write!(f, "layout notation: duplicate pane id {id:?}"),
        }
    }
}

impl std::error::Error for PaneNotationError {}

#[inline]
fn is_valid_pane_id(id: &str) -> bool {
    !id.is_empty()
        && !id
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '|' | '/' | '~'))
}

/// Vertical stack of pane IDs within a single column (topology only).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PaneColumn {
    pub panes: Vec<String>,
}

impl PaneColumn {
    #[must_use]
    pub fn single(id: impl Into<String>) -> Self {
        Self {
            panes: vec![id.into()],
        }
    }
}

/// Horizontal sequence of [`PaneColumn`]s representing 2D tiled pane topology.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PaneStructure {
    pub columns: Vec<PaneColumn>,
}

impl PaneStructure {
    /// Parses `"s1 | s2"` or `"s1 | s2/s3"` topology notation into a [`PaneStructure`].
    ///
    /// Whitespace-only input parses as an empty structure.
    pub fn parse(notation: &str) -> Result<Self, PaneNotationError> {
        let trimmed = notation.trim();
        if trimmed.is_empty() {
            return Ok(Self {
                columns: Vec::new(),
            });
        }

        let mut columns = Vec::new();
        let mut seen = HashSet::new();

        for raw_col in trimmed.split('|') {
            let col_str = raw_col.trim();
            if col_str.is_empty() {
                return Err(PaneNotationError::EmptyColumn);
            }
            let mut panes = Vec::new();
            for raw_pane in col_str.split('/') {
                let id = raw_pane.trim();
                if id.is_empty() {
                    return Err(PaneNotationError::EmptyPane);
                }
                if !is_valid_pane_id(id) {
                    return Err(PaneNotationError::InvalidId(id.to_owned()));
                }
                if !seen.insert(id.to_owned()) {
                    return Err(PaneNotationError::DuplicateId(id.to_owned()));
                }
                panes.push(id.to_owned());
            }
            columns.push(PaneColumn { panes });
        }

        Ok(Self { columns })
    }

    /// Formats this structure into canonical notation (`"s1 | s2/s3"`).
    ///
    /// Empty columns are skipped so round-tripping through [`Self::parse`] stays valid.
    #[must_use]
    pub fn to_notation(&self) -> String {
        self.columns
            .iter()
            .filter(|col| !col.panes.is_empty())
            .map(|col| col.panes.join("/"))
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// Returns all pane IDs in column-major, top-to-bottom order.
    #[must_use]
    pub fn member_ids(&self) -> Vec<&str> {
        self.columns
            .iter()
            .flat_map(|col| col.panes.iter().map(String::as_str))
            .collect()
    }

    /// Returns `true` if `id` is a member of any column.
    #[must_use]
    pub fn contains(&self, id: &str) -> bool {
        self.columns
            .iter()
            .any(|col| col.panes.iter().any(|p| p == id))
    }

    /// Appends `id` as a new trailing column. Returns `false` if `id` is invalid or already present.
    pub fn append_column(&mut self, id: impl Into<String>) -> bool {
        let id = id.into();
        if !is_valid_pane_id(&id) || self.contains(&id) {
            return false;
        }
        self.columns.push(PaneColumn::single(id));
        true
    }

    /// Inserts `id` at the bottom of `col_index` (or appends a new column if out of bounds).
    /// Returns `false` if `id` is invalid or already present.
    pub fn insert_into_column(&mut self, col_index: usize, id: impl Into<String>) -> bool {
        let id = id.into();
        if !is_valid_pane_id(&id) || self.contains(&id) {
            return false;
        }
        if let Some(col) = self.columns.get_mut(col_index) {
            col.panes.push(id);
        } else {
            self.columns.push(PaneColumn::single(id));
        }
        true
    }

    /// Removes `id` from its column and prunes any column that becomes empty.
    pub fn remove_pane(&mut self, id: &str) -> bool {
        let mut removed = false;
        for col in &mut self.columns {
            let prev_len = col.panes.len();
            col.panes.retain(|p| p != id);
            if col.panes.len() != prev_len {
                removed = true;
            }
        }
        if removed {
            self.columns.retain(|col| !col.panes.is_empty());
        }
        removed
    }
}

/// Resolved visible pane entry inside a [`ResolvedPaneColumn`].
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPaneRow {
    pub id: String,
    /// Normalized height share in `(0.0, 1.0]` within its column (rows in a column sum to `1.0`).
    pub height_fraction: f32,
}

/// Resolved visible column with normalized width fraction and visible vertical pane stack.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPaneColumn {
    /// Column index in [`PaneStructure::columns`].
    pub column_index: usize,
    /// Normalized width share in `(0.0, 1.0]` across all visible columns (columns sum to `1.0`).
    pub width_fraction: f32,
    /// Visible panes stacked top-to-bottom in this column.
    pub panes: Vec<ResolvedPaneRow>,
}

/// Serializable multi-pane layout combining 2D topology ([`PaneStructure`]) and continuous
/// `attention` weights (`pane_id -> weight >= 0.0`, where `0.0` hides the pane).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PaneLayout {
    pub structure: PaneStructure,
    pub attention: BTreeMap<String, f32>,
}

impl PaneLayout {
    /// Creates a layout containing a single visible pane with attention weight `1.0`.
    #[must_use]
    pub fn from_single(id: impl Into<String>) -> Self {
        let id = id.into();
        let mut attention = BTreeMap::new();
        let mut structure = PaneStructure::default();
        if structure.append_column(id.clone()) {
            attention.insert(id, 1.0);
        }
        Self {
            structure,
            attention,
        }
    }

    /// Parses topology notation (e.g. `"s1 | s2/s3"`) and assigns equal `1.0` attention to every pane.
    pub fn from_notation_equal(notation: &str) -> Result<Self, PaneNotationError> {
        let structure = PaneStructure::parse(notation)?;
        let attention = structure
            .member_ids()
            .into_iter()
            .map(|id| (id.to_owned(), 1.0_f32))
            .collect();
        Ok(Self {
            structure,
            attention,
        })
    }

    #[inline]
    fn eff(&self, id: &str) -> f64 {
        match self.attention.get(id).copied() {
            Some(v) if v.is_finite() && v > 0.0 => f64::from(v),
            _ => 0.0,
        }
    }

    fn mean_visible_weight(&self, exclude_id: &str) -> f32 {
        let mut sum = 0.0_f64;
        let mut count = 0_usize;
        for id in self.structure.member_ids() {
            if id == exclude_id {
                continue;
            }
            let w = self.eff(id);
            if w > 0.0 {
                sum += w;
                count += 1;
            }
        }
        if count > 0 {
            clamp_positive_f32(sum / count as f64)
        } else {
            1.0
        }
    }

    /// Returns `true` if `id` is in `structure` and has a finite positive attention weight.
    #[must_use]
    pub fn is_visible(&self, id: &str) -> bool {
        self.structure.contains(id) && self.eff(id) > 0.0
    }

    /// Returns visible pane IDs in structure order (column-major, top-to-bottom).
    #[must_use]
    pub fn visible_ids(&self) -> Vec<&str> {
        self.structure
            .member_ids()
            .into_iter()
            .filter(|id| self.eff(id) > 0.0)
            .collect()
    }

    /// Returns the number of currently visible panes.
    #[must_use]
    pub fn visible_count(&self) -> usize {
        self.structure
            .member_ids()
            .into_iter()
            .filter(|id| self.eff(id) > 0.0)
            .count()
    }

    /// Admits `id` into the tiled structure as a new trailing column (if not already present)
    /// and ensures it is visible with the mean attention weight of currently visible panes.
    pub fn admit(&mut self, id: impl Into<String>) {
        let id = id.into();
        if !is_valid_pane_id(&id) {
            return;
        }
        if !self.structure.contains(&id) {
            self.structure.append_column(id.clone());
        }
        if self.eff(&id) <= 0.0 {
            let weight = self.mean_visible_weight(&id);
            self.attention.insert(id, weight);
        }
    }

    /// Admits `id` into `col_index` (vertical split inside an existing column) and ensures it is visible.
    pub fn admit_into_column(&mut self, col_index: usize, id: impl Into<String>) {
        let id = id.into();
        if !is_valid_pane_id(&id) {
            return;
        }
        if !self.structure.contains(&id) {
            self.structure.insert_into_column(col_index, id.clone());
        }
        if self.eff(&id) <= 0.0 {
            let weight = self.mean_visible_weight(&id);
            self.attention.insert(id, weight);
        }
    }

    /// Makes `id` the sole visible pane while retaining all other panes in `structure` at weight `0.0`.
    /// If `id` is not yet in `structure`, it is appended first.
    pub fn solo(&mut self, id: impl Into<String>) {
        let id = id.into();
        if !is_valid_pane_id(&id) {
            return;
        }
        if !self.structure.contains(&id) {
            self.structure.append_column(id.clone());
        }
        let keep_weight = {
            let prev = self.eff(&id);
            if prev > 0.0 {
                clamp_positive_f32(prev)
            } else {
                1.0
            }
        };
        for weight in self.attention.values_mut() {
            *weight = 0.0;
        }
        for member in self.structure.member_ids() {
            self.attention.entry(member.to_owned()).or_insert(0.0);
        }
        self.attention.insert(id, keep_weight);
    }

    /// Toggles visibility of `id` and returns its resulting visibility (`true` = visible).
    ///
    /// - Never hides the last remaining visible pane (returns `true` unchanged).
    /// - If `id` is not yet in `structure`, admits it as a new trailing column and returns `true`.
    pub fn toggle_visible(&mut self, id: impl Into<String>) -> bool {
        let id = id.into();
        if !is_valid_pane_id(&id) {
            return false;
        }
        if self.is_visible(&id) {
            if self.visible_count() <= 1 {
                return true;
            }
            self.attention.insert(id, 0.0);
            false
        } else {
            self.admit(id);
            true
        }
    }

    /// Removes `id` from both `structure` and `attention`.
    ///
    /// If removing `id` hides the last visible pane while other panes remain in `structure`,
    /// the first remaining pane is promoted to `1.0` so the layout never goes blank.
    pub fn remove_pane(&mut self, id: &str) -> bool {
        let removed_struct = self.structure.remove_pane(id);
        let removed_att = self.attention.remove(id).is_some();
        if (removed_struct || removed_att)
            && self.visible_count() == 0
            && let Some(first) = self.structure.member_ids().first().map(|s| (*s).to_owned())
        {
            self.attention.insert(first, 1.0);
        }
        removed_struct || removed_att
    }

    /// Resets every currently visible pane's attention weight to `1.0` (hidden panes stay `0.0`).
    pub fn equalize(&mut self) {
        let visible: Vec<String> = self
            .visible_ids()
            .into_iter()
            .map(ToOwned::to_owned)
            .collect();
        for id in visible {
            self.attention.insert(id, 1.0);
        }
    }

    /// Adjusts the relative width share between two visible columns (`left_col` and `right_col`,
    /// indexed into [`PaneStructure::columns`]) by `delta_fraction` (positive widens `left_col`
    /// and narrows `right_col`).
    ///
    /// Preserves untouched sibling column widths and internal vertical row ratios within both columns.
    pub fn adjust_column_pair(
        &mut self,
        left_col: usize,
        right_col: usize,
        delta_fraction: f32,
        min_fraction: f32,
    ) -> bool {
        if left_col == right_col || !delta_fraction.is_finite() {
            return false;
        }
        let col_effs: Vec<f64> = self
            .structure
            .columns
            .iter()
            .map(|col| col.panes.iter().fold(0.0_f64, |m, p| m.max(self.eff(p))))
            .collect();

        let (Some(&eff_left), Some(&eff_right)) = (col_effs.get(left_col), col_effs.get(right_col))
        else {
            return false;
        };
        if eff_left <= 0.0 || eff_right <= 0.0 {
            return false;
        }
        let total_eff: f64 = col_effs.iter().copied().filter(|w| *w > 0.0).sum();
        if !total_eff.is_finite() || total_eff <= 0.0 {
            return false;
        }

        let frac_left = eff_left / total_eff;
        let frac_right = eff_right / total_eff;
        let pair_sum = frac_left + frac_right;
        let (next_left, next_right) = clamp_pair_next(
            frac_left,
            pair_sum,
            f64::from(delta_fraction),
            f64::from(min_fraction),
        );

        let scale_left = (next_left * total_eff) / eff_left;
        let scale_right = (next_right * total_eff) / eff_right;

        let left_panes: Vec<String> = self.structure.columns[left_col].panes.clone();
        let right_panes: Vec<String> = self.structure.columns[right_col].panes.clone();

        for p in left_panes {
            let w = self.eff(&p);
            if w > 0.0 {
                self.attention.insert(p, clamp_positive_f32(w * scale_left));
            }
        }
        for p in right_panes {
            let w = self.eff(&p);
            if w > 0.0 {
                self.attention
                    .insert(p, clamp_positive_f32(w * scale_right));
            }
        }
        true
    }

    /// Adjusts the relative vertical height share between two visible panes (`top_pane_id` and
    /// `bottom_pane_id`) inside `col_index` by `delta_fraction` (positive grows `top_pane_id` and
    /// shrinks `bottom_pane_id`).
    ///
    /// Rescales the column's positive weights so its max weight stays invariant, ensuring row
    /// dragging never shifts horizontal column widths.
    pub fn adjust_row_pair(
        &mut self,
        col_index: usize,
        top_pane_id: &str,
        bottom_pane_id: &str,
        delta_fraction: f32,
        min_fraction: f32,
    ) -> bool {
        if top_pane_id == bottom_pane_id || !delta_fraction.is_finite() {
            return false;
        }
        let Some(col) = self.structure.columns.get(col_index) else {
            return false;
        };
        if !col.panes.iter().any(|p| p == top_pane_id)
            || !col.panes.iter().any(|p| p == bottom_pane_id)
        {
            return false;
        }
        let eff_top = self.eff(top_pane_id);
        let eff_bottom = self.eff(bottom_pane_id);
        if eff_top <= 0.0 || eff_bottom <= 0.0 {
            return false;
        }

        let mut updated: Vec<(String, f64)> = col
            .panes
            .iter()
            .filter_map(|p| {
                let w = self.eff(p);
                (w > 0.0).then(|| (p.clone(), w))
            })
            .collect();
        let prev_col_max = updated.iter().fold(0.0_f64, |m, (_, w)| m.max(*w));
        let col_sum: f64 = updated.iter().map(|(_, w)| *w).sum();
        if !col_sum.is_finite() || col_sum <= 0.0 || prev_col_max <= 0.0 {
            return false;
        }

        let frac_top = eff_top / col_sum;
        let frac_bottom = eff_bottom / col_sum;
        let pair_sum = frac_top + frac_bottom;
        let (next_top, next_bottom) = clamp_pair_next(
            frac_top,
            pair_sum,
            f64::from(delta_fraction),
            f64::from(min_fraction),
        );

        for (id, w) in &mut updated {
            if id == top_pane_id {
                *w = next_top * col_sum;
            } else if id == bottom_pane_id {
                *w = next_bottom * col_sum;
            }
        }

        // Keep column max weight invariant in f64 before clamping back to f32 so sibling column
        // widths do not shift and large weights never overflow mid-calculation.
        let new_col_max = updated.iter().fold(0.0_f64, |m, (_, w)| m.max(*w));
        let preserve_scale = if new_col_max > 0.0 {
            prev_col_max / new_col_max
        } else {
            1.0
        };
        for (id, w) in updated {
            self.attention
                .insert(id, clamp_positive_f32(w * preserve_scale));
        }
        true
    }

    /// Resolves visible columns and their vertical pane stacks into normalized `(0.0, 1.0]` fractions.
    ///
    /// Matches `@creo-ui/layout`'s column-max aggregation for column widths and column-sum
    /// normalization for row heights. Hidden panes (`attention <= 0`) and empty/hidden columns are omitted.
    #[must_use]
    pub fn resolve_columns(&self) -> Vec<ResolvedPaneColumn> {
        struct RawCol {
            col_index: usize,
            col_max: f64,
            visible_panes: Vec<(String, f64)>,
        }
        let mut raw_cols: Vec<RawCol> = Vec::new();
        let mut total_col_eff = 0.0_f64;

        for (col_index, col) in self.structure.columns.iter().enumerate() {
            let mut visible_panes = Vec::new();
            let mut col_max = 0.0_f64;
            for pane_id in &col.panes {
                let w = self.eff(pane_id);
                if w > 0.0 {
                    col_max = col_max.max(w);
                    visible_panes.push((pane_id.clone(), w));
                }
            }
            if col_max > 0.0 && !visible_panes.is_empty() {
                total_col_eff += col_max;
                raw_cols.push(RawCol {
                    col_index,
                    col_max,
                    visible_panes,
                });
            }
        }

        if !total_col_eff.is_finite() || total_col_eff <= 0.0 {
            return Vec::new();
        }

        raw_cols
            .into_iter()
            .map(|raw| {
                let col_sum: f64 = raw.visible_panes.iter().map(|(_, w)| *w).sum();
                let panes = raw
                    .visible_panes
                    .into_iter()
                    .map(|(id, w)| ResolvedPaneRow {
                        id,
                        height_fraction: if col_sum > 0.0 {
                            (w / col_sum) as f32
                        } else {
                            0.0
                        },
                    })
                    .collect();
                ResolvedPaneColumn {
                    column_index: raw.col_index,
                    width_fraction: (raw.col_max / total_col_eff) as f32,
                    panes,
                }
            })
            .collect()
    }
}

/// Identifies a column or row divider inside [`CreoPaneContainer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaneSplitter {
    /// Vertical divider between two adjacent visible columns (`PaneStructure::columns` indices).
    Column { left_col: usize, right_col: usize },
    /// Horizontal divider between two adjacent visible rows inside `col_index`.
    Row {
        col_index: usize,
        top_pane: String,
        bottom_pane: String,
    },
}

type PaneFocusHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;
type SplitterMouseDownHandler =
    Rc<dyn Fn(&PaneSplitter, &MouseDownEvent, &mut Window, &mut App) + 'static>;
type SplitterDoubleClickHandler = Rc<dyn Fn(&PaneSplitter, &mut Window, &mut App) + 'static>;

/// Independent pane container rendered inside [`CreoPaneContainer`] (or standalone).
#[derive(IntoElement)]
pub struct CreoPane {
    id: ElementId,
    header: Option<AnyElement>,
    body: AnyElement,
    focused: bool,
    multi_pane: bool,
    on_focus: Option<PaneFocusHandler>,
}

impl CreoPane {
    /// Creates a new [`CreoPane`] wrapping `body`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, body: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            header: None,
            body: body.into_any_element(),
            focused: false,
            multi_pane: false,
            on_focus: None,
        }
    }

    /// Attaches an optional top header strip (e.g. pane title / status / close action).
    #[must_use]
    pub fn header(mut self, element: impl IntoElement) -> Self {
        self.header = Some(element.into_any_element());
        self
    }

    /// Conditionally attaches a top header strip when `Some`.
    #[must_use]
    pub fn header_opt(mut self, element: Option<impl IntoElement>) -> Self {
        self.header = element.map(IntoElement::into_any_element);
        self
    }

    /// Marks whether this pane currently holds active focus.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Signals whether multiple panes are visible simultaneously (enables subtle frame + focus cue).
    #[must_use]
    pub fn multi_pane(mut self, multi_pane: bool) -> Self {
        self.multi_pane = multi_pane;
        self
    }

    /// Registers a mouse-down callback invoked when the user interacts with this pane.
    #[must_use]
    pub fn on_focus(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_focus = Some(Box::new(handler));
        self
    }
}

const PANE_BORDER_PX: f32 = 1.0;
const PANE_FOCUS_BAR_HEIGHT_PX: f32 = 2.0;

/// Horizontal inset inside [`CreoPane`]'s `1px` border so the `2px` rounded focus bar pill sits
/// strictly inside the concentric inner corner arc (`0.0px` corner protrusion under GPUI's rectangular `overflow_hidden`).
#[must_use]
const fn pane_focus_bar_inset_px(outer_radius_px: f32) -> f32 {
    let inset = outer_radius_px - PANE_BORDER_PX - (PANE_FOCUS_BAR_HEIGHT_PX * 0.5);
    if inset > 0.0 { inset } else { 0.0 }
}

impl RenderOnce for CreoPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let mut root = apply_creo_ui_font(
            div()
                .id(self.id)
                .size_full()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .overflow_hidden()
                .bg(to_rgba(theme.surface_bg_base)),
            window,
            cx,
        );

        if self.multi_pane {
            let border_color = if self.focused {
                to_rgba(theme.brand_primary).alpha(0.65)
            } else {
                to_rgba(theme.surface_border_subtle)
            };
            root = root
                .rounded(logical_px(tokens::RADIUS_S))
                .border_1()
                .border_color(border_color);

            if self.focused {
                let inset_px = pane_focus_bar_inset_px(tokens::RADIUS_S);
                root = root.child(
                    div()
                        .w_full()
                        .px(logical_px(inset_px))
                        .flex_shrink_0()
                        .child(
                            div()
                                .w_full()
                                .h(logical_px(PANE_FOCUS_BAR_HEIGHT_PX))
                                .rounded(logical_px(tokens::RADIUS_FULL))
                                .bg(to_rgba(theme.brand_primary)),
                        ),
                );
            }
        }

        if let Some(on_focus) = self.on_focus {
            root = root.on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                on_focus(ev, window, cx);
            });
        }

        if let Some(header) = self.header {
            root = root.child(div().w_full().flex_shrink_0().child(header));
        }

        root.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .child(self.body),
        )
    }
}

/// Multi-pane layout container arranging [`CreoPane`]s in columns and rows according to a [`PaneLayout`].
#[derive(IntoElement)]
pub struct CreoPaneContainer {
    id: ElementId,
    resolved_columns: Vec<ResolvedPaneColumn>,
    panes: HashMap<String, AnyElement>,
    min_column_width_px: f32,
    min_row_height_px: f32,
    splitter_thickness_px: f32,
    on_splitter_mouse_down: Option<SplitterMouseDownHandler>,
    on_splitter_double_click: Option<SplitterDoubleClickHandler>,
}

impl CreoPaneContainer {
    /// Creates a container driven by `layout.resolve_columns()`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, layout: &PaneLayout) -> Self {
        Self {
            id: id.into(),
            resolved_columns: layout.resolve_columns(),
            panes: HashMap::new(),
            min_column_width_px: CREO_PANE_DEFAULT_MIN_COLUMN_WIDTH_PX,
            min_row_height_px: CREO_PANE_DEFAULT_MIN_ROW_HEIGHT_PX,
            splitter_thickness_px: CREO_PANE_DEFAULT_SPLITTER_THICKNESS_PX,
            on_splitter_mouse_down: None,
            on_splitter_double_click: None,
        }
    }

    /// Registers an element (typically a [`CreoPane`]) for `pane_id`.
    #[must_use]
    pub fn pane(mut self, pane_id: impl Into<String>, element: impl IntoElement) -> Self {
        self.panes
            .insert(pane_id.into(), element.into_any_element());
        self
    }

    /// Registers multiple `(pane_id, element)` pairs at once.
    #[must_use]
    pub fn panes(mut self, items: impl IntoIterator<Item = (String, AnyElement)>) -> Self {
        self.panes.extend(items);
        self
    }

    /// Sets the minimum column width in logical pixels (defaults to `240.0px`).
    #[must_use]
    pub fn min_column_width(mut self, width_px: f32) -> Self {
        if width_px.is_finite() && width_px >= 0.0 {
            self.min_column_width_px = width_px;
        }
        self
    }

    /// Sets the minimum row height in logical pixels for stacked panes (defaults to `140.0px`).
    #[must_use]
    pub fn min_row_height(mut self, height_px: f32) -> Self {
        if height_px.is_finite() && height_px >= 0.0 {
            self.min_row_height_px = height_px;
        }
        self
    }

    /// Sets the interactive hit thickness of column/row splitters in logical pixels (defaults to `6.0px`).
    #[must_use]
    pub fn splitter_thickness(mut self, thickness_px: f32) -> Self {
        if thickness_px.is_finite() && thickness_px > 0.0 {
            self.splitter_thickness_px = thickness_px;
        }
        self
    }

    /// Called on primary mouse-down (single click) on a column or row splitter to begin drag resizing.
    #[must_use]
    pub fn on_splitter_mouse_down(
        mut self,
        handler: impl Fn(&PaneSplitter, &MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_splitter_mouse_down = Some(Rc::new(handler));
        self
    }

    /// Called when a column or row splitter is double-clicked (e.g. to trigger [`PaneLayout::equalize`]).
    #[must_use]
    pub fn on_splitter_double_click(
        mut self,
        handler: impl Fn(&PaneSplitter, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_splitter_double_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CreoPaneContainer {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let mut root = div()
            .id(self.id.clone())
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_row()
            .overflow_hidden();

        let col_count = self.resolved_columns.len();
        let hairline_idle = to_rgba(theme.surface_border_subtle);
        let hairline_hover = to_rgba(theme.brand_primary).alpha(0.75);
        let splitter_px = self.splitter_thickness_px;
        let min_col_w = self.min_column_width_px;
        let min_row_h = self.min_row_height_px;

        for (vis_idx, col) in self.resolved_columns.iter().enumerate() {
            if vis_idx > 0 {
                let prev_col = self.resolved_columns[vis_idx - 1].column_index;
                let splitter = PaneSplitter::Column {
                    left_col: prev_col,
                    right_col: col.column_index,
                };
                let on_down = self.on_splitter_mouse_down.clone();
                let on_dbl = self.on_splitter_double_click.clone();
                let splitter_el = div()
                    .id((
                        self.id.clone(),
                        SharedString::from(format!("col-split-{prev_col}-{}", col.column_index)),
                    ))
                    .w(logical_px(splitter_px))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor(CursorStyle::ResizeLeftRight)
                    .hover(move |s| s.bg(hairline_hover.alpha(0.14)))
                    .child(div().w(logical_px(1.0)).h_full().bg(hairline_idle))
                    .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                        cx.stop_propagation();
                        if ev.click_count >= 2 {
                            if let Some(ref handler) = on_dbl {
                                handler(&splitter, window, cx);
                            }
                        } else if let Some(ref handler) = on_down {
                            handler(&splitter, ev, window, cx);
                        }
                    });
                root = root.child(splitter_el);
            }

            let mut col_div = div()
                .flex()
                .flex_col()
                .flex_basis(px(0.0))
                .flex_grow(col.width_fraction.max(0.001))
                .h_full()
                .min_h_0()
                .overflow_hidden();

            if col_count > 1 && min_col_w > 0.0 {
                col_div = col_div.min_w(logical_px(min_col_w));
            } else {
                col_div = col_div.min_w_0();
            }

            let row_count = col.panes.len();
            for (row_idx, row) in col.panes.iter().enumerate() {
                if row_idx > 0 {
                    let prev_pane = col.panes[row_idx - 1].id.clone();
                    let splitter = PaneSplitter::Row {
                        col_index: col.column_index,
                        top_pane: prev_pane.clone(),
                        bottom_pane: row.id.clone(),
                    };
                    let on_down = self.on_splitter_mouse_down.clone();
                    let on_dbl = self.on_splitter_double_click.clone();
                    let row_splitter = div()
                        .id((
                            self.id.clone(),
                            SharedString::from(format!(
                                "row-split-{}-{prev_pane}-{}",
                                col.column_index, row.id
                            )),
                        ))
                        .w_full()
                        .h(logical_px(splitter_px))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor(CursorStyle::ResizeUpDown)
                        .hover(move |s| s.bg(hairline_hover.alpha(0.14)))
                        .child(div().w_full().h(logical_px(1.0)).bg(hairline_idle))
                        .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                            cx.stop_propagation();
                            if ev.click_count >= 2 {
                                if let Some(ref handler) = on_dbl {
                                    handler(&splitter, window, cx);
                                }
                            } else if let Some(ref handler) = on_down {
                                handler(&splitter, ev, window, cx);
                            }
                        });
                    col_div = col_div.child(row_splitter);
                }

                let mut row_slot = div()
                    .flex()
                    .flex_col()
                    .flex_basis(px(0.0))
                    .flex_grow(row.height_fraction.max(0.001))
                    .w_full()
                    .min_w_0()
                    .overflow_hidden();

                if row_count > 1 && min_row_h > 0.0 {
                    row_slot = row_slot.min_h(logical_px(min_row_h));
                } else {
                    row_slot = row_slot.min_h_0();
                }

                if let Some(pane_el) = self.panes.remove(&row.id) {
                    row_slot = row_slot.child(pane_el);
                }
                col_div = col_div.child(row_slot);
            }

            root = root.child(col_div);
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notation_parse_and_format_roundtrip_and_reject_invalid() {
        let parsed = PaneStructure::parse("s1 | s2/s3").expect("valid notation");
        assert_eq!(parsed.columns.len(), 2);
        assert_eq!(parsed.columns[0].panes, vec!["s1"]);
        assert_eq!(parsed.columns[1].panes, vec!["s2", "s3"]);
        assert_eq!(parsed.to_notation(), "s1 | s2/s3");
        assert_eq!(parsed.member_ids(), vec!["s1", "s2", "s3"]);
        assert!(parsed.contains("s2"));
        assert!(!parsed.contains("s4"));

        let empty = PaneStructure::parse("   ").expect("empty notation");
        assert!(empty.columns.is_empty());
        assert_eq!(empty.to_notation(), "");

        assert_eq!(
            PaneStructure::parse("s1 | | s2"),
            Err(PaneNotationError::EmptyColumn)
        );
        assert_eq!(
            PaneStructure::parse("s1//s2"),
            Err(PaneNotationError::EmptyPane)
        );
        assert_eq!(
            PaneStructure::parse("s1 | s1"),
            Err(PaneNotationError::DuplicateId("s1".into()))
        );
        assert!(matches!(
            PaneStructure::parse("s1 | bad id"),
            Err(PaneNotationError::InvalidId(_))
        ));
        assert!(matches!(
            PaneStructure::parse("s1 ~ float1"),
            Err(PaneNotationError::InvalidId(_))
        ));
    }

    #[test]
    fn pane_layout_serde_roundtrip_preserves_topology_and_attention() {
        let mut layout = PaneLayout::from_notation_equal("chat-1 | chat-2/console-1").unwrap();
        layout.adjust_column_pair(0, 1, 0.15, 0.15);
        layout.toggle_visible("console-1");

        let json = serde_json::to_string(&layout).expect("serialize");
        let restored: PaneLayout = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(restored, layout);
        assert_eq!(
            restored.structure.to_notation(),
            "chat-1 | chat-2/console-1"
        );
        assert!(!restored.is_visible("console-1"));
        assert_eq!(restored.visible_ids(), vec!["chat-1", "chat-2"]);
    }

    #[test]
    fn solo_toggle_admit_remove_and_equalize_preserve_invariants() {
        let mut layout = PaneLayout::from_single("s1");
        assert_eq!(layout.visible_count(), 1);
        // Last visible pane cannot be toggled off.
        assert!(layout.toggle_visible("s1"));
        assert!(layout.is_visible("s1"));

        layout.admit("s2");
        layout.admit_into_column(1, "s3");
        assert_eq!(layout.structure.to_notation(), "s1 | s2/s3");
        assert_eq!(layout.visible_ids(), vec!["s1", "s2", "s3"]);

        // Solo keeps membership in structure while zeroing other panes.
        layout.solo("s2");
        assert_eq!(layout.structure.to_notation(), "s1 | s2/s3");
        assert_eq!(layout.visible_ids(), vec!["s2"]);
        assert!(!layout.is_visible("s1"));

        // Toggle brings s1 back without removing s2.
        assert!(layout.toggle_visible("s1"));
        assert_eq!(layout.visible_ids(), vec!["s1", "s2"]);

        // Remove visible pane s1 -> s2 stays visible; remove s2 -> s3 promoted so layout never goes blank.
        assert!(layout.remove_pane("s1"));
        assert_eq!(layout.structure.to_notation(), "s2/s3");
        assert_eq!(layout.visible_ids(), vec!["s2"]);

        assert!(layout.remove_pane("s2"));
        assert_eq!(layout.structure.to_notation(), "s3");
        assert_eq!(layout.visible_ids(), vec!["s3"]);

        // Equalize restores uniform 1.0 weights across visible panes only.
        layout.admit("s4");
        layout.adjust_column_pair(0, 1, 0.25, 0.1);
        layout.equalize();
        let cols = layout.resolve_columns();
        assert_eq!(cols.len(), 2);
        assert!((cols[0].width_fraction - 0.5).abs() < 1e-5);
        assert!((cols[1].width_fraction - 0.5).abs() < 1e-5);
    }

    #[test]
    fn adjust_column_pair_and_row_pair_preserve_cross_axis_ratios_and_clamp() {
        let mut layout = PaneLayout::from_notation_equal("s1 | s2/s3 | s4").unwrap();

        // Column 0 + Column 1 adjust must leave Column 2 width (1/3) unchanged and keep s2/s3 50/50.
        assert!(layout.adjust_column_pair(0, 1, 0.10, 0.15));
        let cols = layout.resolve_columns();
        assert_eq!(cols.len(), 3);
        assert!((cols[0].width_fraction - (1.0 / 3.0 + 0.10)).abs() < 1e-4);
        assert!((cols[1].width_fraction - (1.0 / 3.0 - 0.10)).abs() < 1e-4);
        assert!((cols[2].width_fraction - (1.0 / 3.0)).abs() < 1e-4);
        assert!((cols[1].panes[0].height_fraction - 0.5).abs() < 1e-4);
        assert!((cols[1].panes[1].height_fraction - 0.5).abs() < 1e-4);

        let w0_before = cols[0].width_fraction;
        let w1_before = cols[1].width_fraction;
        let w2_before = cols[2].width_fraction;

        // Row adjust inside Column 1 must shift s2/s3 heights WITHOUT shifting any column widths.
        assert!(layout.adjust_row_pair(1, "s2", "s3", 0.20, 0.15));
        let cols_after = layout.resolve_columns();
        assert!((cols_after[0].width_fraction - w0_before).abs() < 1e-4);
        assert!((cols_after[1].width_fraction - w1_before).abs() < 1e-4);
        assert!((cols_after[2].width_fraction - w2_before).abs() < 1e-4);
        assert!((cols_after[1].panes[0].height_fraction - 0.70).abs() < 1e-4);
        assert!((cols_after[1].panes[1].height_fraction - 0.30).abs() < 1e-4);

        // Extreme delta clamps to min_fraction.
        assert!(layout.adjust_row_pair(1, "s2", "s3", 10.0, 0.20));
        let clamped = layout.resolve_columns();
        assert!((clamped[1].panes[0].height_fraction - 0.80).abs() < 1e-4);
        assert!((clamped[1].panes[1].height_fraction - 0.20).abs() < 1e-4);
    }

    #[test]
    fn resolve_columns_ignores_non_finite_and_hidden_entries() {
        let mut layout = PaneLayout::from_notation_equal("s1 | s2/s3").unwrap();
        layout.attention.insert("s2".into(), f32::NAN);
        layout.attention.insert("s3".into(), 0.0);
        let cols = layout.resolve_columns();
        assert_eq!(cols.len(), 1);
        assert_eq!(cols[0].column_index, 0);
        assert!((cols[0].width_fraction - 1.0).abs() < 1e-5);
        assert_eq!(cols[0].panes.len(), 1);
        assert_eq!(cols[0].panes[0].id, "s1");
    }

    #[test]
    fn extreme_weights_and_tiny_pair_sums_never_panic_or_overflow() {
        // pair_sum < 0.10 (2/25 = 0.08) must not panic in clamp
        let mut skew = PaneLayout::from_notation_equal("big | small1 | small2").unwrap();
        skew.attention.insert("big".into(), 23.0);
        skew.attention.insert("small1".into(), 1.0);
        skew.attention.insert("small2".into(), 1.0);
        assert!(skew.adjust_column_pair(1, 2, 0.02, 0.10));
        let cols = skew.resolve_columns();
        assert_eq!(cols.len(), 3);
        assert!(
            cols.iter()
                .all(|c| c.width_fraction.is_finite() && c.width_fraction > 0.0)
        );

        // Large finite f32 weights (2e38 + 2e38 > f32::MAX) must stay finite in f64 intermediates
        let mut huge = PaneLayout::from_notation_equal("a | b/c").unwrap();
        huge.attention.insert("a".into(), 2.0e38);
        huge.attention.insert("b".into(), 2.0e38);
        huge.attention.insert("c".into(), 2.0e38);
        let h_cols = huge.resolve_columns();
        assert!((h_cols[0].width_fraction - 0.5).abs() < 1e-4);
        assert!((h_cols[1].panes[0].height_fraction - 0.5).abs() < 1e-4);
        assert!(huge.adjust_row_pair(1, "b", "c", 0.2, 0.1));
        assert!(huge.is_visible("b") && huge.is_visible("c"));
        let h_after = huge.resolve_columns();
        assert!((h_after[1].panes[0].height_fraction - 0.7).abs() < 1e-4);
        assert!((h_after[1].panes[1].height_fraction - 0.3).abs() < 1e-4);
    }

    #[test]
    fn pane_focus_bar_pill_never_protrudes_past_rounded_pane_corners() {
        for outer_r in [tokens::RADIUS_S, tokens::RADIUS_M, 4.0_f32] {
            let inset = pane_focus_bar_inset_px(outer_r);
            let inner_r = (outer_r - PANE_BORDER_PX).max(0.0);
            let cap_r = PANE_FOCUS_BAR_HEIGHT_PX * 0.5;
            // Outer corner arc center is `(outer_r, outer_r)`; pill left semicircle center is
            // `(PANE_BORDER_PX + inset + cap_r, PANE_BORDER_PX + cap_r)`.
            let dx = (PANE_BORDER_PX + inset + cap_r) - outer_r;
            let dy = (PANE_BORDER_PX + cap_r) - outer_r;
            let max_dist_from_corner_center = (dx * dx + dy * dy).sqrt() + cap_r;
            assert!(
                max_dist_from_corner_center <= inner_r + 1e-4,
                "focus bar protruded for radius {outer_r}: dist={max_dist_from_corner_center} > inner_r={inner_r}"
            );
        }
    }
}
