//! Unified desktop window titlebar (`CreoTitlebar`, `CreoTitlebarButton`, `creo_titlebar_options`).
//!
//! ## Platform Adaptation
//! - **macOS (`target_os = "macos"`)**:
//!   - [`creo_titlebar_options`] enables `appears_transparent: true` (`NSWindowStyleMask::FullSizeContentView`)
//!     and places the standard 14×14pt AppKit traffic light buttons at `point(12px, 10px)`.
//!   - In `gpui_platform_macos-0.3.0/src/window.rs:755`, AppKit's titlebar container height is computed as
//!     `button_height (14px) + 2 * traffic_light_position.y (10px) = 34px` ([`CREO_TITLEBAR_HEIGHT_PX`]),
//!     centering the traffic lights vertically inside `CreoTitlebar`.
//!   - While windowed (`!window.is_fullscreen()`), `CreoTitlebar` automatically reserves
//!     [`CREO_MACOS_TRAFFIC_LIGHT_INSET_PX`] (`76px`) on the left; in macOS fullscreen, the traffic lights
//!     retreat to the menu bar reveal strip and the left inset collapses automatically to `12px`.
//! - **Windows / Linux (`not(target_os = "macos")`)**:
//!   - [`creo_titlebar_options`] keeps `appears_transparent: false` and `traffic_light_position: None` so
//!     Windows retains its native top-right `— □ ✕` caption bar while `CreoTitlebar` renders as a unified
//!     top toolbar strip with a symmetrical `12px` left/right inset.
//! - **Hitbox Isolation for Interactive Titlebar Controls**:
//!   - `CreoTitlebar` marks its bar surface with `WindowControlArea::Drag`.
//!   - [`CreoTitlebarButton`] sets `.occlude()` (`HitboxBehavior::BlockMouse`) and stops left-mouse-down
//!     propagation so `gpui`'s reverse hitbox walk terminates at the button and never leaks button clicks
//!     to `WindowControlArea::Drag` (`WM_NCHITTEST` / CSD window move).
// Action: mem_1ChuBBU2A6R2bTqVVDvaYZ

use creo_ui::tokens;
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FontWeight, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, TitlebarOptions, Window, WindowControlArea, div, point,
};
use smallvec::SmallVec;

use crate::{
    primitives::icon::{CreoIcon, CreoIconName, CreoIconSize},
    theme::{CreoAppThemeExt, apply_creo_ui_font, logical_px, readable_brand_text, to_rgba},
};

/// Default logical height of [`CreoTitlebar`] (`34.0px`).
pub const CREO_TITLEBAR_HEIGHT_PX: f32 = 34.0;

/// Reserved left inset for macOS windowed traffic light buttons (`close` + `minimize` + `zoom` + gap = `76.0px`).
pub const CREO_MACOS_TRAFFIC_LIGHT_INSET_PX: f32 = 76.0;

/// Default horizontal inset (`12.0px`) used on the right edge and on the left edge in fullscreen / non-macOS.
pub const CREO_TITLEBAR_DEFAULT_INSET_PX: f32 = 12.0;

/// Horizontal origin (`x = 12.0px`) for macOS traffic light buttons.
pub const CREO_MACOS_TRAFFIC_LIGHT_X_PX: f32 = 12.0;

/// Standard AppKit traffic light button frame height (`14.0px`).
pub const CREO_MACOS_TRAFFIC_LIGHT_BUTTON_HEIGHT_PX: f32 = 14.0;

/// Default square hit size (`26.0px`) of [`CreoTitlebarButton`].
pub const CREO_TITLEBAR_BUTTON_SIZE_PX: f32 = 26.0;

/// Corner radius (`6.0px`) of [`CreoTitlebarButton`].
pub const CREO_TITLEBAR_BUTTON_RADIUS_PX: f32 = 6.0;

/// Pure calculation of the left padding (`px`) of [`CreoTitlebar`] for a given platform and fullscreen state.
#[inline]
#[must_use]
pub const fn titlebar_left_inset_px(is_macos: bool, is_fullscreen: bool) -> f32 {
    if is_macos && !is_fullscreen {
        CREO_MACOS_TRAFFIC_LIGHT_INSET_PX
    } else {
        CREO_TITLEBAR_DEFAULT_INSET_PX
    }
}

