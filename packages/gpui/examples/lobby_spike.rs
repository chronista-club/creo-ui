//! Phase 1 showcase window for Chronista Hub Lobby primitives + 8-theme live switcher.
//!
//! Exercises all 8 Phase 1 primitives:
//! `CreoSurface`, `CreoButton`, `CreoInput` (Japanese IME), `CreoPill`, `PresenceDot`,
//! `CreoSegmented`, `CreoScrollList`, and `CreoAvatar`.
//!
//! Run locally with:
//! `cargo run --manifest-path packages/gpui/Cargo.toml --example lobby_spike`

use creo_ui_gpui::{
    CreoAppThemeExt, CreoAvatar, CreoAvatarSize, CreoButton, CreoButtonSize, CreoButtonVariant,
    CreoInput, CreoListGap, CreoPill, CreoPillSize, CreoPillVariant, CreoScrollList, CreoSegmented,
    CreoSegmentedSize, CreoSurface, CreoThemeId, PresenceDot, PresenceState, SurfaceElevation,
    SurfacePadding, logical_px, tokens,
};
use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Render, ScrollHandle,
    SharedString, Styled, TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size,
};
use gpui_platform::application;

const DOOR_MODES: [&str; 4] = ["消灯", "自分のみ", "指定公開", "全体公開"];

struct LobbySpikeView {
    door_index: usize,
    timeline_scroll: ScrollHandle,
    message_input: Entity<CreoInput>,
    messages: Vec<(SharedString, SharedString)>,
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
                        view.messages.push(("mako".into(), text));
                        cx.notify();
                    });
                },
            )
        });

        Self {
            door_index: 3,
            timeline_scroll: ScrollHandle::new(),
            message_input,
            messages: vec![
                (
                    "chronista-hub".into(),
                    "Unison QUIC Connected — LobbySnapshot synced".into(),
                ),
                (
                    "creo-ui".into(),
                    "Creo 8 themes + 8 GPUI primitives ready for Phase 1 dogfooding".into(),
                ),
            ],
        }
    }
}

impl Render for LobbySpikeView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active_theme_id = cx.creo_theme_id();
        let reduce_motion = cx.reduce_motion();
        let door_index = self.door_index;

        CreoSurface::new()
            .elevation(SurfaceElevation::Base)
            .padding(SurfacePadding::L)
            .map_div(|d| {
                d.size_full()
                    .flex()
                    .flex_col()
                    .gap(logical_px(tokens::SPACING_M))
            })
            .child(
                // Header + Door Segmented + 8-Theme Switcher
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
                                    .child("Chronista Hub Lobby — creo-ui-gpui Phase 1")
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
                                    cx.set_creo_reduced_motion_override(Some(next));
                                }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(logical_px(tokens::SPACING_M))
                            .child("自分の扉 (DesiredPresence):")
                            .child(
                                CreoSegmented::new("door-segmented", DOOR_MODES, door_index)
                                    .size(CreoSegmentedSize::S)
                                    .aria_label("自分の扉の公開範囲")
                                    .on_select(cx.listener(|this, &idx, _, cx| {
                                        this.door_index = idx;
                                        cx.notify();
                                    })),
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
                // Presence Roster with CreoAvatar + PresenceState ring
                CreoSurface::new()
                    .elevation(SurfaceElevation::Subtle)
                    .padding(SurfacePadding::M)
                    .map_div(|d| d.flex().items_center().gap(logical_px(tokens::SPACING_L)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(tokens::SPACING_S))
                            .child(
                                CreoAvatar::new("av-mako", "Mako")
                                    .size(CreoAvatarSize::M)
                                    .status(PresenceState::Online),
                            )
                            .child("mako")
                            .child(
                                CreoPill::new(DOOR_MODES[door_index])
                                    .variant(CreoPillVariant::Success)
                                    .size(CreoPillSize::S),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(logical_px(tokens::SPACING_S))
                            .child(
                                CreoAvatar::new("av-jp", "まこ")
                                    .size(CreoAvatarSize::M)
                                    .status(PresenceState::Grace),
                            )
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
                            .gap(logical_px(tokens::SPACING_S))
                            .child(
                                CreoAvatar::new("av-vp", "@vp-world")
                                    .size(CreoAvatarSize::M)
                                    .status(PresenceState::Reconnecting),
                            )
                            .child("vp-world")
                            .child(
                                CreoPill::new("Reconnecting")
                                    .variant(CreoPillVariant::Info)
                                    .size(CreoPillSize::S),
                            ),
                    ),
            )
            .child(
                // Room mailbox timeline (CreoScrollList) + IME Input
                CreoSurface::new()
                    .elevation(SurfaceElevation::Card)
                    .padding(SurfacePadding::M)
                    .map_div(|d| {
                        d.flex_1()
                            .flex()
                            .flex_col()
                            .gap(logical_px(tokens::SPACING_S))
                    })
                    .child(
                        CreoScrollList::new("room-timeline")
                            .gap(CreoListGap::S)
                            .aria_label("Room メッセージ一覧")
                            .track_scroll(&self.timeline_scroll)
                            .empty_text("まだメッセージはありません")
                            .children(self.messages.iter().enumerate().map(
                                |(ix, (author, msg))| {
                                    CreoSurface::new()
                                        .elevation(SurfaceElevation::Subtle)
                                        .padding(SurfacePadding::S)
                                        .map_div(|d| {
                                            d.flex()
                                                .items_center()
                                                .gap(logical_px(tokens::SPACING_S))
                                        })
                                        .child(
                                            CreoAvatar::new(("msg-av", ix), author.clone())
                                                .size(CreoAvatarSize::S),
                                        )
                                        .child(msg.clone())
                                },
                            )),
                    )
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
                                            let current =
                                                SharedString::from(input.text().to_owned());
                                            if !current.trim().is_empty() {
                                                input.set_text("", window, cx);
                                            }
                                            current
                                        });
                                        if !text.trim().is_empty() {
                                            this.messages.push(("mako".into(), text));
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
        cx.init_creo_ui();

        let bounds = Bounds::centered(None, size(px(820.0), px(620.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Creo UI × GPUI 0.3 — Phase 1 Primitives".into()),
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
