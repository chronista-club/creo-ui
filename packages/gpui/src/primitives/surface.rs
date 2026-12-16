//! Surface / Card container primitive driven by Creo DTCG surface & spacing tokens.

use creo_ui::tokens;
use gpui::{AnyElement, App, Div, IntoElement, ParentElement, RenderOnce, Styled, Window, div};
use smallvec::SmallVec;

use crate::theme::{CreoAppThemeExt, apply_creo_ui_font, logical_px, to_rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SurfaceElevation {
    /// `color.surface.bg-base` (page root canvas)
    Base,
    /// `color.surface.bg-subtle` (panel / sidebar)
    Subtle,
    /// `color.surface.bg-emphasis` (highlighted block)
    Emphasis,
    /// `color.surface.surface` (card / elevated container)
    #[default]
    Card,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SurfacePadding {
    None,
    Xs,
    S,
    #[default]
    M,
    L,
    Xl,
}

impl SurfacePadding {
    #[must_use]
    pub const fn px_value(self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Xs => tokens::SPACING_XS,
            Self::S => tokens::SPACING_S,
            Self::M => tokens::SPACING_M,
            Self::L => tokens::SPACING_L,
            Self::Xl => tokens::SPACING_XL,
        }
    }
}

#[derive(IntoElement)]
pub struct CreoSurface {
    elevation: SurfaceElevation,
    padding: SurfacePadding,
    bordered: bool,
    base: Div,
    children: SmallVec<[AnyElement; 2]>,
}

impl CreoSurface {
    #[must_use]
    pub fn new() -> Self {
        Self {
            elevation: SurfaceElevation::Card,
            padding: SurfacePadding::M,
            bordered: true,
            base: div(),
            children: SmallVec::new(),
        }
    }

    #[must_use]
    pub fn elevation(mut self, elevation: SurfaceElevation) -> Self {
        self.elevation = elevation;
        self
    }

    #[must_use]
    pub fn padding(mut self, padding: SurfacePadding) -> Self {
        self.padding = padding;
        self
    }

    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    #[must_use]
    pub fn map_div(mut self, f: impl FnOnce(Div) -> Div) -> Self {
        self.base = f(self.base);
        self
    }
}

impl Default for CreoSurface {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for CreoSurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CreoSurface {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.creo_theme_for_window(window);
        let bg = match self.elevation {
            SurfaceElevation::Base => theme.surface_bg_base,
            SurfaceElevation::Subtle => theme.surface_bg_subtle,
            SurfaceElevation::Emphasis => theme.surface_bg_emphasis,
            SurfaceElevation::Card => theme.surface_surface,
        };
        let radius = match self.elevation {
            SurfaceElevation::Base => 0.0,
            SurfaceElevation::Subtle => tokens::RADIUS_S,
            SurfaceElevation::Emphasis | SurfaceElevation::Card => tokens::RADIUS_M,
        };

        let mut el = self
            .base
            .bg(to_rgba(bg))
            .text_color(to_rgba(theme.text_primary))
            .p(logical_px(self.padding.px_value()))
            .rounded(logical_px(radius));

        if self.bordered && self.elevation != SurfaceElevation::Base {
            el = el
                .border_1()
                .border_color(to_rgba(theme.surface_border_subtle));
        }

        apply_creo_ui_font(el, window, cx).children(self.children)
    }
}