/// Computes `traffic_light_position.y` (`px`) for a given titlebar height so that
/// `gpui_platform_macos` (`container_height = 14.0 + 2 * y`) vertically centers the 14px traffic lights.
#[inline]
#[must_use]
pub const fn macos_traffic_light_y_px(titlebar_height_px: f32) -> f32 {
    let y = (titlebar_height_px - CREO_MACOS_TRAFFIC_LIGHT_BUTTON_HEIGHT_PX) * 0.5;
    if y < 0.0 { 0.0 } else { y }
}

/// Platform-parameterized builder behind [`creo_titlebar_options`] and [`creo_titlebar_options_with_height`].
#[must_use]
pub fn creo_titlebar_options_for_os(
    title: impl Into<SharedString>,
    titlebar_height_px: f32,
    is_macos: bool,
) -> TitlebarOptions {
    if is_macos {
        TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            traffic_light_position: Some(point(
                logical_px(CREO_MACOS_TRAFFIC_LIGHT_X_PX),
                logical_px(macos_traffic_light_y_px(titlebar_height_px)),
            )),
        }
    } else {
        TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: false,
            traffic_light_position: None,
        }
    }
}

/// Construct `gpui::TitlebarOptions` tuned for [`CreoTitlebar`] at [`CREO_TITLEBAR_HEIGHT_PX`] (`34px`).
///
/// - **macOS**: `appears_transparent: true`, `traffic_light_position: Some(point(px(12.0), px(10.0)))`
/// - **Windows / Linux**: `appears_transparent: false`, `traffic_light_position: None`
#[must_use]
pub fn creo_titlebar_options(title: impl Into<SharedString>) -> TitlebarOptions {
    creo_titlebar_options_for_os(title, CREO_TITLEBAR_HEIGHT_PX, cfg!(target_os = "macos"))
}

/// Construct `gpui::TitlebarOptions` tuned for [`CreoTitlebar`] with a custom logical height (`px`).
#[must_use]
pub fn creo_titlebar_options_with_height(
    title: impl Into<SharedString>,
    titlebar_height_px: f32,
) -> TitlebarOptions {
    creo_titlebar_options_for_os(title, titlebar_height_px, cfg!(target_os = "macos"))
}

/// Whether live toggling of "Always on Top" window floating level is supported on the current OS.
#[inline]
#[must_use]
pub const fn supports_window_always_on_top() -> bool {
    cfg!(target_os = "macos")
}

/// Toggle the current desktop application's active window between floating (`Always on Top`)
/// and normal z-order without `unsafe` FFI.
///
/// - **macOS**: Switches `NSWindow::setLevel` between `NSFloatingWindowLevel` (`3`) and
///   `NSNormalWindowLevel` (`0`) on `keyWindow -> mainWindow -> windows().firstObject()`.
/// - **Other platforms / non-main thread / no window**: No-op returning `false`.
pub fn set_window_always_on_top(pinned: bool) -> bool {
    #[cfg(target_os = "macos")]
    {
        use objc2::MainThreadMarker;
        use objc2_app_kit::{NSApplication, NSFloatingWindowLevel, NSNormalWindowLevel};

        let Some(mtm) = MainThreadMarker::new() else {
            return false;
        };
        let app = NSApplication::sharedApplication(mtm);
        let Some(window) = app
            .keyWindow()
            .or_else(|| app.mainWindow())
            .or_else(|| app.windows().firstObject())
        else {
            return false;
        };
        let level = if pinned {
            NSFloatingWindowLevel
        } else {
            NSNormalWindowLevel
        };
        window.setLevel(level);
        true
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = pinned;
        false
    }
}

/// Unified top titlebar / toolbar strip for `CreoEdgeShell::up_edge`.
#[derive(IntoElement)]
pub struct CreoTitlebar {
    id: ElementId,
    height_px: f32,
    title: Option<SharedString>,
    left_items: SmallVec<[AnyElement; 4]>,
    center_items: SmallVec<[AnyElement; 2]>,
    right_items: SmallVec<[AnyElement; 4]>,
}

