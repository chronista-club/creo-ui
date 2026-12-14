//! Principal Layout shells and desktop window chrome (`CreoEdgeShell`, `CreoTitlebar`).
// Action: mem_1ChuBBU2A6R2bTqVVDvaYZ

pub mod edge_shell;
pub mod pane;
pub mod regions;
pub mod titlebar;

pub use edge_shell::CreoEdgeShell;
pub use pane::{
    CREO_PANE_DEFAULT_MIN_COLUMN_WIDTH_PX, CREO_PANE_DEFAULT_MIN_ROW_HEIGHT_PX,
    CREO_PANE_DEFAULT_SPLITTER_THICKNESS_PX, CreoPane, CreoPaneContainer, PaneColumn, PaneLayout,
    PaneNotationError, PaneSplitter, PaneStructure, ResolvedPaneColumn, ResolvedPaneRow,
};
pub use regions::{CornerRegion, EdgeRegion, Region};
pub use titlebar::{
    CREO_MACOS_TRAFFIC_LIGHT_BUTTON_HEIGHT_PX, CREO_MACOS_TRAFFIC_LIGHT_INSET_PX,
    CREO_MACOS_TRAFFIC_LIGHT_X_PX, CREO_TITLEBAR_BUTTON_RADIUS_PX, CREO_TITLEBAR_BUTTON_SIZE_PX,
    CREO_TITLEBAR_DEFAULT_INSET_PX, CREO_TITLEBAR_HEIGHT_PX, CreoTitlebar, CreoTitlebarButton,
    creo_titlebar_options, creo_titlebar_options_for_os, creo_titlebar_options_with_height,
    WindowFloatRestore, WindowRect, compute_top_right_window_rect, enter_window_mini_float,
    exit_window_mini_float, macos_traffic_light_y_px, set_window_always_on_top,
    supports_window_always_on_top, supports_window_mini_float,
    titlebar_left_inset_px,
};
