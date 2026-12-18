//! Built-in 256×256 Phosphor vector icon primitive (`CreoIcon` / `CreoIconName` / `CreoIconSize`) backed by GPUI `Svg::data`.
//!
//! Embedded SVG path data is derived from official Phosphor Icons (`@phosphor-icons/core`, 256×256 grid):
//! - Copyright (c) 2020 Helena Zhang, Tobias Fried (https://phosphoricons.com)
//! - License: MIT (https://github.com/phosphor-icons/core/blob/main/LICENSE)
//!
//! All embedded SVGs normalize `fill="#000000"` so `usvg` / `resvg` rasterizes a 100% opaque alpha mask,
//! which GPUI tints dynamically with `CreoTheme` colors via `svg().data(...).text_color(...)`.
// Action: mem_1Chu5zPknJXaEB33kyTURS

use std::sync::Arc;

use creo_ui::tokens::Rgb;
use gpui::{
    App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, svg,
};

use crate::theme::{CreoAppThemeExt, logical_px, to_hsla};

/// Official Phosphor Icons catalog (69 glyphs on a 256×256 grid, MIT License).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CreoIconName {
    SidebarLeft,
    SidebarRight,
    ChevronRight,
    ChevronDown,
    ChevronLeft,
    ChevronUp,
    Plus,
    Close,
    Check,
    Search,
    DotsHorizontal,
    Chat,
    Send,
    Microphone,
    Terminal,
    Globe,
    Gear,
    Folder,
    FolderOpen,
    File,
    GitBranch,
    Sliders,
    Cpu,
    Copy,
    Trash,
    Refresh,
    ExternalLink,
    Sparkles,
    Palette,
    Warning,
    Info,
    TreeStructure,
    GlobeHemisphereWest,
    Tray,
    Magnet,
    MagnetFill,
    GearSix,
    ArrowsClockwise,
    PushPin,
    PushPinFill,
    Robot,
    Play,
    Pause,
    Stop,
    Record,
    GitPullRequest,
    Code,
    Browser,
    FileText,
    Envelope,
    Link,
    Wrench,
    Star,
    StarFill,
    Compass,
    Flask,
    PencilSimple,
    List,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    CheckCircle,
    Crosshair,
    Eye,
    Faders,
    PlugsConnected,
    Devices,
    Usb,
    PianoKeys,
}

