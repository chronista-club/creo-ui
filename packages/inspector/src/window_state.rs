//! Window geometry baseline (`808 × 520`), multi-display persistence (`~/.config/creo/inspector-window.json`),
//! and safe startup clamping / off-screen repositioning for standalone `creo-inspector`.
//!
//! ## Coordinate Space Invariant (GPUI 0.3)
//! - In `gpui` / `gpui_platform_macos`, `Window::window_bounds()`, `PlatformDisplay::visible_bounds()`,
//!   and `WindowOptions { display_id, window_bounds }` share the target display's top-left coordinate
//!   space (display-local `(0..W, 0..H)` on macOS; virtual-desktop global coordinates on Windows/X11).
//! - Pairing `display_uuid` (`PlatformDisplay::uuid()`) with `rect` guarantees 1:1 round-trip placement
//!   on secondary monitors (including negative global `X`/`Y` monitors on macOS), while automatically
//!   re-centering onto the primary display's `visible_bounds` whenever an external monitor is unplugged.
//! - Mini Float HUD frames (`320 × 118`) and degenerate `0 × 0` frames are rejected both by `InspectorView`
//!   and by [`capture_window_state`] so temporary HUD shrinking never overwrites the user's normal layout.
// Action: mem_1CiVTTh9sikmChUAdbJX1m

use std::path::{Path, PathBuf};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};

use gpui::{App, Bounds, DisplayId, Pixels, Window, point, px, size};
use serde::{Deserialize, Serialize};

static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

/// Default landscape baseline width (`808px`), fitting `1×8` `RotoKnobDeck` + 8-tab `RotoPadStrip`.
pub const DEFAULT_INSPECTOR_WIDTH_PX: f32 = 808.0;
/// Default landscape baseline height (`520px`), matching the 2-Card ROTO + Center parameter viewport.
pub const DEFAULT_INSPECTOR_HEIGHT_PX: f32 = 520.0;
/// Minimum normal window width (`380px`).
pub const MIN_INSPECTOR_WIDTH_PX: f32 = 380.0;
/// Minimum normal window height (`440px`).
pub const MIN_INSPECTOR_HEIGHT_PX: f32 = 440.0;
/// Schema version of `inspector-window.json`.
pub const WINDOW_STATE_SCHEMA_VERSION: u32 = 1;

/// Lower sanity threshold below which a native window frame is treated as a transient Mini Float HUD
/// (`320 × 118`) or uninitialized fullscreen restore rect (`0 × 0`) and never persisted as normal bounds.
const MIN_PERSISTABLE_WIDTH_PX: f32 = 340.0;
const MIN_PERSISTABLE_HEIGHT_PX: f32 = 300.0;

/// Serializable rectangle in logical screen points (`Pixels`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SavedRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl SavedRect {
    #[must_use]
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[must_use]
    pub fn from_gpui(bounds: Bounds<Pixels>) -> Self {
        Self {
            x: f32::from(bounds.origin.x),
            y: f32::from(bounds.origin.y),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
        }
    }

    #[must_use]
    pub fn to_gpui(self) -> Bounds<Pixels> {
        Bounds::new(
            point(px(self.x), px(self.y)),
            size(px(self.width), px(self.height)),
        )
    }

    #[must_use]
    pub fn is_valid_positive(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
    }

    #[must_use]
    pub fn is_persistable_normal_window(self) -> bool {
        self.is_valid_positive()
            && self.width >= MIN_PERSISTABLE_WIDTH_PX
            && self.height >= MIN_PERSISTABLE_HEIGHT_PX
    }
}

/// Persisted standalone window placement stored in `~/.config/creo/inspector-window.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedWindowState {
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_uuid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_visible: Option<SavedRect>,
    pub rect: SavedRect,
}

/// Pure snapshot of a connected display for headless-testable startup placement resolution.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplaySnapshot {
    pub id: u64,
    pub uuid: Option<String>,
    pub bounds: SavedRect,
    pub visible_bounds: SavedRect,
}

/// Resolved startup target display and clamped window rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedWindowPlacement {
    pub display_id: Option<u64>,
    pub rect: SavedRect,
    /// `true` when fallback centering or edge/size clamping adjusted the saved coordinates.
    pub repositioned: bool,
}

