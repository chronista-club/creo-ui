//! Read-only multi-line wrapped text primitive (`CreoSelectableText`) with mouse drag selection,
//! word/all selection, and `Cmd+C` / `Ctrl+C` clipboard copy.

use std::ops::Range;

use creo_ui::tokens;
use gpui::{
    App, AvailableSpace, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, Entity,
    FocusHandle, Focusable, Font, GlobalElementId, Hsla, InteractiveElement, IntoElement,
    KeyBinding, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement,
    Pixels, Point, Render, SharedString, Style, Styled, TextAlign, TextRun, TextStyle, Window,
    WrappedLine, actions, div, point, px, relative, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::{
    CreoAppThemeExt, FontPlatform, build_mono_font_for_platform, logical_px, normalize_font_family,
    resolve_ui_font_with_style, to_hsla,
};

pub const CREO_SELECTABLE_TEXT_KEY_CONTEXT: &str = "CreoSelectableText";

actions!(creo_selectable_text, [Copy, SelectAll]);

/// Register desktop keyboard bindings (`Cmd+C` / `Cmd+A` on macOS, `Ctrl+C` / `Ctrl+A` elsewhere)
/// for `CreoSelectableText`.
pub fn bind_creo_selectable_text_keys(cx: &mut App) {
    cx.bind_keys([
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-c", Copy, Some(CREO_SELECTABLE_TEXT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-a", SelectAll, Some(CREO_SELECTABLE_TEXT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-c", Copy, Some(CREO_SELECTABLE_TEXT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-a", SelectAll, Some(CREO_SELECTABLE_TEXT_KEY_CONTEXT)),
    ]);
}

#[inline]
#[must_use]
fn floor_char_boundary(s: &str, idx: usize) -> usize {
    let mut i = idx.min(s.len());
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

#[must_use]
fn common_prefix_char_boundary(a: &str, b: &str) -> usize {
    let common_bytes = a
        .as_bytes()
        .iter()
        .zip(b.as_bytes().iter())
        .take_while(|(x, y)| x == y)
        .count();
    floor_char_boundary(a, common_bytes)
}

/// Pure selection state machine for read-only multi-line text (window-independent).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectableBuffer {
    pub content: String,
    pub selected_range: Range<usize>,
    pub anchor_offset: usize,
    pub is_selecting: bool,
}

impl SelectableBuffer {
    #[must_use]
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            selected_range: 0..0,
            anchor_offset: 0,
            is_selecting: false,
        }
    }

    /// Replace or stream-append text while preserving active selection across streaming appends.
    pub fn set_content(&mut self, next: impl Into<String>) {
        let next = next.into();
        if next == self.content {
            return;
        }
        if next.starts_with(&self.content) {
            self.content = next;
            return;
        }
        let prefix = common_prefix_char_boundary(&self.content, &next);
        if !self.selected_range.is_empty()
            && self.selected_range.end <= prefix
            && self.anchor_offset <= prefix
        {
            self.content = next;
        } else {
            self.content = next;
            self.selected_range = 0..0;
            self.anchor_offset = 0;
            self.is_selecting = false;
        }
    }

    pub fn start_selection(&mut self, offset: usize, extend: bool) {
        let clamped = floor_char_boundary(&self.content, offset);
        self.is_selecting = true;
        if extend {
            let anchor = floor_char_boundary(&self.content, self.anchor_offset);
            self.anchor_offset = anchor;
            self.selected_range = anchor.min(clamped)..anchor.max(clamped);
        } else {
            self.anchor_offset = clamped;
            self.selected_range = clamped..clamped;
        }
    }

    pub fn update_selection(&mut self, offset: usize) {
        let clamped = floor_char_boundary(&self.content, offset);
        let anchor = floor_char_boundary(&self.content, self.anchor_offset);
        self.anchor_offset = anchor;
        self.selected_range = anchor.min(clamped)..anchor.max(clamped);
    }

    pub fn end_selection(&mut self) {
        self.is_selecting = false;
    }

    pub fn select_word_at(&mut self, offset: usize) {
        if self.content.is_empty() {
            self.clear_selection();
            return;
        }
        let clamped = floor_char_boundary(&self.content, offset);
        let chosen = if clamped == self.content.len() {
            self.content
                .split_word_bound_indices()
                .next_back()
                .map(|(start, seg)| start..start + seg.len())
        } else {
            self.content
                .split_word_bound_indices()
                .find(|(start, seg)| *start <= clamped && clamped < *start + seg.len())
                .map(|(start, seg)| start..start + seg.len())
        };
        if let Some(range) = chosen {
            self.anchor_offset = range.start;
            self.selected_range = range;
            self.is_selecting = false;
        }
    }

    pub fn select_all(&mut self) {
        self.anchor_offset = 0;
        self.selected_range = 0..self.content.len();
    }

    pub fn clear_selection(&mut self) {
        self.selected_range = 0..0;
        self.anchor_offset = 0;
        self.is_selecting = false;
    }

    #[must_use]
    pub fn selected_text(&self) -> &str {
        &self.content[self.selected_range.clone()]
    }
}

