//! Segmented control primitive matching Web `.creo-segmented` (`segmented.css`).
//!
//! Designed for 2–4 exclusive state choices such as Chronista Hub Lobby's door selector
//! (`消灯 / 自分のみ / 指定公開 / 全体公開`).

use std::rc::Rc;

use creo_ui::tokens;
use gpui::{
    App, CursorStyle, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Toggled, Window, div,
};

use crate::theme::{CreoAppThemeExt, logical_px, readable_brand_text, to_rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreoSegmentedSize {
    S,
    #[default]
    M,
    L,
}

#[derive(Debug, Clone)]
pub struct CreoSegmentOption {
    pub label: SharedString,
    pub disabled: bool,
}

impl CreoSegmentOption {
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
        }
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<S: Into<SharedString>> From<S> for CreoSegmentOption {
    fn from(value: S) -> Self {
        Self::new(value)
    }
}

/// Pure calculation: next enabled segment index (wraps around, skips disabled options).
#[must_use]
pub(crate) fn next_enabled_segment(
    options: &[CreoSegmentOption],
    current: usize,
    delta: isize,
) -> Option<usize> {
    if options.is_empty() || delta == 0 {
        return None;
    }
    let len = options.len();
    let step = if delta > 0 { 1 } else { len - 1 };
    let start = current.min(len - 1);
    for offset in 1..=len {
        let candidate = (start + step * offset) % len;
        if !options[candidate].disabled {
            return Some(candidate);
        }
    }
    None
}

/// Pure calculation: `(min_height_px, pad_x_px, pad_y_px, font_size_px)` matching `segmented.css`.
#[must_use]
pub(crate) const fn segmented_metrics(size: CreoSegmentedSize) -> (f32, f32, f32, f32) {
    match size {
        CreoSegmentedSize::S => (24.0, tokens::SPACING_S, 2.0, tokens::TYPOGRAPHY_SIZE_S),
        CreoSegmentedSize::M => (
            tokens::LAYOUT_TARGET_FOCUS,
            tokens::SPACING_M,
            tokens::SPACING_XS,
            tokens::TYPOGRAPHY_SIZE_M,
        ),
        CreoSegmentedSize::L => (
            tokens::LAYOUT_TARGET_TAP,
            tokens::SPACING_L,
            tokens::SPACING_S,
            tokens::TYPOGRAPHY_SIZE_L,
        ),
    }
}

type SegmentSelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct CreoSegmented {
    id: ElementId,
    options: Vec<CreoSegmentOption>,
    selected_index: usize,
    size: CreoSegmentedSize,
    full_width: bool,
    disabled: bool,
    aria_label: Option<SharedString>,
    on_select: Option<SegmentSelectHandler>,
}

impl CreoSegmented {
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = impl Into<CreoSegmentOption>>,
        selected_index: usize,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().map(Into::into).collect(),
            selected_index,
            size: CreoSegmentedSize::M,
            full_width: false,
            disabled: false,
            aria_label: None,
            on_select: None,
        }
    }

    #[must_use]
    pub fn size(mut self, size: CreoSegmentedSize) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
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
    pub fn on_select(
        mut self,
        handler: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CreoSegmented {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme();
        let (min_h, pad_x, pad_y, font_px) = segmented_metrics(self.size);
        let focus_ring = to_rgba(theme.focus_ring_color);

        let mut track = div()
            .id(self.id.clone())
            .role(Role::RadioGroup)
            .flex()
            .items_center()
            .gap(logical_px(tokens::SPACING_XS))
            .p(logical_px(tokens::SPACING_XS))
            .rounded(logical_px(tokens::RADIUS_M))
            .bg(to_rgba(theme.surface_bg_subtle))
            .border_1()
            .border_color(to_rgba(theme.surface_border));

        if let Some(label) = self.aria_label {
            track = track.aria_label(label);
        }
        if self.full_width {
            track = track.w_full();
        }

        let selected_index = self.selected_index;
        let whole_disabled = self.disabled;
        let on_select = self.on_select;
        let base_id = self.id;
        let shared_options: Rc<[CreoSegmentOption]> = self.options.clone().into();
        let active_fg = readable_brand_text(&theme, theme.surface_surface);

        track.children(
            self.options
                .into_iter()
                .enumerate()
                .map(move |(idx, option)| {
                    let is_selected = idx == selected_index;
                    let is_disabled = whole_disabled || option.disabled;

                    let (bg, fg, border) = if is_selected {
                        (
                            to_rgba(theme.surface_surface),
                            active_fg,
                            to_rgba(theme.surface_border_subtle),
                        )
                    } else {
                        (
                            to_rgba(theme.surface_surface).alpha(0.0),
                            to_rgba(theme.text_secondary),
                            to_rgba(theme.surface_border).alpha(0.0),
                        )
                    };

                    let hover_fg = to_rgba(theme.text_primary);
                    let active_bg = if is_selected {
                        to_rgba(theme.surface_surface)
                    } else {
                        to_rgba(theme.surface_bg_emphasis)
                    };

                    let mut seg = div()
                        .id((base_id.clone(), SharedString::from(format!("opt-{idx}"))))
                        .role(Role::RadioButton)
                        .aria_label(option.label.clone())
                        .aria_toggled(if is_selected {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .min_h(logical_px(min_h))
                        .px(logical_px(pad_x))
                        .py(logical_px(pad_y))
                        .rounded(logical_px(tokens::RADIUS_S))
                        .bg(bg)
                        .text_color(fg)
                        .border_1()
                        .border_color(border)
                        .text_size(logical_px(font_px))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(option.label);

                    if self.full_width {
                        seg = seg.flex_1();
                    }

                    if is_disabled {
                        seg = seg.opacity(0.5).cursor(CursorStyle::Arrow);
                    } else {
                        seg = seg
                            .focusable()
                            .tab_stop(true)
                            .cursor_pointer()
                            .when(!is_selected, move |s| s.hover(move |h| h.text_color(hover_fg)))
                            .active(move |s| s.bg(active_bg))
                            .focus_visible(move |s| s.border_2().border_color(focus_ring));

                        if let Some(handler) = on_select.clone() {
                            let click_handler = handler.clone();
                            let key_options = shared_options.clone();
                            seg = seg
                                .on_click(move |_ev, window, cx| {
                                    click_handler(&idx, window, cx);
                                })
                                .on_key_down(move |ev, window, cx| {
                                    let delta = match ev.keystroke.key.as_str() {
                                        "left" | "up" => -1,
                                        "right" | "down" => 1,
                                        _ => return,
                                    };
                                    if let Some(next_idx) =
                                        next_enabled_segment(&key_options, idx, delta)
                                    {
                                        handler(&next_idx, window, cx);
                                    }
                                });
                        }
                    }

                    seg
                }),
        )
    }
}

trait FluentWhen: Sized {
    fn when(self, cond: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if cond { f(self) } else { self }
    }
}
impl<T> FluentWhen for T {}

#[cfg(test)]
mod tests {
    use super::*;
    use creo_ui::tokens;

    #[test]
    fn segmented_metrics_match_5_tier_and_hig_targets() {
        let (s_h, _, _, s_font) = segmented_metrics(CreoSegmentedSize::S);
        let (m_h, _, _, m_font) = segmented_metrics(CreoSegmentedSize::M);
        let (l_h, _, _, l_font) = segmented_metrics(CreoSegmentedSize::L);

        assert_eq!(s_h, 24.0);
        assert_eq!(s_font, tokens::TYPOGRAPHY_SIZE_S);
        assert_eq!(m_h, tokens::LAYOUT_TARGET_FOCUS);
        assert_eq!(m_font, tokens::TYPOGRAPHY_SIZE_M);
        assert_eq!(l_h, tokens::LAYOUT_TARGET_TAP);
        assert_eq!(l_font, tokens::TYPOGRAPHY_SIZE_L);
    }

    #[test]
    fn next_enabled_segment_wraps_and_skips_disabled_options() {
        let opts = vec![
            CreoSegmentOption::new("消灯"),
            CreoSegmentOption::new("自分のみ").disabled(true),
            CreoSegmentOption::new("指定公開"),
            CreoSegmentOption::new("全体公開"),
        ];
        assert_eq!(next_enabled_segment(&opts, 0, 1), Some(2));
        assert_eq!(next_enabled_segment(&opts, 3, 1), Some(0));
        assert_eq!(next_enabled_segment(&opts, 0, -1), Some(3));
        assert_eq!(next_enabled_segment(&opts, 2, -1), Some(0));

        let all_disabled = vec![CreoSegmentOption::new("A").disabled(true)];
        assert_eq!(next_enabled_segment(&all_disabled, 0, 1), None);
    }
}
