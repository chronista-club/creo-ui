//! Multi-line wrapped text input primitive (`CreoTextarea`) with Japanese IME (`EntityInputHandler`),
//! Undo/Redo history, configurable submit mode (`EnterSubmits` / `NewlineOnEnter`), and vertical scrolling.

use std::ops::Range;

use creo_ui::tokens;
use gpui::{
    App, AvailableSpace, Bounds, ClipboardItem, ContentMask, Context, CursorStyle, Element,
    ElementId, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable,
    GlobalElementId, Hsla, InteractiveElement, IntoElement, KeyBinding, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels, Point, Render,
    ScrollEvent, SharedString, Style, Styled, TextAlign, TextRun, UTF16Selection, UnderlineStyle,
    Window, WrappedLine, actions, div, fill, point, px, relative, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::{CreoAppThemeExt, logical_px, to_hsla, to_rgba};

pub const CREO_TEXTAREA_KEY_CONTEXT: &str = "CreoTextarea";
const MAX_UNDO_HISTORY: usize = 100;

actions!(
    creo_textarea,
    [
        Backspace,
        Delete,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        Home,
        End,
        SelectHome,
        SelectEnd,
        SelectAll,
        EnterAction,
        ShiftEnterAction,
        ModEnterAction,
        Paste,
        Cut,
        Copy,
        Undo,
        Redo,
        ShowCharacterPalette,
    ]
);

/// Register desktop keyboard bindings (`cmd-*` on macOS, `ctrl-*` elsewhere) for `CreoTextarea`.
pub fn bind_creo_textarea_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("delete", Delete, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("left", Left, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("right", Right, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("up", Up, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("down", Down, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("shift-left", SelectLeft, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("shift-right", SelectRight, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("shift-up", SelectUp, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("shift-down", SelectDown, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("home", Home, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("end", End, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("shift-home", SelectHome, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("shift-end", SelectEnd, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new("enter", EnterAction, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        KeyBinding::new(
            "shift-enter",
            ShiftEnterAction,
            Some(CREO_TEXTAREA_KEY_CONTEXT),
        ),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-enter", ModEnterAction, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-a", SelectAll, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-c", Copy, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-x", Cut, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-v", Paste, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-z", Undo, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-shift-z", Redo, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new(
            "ctrl-cmd-space",
            ShowCharacterPalette,
            Some(CREO_TEXTAREA_KEY_CONTEXT),
        ),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new(
            "ctrl-enter",
            ModEnterAction,
            Some(CREO_TEXTAREA_KEY_CONTEXT),
        ),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-a", SelectAll, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-c", Copy, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-x", Cut, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-v", Paste, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-z", Undo, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-shift-z", Redo, Some(CREO_TEXTAREA_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-y", Redo, Some(CREO_TEXTAREA_KEY_CONTEXT)),
    ]);
}

/// Submit vs newline key behavior for [`CreoTextarea`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextareaSubmitMode {
    /// `Enter` emits `on_submit` (when `!is_composing()`), `Shift+Enter` inserts `"\n"`.
    #[default]
    EnterSubmits,
    /// `Enter` and `Shift+Enter` insert `"\n"`, `Cmd+Enter` (macOS) / `Ctrl+Enter` submits.
    NewlineOnEnter,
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
fn normalize_newlines(text: &str) -> String {
    if text.contains('\r') {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text.to_owned()
    }
}

fn push_history(stack: &mut Vec<(String, Range<usize>)>, entry: (String, Range<usize>)) {
    if stack.len() >= MAX_UNDO_HISTORY {
        let overflow = stack.len() + 1 - MAX_UNDO_HISTORY;
        stack.drain(0..overflow);
    }
    stack.push(entry);
}

/// Pure multi-line UTF-8 / UTF-16 text + IME + Undo/Redo state machine (window-independent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextareaBuffer {
    pub content: String,
    pub selected_range: Range<usize>,
    pub selection_reversed: bool,
    pub marked_range: Option<Range<usize>>,
    undo_stack: Vec<(String, Range<usize>)>,
    redo_stack: Vec<(String, Range<usize>)>,
    pre_ime_snapshot: Option<(String, Range<usize>)>,
}

impl Default for TextareaBuffer {
    fn default() -> Self {
        Self::new("")
    }
}

impl TextareaBuffer {
    #[must_use]
    pub fn new(initial: impl Into<String>) -> Self {
        let content = normalize_newlines(&initial.into());
        let end = content.len();
        Self {
            content,
            selected_range: end..end,
            selection_reversed: false,
            marked_range: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            pre_ime_snapshot: None,
        }
    }

    #[must_use]
    pub fn is_composing(&self) -> bool {
        self.marked_range.is_some()
    }

    /// Guard against premature submission while Japanese IME is actively converting text.
    #[must_use]
    pub fn can_submit(&self) -> bool {
        !self.is_composing()
    }

    #[must_use]
    pub fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    #[must_use]
    pub fn offset_from_utf16(&self, offset_utf16: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset_utf16 {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    #[must_use]
    pub fn offset_to_utf16(&self, offset_utf8: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset_utf8 {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    #[must_use]
    pub fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    #[must_use]
    pub fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    #[must_use]
    pub fn previous_boundary(&self, offset: usize) -> usize {
        let clamped = floor_char_boundary(&self.content, offset);
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < clamped).then_some(idx))
            .unwrap_or(0)
    }

    #[must_use]
    pub fn next_boundary(&self, offset: usize) -> usize {
        let clamped = floor_char_boundary(&self.content, offset);
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > clamped).then_some(idx))
            .unwrap_or(self.content.len())
    }

    pub fn move_to(&mut self, offset: usize) {
        let clamped = floor_char_boundary(&self.content, offset);
        self.selected_range = clamped..clamped;
        self.selection_reversed = false;
    }

    pub fn select_to(&mut self, offset: usize) {
        let clamped = floor_char_boundary(&self.content, offset);
        if self.selection_reversed {
            self.selected_range.start = clamped;
        } else {
            self.selected_range.end = clamped;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
    }

    pub fn select_all(&mut self) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
    }

    /// Byte offset of the start of the logical line containing `offset`.
    #[must_use]
    pub fn line_start_at(&self, offset: usize) -> usize {
        let clamped = floor_char_boundary(&self.content, offset);
        self.content[..clamped].rfind('\n').map_or(0, |nl| nl + 1)
    }

    /// Byte offset of the end (before `\n`) of the logical line containing `offset`.
    #[must_use]
    pub fn line_end_at(&self, offset: usize) -> usize {
        let clamped = floor_char_boundary(&self.content, offset);
        self.content[clamped..]
            .find('\n')
            .map_or(self.content.len(), |rel| clamped + rel)
    }

    /// Logical 0-based `(line, grapheme_column)` for `offset`.
    #[must_use]
    pub fn line_col_at(&self, offset: usize) -> (usize, usize) {
        let clamped = floor_char_boundary(&self.content, offset);
        let line = self.content[..clamped]
            .bytes()
            .filter(|&b| b == b'\n')
            .count();
        let start = self.line_start_at(clamped);
        let col = self.content[start..clamped].graphemes(true).count();
        (line, col)
    }

    /// Resolve a logical `(line, grapheme_column)` back to a UTF-8 byte offset, clamped to line end.
    #[must_use]
    pub fn offset_at_line_col(&self, target_line: usize, target_col: usize) -> usize {
        let mut line_start = 0;
        for (idx, part) in self.content.split('\n').enumerate() {
            if idx == target_line {
                let rel = part
                    .grapheme_indices(true)
                    .nth(target_col)
                    .map_or(part.len(), |(byte_idx, _)| byte_idx);
                return line_start + rel;
            }
            line_start += part.len() + 1;
        }
        self.content.len()
    }

    pub fn move_line_home(&mut self, select: bool) {
        let target = self.line_start_at(self.cursor_offset());
        if select {
            self.select_to(target);
        } else {
            self.move_to(target);
        }
    }

    pub fn move_line_end(&mut self, select: bool) {
        let target = self.line_end_at(self.cursor_offset());
        if select {
            self.select_to(target);
        } else {
            self.move_to(target);
        }
    }

    pub fn move_up_logical(&mut self, select: bool) {
        let (line, col) = self.line_col_at(self.cursor_offset());
        let target = if line == 0 {
            0
        } else {
            self.offset_at_line_col(line - 1, col)
        };
        if select {
            self.select_to(target);
        } else {
            self.move_to(target);
        }
    }

    pub fn move_down_logical(&mut self, select: bool) {
        let total_lines = self.content.bytes().filter(|&b| b == b'\n').count() + 1;
        let (line, col) = self.line_col_at(self.cursor_offset());
        let target = if line + 1 >= total_lines {
            self.content.len()
        } else {
            self.offset_at_line_col(line + 1, col)
        };
        if select {
            self.select_to(target);
        } else {
            self.move_to(target);
        }
    }

    pub fn insert_newline(&mut self) {
        self.replace_text_utf16(None, "\n");
    }

    pub fn replace_text_utf16(&mut self, range_utf16: Option<Range<usize>>, new_text: &str) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let normalized = normalize_newlines(new_text);
        let pre_snapshot = self
            .pre_ime_snapshot
            .take()
            .unwrap_or_else(|| (self.content.clone(), self.selected_range.clone()));

        let mut updated =
            String::with_capacity(self.content.len() - range.len() + normalized.len());
        updated.push_str(&self.content[..range.start]);
        updated.push_str(&normalized);
        updated.push_str(&self.content[range.end..]);

        let cursor = range.start + normalized.len();
        self.content = updated;
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;

        if self.content != pre_snapshot.0 {
            push_history(&mut self.undo_stack, pre_snapshot);
            self.redo_stack.clear();
        }
    }

    pub fn replace_and_mark_utf16(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
    ) {
        if self.pre_ime_snapshot.is_none() && self.marked_range.is_none() {
            self.pre_ime_snapshot = Some((self.content.clone(), self.selected_range.clone()));
        }

        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let normalized = normalize_newlines(new_text);
        let mut updated =
            String::with_capacity(self.content.len() - range.len() + normalized.len());
        updated.push_str(&self.content[..range.start]);
        updated.push_str(&normalized);
        updated.push_str(&self.content[range.end..]);
        self.content = updated;

        self.marked_range =
            (!normalized.is_empty()).then_some(range.start..range.start + normalized.len());

        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_len_utf16 = normalized.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + sel.start.min(inserted_len_utf16)
                        ..insertion_start_utf16 + sel.end.min(inserted_len_utf16)),
                )
            })
            .unwrap_or_else(|| range.start + normalized.len()..range.start + normalized.len());
        self.selection_reversed = false;

        if self.marked_range.is_none()
            && let Some(snapshot) = self.pre_ime_snapshot.take()
            && self.content != snapshot.0
        {
            push_history(&mut self.undo_stack, snapshot);
            self.redo_stack.clear();
        }
    }

    pub fn unmark_text(&mut self) {
        self.marked_range = None;
        if let Some(snapshot) = self.pre_ime_snapshot.take()
            && self.content != snapshot.0
        {
            push_history(&mut self.undo_stack, snapshot);
            self.redo_stack.clear();
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some((prev_content, prev_range)) = self.undo_stack.pop() else {
            return false;
        };
        push_history(
            &mut self.redo_stack,
            (self.content.clone(), self.selected_range.clone()),
        );
        self.content = prev_content;
        self.selected_range = prev_range;
        self.selection_reversed = false;
        self.marked_range = None;
        self.pre_ime_snapshot = None;
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some((next_content, next_range)) = self.redo_stack.pop() else {
            return false;
        };
        push_history(
            &mut self.undo_stack,
            (self.content.clone(), self.selected_range.clone()),
        );
        self.content = next_content;
        self.selected_range = next_range;
        self.selection_reversed = false;
        self.marked_range = None;
        self.pre_ime_snapshot = None;
        true
    }
}

#[must_use]
pub(crate) fn compute_textarea_viewport_height(
    content_height: f32,
    line_height: f32,
    min_rows: usize,
    max_rows: Option<usize>,
) -> f32 {
    let lh = line_height.max(1.0);
    let min_r = min_rows.max(1);
    let min_h = (min_r as f32) * lh;
    let max_h = max_rows
        .map(|m| (m.max(min_r) as f32) * lh)
        .unwrap_or(f32::INFINITY);
    content_height.max(min_h).min(max_h)
}

#[must_use]
pub(crate) fn compute_vertical_scroll(
    scroll_y: f32,
    caret_y: f32,
    line_height: f32,
    content_height: f32,
    viewport_h: f32,
) -> f32 {
    if viewport_h <= 0.0 {
        return 0.0;
    }
    let max_scroll = (content_height - viewport_h).max(0.0);
    let mut next = scroll_y.clamp(0.0, max_scroll);
    if caret_y < next {
        next = caret_y;
    } else if caret_y + line_height > next + viewport_h {
        next = (caret_y + line_height) - viewport_h;
    }
    next.clamp(0.0, max_scroll)
}

#[must_use]
fn paragraph_byte_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    for part in text.split('\n') {
        let end = start + part.len();
        ranges.push(start..end);
        start = end + 1;
    }
    ranges
}

#[must_use]
pub(crate) fn build_textarea_runs(
    text_len: usize,
    is_placeholder: bool,
    selected_range: Range<usize>,
    marked_range: Option<Range<usize>>,
    base_run: TextRun,
    selection_bg: Hsla,
    mark_color: Hsla,
) -> Vec<TextRun> {
    if text_len == 0 {
        return Vec::new();
    }
    if is_placeholder {
        return vec![TextRun {
            len: text_len,
            ..base_run
        }];
    }

    let sel_start = selected_range.start.min(text_len);
    let sel_end = selected_range.end.min(text_len);
    let has_sel = sel_start < sel_end;

    let mark = marked_range.and_then(|r| {
        let s = r.start.min(text_len);
        let e = r.end.min(text_len);
        (s < e).then_some(s..e)
    });

    if !has_sel && mark.is_none() {
        return vec![TextRun {
            len: text_len,
            ..base_run
        }];
    }

    let mut stops = Vec::with_capacity(6);
    stops.push(0);
    stops.push(text_len);
    if has_sel {
        stops.push(sel_start);
        stops.push(sel_end);
    }
    if let Some(ref m) = mark {
        stops.push(m.start);
        stops.push(m.end);
    }
    stops.sort_unstable();
    stops.dedup();

    let underline_style = UnderlineStyle {
        color: Some(mark_color),
        thickness: px(2.0),
        wavy: false,
    };

    stops
        .windows(2)
        .map(|pair| {
            let (s, e) = (pair[0], pair[1]);
            let in_sel = has_sel && s >= sel_start && e <= sel_end;
            let in_mark = mark.as_ref().is_some_and(|m| s >= m.start && e <= m.end);
            TextRun {
                len: e - s,
                background_color: in_sel.then_some(selection_bg),
                underline: in_mark.then_some(underline_style),
                ..base_run.clone()
            }
        })
        .collect()
}

struct TextareaParagraph {
    line: WrappedLine,
    byte_range: Range<usize>,
    y_offset: Pixels,
    height: Pixels,
}

fn hit_test_paragraphs(
    local_pt: Point<Pixels>,
    paragraphs: &[TextareaParagraph],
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
            let rel = match para.line.closest_index_for_position(para_pt, line_height) {
                Ok(i) | Err(i) => i,
            };
            return para.byte_range.start + rel.min(para.line.len());
        }
    }
    total_len
}

fn position_in_paragraphs(
    paragraphs: &[TextareaParagraph],
    byte_offset: usize,
    line_height: Pixels,
) -> Point<Pixels> {
    if paragraphs.is_empty() {
        return point(px(0.0), px(0.0));
    }
    for para in paragraphs {
        if byte_offset <= para.byte_range.end {
            let rel = byte_offset
                .saturating_sub(para.byte_range.start)
                .min(para.line.len());
            let pos = para
                .line
                .position_for_index(rel, line_height)
                .unwrap_or_else(|| point(px(0.0), px(0.0)));
            return point(pos.x, para.y_offset + pos.y);
        }
    }
    if let Some(last) = paragraphs.last() {
        let pos = last
            .line
            .position_for_index(last.line.len(), line_height)
            .unwrap_or_else(|| point(px(0.0), px(0.0)));
        return point(pos.x, last.y_offset + pos.y);
    }
    point(px(0.0), px(0.0))
}

type TextareaCallback =
    Box<dyn Fn(SharedString, &mut Window, &mut Context<CreoTextarea>) + 'static>;

/// Multi-line text input entity (`Entity<CreoTextarea>`) with Japanese IME, Undo/Redo, and auto-scroll.
pub struct CreoTextarea {
    focus_handle: FocusHandle,
    buffer: TextareaBuffer,
    placeholder: SharedString,
    submit_mode: TextareaSubmitMode,
    min_rows: usize,
    max_rows: Option<usize>,
    disabled: bool,
    last_paragraphs: Vec<TextareaParagraph>,
    last_shaped_text: SharedString,
    last_bounds: Option<Bounds<Pixels>>,
    last_line_height: Pixels,
    last_content_height: Pixels,
    scroll_offset_y: Pixels,
    scroll_to_caret_pending: bool,
    preferred_x: Option<Pixels>,
    is_selecting: bool,
    on_change: Option<TextareaCallback>,
    on_submit: Option<TextareaCallback>,
}

impl CreoTextarea {
    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            buffer: TextareaBuffer::default(),
            placeholder: placeholder.into(),
            submit_mode: TextareaSubmitMode::EnterSubmits,
            min_rows: 2,
            max_rows: Some(8),
            disabled: false,
            last_paragraphs: Vec::new(),
            last_shaped_text: SharedString::default(),
            last_bounds: None,
            last_line_height: logical_px(
                tokens::TYPOGRAPHY_SIZE_M * tokens::TYPOGRAPHY_LINE_HEIGHT_NORMAL,
            ),
            last_content_height: px(0.0),
            scroll_offset_y: px(0.0),
            scroll_to_caret_pending: false,
            preferred_x: None,
            is_selecting: false,
            on_change: None,
            on_submit: None,
        }
    }

    #[must_use]
    pub fn with_text(mut self, initial: impl Into<String>) -> Self {
        self.buffer = TextareaBuffer::new(initial);
        self
    }

    #[must_use]
    pub const fn with_submit_mode(mut self, mode: TextareaSubmitMode) -> Self {
        self.submit_mode = mode;
        self
    }

    #[must_use]
    pub fn with_rows(mut self, min_rows: usize, max_rows: Option<usize>) -> Self {
        let min_r = min_rows.max(1);
        self.min_rows = min_r;
        self.max_rows = max_rows.map(|m| m.max(min_r));
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.is_selecting = false;
        }
    }

    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut Context<Self>) + 'static,
    ) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// Registers a handler invoked when submit is triggered outside IME composition.
    ///
    /// Note: `handler` runs while `Entity<CreoTextarea>` holds an exclusive GPUI lease (`Context<Self>`).
    /// To re-read or mutate the same `Entity<CreoTextarea>` from a parent view, schedule that work
    /// with `window.defer(cx, ...)`.
    #[must_use]
    pub fn on_submit(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut Context<Self>) + 'static,
    ) -> Self {
        self.on_submit = Some(Box::new(handler));
        self
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.buffer.content
    }

    #[must_use]
    pub fn is_composing(&self) -> bool {
        self.buffer.is_composing()
    }

    #[must_use]
    pub fn can_submit(&self) -> bool {
        self.buffer.can_submit()
    }

    pub fn set_text(&mut self, text: impl Into<String>, window: &Window, cx: &mut Context<Self>) {
        self.buffer = TextareaBuffer::new(text);
        self.last_paragraphs.clear();
        self.last_shaped_text = SharedString::default();
        self.scroll_offset_y = px(0.0);
        self.scroll_to_caret_pending = true;
        self.preferred_x = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn emit_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(callback) = self.on_change.take() {
            let text = SharedString::from(self.buffer.content.clone());
            callback(text, window, cx);
            self.on_change = Some(callback);
        }
    }

    fn emit_submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.buffer.can_submit() {
            return;
        }
        let text = SharedString::from(self.buffer.content.clone());
        if let Some(callback) = self.on_submit.take() {
            callback(text, window, cx);
            self.on_submit = Some(callback);
        }
    }

    fn move_vertical(&mut self, delta_lines: f32, select: bool) {
        if self.last_paragraphs.is_empty() || self.last_shaped_text.as_ref() != self.buffer.content
        {
            self.preferred_x = None;
            if delta_lines < 0.0 {
                self.buffer.move_up_logical(select);
            } else {
                self.buffer.move_down_logical(select);
            }
            return;
        }

        let cursor_pos = position_in_paragraphs(
            &self.last_paragraphs,
            self.buffer.cursor_offset(),
            self.last_line_height,
        );
        let pref_x = *self.preferred_x.get_or_insert(cursor_pos.x);
        let target_y = cursor_pos.y + self.last_line_height * delta_lines;

        let target_offset = if target_y < px(0.0) {
            0
        } else if target_y >= self.last_content_height {
            self.buffer.content.len()
        } else {
            hit_test_paragraphs(
                point(pref_x, target_y),
                &self.last_paragraphs,
                self.last_line_height,
                self.buffer.content.len(),
            )
        };

        if select {
            self.buffer.select_to(target_offset);
        } else {
            self.buffer.move_to(target_offset);
        }
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        if self.buffer.selected_range.is_empty() {
            let prev = self.buffer.previous_boundary(self.buffer.cursor_offset());
            self.buffer.move_to(prev);
        } else {
            self.buffer.move_to(self.buffer.selected_range.start);
        }
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        if self.buffer.selected_range.is_empty() {
            let next = self.buffer.next_boundary(self.buffer.selected_range.end);
            self.buffer.move_to(next);
        } else {
            self.buffer.move_to(self.buffer.selected_range.end);
        }
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(-1.0, false);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(1.0, false);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        let prev = self.buffer.previous_boundary(self.buffer.cursor_offset());
        self.buffer.select_to(prev);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        let next = self.buffer.next_boundary(self.buffer.cursor_offset());
        self.buffer.select_to(next);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(-1.0, true);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_down(&mut self, _: &SelectDown, window: &mut Window, cx: &mut Context<Self>) {
        self.move_vertical(1.0, true);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        self.buffer.move_line_home(false);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        self.buffer.move_line_end(false);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_home(&mut self, _: &SelectHome, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        self.buffer.move_line_home(true);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_end(&mut self, _: &SelectEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        self.buffer.move_line_end(true);
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.preferred_x = None;
        self.buffer.select_all();
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.buffer.selected_range.is_empty() {
            let prev = self.buffer.previous_boundary(self.buffer.cursor_offset());
            if self.buffer.cursor_offset() == prev {
                return;
            }
            self.buffer.select_to(prev);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.buffer.selected_range.is_empty() {
            let next = self.buffer.next_boundary(self.buffer.cursor_offset());
            if self.buffer.cursor_offset() == next {
                return;
            }
            self.buffer.select_to(next);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn enter(&mut self, _: &EnterAction, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || !self.buffer.can_submit() {
            return;
        }
        match self.submit_mode {
            TextareaSubmitMode::EnterSubmits => self.emit_submit(window, cx),
            TextareaSubmitMode::NewlineOnEnter => {
                self.replace_text_in_range(None, "\n", window, cx);
            }
        }
    }

    fn shift_enter(&mut self, _: &ShiftEnterAction, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || !self.buffer.can_submit() {
            return;
        }
        self.replace_text_in_range(None, "\n", window, cx);
    }

    fn mod_enter(&mut self, _: &ModEnterAction, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || !self.buffer.can_submit() {
            return;
        }
        self.emit_submit(window, cx);
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.buffer.selected_range.is_empty() {
            let slice = self.buffer.content[self.buffer.selected_range.clone()].to_string();
            cx.write_to_clipboard(ClipboardItem::new_string(slice));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if !self.buffer.selected_range.is_empty() {
            let slice = self.buffer.content[self.buffer.selected_range.clone()].to_string();
            cx.write_to_clipboard(ClipboardItem::new_string(slice));
            self.replace_text_in_range(None, "", window, cx);
        }
    }

    fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.buffer.undo() {
            self.preferred_x = None;
            self.scroll_to_caret_pending = true;
            window.notify_text_input_changed(&self.focus_handle);
            window.notify_text_selection_changed(&self.focus_handle);
            self.emit_change(window, cx);
            cx.notify();
        }
    }

    fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.buffer.redo() {
            self.preferred_x = None;
            self.scroll_to_caret_pending = true;
            window.notify_text_input_changed(&self.focus_handle);
            window.notify_text_selection_changed(&self.focus_handle);
            self.emit_change(window, cx);
            cx.notify();
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        if !self.disabled {
            window.show_character_palette();
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.buffer.content.is_empty() {
            return 0;
        }
        let Some(bounds) = self.last_bounds else {
            return 0;
        };
        let local_pt = point(
            position.x - bounds.left(),
            (position.y - bounds.top()) + self.scroll_offset_y,
        );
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
        if self.disabled {
            return;
        }
        self.is_selecting = true;
        self.preferred_x = None;
        window.focus(&self.focus_handle, cx);
        window.request_virtual_keyboard();
        let idx = self.index_for_mouse_position(event.position);
        if event.modifiers.shift {
            self.buffer.select_to(idx);
        } else {
            self.buffer.move_to(idx);
        }
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting && !self.disabled {
            let idx = self.index_for_mouse_position(event.position);
            self.buffer.select_to(idx);
            self.scroll_to_caret_pending = true;
            window.notify_text_selection_changed(&self.focus_handle);
            cx.notify();
        }
    }

    fn on_scroll(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(bounds) = self.last_bounds else {
            return;
        };
        let max_scroll = (self.last_content_height - bounds.size.height).max(px(0.0));
        if max_scroll <= px(0.0) {
            return;
        }
        let delta_y = event.delta.pixel_delta(self.last_line_height).y;
        self.scroll_offset_y = (self.scroll_offset_y - delta_y).clamp(px(0.0), max_scroll);
        self.scroll_to_caret_pending = false;
        cx.notify();
    }
}

impl Focusable for CreoTextarea {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for CreoTextarea {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.buffer.range_from_utf16(&range_utf16);
        adjusted_range.replace(self.buffer.range_to_utf16(&range));
        Some(self.buffer.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if self.disabled && !ignore_disabled_input {
            return None;
        }
        Some(UTF16Selection {
            range: self.buffer.range_to_utf16(&self.buffer.selected_range),
            reversed: self.buffer.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        self.buffer.selected_range = self.buffer.range_from_utf16(&range_utf16);
        self.buffer.selection_reversed = false;
        self.preferred_x = None;
        self.scroll_to_caret_pending = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.buffer.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.buffer
            .marked_range
            .as_ref()
            .map(|r| self.buffer.range_to_utf16(r))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        let prev_composing = self.buffer.is_composing();
        self.buffer.unmark_text();
        if prev_composing {
            self.emit_change(window, cx);
        }
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let prev_content = self.buffer.content.clone();
        self.buffer.replace_text_utf16(range_utf16, text);
        self.preferred_x = None;
        self.scroll_to_caret_pending = true;
        window.notify_text_input_changed(&self.focus_handle);
        if self.buffer.content != prev_content {
            self.emit_change(window, cx);
        }
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        self.buffer
            .replace_and_mark_utf16(range_utf16, new_text, new_selected_range_utf16);
        self.preferred_x = None;
        self.scroll_to_caret_pending = true;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if self.last_shaped_text.as_ref() != self.buffer.content {
            return None;
        }
        let range = self.buffer.range_from_utf16(&range_utf16);
        let start_pt =
            position_in_paragraphs(&self.last_paragraphs, range.start, self.last_line_height);
        let end_pt =
            position_in_paragraphs(&self.last_paragraphs, range.end, self.last_line_height);

        let top = (element_bounds.top() + start_pt.y - self.scroll_offset_y)
            .clamp(element_bounds.top(), element_bounds.bottom());
        let bottom =
            (top + self.last_line_height).clamp(element_bounds.top(), element_bounds.bottom());
        let left = (element_bounds.left() + start_pt.x)
            .clamp(element_bounds.left(), element_bounds.right());
        let right = if (start_pt.y - end_pt.y).abs() < px(1.0) {
            (element_bounds.left() + end_pt.x).clamp(element_bounds.left(), element_bounds.right())
        } else {
            element_bounds.right()
        };

        Some(Bounds::from_corners(
            point(left, top),
            point(right.max(left), bottom),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, element_bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        pt: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let local = self.last_bounds?.localize(&pt)?;
        if self.last_shaped_text.as_ref() != self.buffer.content {
            return None;
        }
        let utf8_idx = hit_test_paragraphs(
            point(local.x, local.y + self.scroll_offset_y),
            &self.last_paragraphs,
            self.last_line_height,
            self.buffer.content.len(),
        );
        Some(self.buffer.offset_to_utf16(utf8_idx))
    }
}

struct CreoTextareaElement {
    textarea: Entity<CreoTextarea>,
}

struct TextareaPrepaint {
    paragraphs: Vec<TextareaParagraph>,
    shaped_text: SharedString,
    line_height: Pixels,
    content_height: Pixels,
    scroll_y: Pixels,
    cursor: Option<PaintQuad>,
}

impl Element for CreoTextareaElement {
    type RequestLayoutState = ();
    type PrepaintState = TextareaPrepaint;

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

        let textarea = self.textarea.clone();
        let layout_id = window.request_measured_layout(
            style,
            move |known_dimensions, available_space, window, cx| {
                let wrap_width = known_dimensions.width.or(match available_space.width {
                    AvailableSpace::Definite(w) => Some(w),
                    _ => None,
                });

                let (text, min_rows, max_rows) = {
                    let state = textarea.read(cx);
                    (
                        SharedString::from(state.buffer.content.clone()),
                        state.min_rows,
                        state.max_rows,
                    )
                };

                let text_style = window.text_style();
                let font_size = text_style.font_size.to_pixels(window.rem_size());
                let line_height = window.line_height();

                let content_height = if text.is_empty() {
                    line_height
                } else {
                    let theme = cx.creo_theme_for_window(window);
                    let run = TextRun {
                        len: text.len(),
                        font: cx.resolve_creo_text_style_font(&text_style),
                        color: to_hsla(theme.text_primary),
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let lines = window
                        .text_system()
                        .shape_text(text, font_size, &[run], wrap_width, None)
                        .unwrap_or_default();
                    let mut sum = px(0.0);
                    for line in &lines {
                        sum += line.size(line_height).height;
                    }
                    sum.max(line_height)
                };

                let clamped_h = compute_textarea_viewport_height(
                    f32::from(content_height),
                    f32::from(line_height),
                    min_rows,
                    max_rows,
                );
                let width = wrap_width.unwrap_or(px(0.0));
                let height = known_dimensions.height.unwrap_or(px(clamped_h));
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
        let theme = cx.creo_theme_for_window(window);
        let text_style = window.text_style();
        let font_size = text_style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();

        let (
            content,
            placeholder,
            selected_range,
            marked_range,
            cursor_offset,
            prev_scroll_y,
            scroll_to_caret,
            disabled,
        ) = {
            let state = self.textarea.read(cx);
            (
                SharedString::from(state.buffer.content.clone()),
                state.placeholder.clone(),
                state.buffer.selected_range.clone(),
                state.buffer.marked_range.clone(),
                state.buffer.cursor_offset(),
                state.scroll_offset_y,
                state.scroll_to_caret_pending,
                state.disabled,
            )
        };

        let is_placeholder = content.is_empty();
        let display_text = if is_placeholder {
            placeholder
        } else {
            content.clone()
        };

        let text_color = if is_placeholder {
            to_hsla(theme.text_tertiary)
        } else if disabled {
            to_hsla(theme.text_disabled)
        } else {
            to_hsla(theme.text_primary)
        };

        let mut paragraphs = Vec::new();
        let mut content_height = line_height;

        if !display_text.is_empty() {
            let base_run = TextRun {
                len: display_text.len(),
                font: cx.resolve_creo_text_style_font(&text_style),
                color: text_color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let selection_bg = to_hsla(theme.focus_ring_color).opacity(0.28);
            let mark_color = to_hsla(theme.brand_primary);
            let runs = build_textarea_runs(
                display_text.len(),
                is_placeholder,
                selected_range.clone(),
                marked_range,
                base_run,
                selection_bg,
                mark_color,
            );
            let byte_ranges = paragraph_byte_ranges(display_text.as_ref());
            let wrap_width = (bounds.size.width > px(0.0)).then_some(bounds.size.width);

            let lines = window
                .text_system()
                .shape_text(display_text, font_size, &runs, wrap_width, None)
                .unwrap_or_default();

            let mut y_offset = px(0.0);
            for (line, byte_range) in lines.into_iter().zip(byte_ranges) {
                let h = line.size(line_height).height;
                paragraphs.push(TextareaParagraph {
                    line,
                    byte_range,
                    y_offset,
                    height: h,
                });
                y_offset += h;
            }
            content_height = y_offset.max(line_height);
        }

        let caret_pos = if is_placeholder {
            point(px(0.0), px(0.0))
        } else {
            position_in_paragraphs(&paragraphs, cursor_offset, line_height)
        };

        let viewport_h = f32::from(bounds.size.height);
        let max_scroll = (f32::from(content_height) - viewport_h).max(0.0);
        let scroll_y = if scroll_to_caret {
            px(compute_vertical_scroll(
                f32::from(prev_scroll_y),
                f32::from(caret_pos.y),
                f32::from(line_height),
                f32::from(content_height),
                viewport_h,
            ))
        } else {
            px(f32::from(prev_scroll_y).clamp(0.0, max_scroll))
        };

        let cursor = if !disabled && selected_range.is_empty() {
            Some(fill(
                Bounds::new(
                    point(
                        bounds.left() + caret_pos.x,
                        bounds.top() + caret_pos.y - scroll_y,
                    ),
                    size(px(2.0), line_height),
                ),
                to_rgba(theme.brand_primary),
            ))
        } else {
            None
        };

        TextareaPrepaint {
            paragraphs,
            shaped_text: content,
            line_height,
            content_height,
            scroll_y,
            cursor,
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
        let (focus_handle, disabled) = {
            let state = self.textarea.read(cx);
            (state.focus_handle.clone(), state.disabled)
        };
        if !disabled {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.textarea.clone()),
                cx,
            );
        }

        let scroll_y = prepaint.scroll_y;
        let line_height = prepaint.line_height;
        let cursor_opt = prepaint.cursor.take();

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            let mut origin = point(bounds.origin.x, bounds.origin.y - scroll_y);
            for para in &prepaint.paragraphs {
                if origin.y + para.height >= bounds.top() && origin.y <= bounds.bottom() {
                    let _ = para.line.paint_background(
                        origin,
                        line_height,
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                    let _ = para
                        .line
                        .paint(origin, line_height, TextAlign::Left, None, window, cx);
                }
                origin.y += para.height;
            }
            if !disabled
                && focus_handle.is_focused(window)
                && let Some(cursor) = cursor_opt
            {
                window.paint_quad(cursor);
            }
        });

        let paragraphs = std::mem::take(&mut prepaint.paragraphs);
        let shaped_text = prepaint.shaped_text.clone();
        let content_height = prepaint.content_height;
        self.textarea.update(cx, |state, _cx| {
            if shaped_text.is_empty() {
                state.last_paragraphs.clear();
            } else {
                state.last_paragraphs = paragraphs;
            }
            state.last_shaped_text = shaped_text;
            state.last_bounds = Some(bounds);
            state.last_line_height = line_height;
            state.last_content_height = content_height;
            state.scroll_offset_y = scroll_y;
            state.scroll_to_caret_pending = false;
        });
    }
}

impl Render for CreoTextarea {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let is_focused = !self.disabled && self.focus_handle.is_focused(window);
        let border_color = if is_focused {
            to_rgba(theme.focus_ring_color)
        } else {
            to_rgba(theme.surface_border)
        };

        let mut container = div()
            .w_full()
            .overflow_hidden()
            .px(logical_px(tokens::SPACING_M))
            .py(logical_px(tokens::SPACING_S))
            .rounded(logical_px(tokens::RADIUS_S))
            .bg(to_rgba(theme.surface_bg_base))
            .border_1()
            .border_color(border_color)
            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_M))
            .line_height(logical_px(
                tokens::TYPOGRAPHY_SIZE_M * tokens::TYPOGRAPHY_LINE_HEIGHT_NORMAL,
            ))
            .key_context(CREO_TEXTAREA_KEY_CONTEXT)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::shift_enter))
            .on_action(cx.listener(Self::mod_enter))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_action(cx.listener(Self::show_character_palette))
            .on_scroll(cx.listener(Self::on_scroll));

        if self.disabled {
            container = container.opacity(0.5).cursor(CursorStyle::Arrow);
        } else {
            container = container
                .track_focus(&self.focus_handle)
                .cursor(CursorStyle::IBeam)
                .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
                .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
                .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
                .on_mouse_move(cx.listener(Self::on_mouse_move));
        }

        container.child(CreoTextareaElement {
            textarea: cx.entity(),
        })
    }
}

#[cfg(test)]
mod tests {
    use gpui::{font, hsla};

    use super::*;

    #[test]
    fn japanese_ime_blocks_submit_until_commit_and_preserves_multiline_utf16_offsets() {
        let mut buf = TextareaBuffer::new("一行目 🚀\n");
        let base_utf16 = buf.offset_to_utf16(buf.content.len());
        // "一行目 " (4 UTF-16) + "🚀" (2 UTF-16) + "\n" (1 UTF-16) = 7
        assert_eq!(base_utf16, 7);

        buf.replace_and_mark_utf16(None, "にほんご", Some(4..4));
        assert!(buf.is_composing());
        assert!(
            !buf.can_submit(),
            "Enter must NOT submit during active IME composition"
        );
        assert_eq!(buf.content, "一行目 🚀\nにほんご");
        let expected_mark_start = "一行目 🚀\n".len();
        assert_eq!(
            buf.marked_range,
            Some(expected_mark_start..expected_mark_start + "にほんご".len())
        );
        assert_eq!(
            buf.range_to_utf16(buf.marked_range.as_ref().unwrap()),
            7..11
        );

        buf.replace_and_mark_utf16(None, "日本語", Some(3..3));
        assert!(buf.is_composing());
        assert!(!buf.can_submit());
        assert_eq!(buf.content, "一行目 🚀\n日本語");

        buf.replace_text_utf16(None, "日本語");
        assert!(!buf.is_composing());
        assert!(buf.can_submit());
        assert_eq!(buf.content, "一行目 🚀\n日本語");
        assert_eq!(buf.marked_range, None);

        // Multi-line UTF-16 roundtrip with ZWJ emoji & Japanese
        let full_utf16 = buf.offset_to_utf16(buf.content.len());
        assert_eq!(buf.offset_from_utf16(full_utf16), buf.content.len());
    }

    #[test]
    fn undo_redo_skips_intermediate_ime_composition_and_respects_100_cap() {
        let mut buf = TextareaBuffer::new("");
        buf.replace_text_utf16(None, "Hello");
        buf.insert_newline();
        assert_eq!(buf.content, "Hello\n");

        // Active IME composition should collapse into a single undo unit on commit
        buf.replace_and_mark_utf16(None, "せ", Some(1..1));
        buf.replace_and_mark_utf16(None, "せかい", Some(3..3));
        buf.replace_and_mark_utf16(None, "世界", Some(2..2));
        buf.replace_text_utf16(None, "世界");
        assert_eq!(buf.content, "Hello\n世界");

        assert!(buf.undo());
        assert_eq!(buf.content, "Hello\n");
        assert!(buf.undo());
        assert_eq!(buf.content, "Hello");
        assert!(buf.undo());
        assert_eq!(buf.content, "");
        assert!(!buf.undo());

        assert!(buf.redo());
        assert_eq!(buf.content, "Hello");
        assert!(buf.redo());
        assert_eq!(buf.content, "Hello\n");
        assert!(buf.redo());
        assert_eq!(buf.content, "Hello\n世界");
        assert!(!buf.redo());

        // History cap at 100 entries
        let mut capped = TextareaBuffer::new("");
        for i in 0..130 {
            capped.replace_text_utf16(None, &format!("{i}\n"));
        }
        let mut undo_steps = 0;
        while capped.undo() {
            undo_steps += 1;
        }
        assert_eq!(undo_steps, 100);
    }

    #[test]
    fn multiline_home_end_and_vertical_navigation_handle_japanese_and_emoji() {
        let mut buf = TextareaBuffer::new("あいう\nえ🎉お\nかき");
        // Place cursor after '🎉' on line 1 (col 2)
        let line1_after_emoji = "あいう\nえ🎉".len();
        buf.move_to(line1_after_emoji);
        assert_eq!(buf.line_col_at(buf.cursor_offset()), (1, 2));

        // Line Home / End on line 1
        buf.move_line_home(false);
        assert_eq!(buf.cursor_offset(), "あいう\n".len());
        buf.move_line_end(false);
        assert_eq!(buf.cursor_offset(), "あいう\nえ🎉お".len());

        // Shift+Home selects current logical line
        buf.move_line_home(true);
        assert_eq!(&buf.content[buf.selected_range.clone()], "え🎉お");

        // Up/Down column preservation
        buf.move_to(line1_after_emoji);
        buf.move_up_logical(false);
        assert_eq!(buf.line_col_at(buf.cursor_offset()), (0, 2));
        buf.move_down_logical(false);
        assert_eq!(buf.line_col_at(buf.cursor_offset()), (1, 2));
        buf.move_down_logical(false);
        // Line 2 has length 2 graphemes ("かき"), col 2 lands at end
        assert_eq!(buf.line_col_at(buf.cursor_offset()), (2, 2));
        buf.move_down_logical(false);
        assert_eq!(buf.cursor_offset(), buf.content.len());
    }

    #[test]
    fn viewport_height_and_vertical_scroll_clamp_cleanly() {
        // min_rows = 2, max_rows = Some(8), line_height = 20.0
        assert_eq!(
            compute_textarea_viewport_height(20.0, 20.0, 2, Some(8)),
            40.0
        );
        assert_eq!(
            compute_textarea_viewport_height(100.0, 20.0, 2, Some(8)),
            100.0
        );
        assert_eq!(
            compute_textarea_viewport_height(300.0, 20.0, 2, Some(8)),
            160.0
        );

        // Caret below viewport scrolls down
        assert_eq!(
            compute_vertical_scroll(0.0, 220.0, 20.0, 300.0, 160.0),
            80.0
        );
        // Caret inside viewport keeps scroll
        assert_eq!(
            compute_vertical_scroll(80.0, 120.0, 20.0, 300.0, 160.0),
            80.0
        );
        // Caret above viewport scrolls up
        assert_eq!(
            compute_vertical_scroll(80.0, 40.0, 20.0, 300.0, 160.0),
            40.0
        );
    }

    #[test]
    fn textarea_runs_preserve_total_byte_length_with_overlapping_selection_and_mark() {
        let text = "abc\n日本語テスト";
        let base = TextRun {
            len: text.len(),
            font: font("Menlo"),
            color: hsla(0.0, 0.0, 1.0, 1.0),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let sel_bg = hsla(0.4, 0.8, 0.5, 0.3);
        let mark_color = hsla(0.4, 0.8, 0.5, 1.0);

        let runs = build_textarea_runs(
            text.len(),
            false,
            2..10,
            Some(4..13),
            base,
            sel_bg,
            mark_color,
        );
        assert_eq!(runs.iter().map(|r| r.len).sum::<usize>(), text.len());
        assert!(runs.iter().all(|r| r.len > 0));
    }
}