/// Split `0..text_len` into up to 3 non-empty `TextRun`s so `sum(run.len) == text_len` (including `\n`).
#[must_use]
pub(crate) fn build_selection_runs(
    text_len: usize,
    selected_range: Range<usize>,
    base_run: TextRun,
    selection_bg: Hsla,
) -> Vec<TextRun> {
    if text_len == 0 {
        return Vec::new();
    }
    let sel_start = selected_range.start.min(text_len);
    let sel_end = selected_range.end.min(text_len);
    if sel_start >= sel_end {
        return vec![TextRun {
            len: text_len,
            ..base_run
        }];
    }

    let mut runs = Vec::with_capacity(3);
    if sel_start > 0 {
        runs.push(TextRun {
            len: sel_start,
            ..base_run.clone()
        });
    }
    runs.push(TextRun {
        len: sel_end - sel_start,
        background_color: Some(selection_bg),
        ..base_run.clone()
    });
    if sel_end < text_len {
        runs.push(TextRun {
            len: text_len - sel_end,
            ..base_run
        });
    }
    runs
}

#[must_use]
pub(crate) fn paragraph_byte_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    for part in text.split('\n') {
        let end = start + part.len();
        ranges.push(start..end);
        start = end + 1;
    }
    ranges
}

struct ShapedParagraph {
    line: WrappedLine,
    byte_range: Range<usize>,
    y_offset: Pixels,
    height: Pixels,
}

fn hit_test_paragraphs(
    local_pt: Point<Pixels>,
    paragraphs: &[ShapedParagraph],
    line_height: Pixels,
    total_len: usize,
) -> usize {
    if total_len == 0 || paragraphs.is_empty() || local_pt.y < px(0.0) {
        return 0;
    }
    for para in paragraphs {
        if local_pt.y < para.y_offset + para.height {
            if para.line.len() == 0 {
                return para.byte_range.start;
            }
            let para_pt = point(local_pt.x, (local_pt.y - para.y_offset).max(px(0.0)));
            let rel_idx = match para.line.closest_index_for_position(para_pt, line_height) {
                Ok(i) | Err(i) => i,
            };
            return para.byte_range.start + rel_idx.min(para.line.len());
        }
    }
    total_len
}

/// Multi-line wrapped selectable text entity (`Entity<CreoSelectableText>`).
pub struct CreoSelectableText {
    focus_handle: FocusHandle,
    buffer: SelectableBuffer,
    font_size: Option<Pixels>,
    font_family: Option<SharedString>,
    monospace: bool,
    text_color: Option<Hsla>,
    last_paragraphs: Vec<ShapedParagraph>,
    last_bounds: Option<Bounds<Pixels>>,
    last_line_height: Pixels,
}

