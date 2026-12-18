//! Button primitive matching Web `CUButton` / Swift `CreoButton` (5-tier & HIG tap target).

use creo_ui::tokens;
use gpui::{
    App, ClickEvent, CursorStyle, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
};

use crate::theme::{
    CreoAppThemeExt, apply_creo_ui_font, logical_px, on_solid_fill, readable_brand_text, to_rgba,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoButtonVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoButtonSize {
    S,
    #[default]
    M,
    L,
}

type ButtonClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct CreoButton {
    id: ElementId,
    label: SharedString,
    variant: CreoButtonVariant,
    size: CreoButtonSize,
    disabled: bool,
    selected: bool,
    on_click: Option<ButtonClickHandler>,
}

impl CreoButton {
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: CreoButtonVariant::Primary,
            size: CreoButtonSize::M,
            disabled: false,
            selected: false,
            on_click: None,
        }
    }

    #[must_use]
    pub fn variant(mut self, variant: CreoButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    #[must_use]
    pub fn size(mut self, size: CreoButtonSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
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

#[must_use]
pub(crate) const fn button_metrics(size: CreoButtonSize) -> (f32, f32, f32, f32, f32) {
    match size {
        CreoButtonSize::S => (
            tokens::LAYOUT_TARGET_FOCUS,
            10.0,
            tokens::SPACING_XS,
            tokens::TYPOGRAPHY_SIZE_XS,
            tokens::RADIUS_XS,
        ),
        CreoButtonSize::M => (
            tokens::LAYOUT_TARGET_TAP,
            tokens::SPACING_M,
            tokens::SPACING_S,
            tokens::TYPOGRAPHY_SIZE_M,
            tokens::RADIUS_S,
        ),
        CreoButtonSize::L => (
            tokens::LAYOUT_TARGET_TAP * 1.15,
            tokens::SPACING_L,
            tokens::SPACING_M,
            tokens::TYPOGRAPHY_SIZE_L,
            tokens::RADIUS_M,
        ),
    }
}

impl RenderOnce for CreoButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);

        let (min_h, pad_x, pad_y, font_px, radius) = button_metrics(self.size);

        let (bg, hover_bg, active_bg, fg, border) = match self.variant {
            CreoButtonVariant::Primary => (
                to_rgba(theme.brand_primary),
                to_rgba(theme.brand_primary_hover),
                to_rgba(theme.brand_primary_active),
                on_solid_fill(theme.brand_primary),
                to_rgba(theme.brand_primary),
            ),
            CreoButtonVariant::Secondary => (
                if self.selected {
                    to_rgba(theme.brand_primary_subtle)
                } else {
                    to_rgba(theme.surface_surface)
                },
                to_rgba(theme.surface_bg_emphasis),
                to_rgba(theme.surface_bg_subtle),
                if self.selected {
                    readable_brand_text(&theme, theme.brand_primary_subtle)
                } else {
                    to_rgba(theme.text_primary)
                },
                if self.selected {
                    to_rgba(theme.brand_primary)
                } else {
                    to_rgba(theme.surface_border)
                },
            ),
            CreoButtonVariant::Ghost => (
                to_rgba(theme.surface_surface).alpha(0.0),
                to_rgba(theme.surface_bg_subtle),
                to_rgba(theme.surface_bg_emphasis),
                to_rgba(theme.text_primary),
                to_rgba(theme.surface_border).alpha(0.0),
            ),
            CreoButtonVariant::Danger => (
                to_rgba(theme.semantic_error),
                to_rgba(theme.semantic_error_hover),
                to_rgba(theme.semantic_error_active),
                on_solid_fill(theme.semantic_error),
                to_rgba(theme.semantic_error),
            ),
        };

        let focus_ring = to_rgba(theme.focus_ring_color);

        let mut el = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .flex()
            .items_center()
            .justify_center()
            .min_h(logical_px(min_h))
            .px(logical_px(pad_x))
            .py(logical_px(pad_y))
            .rounded(logical_px(radius))
            .text_size(logical_px(font_px))
            .font_weight(gpui::FontWeight::MEDIUM)
            .bg(bg)
            .text_color(fg)
            .border_1()
            .border_color(border)
            .child(self.label);

        if self.disabled {
            el = el.opacity(0.5).cursor(CursorStyle::Arrow);
        } else {
            el = el
                .focusable()
                .tab_stop(true)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .active(move |s| s.bg(active_bg))
                .focus_visible(move |s| s.border_2().border_color(focus_ring));

            if let Some(handler) = self.on_click {
                el = el.on_click(handler);
            }
        }

        apply_creo_ui_font(el, window, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_metrics_tighten_small_typography_and_horizontal_padding() {
        assert_eq!(
            button_metrics(CreoButtonSize::S),
            (
                tokens::LAYOUT_TARGET_FOCUS,
                10.0,
                tokens::SPACING_XS,
                tokens::TYPOGRAPHY_SIZE_XS,
                tokens::RADIUS_XS,
            )
        );
        assert_eq!(
            button_metrics(CreoButtonSize::M),
            (
                tokens::LAYOUT_TARGET_TAP,
                tokens::SPACING_M,
                tokens::SPACING_S,
                tokens::TYPOGRAPHY_SIZE_M,
                tokens::RADIUS_S,
            )
        );
    }
}