impl CreoIconName {
    /// Complete slice of all 69 built-in Phosphor icons.
    pub const ALL: &'static [Self] = &[
        Self::SidebarLeft,
        Self::SidebarRight,
        Self::ChevronRight,
        Self::ChevronDown,
        Self::ChevronLeft,
        Self::ChevronUp,
        Self::Plus,
        Self::Close,
        Self::Check,
        Self::Search,
        Self::DotsHorizontal,
        Self::Chat,
        Self::Send,
        Self::Microphone,
        Self::Terminal,
        Self::Globe,
        Self::Gear,
        Self::Folder,
        Self::FolderOpen,
        Self::File,
        Self::GitBranch,
        Self::Sliders,
        Self::Cpu,
        Self::Copy,
        Self::Trash,
        Self::Refresh,
        Self::ExternalLink,
        Self::Sparkles,
        Self::Palette,
        Self::Warning,
        Self::Info,
        Self::TreeStructure,
        Self::GlobeHemisphereWest,
        Self::Tray,
        Self::Magnet,
        Self::MagnetFill,
        Self::GearSix,
        Self::ArrowsClockwise,
        Self::PushPin,
        Self::PushPinFill,
        Self::Robot,
        Self::Play,
        Self::Pause,
        Self::Stop,
        Self::Record,
        Self::GitPullRequest,
        Self::Code,
        Self::Browser,
        Self::FileText,
        Self::Envelope,
        Self::Link,
        Self::Wrench,
        Self::Star,
        Self::StarFill,
        Self::Compass,
        Self::Flask,
        Self::PencilSimple,
        Self::List,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::ArrowLeft,
        Self::ArrowRight,
        Self::CheckCircle,
        Self::Crosshair,
        Self::Eye,
        Self::Faders,
        Self::PlugsConnected,
        Self::Devices,
        Self::Usb,
        Self::PianoKeys,
    ];

    /// Stable kebab-case identifier for diagnostics and icon pickers.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SidebarLeft => "sidebar-left",
            Self::SidebarRight => "sidebar-right",
            Self::ChevronRight => "chevron-right",
            Self::ChevronDown => "chevron-down",
            Self::ChevronLeft => "chevron-left",
            Self::ChevronUp => "chevron-up",
            Self::Plus => "plus",
            Self::Close => "close",
            Self::Check => "check",
            Self::Search => "search",
            Self::DotsHorizontal => "dots-horizontal",
            Self::Chat => "chat",
            Self::Send => "send",
            Self::Microphone => "microphone",
            Self::Terminal => "terminal",
            Self::Globe => "globe",
            Self::Gear => "gear",
            Self::Folder => "folder",
            Self::FolderOpen => "folder-open",
            Self::File => "file",
            Self::GitBranch => "git-branch",
            Self::Sliders => "sliders",
            Self::Cpu => "cpu",
            Self::Copy => "copy",
            Self::Trash => "trash",
            Self::Refresh => "refresh",
            Self::ExternalLink => "external-link",
            Self::Sparkles => "sparkles",
            Self::Palette => "palette",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::TreeStructure => "tree-structure",
            Self::GlobeHemisphereWest => "globe-hemisphere-west",
            Self::Tray => "tray",
            Self::Magnet => "magnet",
            Self::MagnetFill => "magnet-fill",
            Self::GearSix => "gear-six",
            Self::ArrowsClockwise => "arrows-clockwise",
            Self::PushPin => "push-pin",
            Self::PushPinFill => "push-pin-fill",
            Self::Robot => "robot",
            Self::Play => "play",
            Self::Pause => "pause",
            Self::Stop => "stop",
            Self::Record => "record",
            Self::GitPullRequest => "git-pull-request",
            Self::Code => "code",
            Self::Browser => "browser",
            Self::FileText => "file-text",
            Self::Envelope => "envelope",
            Self::Link => "link",
            Self::Wrench => "wrench",
            Self::Star => "star",
            Self::StarFill => "star-fill",
            Self::Compass => "compass",
            Self::Flask => "flask",
            Self::PencilSimple => "pencil-simple",
            Self::List => "list",
            Self::ArrowUp => "arrow-up",
            Self::ArrowDown => "arrow-down",
            Self::ArrowLeft => "arrow-left",
            Self::ArrowRight => "arrow-right",
            Self::CheckCircle => "check-circle",
            Self::Crosshair => "crosshair",
            Self::Eye => "eye",
            Self::Faders => "faders",
            Self::PlugsConnected => "plugs-connected",
            Self::Devices => "devices",
            Self::Usb => "usb",
            Self::PianoKeys => "piano-keys",
        }
    }

    /// Embedded 256×256 Phosphor SVG bytes (`fill="#000000"`) suitable for `gpui::svg().data(...)`.
    #[must_use]
    pub const fn svg_bytes(self) -> &'static [u8] {
        match self {
            Self::SidebarLeft => SVG_SIDEBAR_LEFT,
            Self::SidebarRight => SVG_SIDEBAR_RIGHT,
            Self::ChevronRight => SVG_CHEVRON_RIGHT,
            Self::ChevronDown => SVG_CHEVRON_DOWN,
            Self::ChevronLeft => SVG_CHEVRON_LEFT,
            Self::ChevronUp => SVG_CHEVRON_UP,
            Self::Plus => SVG_PLUS,
            Self::Close => SVG_CLOSE,
            Self::Check => SVG_CHECK,
            Self::Search => SVG_SEARCH,
            Self::DotsHorizontal => SVG_DOTS_HORIZONTAL,
            Self::Chat => SVG_CHAT,
            Self::Send => SVG_SEND,
            Self::Microphone => SVG_MICROPHONE,
            Self::Terminal => SVG_TERMINAL,
            Self::Globe => SVG_GLOBE,
            Self::Gear => SVG_GEAR,
            Self::Folder => SVG_FOLDER,
            Self::FolderOpen => SVG_FOLDER_OPEN,
            Self::File => SVG_FILE,
            Self::GitBranch => SVG_GIT_BRANCH,
            Self::Sliders => SVG_SLIDERS,
            Self::Cpu => SVG_CPU,
            Self::Copy => SVG_COPY,
            Self::Trash => SVG_TRASH,
            Self::Refresh => SVG_REFRESH,
            Self::ExternalLink => SVG_EXTERNAL_LINK,
            Self::Sparkles => SVG_SPARKLES,
            Self::Palette => SVG_PALETTE,
            Self::Warning => SVG_WARNING,
            Self::Info => SVG_INFO,
            Self::TreeStructure => SVG_TREE_STRUCTURE,
            Self::GlobeHemisphereWest => SVG_GLOBE_HEMISPHERE_WEST,
            Self::Tray => SVG_TRAY,
            Self::Magnet => SVG_MAGNET,
            Self::MagnetFill => SVG_MAGNET_FILL,
            Self::GearSix => SVG_GEAR_SIX,
            Self::ArrowsClockwise => SVG_ARROWS_CLOCKWISE,
            Self::PushPin => SVG_PUSH_PIN,
            Self::PushPinFill => SVG_PUSH_PIN_FILL,
            Self::Robot => SVG_ROBOT,
            Self::Play => SVG_PLAY,
            Self::Pause => SVG_PAUSE,
            Self::Stop => SVG_STOP,
            Self::Record => SVG_RECORD,
            Self::GitPullRequest => SVG_GIT_PULL_REQUEST,
            Self::Code => SVG_CODE,
            Self::Browser => SVG_BROWSER,
            Self::FileText => SVG_FILE_TEXT,
            Self::Envelope => SVG_ENVELOPE,
            Self::Link => SVG_LINK,
            Self::Wrench => SVG_WRENCH,
            Self::Star => SVG_STAR,
            Self::StarFill => SVG_STAR_FILL,
            Self::Compass => SVG_COMPASS,
            Self::Flask => SVG_FLASK,
            Self::PencilSimple => SVG_PENCIL_SIMPLE,
            Self::List => SVG_LIST,
            Self::ArrowUp => SVG_ARROW_UP,
            Self::ArrowDown => SVG_ARROW_DOWN,
            Self::ArrowLeft => SVG_ARROW_LEFT,
            Self::ArrowRight => SVG_ARROW_RIGHT,
            Self::CheckCircle => SVG_CHECK_CIRCLE,
            Self::Crosshair => SVG_CROSSHAIR,
            Self::Eye => SVG_EYE,
            Self::Faders => SVG_FADERS,
            Self::PlugsConnected => SVG_PLUGS_CONNECTED,
            Self::Devices => SVG_DEVICES,
            Self::Usb => SVG_USB,
            Self::PianoKeys => SVG_PIANO_KEYS,
        }
    }
}