impl CreoSelectableText {
    pub fn new(text: impl Into<String>, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            buffer: SelectableBuffer::new(text),
            font_size: None,
            font_family: None,
            monospace: false,
            text_color: None,
            last_paragraphs: Vec::new(),
            last_bounds: None,
            last_line_height: logical_px(
                tokens::TYPOGRAPHY_SIZE_M * tokens::TYPOGRAPHY_LINE_HEIGHT_NORMAL,
            ),
        }
    }

    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.buffer.set_content(text);
        cx.notify();
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.buffer.content
    }

    #[must_use]
    pub fn selected_text(&self) -> &str {
        self.buffer.selected_text()
    }

    #[must_use]
    pub const fn with_font_size(mut self, font_size: Pixels) -> Self {
        self.font_size = Some(font_size);
        self
    }

    /// Override the font family for this specific `CreoSelectableText` instance (blank strings normalize to `None`).
    #[must_use]
    pub fn with_font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family = normalize_font_family(Some(family));
        self
    }

    /// Set or clear an optional per-instance font family override.
    #[must_use]
    pub fn with_font_family_opt(mut self, family: Option<SharedString>) -> Self {
        self.font_family = normalize_font_family(family);
        self
    }

    /// Dynamically update the per-instance font family override and notify GPUI when changed.
    pub fn set_font_family(&mut self, family: Option<SharedString>, cx: &mut Context<Self>) {
        let normalized = normalize_font_family(family);
        if self.font_family != normalized {
            self.font_family = normalized;
            cx.notify();
        }
    }

    #[must_use]
    pub const fn with_monospace(mut self, monospace: bool) -> Self {
        self.monospace = monospace;
        self
    }

    /// Dynamically toggle monospace rendering (e.g. code block vs prose) and notify GPUI when changed.
    pub fn set_monospace(&mut self, monospace: bool, cx: &mut Context<Self>) {
        if self.monospace != monospace {
            self.monospace = monospace;
            cx.notify();
        }
    }

    #[must_use]
    pub fn with_text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = Some(color.into());
        self
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        let selected = self.buffer.selected_text();
        if !selected.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(selected.to_owned()));
        }
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.buffer.select_all();
        cx.notify();
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds else {
            return 0;
        };
        let local_pt = point(position.x - bounds.left(), position.y - bounds.top());
        hit_test_paragraphs(
            local_pt,
            &self.last_paragraphs,
            self.last_line_height,
            self.buffer.content.len(),
        )
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        let idx = self.index_for_mouse_position(event.position);
        if event.click_count >= 3 {
            self.buffer.select_all();
        } else if event.click_count == 2 {
            self.buffer.select_word_at(idx);
        } else {
            self.buffer.start_selection(idx, event.modifiers.shift);
        }
        cx.notify();
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.buffer.end_selection();
    }

    fn on_mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.buffer.is_selecting {
            let idx = self.index_for_mouse_position(event.position);
            self.buffer.update_selection(idx);
            cx.notify();
        }
    }

    fn resolve_typography(&self, window: &Window, cx: &App) -> (Font, Pixels, Pixels, Hsla, Hsla) {
        let theme = cx.creo_theme_for_window(window);
        let style = window.text_style();
        let resolved_font = resolve_selectable_text_font(
            self.font_family.as_ref(),
            self.monospace,
            &style,
            cx.creo_ui_font_family(),
            cx.creo_mono_font_family(),
            FontPlatform::current(),
        );
        let font_size = self
            .font_size
            .unwrap_or_else(|| logical_px(tokens::TYPOGRAPHY_SIZE_M));
        let line_height = font_size * tokens::TYPOGRAPHY_LINE_HEIGHT_NORMAL;
        let text_color = self
            .text_color
            .unwrap_or_else(|| to_hsla(theme.text_primary));
        let selection_bg = to_hsla(theme.focus_ring_color).opacity(0.28);
        (
            resolved_font,
            font_size,
            line_height,
            text_color,
            selection_bg,
        )
    }
}

