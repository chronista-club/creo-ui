//! Minimal spike window for Chronista Hub Lobby primitives + 8-theme live switcher.
//!
//! Run locally with:
//! `cargo run --manifest-path packages/gpui/Cargo.toml --example lobby_spike`

use creo_ui_gpui::{
    CreoAppThemeExt, CreoButton, CreoButtonSize, CreoButtonVariant, CreoInput, CreoPill,
    CreoPillSize, CreoPillVariant, CreoSurface, CreoThemeId, PresenceDot, PresenceState,
    SurfaceElevation, SurfacePadding, bind_creo_input_keys, logical_px, tokens,
};
use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_platform::application;

struct LobbySpikeView {
    message_input: Entity<CreoInput>,
    messages: Vec<SharedString>,
}

impl LobbySpikeView {
    fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let this_weak = cx.weak_entity();
        let message_input = cx.new(|cx| {
            CreoInput::new("日本語 IME でメッセージを入力して Enter…", cx).on_submit(
                move |text, window, cx| {
                    if text.trim().is_empty() {
                        return;
                    }
                    cx.entity().update(cx, |input, cx| {
                        input.set_text("", window, cx);
                    });
                    let _ = this_weak.update(cx, |view, cx| {
                        view.messages.push(text);
                        cx.notify();
                    });
                },
            )
        });

        Self {
            message_input,
            messages: vec![
                "Unison QUIC Connected — LobbySnapshot synced".into(),
                "Creo 8 themes (including oldschool-dark) generated from DTCG SSOT".into(),
            ],
        }
    }
}

impl Render for LobbySpikeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active_theme_id = cx.creo_theme_id();
        let reduce_motion = cx.reduce_motion();

        CreoSurface::new()
            .elevation(SurfaceElevation::Base)
            .padding(SurfacePadding::L)
            .map_div(|d| d.size_full().flex().flex_col().gap(logical_px(tokens::SPACING_M)))
            .child(
                // Header + Theme Switcher
                CreoSurface::new()
                    .elevation(SurfaceElevation::Card)
                    .padding(SurfacePadding::M)
                    .map_div(|d| d.flex().flex_col().gap(logical_px(tokens::SPACING_S)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(logical_px(tokens::SPACING_S))
                                    .child(PresenceDot::new("conn-dot", PresenceState::Online))
                                    .child("Chronista Hub Lobby — GPUI Spike")
                                    .child(
                                        CreoPill::new(active_theme_id.as_str())
                                            .variant(CreoPillVariant::Brand)
                                            .size(CreoPillSize::S),
                                    ),
                            )
                            .child(
                                CreoButton::new(
                                    "toggle-motion",
                                    if reduce_motion {
                                        "Reduced Motion: ON"
                                    } else {
                                        "Reduced Motion: OFF"
                                    },
                                )
                                .variant(CreoButtonVariant::Ghost)
                                .size(CreoButtonSize::S)
                                .on_click(|_, _, cx| {
                                    let next = !cx.reduce_motion();
                                    cx.set_reduce_motion(next);
                                    cx.refresh_windows();
                                }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(logical_px(tokens::SPACING_XS))
                            .children(CreoThemeId::ALL.into_iter().enumerate().map(|(idx, id)| {
                                CreoButton::new(("theme", idx), id.as_str())
                                    .variant(CreoButtonVariant::Secondary)
                                    .size(CreoButtonSize::S)
                                    .selected(id == active_theme_id)
                                    .on_click(move |_, _, cx| {
                                        cx.set_creo_theme_id(id);
                                    })
                            })),
                    ),
            )
            .child(
                // Presence Roster preview
                CreoSurface::new()
                    .elevation(SurfaceElevation::Subtle)
                    .padding(SurfacePadding::M)
                    .map_div(|d| d.flex().items_center().gap(logical_px(tokens::SPACING_M)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(tokens::SPACING_XS))
                            .child(PresenceDot::new("p-mako", PresenceState::Online))
                            .child("mako")
                            .child(
                                CreoPill::new("Online")
                                    .variant(CreoPillVariant::Success)
                                    .size(CreoPillSize::S),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(tokens::SPACING_XS))
                            .child(PresenceDot::new("p-grace", PresenceState::Grace))
                            .child("field-alpha")
                            .child(
                                CreoPill::new("Grace 25s")
                                    .variant(CreoPillVariant::Warning)
                                    .size(CreoPillSize::S),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(tokens::SPACING_XS))
                            .child(PresenceDot::new("p-reconn", PresenceState::Reconnecting))
                            .child("vp-world")
                            .child(
                                CreoPill::new("Reconnecting")
                                    .variant(CreoPillVariant::Info)
                                    .size(CreoPillSize::S),
                            ),
                    ),
            )
            .child(
                // Room mailbox + IME Input
                CreoSurface::new()
                    .elevation(SurfaceElevation::Card)
                    .padding(SurfacePadding::M)
                    .map_div(|d| d.flex().flex_col().gap(logical_px(tokens::SPACING_S)))
                    .children(self.messages.iter().cloned().map(|msg| {
                        CreoSurface::new()
                            .elevation(SurfaceElevation::Subtle)
                            .padding(SurfacePadding::S)
                            .child(msg)
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(tokens::SPACING_S))
                            .child(div().flex_1().child(self.message_input.clone()))
                            .child(
                                CreoButton::new("send-btn", "送信")
                                    .variant(CreoButtonVariant::Primary)
                                    .size(CreoButtonSize::M)
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let text = this.message_input.update(cx, |input, cx| {
                                            if input.is_composing() {
                                                return SharedString::default();
                                            }
                                            let current = SharedString::from(input.text().to_owned());
                                            if !current.trim().is_empty() {
                                                input.set_text("", window, cx);
                                            }
                                            current
                                        });
                                        if !text.trim().is_empty() {
                                            this.messages.push(text);
                                            cx.notify();
                                        }
                                    })),
                            ),
                    ),
            )
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.init_creo_theme();
        bind_creo_input_keys(cx);

        let bounds = Bounds::centered(None, size(px(780.0), px(540.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Creo UI × GPUI 0.3 — Lobby Spike".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| LobbySpikeView::new(window, cx)),
        )
        .detach();
        cx.activate(true);
    });
}
