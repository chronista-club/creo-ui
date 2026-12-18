//! Boolean switch primitive matching Web `.creo-switch` / Swift `CreoSwitch`.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::rc::Rc;

use creo_ui::tokens;
use gpui::{
    App, CursorStyle, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba,
    Role, SharedString, StatefulInteractiveElement, Styled, Toggled, Window, div,
};

use crate::{
    primitives::slider::CreoKnobBadge,
    theme::{CreoAppThemeExt, apply_creo_ui_font, logical_px, on_solid_fill, to_rgba},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoSwitchSize {
    S,
    #[default]
    M,
}

#[must_use]
pub(crate) const fn switch_metrics(size: CreoSwitchSize) -> (f32, f32, f32) {
    match size {
        CreoSwitchSize::S => (32.0, 18.0, 14.0),
        CreoSwitchSize::M => (40.0, 22.0, 18.0),
    }
}

#[must_use]
pub(crate) const fn next_switch_state(checked: bool, disabled: bool) -> Option<bool> {
    if disabled { None } else { Some(!checked) }
}

type SwitchChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct CreoSwitch {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    knob_badge: Option<CreoKnobBadge>,
    ground_key: Option<SharedString>,
    ground_accent: Option<Rgba>,
    size: CreoSwitchSize,
    disabled: bool,
    on_change: Option<SwitchChangeHandler>,
}

impl CreoSwitch {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            label: None,
            knob_badge: None,
            ground_key: None,
            ground_accent: None,
            size: CreoSwitchSize::M,
            disabled: false,
            on_change: None,
        }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub const fn knob_badge(mut self, badge: Option<CreoKnobBadge>) -> Self {
        self.knob_badge = badge;
        self
    }

    /// Optional `1..=12` printable-ASCII hardware key rendered quietly on the Ground (`地`) layer (`10px` monospace).
    #[must_use]
    pub fn ground_key(mut self, key: impl Into<SharedString>) -> Self {
        let s: SharedString = key.into();
        if !s.is_empty() {
            self.ground_key = Some(s);
        }
        self
    }

    /// Optional group accent color dot paired with [`CreoSwitch::ground_key`].
    #[must_use]
    pub const fn ground_accent(mut self, accent: Option<Rgba>) -> Self {
        self.ground_accent = accent;
        self
    }

    #[must_use]
    pub fn size(mut self, size: CreoSwitchSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CreoSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let (track_w, track_h, thumb_d) = switch_metrics(self.size);
        let focus_ring = to_rgba(theme.focus_ring_color);

        let (track_bg, track_border, thumb_bg) = if self.checked {
            (
                to_rgba(theme.brand_primary),
                to_rgba(theme.brand_primary),
                on_solid_fill(theme.brand_primary),
            )
        } else {
            (
                to_rgba(theme.surface_bg_emphasis),
                to_rgba(theme.surface_border),
                to_rgba(theme.text_secondary),
            )
        };

        let mut track = div()
            .flex()
            .items_center()
            .w(logical_px(track_w))
            .h(logical_px(track_h))
            .px(logical_px(2.0))
            .rounded(logical_px(tokens::RADIUS_FULL))
            .bg(track_bg)
            .border_1()
            .border_color(track_border);

        track = if self.checked {
            track.justify_end()
        } else {
            track.justify_start()
        };

        track = track.child(
            div()
                .w(logical_px(thumb_d))
                .h(logical_px(thumb_d))
                .rounded(logical_px(tokens::RADIUS_FULL))
                .bg(thumb_bg),
        );

        let mut row = div()
            .id(self.id)
            .role(Role::Switch)
            .aria_toggled(if self.checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex()
            .items_center()
            .justify_between()
            .gap(logical_px(tokens::SPACING_S));

        if self.label.is_some() || self.knob_badge.is_some() || self.ground_key.is_some() {
            let mut left = div().flex().items_center().gap(logical_px(6.0)).min_w_0();
            if let Some(badge) = self.knob_badge {
                if badge.armed {
                    left = left.child(badge.render_badge(&theme));
                } else {
                    left = left.child(
                        div()
                            .min_w(logical_px(14.0))
                            .text_size(logical_px(11.0))
                            .font(cx.resolve_creo_mono_font())
                            .text_color(to_rgba(theme.text_tertiary))
                            .child(SharedString::from(badge.slot.to_string())),
                    );
                }
            }
            if let Some(label) = self.label {
                row = row.aria_label(label.clone());
                left = left.child(
                    div()
                        .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                        .text_color(to_rgba(theme.text_secondary))
                        .truncate()
                        .child(label),
                );
            }
            if let Some(gkey) = self.ground_key {
                let mut ground_tag = div()
                    .flex()
                    .items_center()
                    .gap(logical_px(4.0))
                    .flex_shrink_0();
                if let Some(acc) = self.ground_accent {
                    ground_tag = ground_tag.child(
                        div()
                            .w(logical_px(5.0))
                            .h(logical_px(5.0))
                            .rounded(logical_px(tokens::RADIUS_FULL))
                            .bg(acc.alpha(0.8)),
                    );
                }
                ground_tag = ground_tag.child(
                    div()
                        .font(cx.resolve_creo_mono_font())
                        .text_size(logical_px(10.0))
                        .text_color(to_rgba(theme.text_tertiary))
                        .child(gkey),
                );
                left = left.child(ground_tag);
            }
            row = row.child(left);
        }

        row = row.child(track);

        if self.disabled {
            row = row.opacity(0.5).cursor(CursorStyle::Arrow);
        } else {
            row = row
                .focusable()
                .tab_stop(true)
                .cursor_pointer()
                .focus_visible(move |s| s.border_2().border_color(focus_ring));

            if let Some(next) = next_switch_state(self.checked, self.disabled)
                && let Some(handler) = self.on_change
            {
                let click_cb = handler.clone();
                row = row
                    .on_click(move |_ev, window, cx| {
                        click_cb(&next, window, cx);
                    })
                    .on_key_down(move |ev, window, cx| {
                        if matches!(ev.keystroke.key.as_str(), "space" | "enter") {
                            handler(&next, window, cx);
                        }
                    });
            }
        }

        apply_creo_ui_font(row, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_metrics_preserve_pill_proportions() {
        let (s_w, s_h, s_thumb) = switch_metrics(CreoSwitchSize::S);
        let (m_w, m_h, m_thumb) = switch_metrics(CreoSwitchSize::M);
        assert!(s_w > s_h && s_h > s_thumb);
        assert!(m_w > m_h && m_h > m_thumb);
        assert!(m_w > s_w);
    }

    #[test]
    fn next_switch_state_flips_when_enabled_and_blocks_when_disabled() {
        assert_eq!(next_switch_state(false, false), Some(true));
        assert_eq!(next_switch_state(true, false), Some(false));
        assert_eq!(next_switch_state(false, true), None);
    }
}