#[must_use]
pub(crate) fn resolve_selectable_text_font(
    explicit_family: Option<&SharedString>,
    monospace: bool,
    style: &TextStyle,
    global_ui_family: Option<SharedString>,
    global_mono_family: Option<SharedString>,
    platform: FontPlatform,
) -> Font {
    if let Some(explicit) = explicit_family.and_then(|f| normalize_font_family(Some(f.clone()))) {
        let mut resolved = style.font();
        resolved.family = explicit;
        if resolved.fallbacks.is_none() {
            resolved.fallbacks = Some(if monospace {
                platform.mono_fallbacks()
            } else {
                platform.ui_fallbacks()
            });
        }
        return resolved;
    }

    if monospace {
        let mut mono = build_mono_font_for_platform(global_mono_family, platform);
        mono.weight = style.font_weight;
        mono.style = style.font_style;
        mono
    } else {
        resolve_ui_font_with_style(style, global_ui_family, platform)
    }
}

impl Focusable for CreoSelectableText {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

struct SelectableTextElement {
    view: Entity<CreoSelectableText>,
}

struct SelectableTextPrepaint {
    paragraphs: Vec<ShapedParagraph>,
    line_height: Pixels,
}

impl Element for SelectableTextElement {
    type RequestLayoutState = ();
    type PrepaintState = SelectableTextPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();

        let view = self.view.clone();
        let layout_id = window.request_measured_layout(
            style,
            move |known_dimensions, available_space, window, cx| {
                let wrap_width = known_dimensions.width.or(match available_space.width {
                    AvailableSpace::Definite(w) => Some(w),
                    _ => None,
                });

                let (text, resolved_font, font_size, line_height, text_color) = {
                    let state = view.read(cx);
                    let (f, fs, lh, tc, _) = state.resolve_typography(window, cx);
                    (
                        SharedString::from(state.buffer.content.clone()),
                        f,
                        fs,
                        lh,
                        tc,
                    )
                };

                if text.is_empty() {
                    let w = wrap_width.unwrap_or(px(0.0));
                    let h = known_dimensions.height.unwrap_or(line_height);
                    return size(w, h);
                }

                let run = TextRun {
                    len: text.len(),
                    font: resolved_font,
                    color: text_color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };

                let lines = window
                    .text_system()
                    .shape_text(text, font_size, &[run], wrap_width, None)
                    .unwrap_or_default();

                let mut total_height = px(0.0);
                let mut max_width = px(0.0);
                for line in &lines {
                    let sz = line.size(line_height);
                    total_height += sz.height;
                    if sz.width > max_width {
                        max_width = sz.width;
                    }
                }
                if total_height <= px(0.0) {
                    total_height = line_height;
                }

                let width = wrap_width.unwrap_or(max_width);
                let height = known_dimensions.height.unwrap_or(total_height);
                size(width, height)
            },
        );

        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let (text, selected_range, resolved_font, font_size, line_height, text_color, selection_bg) = {
            let state = self.view.read(cx);
            let (f, fs, lh, tc, sb) = state.resolve_typography(window, cx);
            (
                SharedString::from(state.buffer.content.clone()),
                state.buffer.selected_range.clone(),
                f,
                fs,
                lh,
                tc,
                sb,
            )
        };

        if text.is_empty() {
            return SelectableTextPrepaint {
                paragraphs: Vec::new(),
                line_height,
            };
        }

        let base_run = TextRun {
            len: text.len(),
            font: resolved_font,
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let runs = build_selection_runs(text.len(), selected_range, base_run, selection_bg);
        let byte_ranges = paragraph_byte_ranges(text.as_ref());
        let wrap_width = (bounds.size.width > px(0.0)).then_some(bounds.size.width);

        let wrapped_lines = window
            .text_system()
            .shape_text(text, font_size, &runs, wrap_width, None)
            .unwrap_or_default();

        let mut paragraphs = Vec::with_capacity(wrapped_lines.len());
        let mut y_offset = px(0.0);
        for (line, byte_range) in wrapped_lines.into_iter().zip(byte_ranges) {
            let h = line.size(line_height).height;
            paragraphs.push(ShapedParagraph {
                line,
                byte_range,
                y_offset,
                height: h,
            });
            y_offset += h;
        }

        SelectableTextPrepaint {
            paragraphs,
            line_height,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let line_height = prepaint.line_height;
        let mut origin = bounds.origin;
        for para in &prepaint.paragraphs {
            let _ =
                para.line
                    .paint_background(origin, line_height, TextAlign::Left, None, window, cx);
            let _ = para
                .line
                .paint(origin, line_height, TextAlign::Left, None, window, cx);
            origin.y += para.height;
        }

        let paragraphs = std::mem::take(&mut prepaint.paragraphs);
        self.view.update(cx, |state, _cx| {
            state.last_paragraphs = paragraphs;
            state.last_bounds = Some(bounds);
            state.last_line_height = line_height;
        });
    }
}

impl Render for CreoSelectableText {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w_full()
            .key_context(CREO_SELECTABLE_TEXT_KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::select_all))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(SelectableTextElement { view: cx.entity() })
    }
}