/// Resolve the default persistence path (`$CREO_INSPECTOR_WINDOW_STATE_PATH`,
/// `$XDG_CONFIG_HOME/creo/inspector-window.json`, or `~/.config/creo/inspector-window.json`).
#[must_use]
pub fn default_window_state_path() -> PathBuf {
    if let Ok(custom) = std::env::var("CREO_INSPECTOR_WINDOW_STATE_PATH") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        let trimmed = xdg.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed)
                .join("creo")
                .join("inspector-window.json");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed)
                .join(".config")
                .join("creo")
                .join("inspector-window.json");
        }
    }
    PathBuf::from(".creo-inspector-window.json")
}

/// Load [`PersistedWindowState`] from `path`, returning `None` if missing, unreadable, corrupt,
/// wrong schema version, or degenerate (`Mini Float` / `0×0`).
#[must_use]
pub fn load_window_state(path: &Path) -> Option<PersistedWindowState> {
    let raw = std::fs::read_to_string(path).ok()?;
    let mut parsed: PersistedWindowState = serde_json::from_str(&raw).ok()?;
    if parsed.version != WINDOW_STATE_SCHEMA_VERSION {
        return None;
    }
    if !parsed.rect.is_persistable_normal_window() {
        return None;
    }
    parsed.display_uuid = parsed
        .display_uuid
        .take()
        .map(|u| u.trim().to_owned())
        .filter(|u| !u.is_empty());
    Some(parsed)
}

/// Atomically persist [`PersistedWindowState`] to `path` via a sibling temporary file + `rename`.
pub fn save_window_state_atomic(path: &Path, state: &PersistedWindowState) -> std::io::Result<()> {
    if !state.rect.is_persistable_normal_window() {
        return Ok(());
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec_pretty(state).map_err(std::io::Error::other)?;
    let file_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("inspector-window.json");
    let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = path.with_file_name(format!(".{file_name}.tmp.{}.{seq}", std::process::id()));
    std::fs::write(&tmp_path, json)?;
    if let Err(err) = std::fs::rename(&tmp_path, path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(err);
    }
    Ok(())
}

#[derive(Debug, Default)]
struct WindowStateBuffer {
    latest: Option<PersistedWindowState>,
    latest_seq: u64,
    flushed_seq: u64,
}

/// Thread-safe, serialized persistence coordinator ensuring background debounce writes and
/// synchronous close / quit / exit flushes never race or overwrite a newer state with an older one.
#[derive(Debug)]
pub struct WindowStatePersistence {
    path: PathBuf,
    buffer: Mutex<WindowStateBuffer>,
    write_gate: Mutex<()>,
}

impl WindowStatePersistence {
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            buffer: Mutex::new(WindowStateBuffer::default()),
            write_gate: Mutex::new(()),
        }
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Record a new normal window state in memory (O(1), zero disk I/O).
    /// Non-persistable rectangles (e.g. Mini Float HUD `320 × 118`) are ignored.
    pub fn record(&self, state: PersistedWindowState) -> bool {
        if !state.rect.is_persistable_normal_window() {
            return false;
        }
        let Ok(mut buf) = self.buffer.lock() else {
            return false;
        };
        if buf.latest.as_ref() == Some(&state) {
            return false;
        }
        buf.latest_seq = buf.latest_seq.wrapping_add(1);
        buf.latest = Some(state);
        true
    }

    /// Flush the most recently recorded window state to disk if it has not yet been written.
    /// Acquires `write_gate` across the disk write + atomic rename so concurrent callers
    /// strictly serialize and always leave the newest state on disk.
    pub fn flush(&self) -> std::io::Result<bool> {
        let _gate = self
            .write_gate
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (snapshot, seq) = {
            let buf = self
                .buffer
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if buf.latest_seq == buf.flushed_seq {
                return Ok(false);
            }
            (buf.latest.clone(), buf.latest_seq)
        };
        let Some(state) = snapshot else {
            return Ok(false);
        };
        save_window_state_atomic(&self.path, &state)?;
        let mut buf = self
            .buffer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if buf.flushed_seq < seq {
            buf.flushed_seq = seq;
        }
        Ok(true)
    }
}

fn sanitize_visible_rect(display: &DisplaySnapshot) -> SavedRect {
    if display.visible_bounds.is_valid_positive() {
        display.visible_bounds
    } else if display.bounds.is_valid_positive() {
        display.bounds
    } else {
        SavedRect::new(0.0, 0.0, 1440.0, 900.0)
    }
}

