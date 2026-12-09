//! Avatar primitive matching Web `.creo-avatar` (`avatar.css`) & Swift `CreoAvatar`.
//!
//! Displays compact initials derived from a handle / display name plus an optional
//! `PresenceState` status ring dot (`Online / Grace / Reconnecting / Offline`).

use creo_ui::tokens;
use gpui::{
    App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    primitives::presence_dot::PresenceState,
    theme::{CreoAppThemeExt, logical_px, to_rgba},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoAvatarSize {
    S,
    #[default]
    M,
    L,
    Xl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoAvatarShape {
    #[default]
    Circle,
    Square,
}

/// Pure calculation: derive compact badge initials from a display name or handle.
///
/// - Multi-word ASCII/Latin (`"Mako Tanaka"`, `"@chronista-hub"`): first 2 word initials (`"MT"`, `"CH"`)
/// - Single ASCII word (`"mako"`): first 2 letters uppercased (`"MA"`)
/// - CJK / non-ASCII (`"まこ"`, `"クロニスタ"`): first 1 grapheme (`"ま"`, `"ク"`) so badge never overflows
#[must_use]
pub(crate) fn derive_avatar_initials(name: &str) -> String {
    let trimmed = name.trim().trim_start_matches('@').trim();
    if trimmed.is_empty() {
        return "?".to_owned();
    }

    if let Some(first_grapheme) = trimmed.graphemes(true).next()
        && !first_grapheme.is_ascii()
    {
        return first_grapheme.to_owned();
    }

    let words: Vec<&str> = trimmed
        .split(|c: char| c.is_whitespace() || c == '-' || c == '_' || c == '.')
        .filter(|w| !w.is_empty())
        .collect();

    if words.len() >= 2 {
        let mut out = String::with_capacity(2);
        for w in words.into_iter().take(2) {
            if let Some(g) = w.graphemes(true).next() {
                out.push_str(&g.to_uppercase());
            }
        }
        return out;
    }

    let single = words.first().copied().unwrap_or(trimmed);
    single
        .graphemes(true)
        .take(2)
        .map(str::to_uppercase)
        .collect()
}

/// Pure calculation: `(diameter_px, font_size_px, status_dot_px)` matching Swift `CreoAvatar`.
#[must_use]
pub(crate) fn avatar_metrics(size: CreoAvatarSize) -> (f32, f32, f32) {
    let (diameter, font_px) = match size {
        CreoAvatarSize::S => (24.0, tokens::TYPOGRAPHY_SIZE_XS),
        CreoAvatarSize::M => (32.0, tokens::TYPOGRAPHY_SIZE_S),
        CreoAvatarSize::L => (tokens::LAYOUT_TARGET_TAP, tokens::TYPOGRAPHY_SIZE_M),
        CreoAvatarSize::Xl => (64.0, tokens::TYPOGRAPHY_SIZE_L),
    };
    let dot_px = (diameter * 0.25).max(8.0);
    (diameter, font_px, dot_px)
}

#[derive(IntoElement)]
pub struct CreoAvatar {
    id: ElementId,
    name: SharedString,
    initials_override: Option<SharedString>,
    size: CreoAvatarSize,
    shape: CreoAvatarShape,
    status: Option<PresenceState>,
}

impl CreoAvatar {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            initials_override: None,
            size: CreoAvatarSize::M,
            shape: CreoAvatarShape::Circle,
            status: None,
        }
    }

    #[must_use]
    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials_override = Some(initials.into());
        self
    }

    #[must_use]
    pub fn size(mut self, size: CreoAvatarSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn shape(mut self, shape: CreoAvatarShape) -> Self {
        self.shape = shape;
        self
    }

    #[must_use]
    pub fn status(mut self, status: PresenceState) -> Self {
        self.status = Some(status);
        self
    }
}

impl RenderOnce for CreoAvatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme();
        let (diameter, font_px, dot_px) = avatar_metrics(self.size);
        let radius = match self.shape {
            CreoAvatarShape::Circle => tokens::RADIUS_FULL,
            CreoAvatarShape::Square => tokens::RADIUS_S,
        };
        let initials = self
            .initials_override
            .unwrap_or_else(|| SharedString::from(derive_avatar_initials(&self.name)));

        let aria = match self.status {
            Some(status) => SharedString::from(format!("{} — {}", self.name, status.a11y_label())),
            None => self.name,
        };

        let mut container = div()
            .id(self.id)
            .role(Role::Image)
            .aria_label(aria)
            .relative()
            .flex_shrink_0()
            .size(logical_px(diameter))
            .child(
                div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(logical_px(radius))
                    .bg(to_rgba(theme.brand_primary_subtle))
                    .text_color(to_rgba(theme.text_primary))
                    .text_size(logical_px(font_px))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(initials),
            );

        if let Some(status) = self.status {
            let dot_color = match status {
                PresenceState::Online => to_rgba(theme.semantic_success),
                PresenceState::Grace => to_rgba(theme.semantic_warning),
                PresenceState::Reconnecting => to_rgba(theme.semantic_info),
                PresenceState::Offline => to_rgba(theme.text_tertiary),
            };
            container = container.child(
                div()
                    .absolute()
                    .right(px(0.0))
                    .bottom(px(0.0))
                    .size(logical_px(dot_px))
                    .rounded(logical_px(tokens::RADIUS_FULL))
                    .bg(dot_color)
                    .border_2()
                    .border_color(to_rgba(theme.surface_surface)),
            );
        }

        container
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use creo_ui::tokens;

    #[test]
    fn avatar_initials_handle_ascii_handles_multiword_and_japanese() {
        assert_eq!(derive_avatar_initials("Mako Tanaka"), "MT");
        assert_eq!(derive_avatar_initials("@chronista-hub"), "CH");
        assert_eq!(derive_avatar_initials("mako"), "MA");
        assert_eq!(derive_avatar_initials("x"), "X");
        assert_eq!(derive_avatar_initials("まこ"), "ま");
        assert_eq!(derive_avatar_initials("  "), "?");
    }

    #[test]
    fn avatar_metrics_match_swift_and_css_scales() {
        assert_eq!(
            avatar_metrics(CreoAvatarSize::S),
            (24.0, tokens::TYPOGRAPHY_SIZE_XS, 8.0)
        );
        assert_eq!(
            avatar_metrics(CreoAvatarSize::M),
            (32.0, tokens::TYPOGRAPHY_SIZE_S, 8.0)
        );
        assert_eq!(
            avatar_metrics(CreoAvatarSize::L),
            (tokens::LAYOUT_TARGET_TAP, tokens::TYPOGRAPHY_SIZE_M, 11.0)
        );
        assert_eq!(
            avatar_metrics(CreoAvatarSize::Xl),
            (64.0, tokens::TYPOGRAPHY_SIZE_L, 16.0)
        );
    }
}
