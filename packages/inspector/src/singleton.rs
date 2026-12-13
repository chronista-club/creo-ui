//! Single-window process consolidation for `creo-inspector`.
//!
//! Multiple parallel target processes (VP, Web DEV apps, standalone GPUI apps) may invoke
//! `creo-inspector` on the same LinkHub port. When a window is already running for that port,
//! the newly spawned process forwards an `ACTIVATE` command (with optional `--surface <id>` focus)
//! to the existing 1-window instance and exits cleanly with status 0.
// Action: mem_1ChwNCrP8fQJnFizoBuLa1

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::sync::mpsc;

const ACTIVATE_PREFIX: &str = "CREO_INSPECTOR_ACTIVATE\t";
const ACK_LINE: &str = "OK\n";

/// Activation request forwarded from a secondary `creo-inspector` invocation into the primary 1-window process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivateCommand {
    pub focus_surface: Option<String>,
}

#[must_use]
pub(crate) fn encode_activate_line(focus_surface: Option<&str>) -> String {
    let sanitized = focus_surface
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.replace(['\r', '\n', '\t'], " "))
        .unwrap_or_default();
    format!("{ACTIVATE_PREFIX}{sanitized}\n")
}

#[must_use]
pub(crate) fn decode_activate_line(line: &str) -> Option<ActivateCommand> {
    let rest = line
        .trim_end_matches(['\r', '\n'])
        .strip_prefix(ACTIVATE_PREFIX)?;
    let trimmed = rest.trim();
    Some(ActivateCommand {
        focus_surface: (!trimmed.is_empty()).then(|| trimmed.to_owned()),
    })
}

/// Outcome of attempting to acquire the 1-window inspector slot for a LinkHub port.
pub enum InstanceAcquisition {
    /// This process owns the single inspector window and receives forwarded activation requests.
    Primary {
        guard: SingletonGuard,
        activate_rx: mpsc::UnboundedReceiver<ActivateCommand>,
    },
    /// An existing `creo-inspector` window acknowledged activation; caller should exit(0).
    ForwardedToExisting,
}

/// RAII guard cleaning up the local IPC endpoint when the primary window closes.
pub struct SingletonGuard {
    #[cfg(unix)]
    socket_path: std::sync::Arc<std::sync::Mutex<Option<PathBuf>>>,
}

impl SingletonGuard {
    /// Returns an idempotent cleanup closure safe to invoke from a `SIGTERM` / `SIGINT` shutdown hook.
    #[must_use]
    pub fn cleanup_hook(&self) -> std::sync::Arc<dyn Fn() + Send + Sync> {
        #[cfg(unix)]
        {
            let slot = std::sync::Arc::clone(&self.socket_path);
            std::sync::Arc::new(move || {
                if let Ok(mut guard) = slot.lock()
                    && let Some(path) = guard.take()
                {
                    let _ = std::fs::remove_file(path);
                }
            })
        }
        #[cfg(not(unix))]
        {
            std::sync::Arc::new(|| {})
        }
    }
}

impl Drop for SingletonGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Ok(mut guard) = self.socket_path.lock()
            && let Some(path) = guard.take()
        {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(unix)]
fn default_runtime_dir() -> PathBuf {
    let raw_user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "u".into());
    // Keep socket paths strictly below macOS/BSD `SUN_LEN` (104 bytes) even under long `$TMPDIR`.
    let safe_user: String = raw_user
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(12)
        .collect();
    let dir_name = format!("ci-{safe_user}");
    let candidate = std::env::temp_dir().join(&dir_name);
    if candidate.as_os_str().len() <= 80 {
        candidate
    } else {
        PathBuf::from("/tmp").join(dir_name)
    }
}

#[cfg(unix)]
fn ensure_private_dir(dir: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    if !dir.exists() {
        let mut builder = std::fs::DirBuilder::new();
        builder.recursive(true).mode(0o700);
        builder.create(dir)?;
    } else {
        let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

#[cfg(unix)]
fn try_forward_unix(socket_path: &Path, focus_surface: Option<&str>) -> bool {
    use std::os::unix::net::UnixStream;
    let Ok(mut stream) = UnixStream::connect(socket_path) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
    let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
    let payload = encode_activate_line(focus_surface);
    if stream.write_all(payload.as_bytes()).is_err() || stream.flush().is_err() {
        return false;
    }
    let mut reader = BufReader::new(stream);
    let mut reply = String::new();
    reader.read_line(&mut reply).is_ok() && reply == ACK_LINE
}

#[cfg(unix)]
pub fn acquire_instance_in_dir(
    runtime_dir: &Path,
    preferred_port: u16,
    focus_surface: Option<&str>,
) -> InstanceAcquisition {
    use std::os::unix::net::UnixListener;

    if ensure_private_dir(runtime_dir).is_err() {
        let (_tx, rx) = mpsc::unbounded_channel();
        return InstanceAcquisition::Primary {
            guard: SingletonGuard {
                socket_path: std::sync::Arc::new(std::sync::Mutex::new(None)),
            },
            activate_rx: rx,
        };
    }

    let socket_path = runtime_dir.join(format!("w-{preferred_port}.sock"));
    if socket_path.exists() {
        if try_forward_unix(&socket_path, focus_surface) {
            return InstanceAcquisition::ForwardedToExisting;
        }
        // Stale socket left behind by an abrupt crash; remove before re-binding.
        let _ = std::fs::remove_file(&socket_path);
    }

    let listener = match UnixListener::bind(&socket_path) {
        Ok(l) => l,
        Err(_) => {
            if try_forward_unix(&socket_path, focus_surface) {
                return InstanceAcquisition::ForwardedToExisting;
            }
            let (_tx, rx) = mpsc::unbounded_channel();
            return InstanceAcquisition::Primary {
                guard: SingletonGuard {
                    socket_path: std::sync::Arc::new(std::sync::Mutex::new(None)),
                },
                activate_rx: rx,
            };
        }
    };

    let (tx, rx) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        for incoming in listener.incoming() {
            let Ok(mut stream) = incoming else {
                continue;
            };
            let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
            let mut line = String::new();
            if let Ok(cloned) = stream.try_clone() {
                let mut reader = BufReader::new(cloned);
                if reader.read_line(&mut line).is_ok()
                    && let Some(cmd) = decode_activate_line(&line)
                {
                    let _ = stream.write_all(ACK_LINE.as_bytes());
                    let _ = stream.flush();
                    if tx.send(cmd).is_err() {
                        break;
                    }
                }
            }
        }
    });

    InstanceAcquisition::Primary {
        guard: SingletonGuard {
            socket_path: std::sync::Arc::new(std::sync::Mutex::new(Some(socket_path))),
        },
        activate_rx: rx,
    }
}