fn clamp_window_size(req_width: f32, req_height: f32, vis: SavedRect) -> (f32, f32) {
    let safe_vis_w = vis.width.max(1.0);
    let safe_vis_h = vis.height.max(1.0);
    let min_w = MIN_INSPECTOR_WIDTH_PX.min(safe_vis_w);
    let min_h = MIN_INSPECTOR_HEIGHT_PX.min(safe_vis_h);
    let w = if req_width.is_finite() && req_width > 0.0 {
        req_width.clamp(min_w, safe_vis_w)
    } else {
        DEFAULT_INSPECTOR_WIDTH_PX.clamp(min_w, safe_vis_w)
    };
    let h = if req_height.is_finite() && req_height > 0.0 {
        req_height.clamp(min_h, safe_vis_h)
    } else {
        DEFAULT_INSPECTOR_HEIGHT_PX.clamp(min_h, safe_vis_h)
    };
    (w, h)
}

fn center_in_visible(width: f32, height: f32, vis: SavedRect) -> SavedRect {
    SavedRect {
        x: vis.x + (vis.width - width) * 0.5,
        y: vis.y + (vis.height - height) * 0.5,
        width,
        height,
    }
}

fn rect_intersection_area(a: SavedRect, b: SavedRect) -> f32 {
    if !a.is_valid_positive() || !b.is_valid_positive() {
        return 0.0;
    }
    let left = a.x.max(b.x);
    let top = a.y.max(b.y);
    let right = (a.x + a.width).min(b.x + b.width);
    let bottom = (a.y + a.height).min(b.y + b.height);
    let w = (right - left).max(0.0);
    let h = (bottom - top).max(0.0);
    w * h
}

/// Pure multi-display startup window placement resolver:
/// 1. When `saved` is `None` or invalid, centers [`DEFAULT_INSPECTOR_WIDTH_PX`] × [`DEFAULT_INSPECTOR_HEIGHT_PX`]
///    (`808 × 520`, clamped to `visible_bounds`) on the primary display.
/// 2. When `saved` matches a connected display by `display_uuid` (or `display_id` / global intersection
///    when UUID is absent), restores `(x, y, width, height)` on that display, clamping size and shifting
///    `(x, y)` inward whenever any edge overflows `visible_bounds` (Menu Bar / Dock / resolution change).
/// 3. When the previously used external display was disconnected (`display_uuid` not present in `displays`),
///    preserves the user's preferred window size (clamped) and centers it cleanly on the primary display.
#[must_use]
pub fn resolve_startup_window_placement(
    saved: Option<&PersistedWindowState>,
    displays: &[DisplaySnapshot],
    primary_display_id: Option<u64>,
) -> ResolvedWindowPlacement {
    let Some(primary) = primary_display_id
        .and_then(|pid| displays.iter().find(|d| d.id == pid))
        .or_else(|| displays.first())
    else {
        return ResolvedWindowPlacement {
            display_id: None,
            rect: SavedRect::new(
                0.0,
                0.0,
                DEFAULT_INSPECTOR_WIDTH_PX,
                DEFAULT_INSPECTOR_HEIGHT_PX,
            ),
            repositioned: true,
        };
    };

    let Some(saved) = saved.filter(|s| s.rect.is_persistable_normal_window()) else {
        let vis = sanitize_visible_rect(primary);
        let (w, h) =
            clamp_window_size(DEFAULT_INSPECTOR_WIDTH_PX, DEFAULT_INSPECTOR_HEIGHT_PX, vis);
        return ResolvedWindowPlacement {
            display_id: Some(primary.id),
            rect: center_in_visible(w, h, vis),
            repositioned: false,
        };
    };

    let saved_uuid = saved
        .display_uuid
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty());

    let matched_display: Option<&DisplaySnapshot> = if let Some(uuid) = saved_uuid {
        displays
            .iter()
            .find(|d| d.uuid.as_deref().map(str::trim) == Some(uuid))
    } else {
        let uses_global_coords = displays
            .iter()
            .any(|d| d.bounds.x.abs() > 0.5 || d.bounds.y.abs() > 0.5);
        let by_id = saved
            .display_id
            .and_then(|id| displays.iter().find(|d| d.id == id))
            .filter(|d| {
                !uses_global_coords
                    || rect_intersection_area(saved.rect, sanitize_visible_rect(d)) > 0.0
            });
        by_id.or_else(|| {
            if uses_global_coords {
                displays
                    .iter()
                    .filter_map(|d| {
                        let area = rect_intersection_area(saved.rect, sanitize_visible_rect(d));
                        (area > 0.0).then_some((d, area))
                    })
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(d, _)| d)
            } else {
                None
            }
        })
    };

    let Some(target) = matched_display else {
        // Previous display was unplugged: fall back to primary display and center user's preferred size.
        let vis = sanitize_visible_rect(primary);
        let (w, h) = clamp_window_size(saved.rect.width, saved.rect.height, vis);
        return ResolvedWindowPlacement {
            display_id: Some(primary.id),
            rect: center_in_visible(w, h, vis),
            repositioned: true,
        };
    };

    let vis = sanitize_visible_rect(target);
    let (w, h) = clamp_window_size(saved.rect.width, saved.rect.height, vis);
    let max_x = (vis.x + vis.width - w).max(vis.x);
    let max_y = (vis.y + vis.height - h).max(vis.y);
    let x = saved.rect.x.clamp(vis.x, max_x);
    let y = saved.rect.y.clamp(vis.y, max_y);
    let repositioned = (x - saved.rect.x).abs() > 0.5
        || (y - saved.rect.y).abs() > 0.5
        || (w - saved.rect.width).abs() > 0.5
        || (h - saved.rect.height).abs() > 0.5;

    ResolvedWindowPlacement {
        display_id: Some(target.id),
        rect: SavedRect {
            x,
            y,
            width: w,
            height: h,
        },
        repositioned,
    }
}