#[cfg(test)]
mod tests {
    use gpui::hsla;

    use super::*;

    #[test]
    fn forward_reverse_and_shift_drag_selection_with_japanese_and_emoji() {
        let text = "こんにちは 🌍\n日本語テスト🎉です";
        let mut buf = SelectableBuffer::new(text);

        let idx_world = "こんにちは ".len();
        let idx_after_emoji = idx_world + "🌍".len();
        let idx_newline = idx_after_emoji + "\n".len();
        let idx_after_nihongo = idx_newline + "日本語".len();

        // Forward drag across newline
        buf.start_selection(idx_world, false);
        buf.update_selection(idx_after_nihongo);
        buf.end_selection();
        assert_eq!(buf.selected_text(), "🌍\n日本語");
        assert!(!buf.is_selecting);

        // Reverse drag (right-to-left / bottom-to-top)
        buf.start_selection(idx_after_nihongo, false);
        buf.update_selection(idx_world);
        assert_eq!(buf.selected_text(), "🌍\n日本語");

        // Shift-extend from existing anchor (anchor is idx_after_nihongo)
        buf.start_selection(0, true);
        assert_eq!(buf.selected_text(), "こんにちは 🌍\n日本語");

        // Mid-codepoint offset snaps safely to char boundary
        buf.start_selection(1, false);
        buf.update_selection(idx_world + 1);
        assert!(buf.content.is_char_boundary(buf.selected_range.start));
        assert!(buf.content.is_char_boundary(buf.selected_range.end));
    }

    #[test]
    fn double_click_selects_word_across_ascii_japanese_and_emoji() {
        let text = "hello カタカナ 世界 🎉!";
        let mut buf = SelectableBuffer::new(text);

        // Inside "hello"
        buf.select_word_at(2);
        assert_eq!(buf.selected_text(), "hello");

        // Inside Katakana run "カタカナ" (UAX #29 groups Katakana)
        let katakana_start = "hello ".len();
        buf.select_word_at(katakana_start + 3);
        assert_eq!(buf.selected_text(), "カタカナ");

        // Inside Han ideographs "世界" (UAX #29 segments each ideograph cleanly on UTF-8 boundary)
        let sekai_start = "hello カタカナ ".len();
        buf.select_word_at(sekai_start + 3);
        assert_eq!(buf.selected_text(), "界");

        // Inside emoji
        let emoji_start = "hello カタカナ 世界 ".len();
        buf.select_word_at(emoji_start);
        assert_eq!(buf.selected_text(), "🎉");

        // Select all & clear
        buf.select_all();
        assert_eq!(buf.selected_text(), text);
        buf.clear_selection();
        assert_eq!(buf.selected_text(), "");
    }

    #[test]
    fn streaming_append_preserves_selection_and_full_replace_keeps_char_boundaries() {
        let mut buf = SelectableBuffer::new("AI応答: テスト");
        let start = "AI応答: ".len();
        let end = buf.content.len();
        buf.start_selection(start, false);
        buf.update_selection(end);
        assert_eq!(buf.selected_text(), "テスト");

        // Streaming append preserves selected_range and anchor_offset
        buf.set_content("AI応答: テストの続きを出力中です🚀");
        assert_eq!(buf.selected_range, start..end);
        assert_eq!(buf.anchor_offset, start);
        assert_eq!(buf.selected_text(), "テスト");

        // Full replacement with shorter multibyte string safely resets without panicking
        buf.set_content("別");
        assert!(buf.content.is_char_boundary(buf.selected_range.start));
        assert!(buf.content.is_char_boundary(buf.selected_range.end));
        assert_eq!(buf.selected_text(), "");
    }

