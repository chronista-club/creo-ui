//! Discrete option selector primitive (`CreoSelect`) with optional `1..=8` ROTO knob badge.
// Action: mem_1ChsNosTLfPnoePjUn4KnC

use std::rc::Rc;

use creo_ui::tokens;
use gpui::{
    App, CursorStyle, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce, Rgba,
    Role, SharedString, StatefulInteractiveElement, Styled, Toggled, Window, div,
};

use crate::{
    primitives::{
        icon::{CreoIcon, CreoIconName, CreoIconSize},
        slider::CreoKnobBadge,
    },
    theme::{CreoAppThemeExt, apply_creo_ui_font, logical_px, readable_brand_text, to_rgba},
};

#[must_use]
pub(crate) fn step_select_index(
    len: usize,
    current: usize,
    delta: isize,
    wrap: bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let idx = current.min(len - 1);
    if wrap {
        let rem = (idx as isize + delta).rem_euclid(len as isize);
        Some(rem as usize)
    } else {
        let clamped = (idx as isize + delta).clamp(0, (len - 1) as isize);
        Some(clamped as usize)
    }
}

#[must_use]
pub(crate) const fn use_compact_stepper(len: usize) -> bool {
    len > 6
}

type SelectChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;
type SelectToggleOpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type SelectResetHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

#[must_use]
pub(crate) fn resolve_dropdown_trigger_label(
    options: &[SharedString],
    selected_index: usize,
    display_value: Option<&SharedString>,
    placeholder: Option<&SharedString>,
) -> SharedString {
    if let Some(explicit) = display_value.filter(|s| !s.is_empty()) {
        return explicit.clone();
    }
    if !options.is_empty() {
        return options[selected_index.min(options.len() - 1)].clone();
    }
    placeholder
        .cloned()
        .unwrap_or_else(|| SharedString::from("選択なし"))
}

#[must_use]
pub(crate) fn next_enabled_dropdown_index(
    len: usize,
    disabled_mask: &[bool],
    current: usize,
    delta: isize,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let is_disabled = |idx: usize| disabled_mask.get(idx).copied().unwrap_or(false);
    if (0..len).all(is_disabled) {
        return None;
    }
    let mut probe = current.min(len - 1);
    for _ in 0..len {
        probe = step_select_index(len, probe, delta, true)?;
        if !is_disabled(probe) {
            return Some(probe);
        }
    }
    None
}

#[derive(IntoElement)]
pub struct CreoSelect {
    id: ElementId,
    label: Option<SharedString>,
    options: Vec<SharedString>,
    selected_index: usize,
    dropdown_open: Option<bool>,
    display_value: Option<SharedString>,
    placeholder: Option<SharedString>,
    disabled_options: Vec<bool>,
    leading_dot: Option<Rgba>,
    knob_badge: Option<CreoKnobBadge>,
    ground_key: Option<SharedString>,
    ground_accent: Option<Rgba>,
    modified: bool,
    disabled: bool,
    on_select: Option<SelectChangeHandler>,
    on_toggle_open: Option<SelectToggleOpenHandler>,
    on_reset: Option<SelectResetHandler>,
}

