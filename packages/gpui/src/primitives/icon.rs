//! Built-in 256×256 vector icon primitive (`CreoIcon` / `CreoIconName` / `CreoIconSize`) backed by GPUI `Svg::data`.

use std::sync::Arc;

use creo_ui::tokens::Rgb;
use gpui::{
    App, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, Pixels, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, svg,
};

use crate::theme::{CreoAppThemeExt, logical_px, to_hsla};

/// Built-in Creo GPUI vector icon catalog (30 glyphs on a 256×256 grid).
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
    Warning,
    Info,
}

impl CreoIconName {
    /// Complete slice of all 30 built-in icons.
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
        Self::Warning,
        Self::Info,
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
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }

    /// Embedded 256×256 SVG bytes suitable for `gpui::svg().data(...)`.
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
            Self::Warning => SVG_WARNING,
            Self::Info => SVG_INFO,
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self
            .color
            .unwrap_or_else(|| to_hsla(cx.creo_theme().text_secondary));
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

const SVG_SIDEBAR_LEFT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><rect x="32" y="40" width="192" height="176" rx="16" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/><line x1="92" y1="40" x2="92" y2="216" stroke="#000000" stroke-width="18"/></svg>"##;
const SVG_SIDEBAR_RIGHT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><rect x="32" y="40" width="192" height="176" rx="16" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/><line x1="164" y1="40" x2="164" y2="216" stroke="#000000" stroke-width="18"/></svg>"##;
const SVG_CHEVRON_RIGHT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><polyline points="96 48 176 128 96 208" fill="none" stroke="#000000" stroke-width="20" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const SVG_CHEVRON_DOWN: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><polyline points="48 96 128 176 208 96" fill="none" stroke="#000000" stroke-width="20" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const SVG_CHEVRON_LEFT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><polyline points="160 48 80 128 160 208" fill="none" stroke="#000000" stroke-width="20" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const SVG_CHEVRON_UP: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><polyline points="48 160 128 80 208 160" fill="none" stroke="#000000" stroke-width="20" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const SVG_PLUS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><line x1="40" y1="128" x2="216" y2="128" stroke="#000000" stroke-width="20" stroke-linecap="round"/><line x1="128" y1="40" x2="128" y2="216" stroke="#000000" stroke-width="20" stroke-linecap="round"/></svg>"##;
const SVG_CLOSE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><line x1="56" y1="56" x2="200" y2="200" stroke="#000000" stroke-width="20" stroke-linecap="round"/><line x1="200" y1="56" x2="56" y2="200" stroke="#000000" stroke-width="20" stroke-linecap="round"/></svg>"##;
const SVG_CHECK: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><polyline points="44 136 98 190 212 72" fill="none" stroke="#000000" stroke-width="20" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const SVG_SEARCH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><circle cx="112" cy="112" r="68" fill="none" stroke="#000000" stroke-width="18"/><line x1="162" y1="162" x2="220" y2="220" stroke="#000000" stroke-width="20" stroke-linecap="round"/></svg>"##;
const SVG_DOTS_HORIZONTAL: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><circle cx="56" cy="128" r="18" fill="#000000"/><circle cx="128" cy="128" r="18" fill="#000000"/><circle cx="200" cy="128" r="18" fill="#000000"/></svg>"##;
const SVG_CHAT: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><path d="M60 52 H212 A16 16 0 0 1 228 68 V172 A16 16 0 0 1 212 188 H92 L44 224 V68 A16 16 0 0 1 60 52 Z" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/></svg>"##;
const SVG_SEND: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><polygon points="224 128 36 36 74 128 36 220 224 128" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/><line x1="74" y1="128" x2="224" y2="128" stroke="#000000" stroke-width="18" stroke-linecap="round"/></svg>"##;
const SVG_MICROPHONE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><rect x="96" y="32" width="64" height="112" rx="32" fill="none" stroke="#000000" stroke-width="18"/><path d="M56 120 A72 72 0 0 0 200 120" fill="none" stroke="#000000" stroke-width="18" stroke-linecap="round"/><line x1="128" y1="192" x2="128" y2="228" stroke="#000000" stroke-width="18" stroke-linecap="round"/><line x1="92" y1="228" x2="164" y2="228" stroke="#000000" stroke-width="18" stroke-linecap="round"/></svg>"##;
const SVG_TERMINAL: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><rect x="28" y="44" width="200" height="168" rx="16" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/><polyline points="68 96 108 128 68 160" fill="none" stroke="#000000" stroke-width="18" stroke-linecap="round" stroke-linejoin="round"/><line x1="124" y1="160" x2="188" y2="160" stroke="#000000" stroke-width="18" stroke-linecap="round"/></svg>"##;
const SVG_GLOBE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><circle cx="128" cy="128" r="92" fill="none" stroke="#000000" stroke-width="18"/><ellipse cx="128" cy="128" rx="40" ry="92" fill="none" stroke="#000000" stroke-width="16"/><line x1="36" y1="128" x2="220" y2="128" stroke="#000000" stroke-width="16"/><line x1="48" y1="84" x2="208" y2="84" stroke="#000000" stroke-width="16"/><line x1="48" y1="172" x2="208" y2="172" stroke="#000000" stroke-width="16"/></svg>"##;
const SVG_GEAR: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><circle cx="128" cy="128" r="34" fill="none" stroke="#000000" stroke-width="18"/><circle cx="128" cy="128" r="68" fill="none" stroke="#000000" stroke-width="18"/><path d="M128 28 V50 M128 206 V228 M28 128 H50 M206 128 H228 M57 57 L73 73 M183 183 L199 199 M199 57 L183 73 M73 183 L57 199" fill="none" stroke="#000000" stroke-width="20" stroke-linecap="round"/></svg>"##;
const SVG_FOLDER: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><path d="M32 68 A16 16 0 0 1 48 52 H100 L122 76 H208 A16 16 0 0 1 224 92 V192 A16 16 0 0 1 208 208 H48 A16 16 0 0 1 32 192 Z" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/></svg>"##;
const SVG_FOLDER_OPEN: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><path d="M32 192 V68 A16 16 0 0 1 48 52 H100 L122 76 H196 A16 16 0 0 1 212 92 V112 M32 192 L58 116 H228 L202 192 A12 12 0 0 1 190 202 H44 A12 12 0 0 1 32 192 Z" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/></svg>"##;
const SVG_FILE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><path d="M56 36 H152 L200 84 V208 A12 12 0 0 1 188 220 H56 A12 12 0 0 1 44 208 V48 A12 12 0 0 1 56 36 Z" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/><polyline points="148 36 148 88 200 88" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/></svg>"##;
const SVG_GIT_BRANCH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><circle cx="72" cy="64" r="22" fill="none" stroke="#000000" stroke-width="18"/><circle cx="72" cy="192" r="22" fill="none" stroke="#000000" stroke-width="18"/><circle cx="184" cy="84" r="22" fill="none" stroke="#000000" stroke-width="18"/><line x1="72" y1="86" x2="72" y2="170" stroke="#000000" stroke-width="18"/><path d="M184 106 V120 A28 28 0 0 1 156 148 H100 A28 28 0 0 0 72 170" fill="none" stroke="#000000" stroke-width="18"/></svg>"##;
const SVG_SLIDERS: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><line x1="40" y1="68" x2="216" y2="68" stroke="#000000" stroke-width="18" stroke-linecap="round"/><circle cx="156" cy="68" r="18" fill="#000000"/><line x1="40" y1="128" x2="216" y2="128" stroke="#000000" stroke-width="18" stroke-linecap="round"/><circle cx="92" cy="128" r="18" fill="#000000"/><line x1="40" y1="188" x2="216" y2="188" stroke="#000000" stroke-width="18" stroke-linecap="round"/><circle cx="168" cy="188" r="18" fill="#000000"/></svg>"##;
const SVG_CPU: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><rect x="64" y="64" width="128" height="128" rx="14" fill="none" stroke="#000000" stroke-width="18"/><rect x="102" y="102" width="52" height="52" rx="6" fill="none" stroke="#000000" stroke-width="16"/><path d="M96 32 V64 M160 32 V64 M96 192 V224 M160 192 V224 M32 96 H64 M32 160 H64 M192 96 H224 M192 160 H224" fill="none" stroke="#000000" stroke-width="18" stroke-linecap="round"/></svg>"##;
const SVG_COPY: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><rect x="88" y="88" width="124" height="124" rx="14" fill="none" stroke="#000000" stroke-width="18"/><path d="M168 88 V56 A14 14 0 0 0 154 42 H56 A14 14 0 0 0 42 56 V154 A14 14 0 0 0 56 168 H88" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/></svg>"##;
const SVG_TRASH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><line x1="40" y1="68" x2="216" y2="68" stroke="#000000" stroke-width="18" stroke-linecap="round"/><path d="M92 68 V44 A12 12 0 0 1 104 32 H152 A12 12 0 0 1 164 44 V68" fill="none" stroke="#000000" stroke-width="18"/><path d="M60 68 L72 208 A14 14 0 0 0 86 220 H170 A14 14 0 0 0 184 208 L196 68" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/><line x1="106" y1="108" x2="106" y2="180" stroke="#000000" stroke-width="16" stroke-linecap="round"/><line x1="150" y1="108" x2="150" y2="180" stroke="#000000" stroke-width="16" stroke-linecap="round"/></svg>"##;
const SVG_REFRESH: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><path d="M208 128 A80 80 0 1 1 184 71" fill="none" stroke="#000000" stroke-width="18" stroke-linecap="round"/><polyline points="196 36 196 80 152 80" fill="none" stroke="#000000" stroke-width="18" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const SVG_EXTERNAL_LINK: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><path d="M188 136 V200 A16 16 0 0 1 172 216 H56 A16 16 0 0 1 40 200 V84 A16 16 0 0 1 56 68 H120" fill="none" stroke="#000000" stroke-width="18" stroke-linecap="round" stroke-linejoin="round"/><polyline points="156 40 216 40 216 100" fill="none" stroke="#000000" stroke-width="18" stroke-linecap="round" stroke-linejoin="round"/><line x1="120" y1="136" x2="216" y2="40" stroke="#000000" stroke-width="18" stroke-linecap="round"/></svg>"##;
const SVG_SPARKLES: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><path d="M116 32 L134 94 L196 112 L134 130 L116 192 L98 130 L36 112 L98 94 Z" fill="none" stroke="#000000" stroke-width="16" stroke-linejoin="round"/><path d="M196 156 L206 184 L234 194 L206 204 L196 232 L186 204 L158 194 L186 184 Z" fill="#000000"/></svg>"##;
const SVG_WARNING: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><path d="M114 42 A16 16 0 0 1 142 42 L222 192 A16 16 0 0 1 208 216 H48 A16 16 0 0 1 34 192 Z" fill="none" stroke="#000000" stroke-width="18" stroke-linejoin="round"/><line x1="128" y1="98" x2="128" y2="148" stroke="#000000" stroke-width="18" stroke-linecap="round"/><circle cx="128" cy="180" r="11" fill="#000000"/></svg>"##;
const SVG_INFO: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="#000000"><circle cx="128" cy="128" r="92" fill="none" stroke="#000000" stroke-width="18"/><line x1="128" y1="118" x2="128" y2="176" stroke="#000000" stroke-width="18" stroke-linecap="round"/><circle cx="128" cy="84" r="11" fill="#000000"/></svg>"##;

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use gpui::px;

    use super::*;

    #[test]
    fn all_thirty_icons_have_valid_256_svg_bytes_and_unique_names() {
        assert_eq!(CreoIconName::ALL.len(), 30);
        let mut names = HashSet::new();
        for &icon in CreoIconName::ALL {
            let name = icon.as_str();
            assert!(!name.is_empty());
            assert!(
                names.insert(name),
                "duplicate CreoIconName::as_str() `{name}`"
            );

            let svg = std::str::from_utf8(icon.svg_bytes())
                .unwrap_or_else(|e| panic!("icon `{name}` svg_bytes not valid UTF-8: {e}"));
            assert!(svg.contains("<svg"), "icon `{name}` missing <svg");
            assert!(
                svg.contains("viewBox=\"0 0 256 256\""),
                "icon `{name}` missing 256x256 viewBox"
            );
            let has_shape = [
                "<path",
                "<circle",
                "<rect",
                "<polyline",
                "<line",
                "<ellipse",
                "<polygon",
            ]
            .iter()
            .any(|tag| svg.contains(tag));
            assert!(has_shape, "icon `{name}` missing vector shape element");
            assert!(
                svg.trim_end().ends_with("</svg>"),
                "icon `{name}` not closed with </svg>"
            );
        }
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
