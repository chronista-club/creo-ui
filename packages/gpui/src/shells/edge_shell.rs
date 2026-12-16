//! 5-region Edge Ring window shell (`CreoEdgeShell`) matching Web `CUEdgeShell`.
//!
//! Layout structure:
//! - Root: full-viewport vertical flex column (`surface_bg_base` / `text_primary`, `overflow_hidden`)
//! - `up_edge` (optional): full-width top strip (`flex_shrink_0`), e.g. [`crate::shells::CreoTitlebar`]
//! - Middle row (`flex_1`, `min_h_0`, `overflow_hidden`):
//!   - `left_edge` (optional): `h_full`, `flex_shrink_0` (Lrail + Sidebar Peek)
//!   - `center`: `flex_1`, `min_w_0`, `min_h_0`, `h_full`, `flex_col` (Main Stage)
//!   - `right_edge` (optional): `h_full`, `flex_shrink_0` (Rrail + Drawer)
//! - `down_edge` (optional): full-width bottom strip (`flex_shrink_0`, Status Strip)
//!
//! Unpopulated edges emit zero elements and collapse cleanly to 0px.
// Action: mem_1ChuBBU2A6R2bTqVVDvaYZ

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Styled,
    Window, div,
};
use smallvec::SmallVec;

use crate::{
    shells::regions::EdgeRegion,
    theme::{CreoAppThemeExt, apply_creo_ui_font, to_rgba},
};

/// Principal Layout 5-region Edge Ring container for GPUI native applications.
#[derive(IntoElement)]
pub struct CreoEdgeShell {
    id: Option<ElementId>,
    up_edge: Option<AnyElement>,
    left_edge: Option<AnyElement>,
    center_children: SmallVec<[AnyElement; 2]>,
    right_edge: Option<AnyElement>,
    down_edge: Option<AnyElement>,
}

impl CreoEdgeShell {
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            up_edge: None,
            left_edge: None,
            center_children: SmallVec::new(),
            right_edge: None,
            down_edge: None,
        }
    }

    /// Attach an optional GPUI `ElementId` to the root shell container.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Populate `EdgeRegion::UpEdge` (e.g. unified `CreoTitlebar` or top bar).
    #[must_use]
    pub fn up_edge(mut self, element: impl IntoElement) -> Self {
        self.up_edge = Some(element.into_any_element());
        self
    }

    /// Conditionally populate `EdgeRegion::UpEdge` when `Some`.
    #[must_use]
    pub fn up_edge_opt(mut self, element: Option<impl IntoElement>) -> Self {
        self.up_edge = element.map(IntoElement::into_any_element);
        self
    }

    /// Populate `EdgeRegion::LeftEdge` (e.g. Lrail + collapsible Sidebar Peek).
    #[must_use]
    pub fn left_edge(mut self, element: impl IntoElement) -> Self {
        self.left_edge = Some(element.into_any_element());
        self
    }

    /// Conditionally populate `EdgeRegion::LeftEdge` when `Some`.
    #[must_use]
    pub fn left_edge_opt(mut self, element: Option<impl IntoElement>) -> Self {
        self.left_edge = element.map(IntoElement::into_any_element);
        self
    }

    /// Populate `Region::Center` (Main Stage). You may also use `.child(...)` / `.children(...)` via `ParentElement`.
    #[must_use]
    pub fn center(mut self, element: impl IntoElement) -> Self {
        self.center_children.clear();
        self.center_children.push(element.into_any_element());
        self
    }

    /// Populate `EdgeRegion::RightEdge` (e.g. Rrail + Inspector/Chat Drawer).
    #[must_use]
    pub fn right_edge(mut self, element: impl IntoElement) -> Self {
        self.right_edge = Some(element.into_any_element());
        self
    }

    /// Conditionally populate `EdgeRegion::RightEdge` when `Some`.
    #[must_use]
    pub fn right_edge_opt(mut self, element: Option<impl IntoElement>) -> Self {
        self.right_edge = element.map(IntoElement::into_any_element);
        self
    }

    /// Populate `EdgeRegion::DownEdge` (e.g. Status Strip).
    #[must_use]
    pub fn down_edge(mut self, element: impl IntoElement) -> Self {
        self.down_edge = Some(element.into_any_element());
        self
    }

    /// Conditionally populate `EdgeRegion::DownEdge` when `Some`.
    #[must_use]
    pub fn down_edge_opt(mut self, element: Option<impl IntoElement>) -> Self {
        self.down_edge = element.map(IntoElement::into_any_element);
        self
    }

    /// Check whether a given perimeter `EdgeRegion` is populated (non-collapsed).
    #[must_use]
    pub fn has_edge(&self, edge: EdgeRegion) -> bool {
        match edge {
            EdgeRegion::UpEdge => self.up_edge.is_some(),
            EdgeRegion::LeftEdge => self.left_edge.is_some(),
            EdgeRegion::RightEdge => self.right_edge.is_some(),
            EdgeRegion::DownEdge => self.down_edge.is_some(),
        }
    }
}

impl Default for CreoEdgeShell {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for CreoEdgeShell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.center_children.extend(elements);
    }
}

impl RenderOnce for CreoEdgeShell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);

        let mut root = apply_creo_ui_font(
            div()
                .size_full()
                .flex()
                .flex_col()
                .overflow_hidden()
                .bg(to_rgba(theme.surface_bg_base))
                .text_color(to_rgba(theme.text_primary)),
            window,
            cx,
        );

        if let Some(up) = self.up_edge {
            root = root.child(div().w_full().flex_shrink_0().child(up));
        }

        let mut middle = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_row()
            .overflow_hidden();

        if let Some(left) = self.left_edge {
            middle = middle.child(div().h_full().flex_shrink_0().child(left));
        }

        middle = middle.child(
            div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .h_full()
                .flex()
                .flex_col()
                .children(self.center_children),
        );

        if let Some(right) = self.right_edge {
            middle = middle.child(div().h_full().flex_shrink_0().child(right));
        }

        root = root.child(middle);

        if let Some(down) = self.down_edge {
            root = root.child(div().w_full().flex_shrink_0().child(down));
        }

        if let Some(id) = self.id {
            root.id(id).into_any_element()
        } else {
            root.into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpopulated_edges_remain_collapsed_and_populated_edges_track_accurately() {
        let empty = CreoEdgeShell::new();
        for &edge in EdgeRegion::ALL {
            assert!(!empty.has_edge(edge));
        }
        assert!(empty.center_children.is_empty());
        assert!(empty.id.is_none());

        let configured = CreoEdgeShell::new()
            .id("vp-shell")
            .up_edge(div())
            .left_edge_opt(Some(div()))
            .right_edge_opt(None::<gpui::Div>)
            .center(div());

        assert!(configured.id.is_some());
        assert!(configured.has_edge(EdgeRegion::UpEdge));
        assert!(configured.has_edge(EdgeRegion::LeftEdge));
        assert!(!configured.has_edge(EdgeRegion::RightEdge));
        assert!(!configured.has_edge(EdgeRegion::DownEdge));
        assert_eq!(configured.center_children.len(), 1);
    }

    #[test]
    fn parent_element_child_appends_to_center_stage() {
        let shell = CreoEdgeShell::default().child(div()).child(div());
        assert_eq!(shell.center_children.len(), 2);

        // `.center(...)` replaces center children cleanly when called explicitly.
        let replaced = shell.center(div());
        assert_eq!(replaced.center_children.len(), 1);
    }
}