/// Acquire the 1-window inspector instance for `preferred_port` (or forward activation to existing window).
pub fn acquire_single_window(
    preferred_port: u16,
    focus_surface: Option<&str>,
) -> InstanceAcquisition {
    #[cfg(unix)]
    {
        let dir = default_runtime_dir();
        acquire_instance_in_dir(&dir, preferred_port, focus_surface)
    }
    #[cfg(not(unix))]
    {
        use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};

        let control_port = preferred_port.wrapping_add(173);
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, control_port));
        let try_forward_tcp = || -> bool {
            let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250))
            else {
                return false;
            };
            let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
            let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
            let payload = encode_activate_line(focus_surface);
            if stream.write_all(payload.as_bytes()).is_err() || stream.flush().is_err() {
                return false;
            }
            let mut reader = BufReader::new(stream);
            let mut reply = String::new();
            reader.read_line(&mut reply).is_ok() && reply == ACK_LINE
        };

        match TcpListener::bind(addr) {
            Ok(listener) => {
                let (tx, rx) = mpsc::unbounded_channel();
                std::thread::spawn(move || {
                    for incoming in listener.incoming().flatten() {
                        let mut stream = incoming;
                        let _ = stream.set_read_timeout(Some(Duration::from_millis(300)));
                        let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
                        if let Ok(cloned) = stream.try_clone() {
                            let mut line = String::new();
                            let mut reader = BufReader::new(cloned);
                            if reader.read_line(&mut line).is_ok()
                                && let Some(cmd) = decode_activate_line(&line)
                            {
                                let _ = stream.write_all(ACK_LINE.as_bytes());
                                let _ = stream.flush();
                                if tx.send(cmd).is_err() {
                                    break;
                                }
                            }
                        }
                    }
                });
                InstanceAcquisition::Primary {
                    guard: SingletonGuard {},
                    activate_rx: rx,
                }
            }
            Err(_) if try_forward_tcp() => InstanceAcquisition::ForwardedToExisting,
            Err(_) => {
                let (_tx, rx) = mpsc::unbounded_channel();
                InstanceAcquisition::Primary {
                    guard: SingletonGuard {},
                    activate_rx: rx,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activate_wire_line_roundtrips_and_sanitizes_control_characters() {
        let encoded_none = encode_activate_line(None);
        assert_eq!(
            decode_activate_line(&encoded_none),
            Some(ActivateCommand {
                focus_surface: None
            })
        );

        let encoded_some = encode_activate_line(Some("  vp-app#0\n"));
        assert_eq!(
            decode_activate_line(&encoded_some),
            Some(ActivateCommand {
                focus_surface: Some("vp-app#0".into())
            })
        );

        assert_eq!(decode_activate_line("UNRELATED\n"), None);
    }

    #[cfg(unix)]
    #[test]
    fn parallel_invocations_consolidate_into_single_primary_and_recover_stale_socket() {
        let nanos_tail = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let unique_dir =
            std::env::temp_dir().join(format!("cit-{}-{nanos_tail}", std::process::id(),));

        let InstanceAcquisition::Primary {
            guard,
            mut activate_rx,
        } = acquire_instance_in_dir(&unique_dir, 32991, None)
        else {
            panic!("first caller must become Primary");
        };

        // Second invocation on the same port forwards focus_surface to Primary and exits cleanly!
        let second = acquire_instance_in_dir(&unique_dir, 32991, Some("vp-app#0"));
        assert!(matches!(second, InstanceAcquisition::ForwardedToExisting));

        let received = activate_rx.blocking_recv().expect("forwarded command");
        assert_eq!(
            received,
            ActivateCommand {
                focus_surface: Some("vp-app#0".into())
            }
        );

        // Dropping primary guard removes socket; next caller becomes Primary cleanly.
        drop(guard);
        drop(activate_rx);

        // Also simulate a stale socket file with no listener behind it:
        let stale_sock = unique_dir.join("w-32991.sock");
        let _ = std::os::unix::net::UnixListener::bind(&stale_sock).expect("create stale");
        // Notice the temporary UnixListener is dropped immediately while the file remains on disk!
        assert!(stale_sock.exists());

        let recovered = acquire_instance_in_dir(&unique_dir, 32991, None);
        assert!(matches!(recovered, InstanceAcquisition::Primary { .. }));
        drop(recovered);
        let _ = std::fs::remove_dir_all(&unique_dir);
    }
}
