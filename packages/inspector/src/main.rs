//! Binary entry point for `creo-inspector` (`cargo run -p creo-ui-inspector` / `creo-inspector`).
// Action: mem_1ChsNosTLfPnoePjUn4KnC / mem_1ChwNCrP8fQJnFizoBuLa1

#![forbid(unsafe_code)]

use std::sync::Arc;

use creo_ui_gpui::{CreoAppThemeExt, creo_titlebar_options};
use creo_ui_inspector::{
    MIN_INSPECTOR_HEIGHT_PX, MIN_INSPECTOR_WIDTH_PX, WindowStatePersistence,
    default_window_state_path,
    hub::spawn_hybrid_hub,
    protocol::DEFAULT_LINK_PORT,
    resolve_gpui_startup_bounds,
    singleton::{InstanceAcquisition, acquire_single_window},
    ui::InspectorView,
};
use gpui::{AppContext, WindowBounds, WindowOptions, px, size};
use gpui_platform::application;

#[cfg(feature = "midi-io")]
use creo_ui_inspector::gear_bridge::spawn_gear_bridge_with_cleanup;

#[derive(Debug, PartialEq, Eq)]
enum CliAction {
    Run {
        preferred_port: u16,
        focus_surface: Option<String>,
    },
    PrintHelp,
    PrintVersion,
}

fn normalize_surface_arg(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn parse_cli_action<I, S>(args: I, env_port: Option<&str>) -> CliAction
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut iter = args.into_iter();
    let mut explicit_port: Option<u16> = None;
    let mut focus_surface: Option<String> = None;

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
            "--surface" | "--focus-surface" => {
                if let Some(val) = iter.next() {
                    focus_surface = normalize_surface_arg(val.as_ref());
                }
            }
            _ => {
                if let Some(val) = s.strip_prefix("--port=")
                    && let Ok(p) = val.parse::<u16>()
                {
                    explicit_port = Some(p);
                } else if let Some(val) = s
                    .strip_prefix("--surface=")
                    .or_else(|| s.strip_prefix("--focus-surface="))
                {
                    focus_surface = normalize_surface_arg(val);
                }
            }
        }
    }

    let preferred_port = explicit_port
        .or_else(|| env_port.and_then(|v| v.parse::<u16>().ok()))
        .unwrap_or(DEFAULT_LINK_PORT);
    CliAction::Run {
        preferred_port,
        focus_surface,
    }
}

