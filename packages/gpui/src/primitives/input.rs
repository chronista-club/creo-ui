//! Single-line text input primitive with full Japanese IME (`EntityInputHandler`) support.
//!
//! Architecture (`chronista-style` Simplicity):
//! - `InputBuffer` (pure calculations/data): UTF-8 ↔ UTF-16 offset conversion, grapheme cursor
//!   boundaries, IME marked composition (`replace_and_mark`), commit (`replace_text`), and
//!   `can_submit()` guard that blocks `Enter` submission while Japanese IME composition is active.
//! - `CreoInput` (GPUI Entity / actions): wraps `InputBuffer`, implements `EntityInputHandler`,
//!   `Focusable`, and custom `Element` painting with Creo theme tokens.

use std::ops::Range;

use creo_ui::tokens;
use gpui::{
    App, Bounds, ClipboardItem, ContentMask, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, GlobalElementId,
    InteractiveElement, IntoElement, KeyBinding, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels, Point, Render, ShapedLine,
    SharedString, Style, Styled, TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window,
    actions, div, fill, point, px, relative, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::{CreoAppThemeExt, logical_px, to_hsla, to_rgba};

pub const CREO_INPUT_KEY_CONTEXT: &str = "CreoInput";

actions!(
    creo_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        Submit,
        Paste,
        Cut,
        Copy,
        ShowCharacterPalette,
    ]
);

/// Register standard desktop keyboard bindings (macOS `cmd-*` & Windows `ctrl-*`) for `CreoInput`.
pub fn bind_creo_input_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, Some(CREO_INPUT_KEY_CONTEXT)),
        KeyBinding::new("delete", Delete, Some(CREO_INPUT_KEY_CONTEXT)),
        KeyBinding::new("left", Left, Some(CREO_INPUT_KEY_CONTEXT)),
        KeyBinding::new("right", Right, Some(CREO_INPUT_KEY_CONTEXT)),
        KeyBinding::new("shift-left", SelectLeft, Some(CREO_INPUT_KEY_CONTEXT)),
        KeyBinding::new("shift-right", SelectRight, Some(CREO_INPUT_KEY_CONTEXT)),
        KeyBinding::new("home", Home, Some(CREO_INPUT_KEY_CONTEXT)),
        KeyBinding::new("end", End, Some(CREO_INPUT_KEY_CONTEXT)),
        KeyBinding::new("enter", Submit, Some(CREO_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-a", SelectAll, Some(CREO_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-v", Paste, Some(CREO_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-c", Copy, Some(CREO_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-x", Cut, Some(CREO_INPUT_KEY_CONTEXT)),
        #[cfg(target_os = "macos")]
        KeyBinding::new(
            "ctrl-cmd-space",
            ShowCharacterPalette,
            Some(CREO_INPUT_KEY_CONTEXT),
        ),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-a", SelectAll, Some(CREO_INPUT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-v", Paste, Some(CREO_INPUT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-c", Copy, Some(CREO_INPUT_KEY_CONTEXT)),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-x", Cut, Some(CREO_INPUT_KEY_CONTEXT)),
    ]);
}

/// Pure UTF-8 / UTF-16 text + IME composition state machine (zero GPUI window dependency).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputBuffer {
    pub content: String,
    pub selected_range: Range<usize>,
    pub selection_reversed: bool,
    pub marked_range: Option<Range<usize>>,
}

impl Default for InputBuffer {
    fn default() -> Self {
        Self::new("")
    }
}

impl InputBuffer {
    #[must_use]
    pub fn new(initial: impl Into<String>) -> Self {
        let content = initial.into();
        let end = content.len();
        Self {
            content,
            selected_range: end..end,
            selection_reversed: false,
            marked_range: None,
        }
    }

    #[must_use]
    pub fn is_composing(&self) -> bool {
        self.marked_range.is_some()
    }

    /// Guard against premature form/chat submission while Japanese IME is converting text.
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
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    #[must_use]
    pub fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    pub fn move_to(&mut self, offset: usize) {
        let clamped = offset.min(self.content.len());
        self.selected_range = clamped..clamped;
        self.selection_reversed = false;
    }

    pub fn select_to(&mut self, offset: usize) {
        let clamped = offset.min(self.content.len());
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

    pub fn replace_text_utf16(&mut self, range_utf16: Option<Range<usize>>, new_text: &str) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let sanitized = new_text.replace(['\r', '\n'], " ");
        let mut updated =
            String::with_capacity(self.content.len() - range.len() + sanitized.len());
        updated.push_str(&self.content[..range.start]);
        updated.push_str(&sanitized);
        updated.push_str(&self.content[range.end..]);

        let cursor = range.start + sanitized.len();
        self.content = updated;
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;
    }

