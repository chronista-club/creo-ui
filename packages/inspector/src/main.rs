//! Binary entry point for `creo-inspector` (`cargo run -p creo-ui-inspector` / `creo-inspector`).
// Action: mem_1ChsNosTLfPnoePjUn4KnC

#![forbid(unsafe_code)]

use creo_ui_gpui::CreoAppThemeExt;
use creo_ui_inspector::{hub::spawn_hybrid_hub, protocol::DEFAULT_LINK_PORT, ui::InspectorView};
use gpui::{AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_platform::application;

#[cfg(feature = "midi-io")]
use creo_ui_inspector::gear_bridge::spawn_gear_bridge;

fn resolve_preferred_port() -> u16 {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--port"
            && let Some(val) = args.next()
            && let Ok(p) = val.parse::<u16>()
        {
            return p;
        }
        if let Some(val) = arg.strip_prefix("--port=")
            && let Ok(p) = val.parse::<u16>()
        {
            return p;
        }
    }
    if let Ok(env_p) = std::env::var("CREO_LINK_PORT")
        && let Ok(p) = env_p.parse::<u16>()
    {
        return p;
    }
    DEFAULT_LINK_PORT
}

fn main() {
    let preferred_port = resolve_preferred_port();

    application().run(move |cx| {
        cx.init_creo_ui();

        let hub = spawn_hybrid_hub(preferred_port);
        #[cfg(feature = "midi-io")]
        let gear = spawn_gear_bridge();

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        #[cfg(feature = "midi-io")]
        {
            let shutdown_gear = gear.shutdown_handle();
            cx.on_app_quit(move |cx| {
                let handle = shutdown_gear.clone();
                cx.background_executor().spawn(async move {
                    handle.shutdown_blocking(std::time::Duration::from_millis(1500));
                })
            })
            .detach();
        }

        let bounds = Bounds::centered(None, size(px(460.0), px(780.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Creo Inspector".into()),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                focus: true,
                show: true,
                ..Default::default()
            },
            move |window, cx| {
                cx.new(|cx| {
                    InspectorView::new(
                        hub,
                        #[cfg(feature = "midi-io")]
                        gear,
                        window,
                        cx,
                    )
                })
            },
        )
        .detach();
        cx.activate(true);
    });
}