/// Snapshot all currently connected GPUI displays and the primary display ID.
#[must_use]
pub fn collect_display_snapshots(cx: &App) -> (Vec<DisplaySnapshot>, Option<u64>) {
    let primary_id = cx.primary_display().map(|d| u64::from(d.id()));
    let snapshots = cx
        .displays()
        .into_iter()
        .map(|d| DisplaySnapshot {
            id: u64::from(d.id()),
            uuid: d.uuid().ok().map(|u| u.to_string()),
            bounds: SavedRect::from_gpui(d.bounds()),
            visible_bounds: SavedRect::from_gpui(d.visible_bounds()),
        })
        .collect();
    (snapshots, primary_id)
}

/// Resolve GPUI `(Option<DisplayId>, Bounds<Pixels>)` for `cx.open_window` from disk state at `path`.
#[must_use]
pub fn resolve_gpui_startup_bounds(
    path: &Path,
    cx: &App,
) -> (Option<DisplayId>, Bounds<Pixels>, ResolvedWindowPlacement) {
    let saved = load_window_state(path);
    let (displays, primary_id) = collect_display_snapshots(cx);
    let resolved = resolve_startup_window_placement(saved.as_ref(), &displays, primary_id);
    let gpui_display_id = resolved.display_id.and_then(|target_id| {
        cx.displays()
            .into_iter()
            .find(|d| u64::from(d.id()) == target_id)
            .map(|d| d.id())
    });
    (gpui_display_id, resolved.rect.to_gpui(), resolved)
}