impl CreoTitlebar {
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: ElementId::Name("creo-titlebar".into()),
            height_px: CREO_TITLEBAR_HEIGHT_PX,
            title: None,
            left_items: SmallVec::new(),
            center_items: SmallVec::new(),
            right_items: SmallVec::new(),
        }
    }

    /// Resolve the active platform's left traffic-light / edge inset (`Pixels`) for `is_fullscreen`.
    #[must_use]
    pub const fn platform_traffic_light_inset(is_fullscreen: bool) -> Pixels {
        logical_px(titlebar_left_inset_px(
            cfg!(target_os = "macos"),
            is_fullscreen,
        ))
    }

    /// Override the `ElementId` of the titlebar surface (defaults to `"creo-titlebar"`).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Override the titlebar logical height in pixels (defaults to [`CREO_TITLEBAR_HEIGHT_PX`] = `34.0`).
    #[must_use]
    pub fn height(mut self, height_px: f32) -> Self {
        self.height_px = if height_px.is_finite() && height_px > 0.0 {
            height_px
        } else {
            CREO_TITLEBAR_HEIGHT_PX
        };
        self
    }

    /// Display a compact semibold application/window title before the left action slot.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set the left action slot content (immediately right of the title / traffic lights).
    #[must_use]
    pub fn left(mut self, element: impl IntoElement) -> Self {
        self.left_items.clear();
        self.left_items.push(element.into_any_element());
        self
    }

    /// Append an action element to the left slot (e.g. left sidebar toggle `CreoTitlebarButton`).
    #[must_use]
    pub fn left_child(mut self, element: impl IntoElement) -> Self {
        self.left_items.push(element.into_any_element());
        self
    }

    /// Append multiple elements to the left slot.
    #[must_use]
    pub fn left_children(mut self, elements: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.left_items
            .extend(elements.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Set the center slot content (e.g. workspace switcher or command bar).
    #[must_use]
    pub fn center(mut self, element: impl IntoElement) -> Self {
        self.center_items.clear();
        self.center_items.push(element.into_any_element());
        self
    }

    /// Append an element to the center slot.
    #[must_use]
    pub fn center_child(mut self, element: impl IntoElement) -> Self {
        self.center_items.push(element.into_any_element());
        self
    }

    /// Set the right action slot content (pinned to the trailing edge).
    #[must_use]
    pub fn right(mut self, element: impl IntoElement) -> Self {
        self.right_items.clear();
        self.right_items.push(element.into_any_element());
        self
    }

    /// Append an action element to the right slot (e.g. right drawer toggle `CreoTitlebarButton`).
    #[must_use]
    pub fn right_child(mut self, element: impl IntoElement) -> Self {
        self.right_items.push(element.into_any_element());
        self
    }

    /// Append multiple elements to the right slot.
    #[must_use]
    pub fn right_children(mut self, elements: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.right_items
            .extend(elements.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Default for CreoTitlebar {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for CreoTitlebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme();
        let left_inset_px =
            titlebar_left_inset_px(cfg!(target_os = "macos"), window.is_fullscreen());

        let mut bar = apply_creo_ui_font(
            div()
                .id(self.id)
                .window_control_area(WindowControlArea::Drag)
                .w_full()
                .h(logical_px(self.height_px))
                .flex_shrink_0()
                .pl(logical_px(left_inset_px))
                .pr(logical_px(CREO_TITLEBAR_DEFAULT_INSET_PX))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(logical_px(tokens::SPACING_S))
                .bg(to_rgba(theme.surface_bg_subtle))
                .text_color(to_rgba(theme.text_primary))
                .border_b_1()
                .border_color(to_rgba(theme.surface_border_subtle)),
            window,
            cx,
        );

        let has_leading = self.title.is_some() || !self.left_items.is_empty();
        if has_leading {
            let mut leading = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(logical_px(tokens::SPACING_S))
                .flex_shrink_0();

            if let Some(title) = self.title {
                leading = leading.child(
                    div()
                        .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                        .line_height(logical_px(
                            tokens::TYPOGRAPHY_SIZE_XS * tokens::TYPOGRAPHY_LINE_HEIGHT_TIGHT,
                        ))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(to_rgba(theme.text_primary))
                        .whitespace_nowrap()
                        .child(title),
                );
            }

            if !self.left_items.is_empty() {
                leading = leading.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(logical_px(tokens::LAYOUT_GAP_TIGHT))
                        .children(self.left_items),
                );
            }

            bar = bar.child(leading);
        }

        if !self.center_items.is_empty() {
            bar = bar.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap(logical_px(tokens::LAYOUT_GAP_TIGHT))
                    .children(self.center_items),
            );
        } else {
            bar = bar.child(div().flex_1().h_full());
        }

        if !self.right_items.is_empty() {
            bar = bar.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_end()
                    .gap(logical_px(tokens::LAYOUT_GAP_TIGHT))
                    .flex_shrink_0()
                    .children(self.right_items),
            );
        }

        bar
    }
}

type TitlebarButtonClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Compact `26×26px` (`6px` radius) icon toggle/action button designed for [`CreoTitlebar`].
///
/// Automatically sets `.occlude()` (`HitboxBehavior::BlockMouse`) and stops left-mouse-down propagation
/// so clicks are never swallowed by the parent titlebar's `WindowControlArea::Drag` hitbox.
#[derive(IntoElement)]
pub struct CreoTitlebarButton {
    id: ElementId,
    icon: CreoIconName,
    icon_size: CreoIconSize,
    size_px: f32,
    active: bool,
    disabled: bool,
    aria_label: Option<SharedString>,
    on_click: Option<TitlebarButtonClickHandler>,
}

impl CreoTitlebarButton {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, icon: CreoIconName) -> Self {
        Self {
            id: id.into(),
            icon,
            icon_size: CreoIconSize::M,
            size_px: CREO_TITLEBAR_BUTTON_SIZE_PX,
            active: false,
            disabled: false,
            aria_label: None,
            on_click: None,
        }
    }

    /// Highlight the button in brand active state (e.g. when the corresponding sidebar/drawer is open).
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn icon_size(mut self, size: CreoIconSize) -> Self {
        self.icon_size = size;
        self
    }

    /// Override the square button dimension in logical pixels (defaults to `26.0`, e.g. `28.0`).
    #[must_use]
    pub fn size_px(mut self, size_px: f32) -> Self {
        if size_px.is_finite() && size_px >= tokens::LAYOUT_TARGET_HIT {
            self.size_px = size_px;
        }
        self
    }

    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for CreoTitlebarButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme();
        let label = self
            .aria_label
            .unwrap_or_else(|| SharedString::from(self.icon.as_str()));

        let (bg, hover_bg, pressed_bg, fg, border) = if self.active {
            (
                to_rgba(theme.brand_primary_subtle),
                to_rgba(theme.surface_bg_emphasis),
                to_rgba(theme.surface_surface),
                readable_brand_text(&theme, theme.brand_primary_subtle),
                to_rgba(theme.brand_primary).alpha(0.35),
            )
        } else {
            (
                to_rgba(theme.surface_bg_subtle).alpha(0.0),
                to_rgba(theme.surface_bg_emphasis),
                to_rgba(theme.surface_surface),
                to_rgba(theme.text_secondary),
                to_rgba(theme.surface_border_subtle).alpha(0.0),
            )
        };
        let focus_ring = to_rgba(theme.focus_ring_color);

        let mut btn = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(label)
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .w(logical_px(self.size_px))
            .h(logical_px(self.size_px))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(logical_px(CREO_TITLEBAR_BUTTON_RADIUS_PX))
            .bg(bg)
            .border_1()
            .border_color(border)
            .child(CreoIcon::new(self.icon).size(self.icon_size).color(fg));

        if self.disabled {
            btn = btn.opacity(0.45).cursor(CursorStyle::Arrow);
        } else {
            btn = btn
                .focusable()
                .tab_stop(true)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .active(move |s| s.bg(pressed_bg))
                .focus_visible(move |s| s.border_2().border_color(focus_ring));

            if let Some(handler) = self.on_click {
                btn = btn.on_click(handler);
            }
        }

        btn
    }
}

#[cfg(test)]
mod tests {
    use creo_ui::CreoTheme;
    use gpui::px;

    use super::*;
    use crate::theme::wcag_contrast_ratio;

    #[test]
    fn titlebar_left_inset_reserves_traffic_lights_only_on_windowed_macos() {
        assert_eq!(titlebar_left_inset_px(true, false), 76.0);
        assert_eq!(titlebar_left_inset_px(true, true), 12.0);
        assert_eq!(titlebar_left_inset_px(false, false), 12.0);
        assert_eq!(titlebar_left_inset_px(false, true), 12.0);

        let expected_fullscreen = px(12.0);
        assert_eq!(
            CreoTitlebar::platform_traffic_light_inset(true),
            expected_fullscreen
        );
        let expected_windowed = if cfg!(target_os = "macos") {
            px(76.0)
        } else {
            px(12.0)
        };
        assert_eq!(
            CreoTitlebar::platform_traffic_light_inset(false),
            expected_windowed
        );
    }

