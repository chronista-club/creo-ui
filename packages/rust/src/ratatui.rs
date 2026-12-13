//! ratatui (TUI) interop (`features = ["ratatui"]`): `Rgb` → [`Color::Rgb`], cell padding [`pad`], and [`widgets`].

use crate::tokens::Rgb;
use ratatui::style::Color;

/// Convert [`Rgb`] into [`Color::Rgb`]; drops alpha because terminal cells do not alpha-blend.
#[inline]
#[must_use]
pub fn color(rgb: Rgb) -> Color {
    Color::Rgb(rgb.r, rgb.g, rgb.b)
}

/// Return [`ratatui::style::Style::default()`] for fluent chaining.
#[inline]
#[must_use]
pub fn style() -> ratatui::style::Style {
    ratatui::style::Style::default()
}

/// Character-cell padding helpers (`floor(px / 8.0)` assuming an 8px cell advance).
pub mod pad {
    /// `spacing-xs` → cells
    #[inline]
    #[must_use]
    pub const fn xs() -> u16 {
        cells(crate::tokens::SPACING_XS)
    }
    /// `spacing-sm` → cells
    #[inline]
    #[must_use]
    pub const fn sm() -> u16 {
        cells(crate::tokens::SPACING_S)
    }
    /// `spacing-md` → cells
    #[inline]
    #[must_use]
    pub const fn md() -> u16 {
        cells(crate::tokens::SPACING_M)
    }
    /// `spacing-lg` → cells
    #[inline]
    #[must_use]
    pub const fn lg() -> u16 {
        cells(crate::tokens::SPACING_L)
    }
    /// `spacing-xl` → cells
    #[inline]
    #[must_use]
    pub const fn xl() -> u16 {
        cells(crate::tokens::SPACING_XL)
    }

    #[inline]
    #[must_use]
    const fn cells(px: f32) -> u16 {
        (px / 8.0) as u16
    }
}

/// Shorthand brand / semantic / surface color helpers.
pub mod palette {
    use super::color;
    use crate::tokens;
    use ratatui::style::Color;

    /// `color.brand.primary`
    #[inline]
    #[must_use]
    pub fn brand_primary() -> Color {
        color(tokens::COLOR_BRAND_PRIMARY)
    }
    /// `color.brand.secondary`
    #[inline]
    #[must_use]
    pub fn brand_secondary() -> Color {
        color(tokens::COLOR_BRAND_SECONDARY)
    }
    /// `color.semantic.success`
    #[inline]
    #[must_use]
    pub fn success() -> Color {
        color(tokens::COLOR_SEMANTIC_SUCCESS)
    }
    /// `color.semantic.warning`
    #[inline]
    #[must_use]
    pub fn warning() -> Color {
        color(tokens::COLOR_SEMANTIC_WARNING)
    }
    /// `color.semantic.error`
    #[inline]
    #[must_use]
    pub fn error() -> Color {
        color(tokens::COLOR_SEMANTIC_ERROR)
    }
    /// `color.text.primary`
    #[inline]
    #[must_use]
    pub fn text_primary() -> Color {
        color(tokens::COLOR_TEXT_PRIMARY)
    }
    /// `color.text.secondary`
    #[inline]
    #[must_use]
    pub fn text_secondary() -> Color {
        color(tokens::COLOR_TEXT_SECONDARY)
    }
    /// `color.surface.bg-base`
    #[inline]
    #[must_use]
    pub fn bg_base() -> Color {
        color(tokens::COLOR_SURFACE_BG_BASE)
    }
}

/// Preset TUI [`Block`] / [`Line`] builders backed by Creo tokens.
pub mod widgets {
    use super::{color, palette};
    use crate::tokens;
    use ratatui::style::{Modifier, Style};
    use ratatui::text::{Line, Span};
    use ratatui::widgets::{Block, Borders, Padding};

    /// Standard bordered pane block (`surface.border`, 1-cell padding, optional bold title).
    #[must_use]
    pub fn section_block(title: Option<&str>) -> Block<'_> {
        let mut block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(color(tokens::COLOR_SURFACE_BORDER)))
            .padding(Padding::uniform(1));
        if let Some(t) = title {
            block = block.title(Span::styled(
                t,
                Style::default()
                    .fg(color(tokens::COLOR_TEXT_PRIMARY))
                    .add_modifier(Modifier::BOLD),
            ));
        }
        block
    }

    /// Active/focused pane block (`brand.primary` border and bold title).
    #[must_use]
    pub fn active_block(title: Option<&str>) -> Block<'_> {
        let mut block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(palette::brand_primary()))
            .padding(Padding::uniform(1));
        if let Some(t) = title {
            block = block.title(Span::styled(
                t,
                Style::default()
                    .fg(palette::brand_primary())
                    .add_modifier(Modifier::BOLD),
            ));
        }
        block
    }

    /// Low-emphasis block (`text.secondary` border and title).
    #[must_use]
    pub fn subtle_block(title: Option<&str>) -> Block<'_> {
        let mut block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(palette::text_secondary()))
            .padding(Padding::horizontal(1));
        if let Some(t) = title {
            block = block.title(Span::styled(
                t,
                Style::default().fg(palette::text_secondary()),
            ));
        }
        block
    }

    /// Two-part status line (`left  ·  right`) styled with `text.secondary`.
    #[must_use]
    pub fn status_line<'a>(left: &'a str, right: &'a str) -> Line<'a> {
        Line::from(vec![
            Span::styled(left, Style::default().fg(palette::text_secondary())),
            Span::raw("  ·  "),
            Span::styled(
                right,
                Style::default()
                    .fg(palette::text_secondary())
                    .add_modifier(Modifier::DIM),
            ),
        ])
    }

    /// Bold `brand.primary` header line.
    #[must_use]
    pub fn header_line(text: &str) -> Line<'_> {
        Line::from(vec![Span::styled(
            text,
            Style::default()
                .fg(palette::brand_primary())
                .add_modifier(Modifier::BOLD),
        )])
    }

    /// Bold semantic status tag line.
    #[must_use]
    pub fn tag_line<'a>(label: &'a str, kind: TagKind) -> Line<'a> {
        let c = match kind {
            TagKind::Success => palette::success(),
            TagKind::Warning => palette::warning(),
            TagKind::Error => palette::error(),
            TagKind::Info => color(tokens::COLOR_SEMANTIC_INFO),
            TagKind::Neutral => palette::text_secondary(),
        };
        Line::from(vec![Span::styled(
            label,
            Style::default().fg(c).add_modifier(Modifier::BOLD),
        )])
    }

    /// Semantic tone for [`tag_line`].
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TagKind {
        Success,
        Warning,
        Error,
        Info,
        Neutral,
    }
}