    pub fn replace_and_mark_utf16(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let mut updated = String::with_capacity(self.content.len() - range.len() + new_text.len());
        updated.push_str(&self.content[..range.start]);
        updated.push_str(new_text);
        updated.push_str(&self.content[range.end..]);
        self.content = updated;

        self.marked_range = (!new_text.is_empty()).then_some(range.start..range.start + new_text.len());

        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_len_utf16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + sel.start.min(inserted_len_utf16)
                        ..insertion_start_utf16 + sel.end.min(inserted_len_utf16)),
                )
            })
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
        self.selection_reversed = false;
    }
}

type SubmitCallback = Box<dyn Fn(SharedString, &mut Window, &mut Context<CreoInput>) + 'static>;

pub struct CreoInput {
    focus_handle: FocusHandle,
    buffer: InputBuffer,
    placeholder: SharedString,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    scroll_offset_x: Pixels,
    is_selecting: bool,
    on_submit: Option<SubmitCallback>,
}

impl CreoInput {
    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            buffer: InputBuffer::default(),
            placeholder: placeholder.into(),
            last_layout: None,
            last_bounds: None,
            scroll_offset_x: px(0.0),
            is_selecting: false,
            on_submit: None,
        }
    }

    #[must_use]
    pub fn with_text(mut self, initial: impl Into<String>) -> Self {
        self.buffer = InputBuffer::new(initial);
        self
    }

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

    pub fn set_text(&mut self, text: impl Into<String>, window: &Window, cx: &mut Context<Self>) {
        self.buffer = InputBuffer::new(text);
        self.last_layout = None;
        self.scroll_offset_x = px(0.0);
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.buffer.selected_range.is_empty() {
            let prev = self.buffer.previous_boundary(self.buffer.cursor_offset());
            self.buffer.move_to(prev);
        } else {
            self.buffer.move_to(self.buffer.selected_range.start);
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.buffer.selected_range.is_empty() {
            let next = self.buffer.next_boundary(self.buffer.selected_range.end);
            self.buffer.move_to(next);
        } else {
            self.buffer.move_to(self.buffer.selected_range.end);
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        let prev = self.buffer.previous_boundary(self.buffer.cursor_offset());
        self.buffer.select_to(prev);
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.buffer.next_boundary(self.buffer.cursor_offset());
        self.buffer.select_to(next);
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.buffer.move_to(0);
        self.buffer.select_to(self.buffer.content.len());
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.buffer.move_to(0);
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.buffer.move_to(self.buffer.content.len());
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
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
        if self.buffer.selected_range.is_empty() {
            let next = self.buffer.next_boundary(self.buffer.cursor_offset());
            if self.buffer.cursor_offset() == next {
                return;
            }
            self.buffer.select_to(next);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        if !self.buffer.can_submit() {
            return;
        }
        let text = SharedString::from(self.buffer.content.clone());
        if let Some(callback) = self.on_submit.take() {
            callback(text, window, cx);
            self.on_submit = Some(callback);
        }
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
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
        if !self.buffer.selected_range.is_empty() {
            let slice = self.buffer.content[self.buffer.selected_range.clone()].to_string();
            cx.write_to_clipboard(ClipboardItem::new_string(slice));
            self.replace_text_in_range(None, "", window, cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.buffer.content.is_empty() {
            return 0;
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.buffer.content.len();
        }
        line.closest_index_for_x((position.x - bounds.left()) + self.scroll_offset_x)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_selecting = true;
        window.focus(&self.focus_handle, cx);
        window.request_virtual_keyboard();
        let idx = self.index_for_mouse_position(event.position);
        if event.modifiers.shift {
            self.buffer.select_to(idx);
        } else {
            self.buffer.move_to(idx);
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            let idx = self.index_for_mouse_position(event.position);
            self.buffer.select_to(idx);
            window.notify_text_selection_changed(&self.focus_handle);
            cx.notify();
        }
    }
}

impl Focusable for CreoInput {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for CreoInput {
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
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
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
        self.buffer.selected_range = self.buffer.range_from_utf16(&range_utf16);
        self.buffer.selection_reversed = false;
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
        self.buffer.marked_range = None;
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
        self.buffer.replace_text_utf16(range_utf16, text);
        window.notify_text_input_changed(&self.focus_handle);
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
        self.buffer
            .replace_and_mark_utf16(range_utf16, new_text, new_selected_range_utf16);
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
        let last_layout = self.last_layout.as_ref()?;
        if last_layout.text.as_ref() != self.buffer.content {
            return None;
        }
        let range = self.buffer.range_from_utf16(&range_utf16);
        let start_x = (element_bounds.left() + last_layout.x_for_index(range.start)
            - self.scroll_offset_x)
            .clamp(element_bounds.left(), element_bounds.right());
        let end_x = (element_bounds.left() + last_layout.x_for_index(range.end)
            - self.scroll_offset_x)
            .clamp(element_bounds.left(), element_bounds.right());
        Some(Bounds::from_corners(
            point(start_x, element_bounds.top()),
            point(end_x, element_bounds.bottom()),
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
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line_point = self.last_bounds?.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;
        if last_layout.text.as_ref() != self.buffer.content {
            return None;
        }
        let utf8_index = last_layout.closest_index_for_x(line_point.x + self.scroll_offset_x);
        Some(self.buffer.offset_to_utf16(utf8_index))
    }
}

struct CreoInputTextElement {
    input: Entity<CreoInput>,
}

struct InputPrepaint {
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
    scroll_x: Pixels,
}

impl Element for CreoInputTextElement {
    type RequestLayoutState = ();
    type PrepaintState = InputPrepaint;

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
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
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
        let theme = cx.creo_theme();
        let input = self.input.read(cx);
        let content = SharedString::from(input.buffer.content.clone());
        let selected_range = input.buffer.selected_range.clone();
        let cursor = input.buffer.cursor_offset();
        let style = window.text_style();

        let (display_text, text_color) = if content.is_empty() {
            (input.placeholder.clone(), to_hsla(theme.text_tertiary))
        } else {
            (content, to_hsla(theme.text_primary))
        };

        let base_run = TextRun {
            len: display_text.len(),
            font: style.font(),
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };

        let runs = if let Some(marked_range) = input.buffer.marked_range.as_ref() {
            vec![
                TextRun {
                    len: marked_range.start,
                    ..base_run.clone()
                },
                TextRun {
                    len: marked_range.end - marked_range.start,
                    underline: Some(UnderlineStyle {
                        color: Some(to_hsla(theme.brand_primary)),
                        thickness: px(2.0),
                        wavy: false,
                    }),
                    ..base_run.clone()
                },
                TextRun {
                    len: display_text.len().saturating_sub(marked_range.end),
                    ..base_run
                },
            ]
            .into_iter()
            .filter(|r| r.len > 0)
            .collect()
        } else {
            vec![base_run]
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let cursor_pos = if input.buffer.content.is_empty() {
            px(0.0)
        } else {
            line.x_for_index(cursor)
        };
        let scroll_x = px(compute_horizontal_scroll(
            f32::from(input.scroll_offset_x),
            f32::from(cursor_pos),
            if input.buffer.content.is_empty() {
                0.0
            } else {
                f32::from(line.width)
            },
            f32::from(bounds.size.width),
        ));

        let (selection, cursor_quad) = if selected_range.is_empty() {
            (
                None,
                Some(fill(
                    Bounds::new(
                        point(bounds.left() + cursor_pos - scroll_x, bounds.top()),
                        size(px(2.0), bounds.bottom() - bounds.top()),
                    ),
                    to_rgba(theme.brand_primary),
                )),
            )
        } else {
            (
                Some(fill(
                    Bounds::from_corners(
                        point(
                            bounds.left() + line.x_for_index(selected_range.start) - scroll_x,
                            bounds.top(),
                        ),
                        point(
                            bounds.left() + line.x_for_index(selected_range.end) - scroll_x,
                            bounds.bottom(),
                        ),
                    ),
                    to_rgba(theme.brand_primary_subtle),
                )),
                None,
            )
        };

        InputPrepaint {
            line: Some(line),
            cursor: cursor_quad,
            selection,
            scroll_x,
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
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        let scroll_x = prepaint.scroll_x;
        let selection = prepaint.selection.take();
        let line_opt = prepaint.line.take();
        let cursor_opt = prepaint.cursor.take();

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if let Some(selection) = selection {
                window.paint_quad(selection);
            }
            if let Some(ref line) = line_opt {
                let _ = line.paint(
                    point(bounds.origin.x - scroll_x, bounds.origin.y),
                    window.line_height(),
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
                if focus_handle.is_focused(window)
                    && let Some(cursor) = cursor_opt
                {
                    window.paint_quad(cursor);
                }
            }
        });

        if let Some(line) = line_opt {
            self.input.update(cx, |input, _cx| {
                input.last_layout = Some(line);
                input.last_bounds = Some(bounds);
                input.scroll_offset_x = scroll_x;
            });
        }
    }
}

impl Render for CreoInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.creo_theme();
        let is_focused = self.focus_handle.is_focused(window);
        let border_color = if is_focused {
            to_rgba(theme.focus_ring_color)
        } else {
            to_rgba(theme.surface_border)
        };

        div()
            .flex()
            .items_center()
            .w_full()
            .overflow_hidden()
            .min_h(logical_px(tokens::LAYOUT_TARGET_TAP))
            .px(logical_px(tokens::SPACING_M))
            .py(logical_px(tokens::SPACING_S))
            .rounded(logical_px(tokens::RADIUS_S))
            .bg(to_rgba(theme.surface_bg_base))
            .border_1()
            .border_color(border_color)
            .text_size(logical_px(tokens::TYPOGRAPHY_SIZE_M))
            .line_height(logical_px(tokens::TYPOGRAPHY_SIZE_M * 1.4))
            .key_context(CREO_INPUT_KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::show_character_palette))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(CreoInputTextElement {
                input: cx.entity(),
            })
    }
}

/// Pure calculation: update horizontal scroll offset (`scroll_x`) so `cursor_x` stays inside
/// `[0.0, viewport_w - caret_w]` and excess scroll clamps back when `line_width` shrinks.
#[must_use]
pub(crate) fn compute_horizontal_scroll(
    scroll_x: f32,
    cursor_x: f32,
    line_width: f32,
    viewport_w: f32,
) -> f32 {
    const CARET_WIDTH: f32 = 2.0;
    let usable_w = (viewport_w - CARET_WIDTH).max(0.0);
    if usable_w <= 0.0 {
        return 0.0;
    }
    let max_scroll = (line_width.max(cursor_x) - usable_w).max(0.0);
    let mut next = scroll_x.clamp(0.0, max_scroll);
    if cursor_x < next {
        next = cursor_x;
    } else if cursor_x > next + usable_w {
        next = cursor_x - usable_w;
    }
    next.clamp(0.0, max_scroll)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizontal_scroll_tracks_caret_and_clamps_on_delete() {
        // Fits inside viewport (200px viewport, 2px caret => 198px usable)
        assert_eq!(compute_horizontal_scroll(0.0, 120.0, 150.0, 200.0), 0.0);
        // Caret moves past right edge (cursor at 250px => scroll to 250 - 198 = 52px)
        let scrolled = compute_horizontal_scroll(0.0, 250.0, 260.0, 200.0);
        assert_eq!(scrolled, 52.0);
        // Caret moves left while still inside [52, 250] => scroll stays 52
        assert_eq!(compute_horizontal_scroll(scrolled, 100.0, 260.0, 200.0), 52.0);
        // Caret moves left of 52 (to 20px) => scroll follows left to 20px
        assert_eq!(compute_horizontal_scroll(scrolled, 20.0, 260.0, 200.0), 20.0);
        // Text deleted so total line_width shrinks to 100px => scroll clamps back to 0
        assert_eq!(compute_horizontal_scroll(52.0, 100.0, 100.0, 200.0), 0.0);
    }

    #[test]
    fn japanese_ime_composition_and_commit_preserve_utf16_offsets() {
        let mut buf = InputBuffer::new("Hello 🌍 ");
        // Emoji 🌍 is 4 UTF-8 bytes, 2 UTF-16 code units.
        // "Hello 🌍 " = 6 + 4 + 1 = 11 UTF-8 bytes, 6 + 2 + 1 = 9 UTF-16 units.
        assert_eq!(buf.offset_to_utf16(buf.content.len()), 9);

        // Start Japanese IME preedit: "にほんご" (4 chars = 12 UTF-8 bytes, 4 UTF-16 units)
        buf.replace_and_mark_utf16(None, "にほんご", Some(4..4));
        assert!(buf.is_composing());
        assert!(!buf.can_submit(), "Enter must NOT submit during active IME composition");
        assert_eq!(buf.content, "Hello 🌍 にほんご");
        assert_eq!(buf.marked_range, Some(11..23));

        // Update preedit conversion candidate: "日本語"
        buf.replace_and_mark_utf16(None, "日本語", Some(3..3));
        assert!(buf.is_composing());
        assert_eq!(buf.content, "Hello 🌍 日本語");
        assert_eq!(buf.marked_range, Some(11..20));

        // Commit candidate from IME
        buf.replace_text_utf16(None, "日本語");
        assert!(!buf.is_composing());
        assert!(buf.can_submit(), "Enter may submit after IME commit finishes");
        assert_eq!(buf.content, "Hello 🌍 日本語");
        assert_eq!(buf.marked_range, None);
    }

    #[test]
    fn grapheme_navigation_handles_multibyte_and_combining_sequences() {
        let buf = InputBuffer::new("あ👨‍👩‍👧‍👦い");
        let end = buf.content.len();
        let before_i = buf.previous_boundary(end);
        assert_eq!(&buf.content[before_i..], "い");
        let before_family = buf.previous_boundary(before_i);
        assert_eq!(before_family, "あ".len());
        assert_eq!(buf.previous_boundary(before_family), 0);
    }
}