    #[test]
    fn always_on_top_capability_matches_platform_and_non_main_thread_is_safe() {
        assert_eq!(supports_window_always_on_top(), cfg!(target_os = "macos"));
        let handle = std::thread::spawn(|| set_window_always_on_top(true));
        assert!(
            !handle.join().expect("thread should not panic"),
            "non-main thread must safely return false"
        );
    }

    #[test]
    fn macos_traffic_light_y_matches_gpui_platform_macos_container_formula() {
        // gpui_platform_macos-0.3.0/src/window.rs:755:
        // container_height = button_height (14.0) + traffic_light_position.y * 2.0
        let y_34 = macos_traffic_light_y_px(34.0);
        assert_eq!(y_34, 10.0);
        assert_eq!(
            CREO_MACOS_TRAFFIC_LIGHT_BUTTON_HEIGHT_PX + y_34 + y_34,
            34.0
        );

        let y_36 = macos_traffic_light_y_px(36.0);
        assert_eq!(y_36, 11.0);
        assert_eq!(
            CREO_MACOS_TRAFFIC_LIGHT_BUTTON_HEIGHT_PX + y_36 + y_36,
            36.0
        );

        // Degenerate tiny height clamps cleanly to 0.0 without going negative.
        assert_eq!(macos_traffic_light_y_px(10.0), 0.0);
    }

    #[test]
    fn creo_titlebar_options_adapts_cleanly_between_macos_and_non_macos() {
        let mac_opts = creo_titlebar_options_for_os("Vantage Point", CREO_TITLEBAR_HEIGHT_PX, true);
        assert_eq!(mac_opts.title.as_deref(), Some("Vantage Point"));
        assert!(mac_opts.appears_transparent);
        assert_eq!(
            mac_opts.traffic_light_position,
            Some(point(px(12.0), px(10.0)))
        );

        let win_opts =
            creo_titlebar_options_for_os("Vantage Point", CREO_TITLEBAR_HEIGHT_PX, false);
        assert_eq!(win_opts.title.as_deref(), Some("Vantage Point"));
        assert!(!win_opts.appears_transparent);
        assert_eq!(win_opts.traffic_light_position, None);

        let host_opts = creo_titlebar_options("Creo Inspector");
        assert_eq!(host_opts.title.as_deref(), Some("Creo Inspector"));
        assert_eq!(host_opts.appears_transparent, cfg!(target_os = "macos"));
    }

    #[test]
    fn titlebar_and_button_builders_handle_slots_and_contrast_across_all_eight_themes() {
        let tb = CreoTitlebar::new()
            .id("vp-titlebar")
            .height(36.0)
            .title("Vantage Point")
            .left_child(CreoTitlebarButton::new(
                "toggle-left",
                CreoIconName::SidebarLeft,
            ))
            .center(div())
            .right_child(
                CreoTitlebarButton::new("toggle-right", CreoIconName::SidebarRight).active(true),
            );
        assert_eq!(tb.height_px, 36.0);
        assert_eq!(tb.title.as_deref(), Some("Vantage Point"));
        assert_eq!(tb.left_items.len(), 1);
        assert_eq!(tb.center_items.len(), 1);
        assert_eq!(tb.right_items.len(), 1);

        // Invalid height falls back to default 34.0px.
        assert_eq!(
            CreoTitlebar::default().height(f32::NAN).height_px,
            CREO_TITLEBAR_HEIGHT_PX
        );

        // Active & inactive icon foregrounds maintain crisp contrast across all 8 Creo themes.
        for theme in &CreoTheme::ALL {
            let active_fg = readable_brand_text(theme, theme.brand_primary_subtle);
            let active_ratio = wcag_contrast_ratio(active_fg, to_rgba(theme.brand_primary_subtle));
            assert!(
                active_ratio >= 4.5,
                "theme {} active CreoTitlebarButton contrast {:.2} < 4.5",
                theme.id,
                active_ratio
            );

            let inactive_ratio = wcag_contrast_ratio(
                to_rgba(theme.text_secondary),
                to_rgba(theme.surface_bg_subtle),
            );
            assert!(
                inactive_ratio >= 3.0,
                "theme {} inactive CreoTitlebarButton icon contrast {:.2} < 3.0",
                theme.id,
                inactive_ratio
            );
        }
    }
}