/// 5-tier icon size presets + custom `Pixels` escape hatch.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum CreoIconSize {
    Xs,
    S,
    #[default]
    M,
    L,
    Xl,
    Custom(Pixels),
}

impl CreoIconSize {
    #[must_use]
    pub const fn to_pixels(self) -> Pixels {
        match self {
            Self::Xs => logical_px(12.0),
            Self::S => logical_px(14.0),
            Self::M => logical_px(16.0),
            Self::L => logical_px(20.0),
            Self::Xl => logical_px(24.0),
            Self::Custom(px_val) => px_val,
        }
    }
}

#[derive(Clone)]
enum IconSource {
    Builtin(CreoIconName),
    Custom(Arc<[u8]>),
}

/// Vector icon element rendered via `gpui::svg().data(...)` and tinted by `CreoTheme`.
#[derive(IntoElement)]
pub struct CreoIcon {
    source: IconSource,
    size: CreoIconSize,
    color: Option<Hsla>,
    aria_label: Option<SharedString>,
    element_id: Option<ElementId>,
}

impl CreoIcon {
    #[must_use]
    pub const fn new(name: CreoIconName) -> Self {
        Self {
            source: IconSource::Builtin(name),
            size: CreoIconSize::M,
            color: None,
            aria_label: None,
            element_id: None,
        }
    }

    #[must_use]
    pub fn from_svg_bytes(bytes: impl Into<Arc<[u8]>>) -> Self {
        Self {
            source: IconSource::Custom(bytes.into()),
            size: CreoIconSize::M,
            color: None,
            aria_label: None,
            element_id: None,
        }
    }

    #[must_use]
    pub const fn size(mut self, size: CreoIconSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    #[must_use]
    pub fn rgb(mut self, rgb: Rgb) -> Self {
        self.color = Some(to_hsla(rgb));
        self
    }

    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.element_id = Some(id.into());
        self
    }
}

impl RenderOnce for CreoIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .color
            .unwrap_or_else(|| to_hsla(cx.creo_theme_for_window(window).text_secondary));
        let px_size = self.size.to_pixels();
        let bytes: &[u8] = match &self.source {
            IconSource::Builtin(name) => name.svg_bytes(),
            IconSource::Custom(data) => data,
        };

        let svg_el = svg()
            .data(bytes)
            .size(px_size)
            .flex_shrink_0()
            .text_color(color);

        if let Some(label) = self.aria_label {
            let id = self.element_id.unwrap_or_else(|| {
                ElementId::Name(SharedString::from(format!("creo-icon:{label}")))
            });
            div()
                .id(id)
                .role(Role::Image)
                .aria_label(label)
                .size(px_size)
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(svg_el)
                .into_any_element()
        } else {
            svg_el.into_any_element()
        }
    }
}