impl CreoSelect {
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        selected_index: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: None,
            options: options.into_iter().map(Into::into).collect(),
            selected_index,
            dropdown_open: None,
            display_value: None,
            placeholder: None,
            disabled_options: Vec::new(),
            leading_dot: None,
            knob_badge: None,
            ground_key: None,
            ground_accent: None,
            modified: false,
            disabled: false,
            on_select: None,
            on_toggle_open: None,
            on_reset: None,
        }
    }

    /// Render as a 1-liner expandable dropdown (`[value ▾]`) instead of multi-chip wrap / stepper.
    /// Non-selected options remain hidden until `open == true`, minimizing vertical space in narrow Peeks.
    #[must_use]
    pub const fn dropdown(mut self, open: bool) -> Self {
        self.dropdown_open = Some(open);
        self
    }

    /// Override the closed 1-liner dropdown summary text while keeping full option labels inside the menu.
    #[must_use]
    pub fn display_value(mut self, text: impl Into<SharedString>) -> Self {
        let s: SharedString = text.into();
        if !s.is_empty() {
            self.display_value = Some(s);
        }
        self
    }

    /// Fallback text displayed in 1-liner dropdown mode when `options` is empty.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        let s: SharedString = text.into();
        if !s.is_empty() {
            self.placeholder = Some(s);
        }
        self
    }

    /// Per-option disabled flags for 1-liner dropdown items (e.g. unplugged hardware controllers).
    #[must_use]
    pub fn disabled_options(mut self, mask: impl IntoIterator<Item = bool>) -> Self {
        self.disabled_options = mask.into_iter().collect();
        self
    }

    /// Optional status dot rendered at the leading edge of the 1-liner dropdown trigger.
    #[must_use]
    pub const fn leading_dot(mut self, color: Option<Rgba>) -> Self {
        self.leading_dot = color;
        self
    }

    /// Callback fired when the 1-liner dropdown trigger is clicked or closed after selection.
    #[must_use]
    pub fn on_toggle_open(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_open = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    #[must_use]
    pub fn knob_badge(mut self, badge: Option<CreoKnobBadge>) -> Self {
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

    /// Optional group accent color dot paired with [`CreoSelect::ground_key`].
    #[must_use]
    pub const fn ground_accent(mut self, accent: Option<Rgba>) -> Self {
        self.ground_accent = accent;
        self
    }

    #[must_use]
    pub const fn modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }

    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    #[must_use]
    pub fn on_reset(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reset = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CreoSelect {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let len = self.options.len();
        let active_idx = if len == 0 {
            0
        } else {
            self.selected_index.min(len - 1)
        };
        let focus_ring = to_rgba(theme.focus_ring_color);

        let mut root = apply_creo_ui_font(
            div()
                .id(self.id.clone())
                .role(Role::RadioGroup)
                .flex()
                .flex_col()
                .gap(logical_px(tokens::SPACING_XS)),
            window,
            cx,
        );

        if self.label.is_some() || self.knob_badge.is_some() || self.ground_key.is_some() {
            let mut left_header = div().flex().items_center().gap(logical_px(6.0)).min_w_0();
            if let Some(badge) = self.knob_badge {
                if badge.armed {
                    left_header = left_header.child(badge.render_badge(&theme));
                } else {
                    left_header = left_header.child(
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
                root = root.aria_label(label.clone());
                left_header = left_header.child(
                    div()
                        .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                        .font_weight(if self.modified {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(if self.modified {
                            to_rgba(theme.text_primary)
                        } else {
                            to_rgba(theme.text_secondary)
                        })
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
                left_header = left_header.child(ground_tag);
            }

            let mut header_row = div()
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(tokens::SPACING_S))
                .child(left_header);

            if self.modified
                && !self.disabled
                && let Some(reset_cb) = self.on_reset.clone()
            {
                let hover_bg = to_rgba(theme.surface_bg_emphasis);
                let brand_fg = readable_brand_text(&theme, theme.surface_bg_base);
                header_row = header_row.child(
                    div()
                        .id((self.id.clone(), SharedString::from("reset")))
                        .role(Role::Button)
                        .aria_label("初期値に戻す")
                        .cursor_pointer()
                        .w(logical_px(18.0))
                        .h(logical_px(18.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(logical_px(tokens::RADIUS_XS))
                        .text_size(logical_px(11.0))
                        .text_color(brand_fg)
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(move |_ev, window, cx| {
                            reset_cb(window, cx);
                        })
                        .child("↺"),
                );
            }

            root = root.child(header_row);
        }

        if let Some(is_open) = self.dropdown_open {
            let trigger_text = resolve_dropdown_trigger_label(
                &self.options,
                active_idx,
                self.display_value.as_ref(),
                self.placeholder.as_ref(),
            );
            let hover_bg = to_rgba(theme.surface_bg_emphasis);
            let trigger_bg = if is_open {
                to_rgba(theme.surface_bg_emphasis)
            } else {
                to_rgba(theme.surface_surface)
            };
            let trigger_border = if is_open {
                to_rgba(theme.brand_primary)
            } else {
                to_rgba(theme.surface_border)
            };
            let trigger_fg = if len == 0 && self.display_value.is_none() {
                to_rgba(theme.text_tertiary)
            } else {
                to_rgba(theme.text_primary)
            };

            let mut left_cluster = div()
                .flex()
                .items_center()
                .gap(logical_px(6.0))
                .min_w_0()
                .flex_1();
            if let Some(dot) = self.leading_dot {
                left_cluster = left_cluster.child(
                    div()
                        .w(logical_px(6.0))
                        .h(logical_px(6.0))
                        .flex_shrink_0()
                        .rounded(logical_px(tokens::RADIUS_FULL))
                        .bg(dot),
                );
            }
            left_cluster = left_cluster.child(
                div()
                    .min_w_0()
                    .flex_1()
                    .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(trigger_fg)
                    .truncate()
                    .child(trigger_text.clone()),
            );

            let mut trigger = div()
                .id((self.id.clone(), SharedString::from("dropdown-trigger")))
                .role(Role::Button)
                .aria_label(trigger_text)
                .w_full()
                .min_w_0()
                .h(logical_px(26.0))
                .px(logical_px(8.0))
                .rounded(logical_px(tokens::RADIUS_XS))
                .bg(trigger_bg)
                .border_1()
                .border_color(trigger_border)
                .flex()
                .items_center()
                .justify_between()
                .gap(logical_px(6.0))
                .child(left_cluster)
                .child(
                    CreoIcon::new(if is_open {
                        CreoIconName::ChevronUp
                    } else {
                        CreoIconName::ChevronDown
                    })
                    .size(CreoIconSize::Xs)
                    .color(to_rgba(theme.text_tertiary)),
                );

            if self.disabled {
                trigger = trigger.opacity(0.5).cursor(CursorStyle::Arrow);
            } else {
                trigger = trigger
                    .focusable()
                    .tab_stop(true)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .focus_visible(move |s| s.border_2().border_color(focus_ring));
                if let Some(toggle_cb) = self.on_toggle_open.clone() {
                    trigger = trigger.on_click(move |_ev, window, cx| {
                        let next = !is_open;
                        toggle_cb(&next, window, cx);
                    });
                }
                if self.on_toggle_open.is_some() || self.on_select.is_some() {
                    let toggle_for_key = self.on_toggle_open.clone();
                    let on_sel_key = self.on_select.clone();
                    let disabled_mask_key = self.disabled_options.clone();
                    trigger = trigger.on_key_down(move |ev, window, cx| {
                        match ev.keystroke.key.as_str() {
                            "escape" if is_open => {
                                if let Some(tcb) = &toggle_for_key {
                                    tcb(&false, window, cx);
                                }
                            }
                            "enter" | "space" => {
                                if let Some(tcb) = &toggle_for_key {
                                    let next = !is_open;
                                    tcb(&next, window, cx);
                                }
                            }
                            "up" | "left" => {
                                if let Some(cb) = &on_sel_key
                                    && let Some(next_idx) = next_enabled_dropdown_index(
                                        len,
                                        &disabled_mask_key,
                                        active_idx,
                                        -1,
                                    )
                                {
                                    cb(&next_idx, window, cx);
                                }
                            }
                            "down" | "right" => {
                                if let Some(cb) = &on_sel_key
                                    && let Some(next_idx) = next_enabled_dropdown_index(
                                        len,
                                        &disabled_mask_key,
                                        active_idx,
                                        1,
                                    )
                                {
                                    cb(&next_idx, window, cx);
                                }
                            }
                            _ => {}
                        }
                    });
                }
            }

            root = root.w_full().min_w_0().child(trigger);

            if is_open && !self.disabled {
                let mut menu = div()
                    .id((self.id.clone(), SharedString::from("dropdown-menu")))
                    .w_full()
                    .max_h(logical_px(184.0))
                    .overflow_y_scroll()
                    .p(logical_px(3.0))
                    .rounded(logical_px(tokens::RADIUS_S))
                    .bg(to_rgba(theme.surface_surface))
                    .border_1()
                    .border_color(to_rgba(theme.surface_border))
                    .flex()
                    .flex_col()
                    .gap(logical_px(2.0));

                if len == 0 {
                    let empty_msg = self
                        .placeholder
                        .unwrap_or_else(|| SharedString::from("選択可能な項目はありません"));
                    menu = menu.child(
                        div()
                            .px(logical_px(8.0))
                            .py(logical_px(5.0))
                            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                            .text_color(to_rgba(theme.text_tertiary))
                            .child(empty_msg),
                    );
                } else {
                    let active_fg = readable_brand_text(&theme, theme.brand_primary_subtle);
                    let base_id = self.id.clone();
                    let on_select = self.on_select.clone();
                    let on_toggle = self.on_toggle_open.clone();
                    let disabled_mask = self.disabled_options;

                    menu = menu.children(self.options.into_iter().enumerate().map(
                        move |(idx, opt)| {
                            let is_selected = idx == active_idx;
                            let opt_disabled = disabled_mask.get(idx).copied().unwrap_or(false);
                            let row_hover_bg = to_rgba(theme.surface_bg_emphasis);
                            let row_bg = if is_selected {
                                to_rgba(theme.brand_primary_subtle)
                            } else {
                                to_rgba(theme.surface_surface).alpha(0.0)
                            };
                            let row_fg = if opt_disabled {
                                to_rgba(theme.text_tertiary)
                            } else if is_selected {
                                active_fg
                            } else {
                                to_rgba(theme.text_primary)
                            };

                            let check_slot = if is_selected {
                                div()
                                    .w(logical_px(12.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        CreoIcon::new(CreoIconName::Check)
                                            .size(CreoIconSize::Xs)
                                            .color(active_fg),
                                    )
                            } else {
                                div().w(logical_px(12.0)).flex_shrink_0()
                            };

                            let mut item = div()
                                .id((base_id.clone(), SharedString::from(format!("opt-{idx}"))))
                                .role(Role::RadioButton)
                                .aria_label(opt.clone())
                                .aria_toggled(if is_selected {
                                    Toggled::True
                                } else {
                                    Toggled::False
                                })
                                .w_full()
                                .min_w_0()
                                .px(logical_px(7.0))
                                .py(logical_px(4.5))
                                .rounded(logical_px(tokens::RADIUS_XS))
                                .bg(row_bg)
                                .flex()
                                .items_center()
                                .gap(logical_px(6.0))
                                .child(check_slot)
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex_1()
                                        .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                                        .font_weight(if is_selected {
                                            gpui::FontWeight::SEMIBOLD
                                        } else {
                                            gpui::FontWeight::NORMAL
                                        })
                                        .text_color(row_fg)
                                        .truncate()
                                        .child(opt),
                                );

                            if opt_disabled {
                                item = item.opacity(0.55).cursor(CursorStyle::Arrow);
                            } else {
                                item = item.cursor_pointer();
                                if !is_selected {
                                    item = item.hover(move |s| s.bg(row_hover_bg));
                                }
                                let sel_cb = on_select.clone();
                                let tog_cb = on_toggle.clone();
                                item = item.on_click(move |_ev, window, cx| {
                                    if let Some(cb) = &sel_cb {
                                        cb(&idx, window, cx);
                                    }
                                    if let Some(tcb) = &tog_cb {
                                        tcb(&false, window, cx);
                                    }
                                });
                            }
                            item
                        },
                    ));
                }

                root = root.child(menu);
            }

            return root;
        }

        if len == 0 {
            return root;
        }

        if use_compact_stepper(len) {
            let current_text = SharedString::from(format!(
                "{}  ({}/{})",
                self.options[active_idx],
                active_idx + 1,
                len
            ));
            let hover_bg = to_rgba(theme.surface_bg_emphasis);
            let make_arrow = |suffix: &'static str, glyph: &'static str, delta: isize| {
                let target = step_select_index(len, active_idx, delta, true).unwrap_or(active_idx);
                let mut btn = div()
                    .id((self.id.clone(), SharedString::from(suffix)))
                    .role(Role::Button)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(logical_px(24.0))
                    .h(logical_px(24.0))
                    .rounded(logical_px(tokens::RADIUS_XS))
                    .bg(to_rgba(theme.surface_bg_subtle))
                    .border_1()
                    .border_color(to_rgba(theme.surface_border))
                    .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                    .text_color(to_rgba(theme.text_secondary))
                    .child(glyph);
                if !self.disabled
                    && let Some(cb) = self.on_select.clone()
                {
                    btn = btn
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(move |_ev, window, cx| {
                            cb(&target, window, cx);
                        });
                }
                btn
            };

            let mut stepper_row = div()
                .id((self.id.clone(), SharedString::from("stepper")))
                .flex()
                .items_center()
                .gap(logical_px(tokens::SPACING_XS))
                .child(make_arrow("prev", "◀", -1))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .h(logical_px(24.0))
                        .px(logical_px(tokens::SPACING_S))
                        .rounded(logical_px(tokens::RADIUS_XS))
                        .bg(to_rgba(theme.surface_surface))
                        .border_1()
                        .border_color(to_rgba(theme.surface_border))
                        .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_S))
                        .text_color(to_rgba(theme.text_primary))
                        .child(current_text),
                )
                .child(make_arrow("next", "▶", 1));

            if self.disabled {
                stepper_row = stepper_row.opacity(0.5).cursor(CursorStyle::Arrow);
            } else {
                stepper_row = stepper_row
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(focus_ring));
                if let Some(cb) = self.on_select {
                    stepper_row = stepper_row.on_key_down(move |ev, window, cx| {
                        let delta = match ev.keystroke.key.as_str() {
                            "left" | "up" => -1,
                            "right" | "down" => 1,
                            _ => return,
                        };
                        if let Some(next_idx) = step_select_index(len, active_idx, delta, true) {
                            cb(&next_idx, window, cx);
                        }
                    });
                }
            }

            root = root.child(stepper_row);
        } else {
            let active_fg = readable_brand_text(&theme, theme.brand_primary_subtle);
            let base_id = self.id;
            let disabled = self.disabled;
            let on_select = self.on_select;

            root = root.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(logical_px(tokens::SPACING_XS))
                    .children(self.options.into_iter().enumerate().map(move |(idx, opt)| {
                        let is_selected = idx == active_idx;
                        let (bg, fg, border) = if is_selected {
                            (
                                to_rgba(theme.brand_primary_subtle),
                                active_fg,
                                to_rgba(theme.brand_primary),
                            )
                        } else {
                            (
                                to_rgba(theme.surface_bg_subtle),
                                to_rgba(theme.text_secondary),
                                to_rgba(theme.surface_border),
                            )
                        };
                        let hover_bg = to_rgba(theme.surface_bg_emphasis);

                        let mut chip = div()
                            .id((base_id.clone(), SharedString::from(format!("chip-{idx}"))))
                            .role(Role::RadioButton)
                            .aria_label(opt.clone())
                            .aria_toggled(if is_selected {
                                Toggled::True
                            } else {
                                Toggled::False
                            })
                            .px(logical_px(tokens::SPACING_S))
                            .py(logical_px(3.0))
                            .rounded(logical_px(tokens::RADIUS_XS))
                            .bg(bg)
                            .text_color(fg)
                            .border_1()
                            .border_color(border)
                            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_XS))
                            .font_weight(if is_selected {
                                gpui::FontWeight::SEMIBOLD
                            } else {
                                gpui::FontWeight::NORMAL
                            })
                            .child(opt);

                        if disabled {
                            chip = chip.opacity(0.5).cursor(CursorStyle::Arrow);
                        } else {
                            chip = chip
                                .focusable()
                                .tab_stop(true)
                                .cursor_pointer()
                                .focus_visible(move |s| s.border_2().border_color(focus_ring));
                            if !is_selected {
                                chip = chip.hover(move |s| s.bg(hover_bg));
                            }
                            if let Some(cb) = on_select.clone() {
                                let key_cb = cb.clone();
                                chip = chip
                                    .on_click(move |_ev, window, cx| {
                                        cb(&idx, window, cx);
                                    })
                                    .on_key_down(move |ev, window, cx| {
                                        let delta = match ev.keystroke.key.as_str() {
                                            "left" | "up" => -1,
                                            "right" | "down" => 1,
                                            _ => return,
                                        };
                                        if let Some(next_idx) =
                                            step_select_index(len, idx, delta, true)
                                        {
                                            key_cb(&next_idx, window, cx);
                                        }
                                    });
                            }
                        }
                        chip
                    })),
            );
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_select_index_supports_clamped_and_wrapping_navigation() {
        assert_eq!(step_select_index(0, 0, 1, true), None);
        assert_eq!(step_select_index(4, 0, -1, false), Some(0));
        assert_eq!(step_select_index(4, 3, 1, false), Some(3));
        assert_eq!(step_select_index(4, 0, -1, true), Some(3));
        assert_eq!(step_select_index(4, 3, 1, true), Some(0));
        assert_eq!(step_select_index(4, 1, 1, false), Some(2));
    }

    #[test]
    fn compact_stepper_activates_above_six_options() {
        assert!(!use_compact_stepper(4));
        assert!(!use_compact_stepper(6));
        assert!(use_compact_stepper(7));
        assert!(use_compact_stepper(16));
    }

    #[test]
    fn dropdown_trigger_label_and_enabled_navigation_skip_disabled_options() {
        let opts = vec![
            SharedString::from("ROTO-CONTROL · 使用中"),
            SharedString::from("LPD8 mk2 · 未接続"),
            SharedString::from("nanoKONTROL2 · 待機"),
        ];
        assert_eq!(
            resolve_dropdown_trigger_label(&opts, 0, None, None).as_ref(),
            "ROTO-CONTROL · 使用中"
        );
        let custom = SharedString::from("ROTO (+1) · 使用中");
        assert_eq!(
            resolve_dropdown_trigger_label(&opts, 0, Some(&custom), None).as_ref(),
            "ROTO (+1) · 使用中"
        );
        let empty_ph = SharedString::from("物理機材なし");
        assert_eq!(
            resolve_dropdown_trigger_label(&[], 0, None, Some(&empty_ph)).as_ref(),
            "物理機材なし"
        );

        let disabled = vec![false, true, false];
        assert_eq!(
            next_enabled_dropdown_index(3, &disabled, 0, 1),
            Some(2),
            "forward step must skip disabled index 1"
        );
        assert_eq!(
            next_enabled_dropdown_index(3, &disabled, 2, -1),
            Some(0),
            "backward step must skip disabled index 1"
        );
        assert_eq!(
            next_enabled_dropdown_index(3, &[true, true, true], 0, 1),
            None
        );
    }
}