    #[test]
    fn selection_runs_always_sum_to_full_text_len_including_newlines() {
        let text = "line1\n\nline3 🎉\n";
        let base = TextRun {
            len: text.len(),
            font: gpui::font("Menlo"),
            color: hsla(0.0, 0.0, 1.0, 1.0),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let sel_bg = hsla(0.4, 0.8, 0.5, 0.3);

        for range in [0..0, 0..text.len(), 3..10, 6..7] {
            let runs = build_selection_runs(text.len(), range, base.clone(), sel_bg);
            let total: usize = runs.iter().map(|r| r.len).sum();
            assert_eq!(total, text.len());
            assert!(runs.iter().all(|r| r.len > 0));
        }

        let paras = paragraph_byte_ranges(text);
        assert_eq!(paras, vec![0..5, 6..6, 7..17, 18..18]);
    }

    #[test]
    fn selectable_text_font_resolution_honors_explicit_monospace_global_and_parent_inheritance() {
        let default_style = TextStyle::default();

        // 1. Explicit per-instance `with_font_family` takes top priority.
        let explicit = SharedString::from("Fira Code");
        let resolved_explicit = resolve_selectable_text_font(
            Some(&explicit),
            true,
            &default_style,
            Some(SharedString::from("Gen Interface JP")),
            Some(SharedString::from("JetBrains Mono")),
            FontPlatform::MacOs,
        );
        assert_eq!(resolved_explicit.family.as_ref(), "Fira Code");
        assert!(resolved_explicit.fallbacks.is_some());

        // 2. Monospace without explicit override uses global mono font (or OS default) + mono fallbacks.
        let resolved_mono_custom = resolve_selectable_text_font(
            None,
            true,
            &default_style,
            Some(SharedString::from("Gen Interface JP")),
            Some(SharedString::from("JetBrains Mono")),
            FontPlatform::MacOs,
        );
        assert_eq!(resolved_mono_custom.family.as_ref(), "JetBrains Mono");
        assert_eq!(
            resolved_mono_custom
                .fallbacks
                .as_ref()
                .unwrap()
                .fallback_list()[0],
            "Menlo"
        );

        let resolved_mono_default = resolve_selectable_text_font(
            None,
            true,
            &default_style,
            None,
            None,
            FontPlatform::Windows,
        );
        assert_eq!(resolved_mono_default.family.as_ref(), "Consolas");

        // 3. Prose with `.SystemUIFont` style uses global UI font when configured, or OS `.SystemUIFont` when None.
        let resolved_prose_global = resolve_selectable_text_font(
            None,
            false,
            &default_style,
            Some(SharedString::from("Gen Interface JP")),
            Some(SharedString::from("JetBrains Mono")),
            FontPlatform::MacOs,
        );
        assert_eq!(resolved_prose_global.family.as_ref(), "Gen Interface JP");

        let resolved_prose_os = resolve_selectable_text_font(
            None,
            false,
            &default_style,
            None,
            None,
            FontPlatform::MacOs,
        );
        assert_eq!(resolved_prose_os.family.as_ref(), ".SystemUIFont");

        // 4. Prose inside a parent `div().font_family("Georgia")` inherits parent font family cleanly.
        let parent_style = TextStyle {
            font_family: SharedString::from("Georgia"),
            ..Default::default()
        };
        let resolved_prose_inherited = resolve_selectable_text_font(
            None,
            false,
            &parent_style,
            Some(SharedString::from("Gen Interface JP")),
            None,
            FontPlatform::MacOs,
        );
        assert_eq!(resolved_prose_inherited.family.as_ref(), "Georgia");
    }
}
