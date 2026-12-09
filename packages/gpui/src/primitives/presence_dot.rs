//! PresenceDot primitive for Chronista Hub Lobby (`Liveness` / `ConnectionStatus`).
//!
//! Uses GPUI's `AnimationExt::with_animation`, which automatically respects
//! `App::reduce_motion`: when enabled, repeating animations freeze to a static frame
//! and zero extra render frames are scheduled.

use std::time::Duration;

use creo_ui::tokens;
use gpui::{
    Animation, AnimationExt, App, ElementId, InteractiveElement, IntoElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, pulsating_between,
};

use crate::theme::{CreoAppThemeExt, logical_px, to_rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PresenceState {
    /// Connected / active presence (`semantic.success`)
    Online,
    /// Temporary disconnect within grace window (`semantic.warning`)
    Grace,
    /// Actively connecting / reconnecting (`semantic.info` + reduced-motion-safe pulse)
    Reconnecting,
    /// Offline / closed door (`text.disabled`)
    #[default]
    Offline,
}

impl PresenceState {
    #[must_use]
    pub const fn a11y_label(self) -> &'static str {
        match self {
            Self::Online => "在席 (Online)",
            Self::Grace => "猶予中 (Grace)",
            Self::Reconnecting => "再接続中 (Reconnecting)",
            Self::Offline => "不在 (Offline)",
        }
    }
}

#[derive(IntoElement)]
pub struct PresenceDot {
    id: ElementId,
    state: PresenceState,
    diameter_px: f32,
}

impl PresenceDot {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, state: PresenceState) -> Self {
        Self {
            id: id.into(),
            state,
            diameter_px: 10.0,
        }
    }

    #[must_use]
    pub fn diameter(mut self, diameter_px: f32) -> Self {
        self.diameter_px = diameter_px;
        self
    }
}

impl RenderOnce for PresenceDot {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme();
        let color = match self.state {
            PresenceState::Online => to_rgba(theme.semantic_success),
            PresenceState::Grace => to_rgba(theme.semantic_warning),
            PresenceState::Reconnecting => to_rgba(theme.semantic_info),
            PresenceState::Offline => to_rgba(theme.text_disabled),
        };

        let dot = div()
            .id(self.id.clone())
            .role(Role::Status)
            .aria_label(SharedString::from(self.state.a11y_label()))
            .size(logical_px(self.diameter_px))
            .rounded(logical_px(tokens::RADIUS_FULL))
            .bg(color);

        if self.state == PresenceState::Reconnecting {
            dot.with_animation(
                (self.id, "pulse"),
                Animation::new(Duration::from_millis(1200))
                    .repeat_synced()
                    .with_easing(pulsating_between(0.35, 1.0)),
                |el, opacity| el.opacity(opacity),
            )
            .into_any_element()
        } else {
            dot.into_any_element()
        }
    }
}
