#![cfg(feature = "egui")]

use ::egui::Color32;
use creo_ui::egui as creo_eg;
use creo_ui::tokens;

#[test]
fn to_color32_converts_rgb_with_opaque_alpha() {
    let rgb = tokens::Rgb::new(115, 231, 170);
    let c = creo_eg::to_color32(rgb);
    assert_eq!(c, Color32::from_rgb(115, 231, 170));
    assert_eq!(c.a(), 255);
}

#[test]
fn to_color32_preserves_translucent_alpha() {
    let c = creo_eg::to_color32(tokens::COLOR_SURFACE_SCRIM);
    assert_eq!(c.a(), 102);
    let expected = Color32::from_rgba_unmultiplied(0, 0, 0, 102);
    assert_eq!(c, expected);
}

#[test]
fn from_trait_is_equivalent_to_to_color32() {
    let rgb = tokens::COLOR_BRAND_PRIMARY;
    let via_fn = creo_eg::to_color32(rgb);
    let via_from: Color32 = rgb.into();
    assert_eq!(via_fn, via_from);
}

#[test]
fn palette_brand_primary_is_green_dominant() {
    let c = creo_eg::palette::brand_primary();
    let [r, g, b, _a] = c.to_array();
    assert!(g > r, "g={g} should be > r={r}");
    assert!(g > b, "g={g} should be > b={b}");
    assert!(g > 150, "g={g} should be > 150 for mint");
}

#[test]
fn creo_visuals_uses_mint_dark_tokens() {
    let v = creo_eg::creo_visuals();

    let bg_base = creo_eg::to_color32(tokens::COLOR_SURFACE_BG_BASE);
    assert_eq!(v.window_fill, bg_base, "window_fill should be surface.bg-base");
    assert_eq!(v.panel_fill, bg_base, "panel_fill should be surface.bg-base");

    let brand_subtle = creo_eg::to_color32(tokens::COLOR_BRAND_PRIMARY_SUBTLE);
    assert_eq!(v.selection.bg_fill, brand_subtle);

    let brand = creo_eg::to_color32(tokens::COLOR_BRAND_PRIMARY);
    assert_eq!(v.selection.stroke.color, brand);

    let info = creo_eg::to_color32(tokens::COLOR_SEMANTIC_INFO);
    assert_eq!(v.hyperlink_color, info);

    let text_primary = creo_eg::to_color32(tokens::COLOR_TEXT_PRIMARY);
    assert_eq!(v.widgets.noninteractive.fg_stroke.color, text_primary);

    let text_secondary = creo_eg::to_color32(tokens::COLOR_TEXT_SECONDARY);
    assert_eq!(v.widgets.inactive.fg_stroke.color, text_secondary);

    assert_eq!(
        v.error_fg_color,
        creo_eg::to_color32(tokens::COLOR_SEMANTIC_ERROR_TEXT)
    );
    assert_eq!(
        v.warn_fg_color,
        creo_eg::to_color32(tokens::COLOR_SEMANTIC_WARNING_TEXT)
    );

    assert!(v.dark_mode, "creo mint-dark should preserve dark_mode=true");
}

#[test]
fn creo_visuals_widget_states_distinct() {
    let v = creo_eg::creo_visuals();
    assert_ne!(
        v.widgets.inactive.bg_fill,
        v.widgets.hovered.bg_fill,
        "inactive と hovered は視認可能な差があるべき"
    );
    assert_ne!(
        v.widgets.hovered.bg_fill,
        v.widgets.active.bg_fill,
        "hovered と active は視認可能な差があるべき"
    );
}

#[test]
fn apply_creo_theme_sets_visuals_on_ctx() {
    let ctx = ::egui::Context::default();
    creo_eg::apply_creo_theme(&ctx);

    let bg_base = creo_eg::to_color32(tokens::COLOR_SURFACE_BG_BASE);
    ctx.style_mut(|s| {
        assert_eq!(s.visuals.window_fill, bg_base);
        assert_eq!(s.visuals.panel_fill, bg_base);
    });
}

#[test]
fn to_color32_and_palette_are_alpha_aware() {
    let primary = creo_eg::to_color32(tokens::COLOR_BRAND_PRIMARY);
    let surface = creo_eg::palette::surface();
    assert_eq!(primary.a(), 255);
    assert_eq!(surface.a(), 255);
}