fn main() {
    let env_port = std::env::var("CREO_LINK_PORT").ok();
    let (preferred_port, focus_surface) = match parse_cli_action(
        std::env::args().skip(1),
        env_port.as_deref(),
    ) {
        CliAction::PrintHelp => {
            println!(
                "creo-inspector {}\nStandalone GPUI native Editor Mode Inspector (1-Window Parallel Process Tabs + LNX + Luau)\n\nUSAGE:\n    creo-inspector [OPTIONS]\n\nOPTIONS:\n    --port <PORT>          Editor Link peer/hub loopback port (default: {} or $CREO_LINK_PORT)\n    --surface <SURFACE>    Focus a specific connected process tab (activates existing window if already open)\n    -h, --help             Print help information\n    -V, --version          Print version information",
                env!("CARGO_PKG_VERSION"),
                DEFAULT_LINK_PORT
            );
            return;
        }
        CliAction::PrintVersion => {
            println!("creo-inspector {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        CliAction::Run {
            preferred_port,
            focus_surface,
        } => (preferred_port, focus_surface),
    };

    // Single-window consolidation: if a window is already open on `preferred_port`,
    // activate it (and focus `focus_surface` if requested) instead of opening a duplicate window.
    let (singleton_guard, activate_rx) =
        match acquire_single_window(preferred_port, focus_surface.as_deref()) {
            InstanceAcquisition::ForwardedToExisting => return,
            InstanceAcquisition::Primary { guard, activate_rx } => (guard, activate_rx),
        };

    // Anchor the process-first CoreMIDI `MIDIClientCreate` onto the macOS main thread
    // (`CFRunLoopGetMain`, pumped continuously by GPUI / `NSApplication::run`) BEFORE spawning
    // `GearBridge` worker threads so dynamically created `Lnx/creo-inspector/...` virtual ports
    // are immediately visible to `midir` without `unsafe` FFI.
    #[cfg(feature = "midi-io")]
    let _coremidi_main_anchor = midir::MidiInput::new("creo-inspector-coremidi").ok();
    #[cfg(feature = "midi-io")]
    let signal_cleanup = singleton_guard.cleanup_hook();
    #[cfg(feature = "midi-io")]
    let gear = spawn_gear_bridge_with_cleanup(Some(signal_cleanup));
    #[cfg(feature = "midi-io")]
    let exit_shutdown_gear = gear.shutdown_handle();

    let window_persistence = Arc::new(WindowStatePersistence::new(default_window_state_path()));
    let run_persistence = Arc::clone(&window_persistence);

    application().run(move |cx| {
        cx.init_creo_ui();

        let hub = spawn_hybrid_hub(preferred_port);

        {
            let close_persistence = Arc::clone(&run_persistence);
            cx.on_window_closed(move |cx, _| {
                let _ = close_persistence.flush();
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
        }

        {
            let quit_persistence = Arc::clone(&run_persistence);
            #[cfg(feature = "midi-io")]
            let shutdown_gear = gear.shutdown_handle();
            cx.on_app_quit(move |cx| {
                let _ = quit_persistence.flush();
                #[cfg(feature = "midi-io")]
                {
                    let handle = shutdown_gear.clone();
                    cx.background_executor().spawn(async move {
                        handle.shutdown_blocking(std::time::Duration::from_millis(800));
                    })
                }
                #[cfg(not(feature = "midi-io"))]
                {
                    cx.background_executor().spawn(async {})
                }
            })
            .detach();
        }

        let (target_display_id, bounds, _) =
            resolve_gpui_startup_bounds(run_persistence.path(), cx);
        let view_persistence = Arc::clone(&run_persistence);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                display_id: target_display_id,
                window_min_size: Some(size(
                    px(MIN_INSPECTOR_WIDTH_PX),
                    px(MIN_INSPECTOR_HEIGHT_PX),
                )),
                titlebar: Some(creo_titlebar_options("Creo Inspector")),
                focus: true,
                show: true,
                ..Default::default()
            },
            move |window, cx| {
                cx.new(|cx| {
                    let mut view = InspectorView::new(
                        hub,
                        #[cfg(feature = "midi-io")]
                        gear,
                        focus_surface,
                        activate_rx,
                        window,
                        cx,
                    );
                    view.attach_window_state_persistence(view_persistence, window, cx);
                    view
                })
            },
        )
        .detach();
        cx.activate(true);
    });

    let _ = window_persistence.flush();

    // Guarantee synchronous LNX QUIC lease release + `client.close()` before process exit
    // even when `application().run` exits right after window close.
    #[cfg(feature = "midi-io")]
    exit_shutdown_gear.shutdown_blocking(std::time::Duration::from_millis(800));
    drop(singleton_guard);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_cli_action_handles_help_version_port_and_surface_focus() {
        assert_eq!(parse_cli_action(["--help"], None), CliAction::PrintHelp);
        assert_eq!(
            parse_cli_action(["-h"], Some("32100")),
            CliAction::PrintHelp
        );
        assert_eq!(
            parse_cli_action(["--version"], None),
            CliAction::PrintVersion
        );
        assert_eq!(parse_cli_action(["-V"], None), CliAction::PrintVersion);
        assert_eq!(
            parse_cli_action(std::iter::empty::<&str>(), None),
            CliAction::Run {
                preferred_port: DEFAULT_LINK_PORT,
                focus_surface: None,
            }
        );
        assert_eq!(
            parse_cli_action(std::iter::empty::<&str>(), Some("33123")),
            CliAction::Run {
                preferred_port: 33123,
                focus_surface: None,
            }
        );
        assert_eq!(
            parse_cli_action(["--port", "34000", "--surface", "vp-app#0"], Some("33123")),
            CliAction::Run {
                preferred_port: 34000,
                focus_surface: Some("vp-app#0".into()),
            }
        );
        assert_eq!(
            parse_cli_action(["--port=35000", "--focus-surface=creo-web#1"], None),
            CliAction::Run {
                preferred_port: 35000,
                focus_surface: Some("creo-web#1".into()),
            }
        );
    }
}