include!("icon_data.rs");

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use gpui::px;
    use resvg::{
        tiny_skia::{Pixmap, Transform},
        usvg::{Options, Tree},
    };

    use super::*;

    #[test]
    fn all_phosphor_icons_parse_and_rasterize_opaque_masks_in_resvg() {
        assert_eq!(CreoIconName::ALL.len(), 70);
        let opts = Options::default();
        let mut names = HashSet::new();

        for &icon in CreoIconName::ALL {
            let name = icon.as_str();
            assert!(!name.is_empty());
            assert!(
                names.insert(name),
                "duplicate CreoIconName::as_str() `{name}`"
            );

            let svg_str = std::str::from_utf8(icon.svg_bytes())
                .unwrap_or_else(|e| panic!("icon `{name}` svg_bytes not valid UTF-8: {e}"));
            assert!(
                svg_str.contains("viewBox=\"0 0 256 256\""),
                "icon `{name}` missing 256x256 viewBox"
            );
            assert!(
                svg_str.contains("fill=\"#000000\""),
                "icon `{name}` must normalize fill=#000000 for resvg mask"
            );
            assert!(
                !svg_str.contains("currentColor"),
                "icon `{name}` must not retain raw currentColor"
            );

            let tree = Tree::from_data(icon.svg_bytes(), &opts)
                .unwrap_or_else(|e| panic!("usvg failed to parse `{name}`: {e}"));
            assert_eq!(tree.size().width(), 256.0);
            assert_eq!(tree.size().height(), 256.0);

            let mut pixmap = Pixmap::new(32, 32).expect("32x32 pixmap");
            resvg::render(
                &tree,
                Transform::from_scale(32.0 / 256.0, 32.0 / 256.0),
                &mut pixmap.as_mut(),
            );
            let max_alpha = pixmap.pixels().iter().map(|p| p.alpha()).max().unwrap_or(0);
            assert_eq!(
                max_alpha, 255,
                "icon `{name}` failed to rasterize full-opacity mask (max_alpha={max_alpha})"
            );
        }
    }

    #[test]
    fn sidebar_left_and_right_are_horizontally_mirrored_in_rasterized_mask() {
        let opts = Options::default();
        let measure_lr = |icon: CreoIconName| -> (u64, u64) {
            let tree = Tree::from_data(icon.svg_bytes(), &opts).unwrap();
            let mut pixmap = Pixmap::new(32, 32).unwrap();
            resvg::render(
                &tree,
                Transform::from_scale(32.0 / 256.0, 32.0 / 256.0),
                &mut pixmap.as_mut(),
            );
            let mut left_ink = 0u64;
            let mut right_ink = 0u64;
            for y in 0..32usize {
                for x in 0..32usize {
                    let a = u64::from(pixmap.pixels()[y * 32 + x].alpha());
                    if x < 16 {
                        left_ink += a;
                    } else {
                        right_ink += a;
                    }
                }
            }
            (left_ink, right_ink)
        };

        let (ll, lr) = measure_lr(CreoIconName::SidebarLeft);
        let (rl, rr) = measure_lr(CreoIconName::SidebarRight);
        assert!(
            ll > lr,
            "SidebarLeft should have divider on left (ll={ll}, lr={lr})"
        );
        assert!(
            rr > rl,
            "SidebarRight should have divider on right (rl={rl}, rr={rr})"
        );
        assert!(
            ll.abs_diff(rr) <= 64,
            "mirrored left/right divider ink should match within AA rounding (ll={ll}, rr={rr})"
        );
        assert!(
            lr.abs_diff(rl) <= 64,
            "mirrored opposite-half ink should match within AA rounding (lr={lr}, rl={rl})"
        );
    }

    #[test]
    fn icon_sizes_map_to_expected_logical_pixels() {
        assert_eq!(CreoIconSize::Xs.to_pixels(), px(12.0));
        assert_eq!(CreoIconSize::S.to_pixels(), px(14.0));
        assert_eq!(CreoIconSize::M.to_pixels(), px(16.0));
        assert_eq!(CreoIconSize::L.to_pixels(), px(20.0));
        assert_eq!(CreoIconSize::Xl.to_pixels(), px(24.0));
        assert_eq!(CreoIconSize::Custom(px(32.0)).to_pixels(), px(32.0));
        assert_eq!(CreoIconSize::default(), CreoIconSize::M);
    }
}