/// Capture the current normal window placement from a live GPUI [`Window`].
/// Returns `None` when the window frame is smaller than normal window thresholds (e.g. Mini Float HUD).
#[must_use]
pub fn capture_window_state(window: &Window, cx: &App) -> Option<PersistedWindowState> {
    let rect = SavedRect::from_gpui(window.window_bounds().get_bounds());
    if !rect.is_persistable_normal_window() {
        return None;
    }
    let display = window.display(cx).or_else(|| cx.primary_display());
    let (display_uuid, display_id, display_visible) = match display {
        Some(d) => (
            d.uuid().ok().map(|u| u.to_string()),
            Some(u64::from(d.id())),
            Some(SavedRect::from_gpui(d.visible_bounds())),
        ),
        None => (None, None, None),
    };
    Some(PersistedWindowState {
        version: WINDOW_STATE_SCHEMA_VERSION,
        display_uuid,
        display_id,
        display_visible,
        rect,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display_local_mac(
        id: u64,
        uuid: &str,
        w: f32,
        h: f32,
        top_bar: f32,
        dock_bottom: f32,
    ) -> DisplaySnapshot {
        DisplaySnapshot {
            id,
            uuid: Some(uuid.to_owned()),
            bounds: SavedRect::new(0.0, 0.0, w, h),
            visible_bounds: SavedRect::new(0.0, top_bar, w, h - top_bar - dock_bottom),
        }
    }

    #[test]
    fn default_placement_uses_808x520_centered_on_primary_visible_bounds() {
        let primary = display_local_mac(1, "uuid-main", 1728.0, 1117.0, 38.0, 79.0);
        let secondary = display_local_mac(2, "uuid-ext", 2560.0, 1440.0, 25.0, 0.0);
        let placed = resolve_startup_window_placement(None, &[primary, secondary], Some(1));
        assert_eq!(placed.display_id, Some(1));
        assert!(!placed.repositioned);
        assert_eq!(placed.rect.width, 808.0);
        assert_eq!(placed.rect.height, 520.0);
        // Visible area on primary is x=0..1728, y=38..1038 (height 1000) -> centered at (460, 278)
        assert_eq!(placed.rect.x, 460.0);
        assert_eq!(placed.rect.y, 278.0);
    }

    #[test]
    fn restores_exact_secondary_display_position_and_size_by_uuid() {
        let primary = display_local_mac(1, "uuid-main", 1728.0, 1117.0, 38.0, 79.0);
        let secondary = display_local_mac(2, "uuid-left-ext", 1920.0, 1080.0, 25.0, 0.0);
        let saved = PersistedWindowState {
            version: WINDOW_STATE_SCHEMA_VERSION,
            display_uuid: Some("uuid-left-ext".into()),
            display_id: Some(99), // DisplayId changed across reboot, UUID still matches!
            display_visible: Some(secondary.visible_bounds),
            rect: SavedRect::new(112.0, 232.0, 807.0, 520.0),
        };
        let placed = resolve_startup_window_placement(Some(&saved), &[primary, secondary], Some(1));
        assert_eq!(placed.display_id, Some(2));
        assert!(!placed.repositioned);
        assert_eq!(placed.rect, SavedRect::new(112.0, 232.0, 807.0, 520.0));
    }

    #[test]
    fn disconnected_external_display_repositions_to_primary_center_preserving_size() {
        let primary = display_local_mac(1, "uuid-main", 1512.0, 982.0, 38.0, 64.0);
        let saved = PersistedWindowState {
            version: WINDOW_STATE_SCHEMA_VERSION,
            display_uuid: Some("uuid-unplugged-4k".into()),
            display_id: Some(2),
            display_visible: Some(SavedRect::new(0.0, 25.0, 3840.0, 2135.0)),
            rect: SavedRect::new(2600.0, 1400.0, 920.0, 600.0),
        };
        let placed = resolve_startup_window_placement(Some(&saved), &[primary], Some(1));
        assert_eq!(placed.display_id, Some(1));
        assert!(placed.repositioned);
        assert_eq!(placed.rect.width, 920.0);
        assert_eq!(placed.rect.height, 600.0);
        // Primary visible: 1512 × 880 at (0, 38) -> centered at ((1512-920)/2 = 296, 38 + (880-600)/2 = 178)
        assert_eq!(placed.rect.x, 296.0);
        assert_eq!(placed.rect.y, 178.0);
    }

    #[test]
    fn clamps_overflowing_edges_menubar_dock_and_oversized_dimensions() {
        let primary = display_local_mac(1, "uuid-main", 1280.0, 800.0, 32.0, 68.0); // visible: (0, 32, 1280, 700)
        // Window overflows right & bottom AND was taller than new visible height (700)
        let saved = PersistedWindowState {
            version: WINDOW_STATE_SCHEMA_VERSION,
            display_uuid: Some("uuid-main".into()),
            display_id: Some(1),
            display_visible: None,
            rect: SavedRect::new(900.0, 500.0, 808.0, 780.0),
        };
        let placed = resolve_startup_window_placement(Some(&saved), &[primary.clone()], Some(1));
        assert_eq!(placed.display_id, Some(1));
        assert!(placed.repositioned);
        assert_eq!(placed.rect.width, 808.0);
        assert_eq!(placed.rect.height, 700.0); // Clamped to visible height!
        assert_eq!(placed.rect.x, 1280.0 - 808.0); // Pulled back inside right edge!
        assert_eq!(placed.rect.y, 32.0); // Pulled up out of bottom dock, flush with top menubar!

        // Window tucked above top menu bar (`y = -20`) and off left edge (`x = -120`)
        let saved_top_left = PersistedWindowState {
            version: WINDOW_STATE_SCHEMA_VERSION,
            display_uuid: Some("uuid-main".into()),
            display_id: Some(1),
            display_visible: None,
            rect: SavedRect::new(-120.0, -20.0, 808.0, 520.0),
        };
        let placed_tl =
            resolve_startup_window_placement(Some(&saved_top_left), &[primary], Some(1));
        assert!(placed_tl.repositioned);
        assert_eq!(placed_tl.rect, SavedRect::new(0.0, 32.0, 808.0, 520.0));
    }

    #[test]
    fn tiny_display_smaller_than_min_size_never_panics_and_rejects_mini_float_persistence() {
        let tiny = DisplaySnapshot {
            id: 7,
            uuid: Some("uuid-tiny".into()),
            bounds: SavedRect::new(0.0, 0.0, 320.0, 240.0),
            visible_bounds: SavedRect::new(0.0, 20.0, 320.0, 220.0),
        };
        let placed = resolve_startup_window_placement(None, &[tiny], Some(7));
        assert_eq!(placed.rect.width, 320.0);
        assert_eq!(placed.rect.height, 220.0);

        // Mini Float HUD (`320 × 118`) is rejected by `is_persistable_normal_window` & atomic save/load
        let mini_float = PersistedWindowState {
            version: WINDOW_STATE_SCHEMA_VERSION,
            display_uuid: Some("uuid-main".into()),
            display_id: Some(1),
            display_visible: None,
            rect: SavedRect::new(1100.0, 40.0, 320.0, 118.0),
        };
        assert!(!mini_float.rect.is_persistable_normal_window());

        // Atomic write + roundtrip load + corrupt JSON fallback
        let dir = std::env::temp_dir().join(format!(
            "creo-inspector-winstate-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join("inspector-window.json");

        let valid = PersistedWindowState {
            version: WINDOW_STATE_SCHEMA_VERSION,
            display_uuid: Some("uuid-ext".into()),
            display_id: Some(2),
            display_visible: Some(SavedRect::new(0.0, 25.0, 2560.0, 1415.0)),
            rect: SavedRect::new(84.0, 190.0, 808.0, 520.0),
        };
        save_window_state_atomic(&file, &valid).expect("atomic save");
        // Mini float write attempt must NOT overwrite the valid normal window file!
        save_window_state_atomic(&file, &mini_float).expect("mini float ignored");
        assert_eq!(load_window_state(&file), Some(valid));

        std::fs::write(&file, b"{ broken json").expect("write corrupt");
        assert_eq!(load_window_state(&file), None);

        // Concurrent multi-thread `record` + `flush` serialization (regression for C1 / R2-1):
        // background debounce writers and synchronous exit flushes must never corrupt JSON or
        // let an earlier background write overwrite the newest recorded window placement.
        let store = std::sync::Arc::new(WindowStatePersistence::new(file.clone()));
        let mut handles = Vec::new();
        for t in 0..8u32 {
            let store_cl = std::sync::Arc::clone(&store);
            handles.push(std::thread::spawn(move || {
                for step in 0..20u32 {
                    let st = PersistedWindowState {
                        version: WINDOW_STATE_SCHEMA_VERSION,
                        display_uuid: Some("uuid-ext".into()),
                        display_id: Some(2),
                        display_visible: None,
                        rect: SavedRect::new((t * 10 + step) as f32, 120.0, 808.0, 520.0),
                    };
                    store_cl.record(st);
                    let _ = store_cl.flush();
                }
            }));
        }
        for h in handles {
            h.join().expect("writer thread join");
        }
        let final_expected = PersistedWindowState {
            version: WINDOW_STATE_SCHEMA_VERSION,
            display_uuid: Some("uuid-final".into()),
            display_id: Some(3),
            display_visible: None,
            rect: SavedRect::new(333.0, 222.0, 860.0, 540.0),
        };
        assert!(store.record(final_expected.clone()));
        assert_eq!(store.flush().expect("final flush"), true);
        // Second flush without changes is a no-op (`Ok(false)`)
        assert_eq!(store.flush().expect("idempotent flush"), false);
        assert_eq!(load_window_state(&file), Some(final_expected));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
