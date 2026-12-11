//! Binary entry point for `creo-inspector` (`cargo run -p creo-ui-inspector` / `creo-inspector`).
// Action: mem_1ChsNosTLfPnoePjUn4KnC

#![forbid(unsafe_code)]

use creo_ui_gpui::CreoAppThemeExt;
use creo_ui_inspector::{hub::spawn_hybrid_hub, protocol::DEFAULT_LINK_PORT, ui::InspectorView};
use gpui::{AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_platform::application;

#[cfg(feature = "midi-io")]
use creo_ui_inspector::gear_bridge::spawn_gear_bridge;

enum CliAction {
    Run { preferred_port: u16 },
    PrintHelp,
    PrintVersion,
}

fn parse_cli_action<I, S>(args: I, env_port: Option<&str>) -> CliAction
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter();
    let mut explicit_port: Option<u16> = None;

    while let Some(arg) = iter.next() {
        let s = arg.as_ref();
        match s {
            "-h" | "--help" => return CliAction::PrintHelp,
            "-V" | "--version" => return CliAction::PrintVersion,
            "--port" => {
                if let Some(val) = iter.next()
                    && let Ok(p) = val.as_ref().parse::<u16>()
                {
                    explicit_port = Some(p);
                }
            }
            _ => {
                if let Some(val) = s.strip_prefix("--port=")
                    && let Ok(p) = val.parse::<u16>()
                {
                    explicit_port = Some(p);
                }
            }
        }
    }

    let preferred_port = explicit_port
        .or_else(|| env_port.and_then(|v| v.parse::<u16>().ok()))
        .unwrap_or(DEFAULT_LINK_PORT);
    CliAction::Run { preferred_port }
}

fn main() {
    let env_port = std::env::var("CREO_LINK_PORT").ok();
    let preferred_port = match parse_cli_action(std::env::args().skip(1), env_port.as_deref()) {
        CliAction::PrintHelp => {
            println!(
                "creo-inspector {}\nStandalone GPUI native Editor Mode Inspector (Editor Link + LNX + Luau)\n\nUSAGE:\n    creo-inspector [OPTIONS]\n\nOPTIONS:\n    --port <PORT>    Editor Link peer/hub loopback port (default: {} or $CREO_LINK_PORT)\n    -h, --help       Print help information\n    -V, --version    Print version information",
                env!("CARGO_PKG_VERSION"),
                DEFAULT_LINK_PORT
            );
            return;
        }
        CliAction::PrintVersion => {
            println!("creo-inspector {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        CliAction::Run { preferred_port } => preferred_port,
    };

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cli_action_handles_help_version_and_port_precedence() {
        assert!(matches!(
            parse_cli_action(["--help"], None),
            CliAction::PrintHelp
        ));
        assert!(matches!(
            parse_cli_action(["-h"], Some("32100")),
            CliAction::PrintHelp
        ));
        assert!(matches!(
            parse_cli_action(["--version"], None),
            CliAction::PrintVersion
        ));
        assert!(matches!(
            parse_cli_action(["-V"], None),
            CliAction::PrintVersion
        ));
        assert!(matches!(
            parse_cli_action(std::iter::empty::<&str>(), None),
            CliAction::Run {
                preferred_port: DEFAULT_LINK_PORT
            }
        ));
        assert!(matches!(
            parse_cli_action(std::iter::empty::<&str>(), Some("33123")),
            CliAction::Run {
                preferred_port: 33123
            }
        ));
        assert!(matches!(
            parse_cli_action(["--port", "34000"], Some("33123")),
            CliAction::Run {
                preferred_port: 34000
            }
        ));
        assert!(matches!(
            parse_cli_action(["--port=35000"], None),
            CliAction::Run {
                preferred_port: 35000
            }
        ));
    }
}
