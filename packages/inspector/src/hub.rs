//! Hybrid Editor Link Hub: `role: "controller"` client to VP (`:32000`) OR isolated standalone `:32010/link` server.
// Action: mem_1ChsNosTLfPnoePjUn4KnC / mem_1ChzvRXdc5qSWgbw5JhitX

use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::{
    Message,
    handshake::server::{ErrorResponse, Request, Response},
    http::StatusCode,
};

use crate::protocol::{
    ControllerInbound, ControllerOutbound, DEFAULT_LINK_PORT, EditorMode, FALLBACK_LINK_PORT,
    LINK_VERSION, SurfaceInbound, SurfaceOutbound, SurfaceSnapshot, admit_loopback_origin,
    coerce_and_clamp_field_value,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HubConnectionMode {
    Connecting,
    StandaloneServer { port: u16 },
    VpControllerPeer { port: u16 },
    Disconnected { reason: String },
}

#[derive(Debug, Clone)]
pub struct HubStateSnapshot {
    pub mode: HubConnectionMode,
    pub hub_name: String,
    pub active_surface: Option<String>,
    pub surfaces: Vec<SurfaceSnapshot>,
    pub lanes: Vec<String>,
    pub active_lane: Option<String>,
    pub last_review_status: Option<String>,
}

impl Default for HubStateSnapshot {
    fn default() -> Self {
        Self {
            mode: HubConnectionMode::Connecting,
            hub_name: "creo-inspector".into(),
            active_surface: None,
            surfaces: Vec::new(),
            lanes: Vec::new(),
            active_lane: None,
            last_review_status: None,
        }
    }
}

pub struct HubHandle {
    pub cmd_tx: mpsc::UnboundedSender<ControllerInbound>,
    pub state_rx: watch::Receiver<HubStateSnapshot>,
}

struct SurfaceRecord {
    conn_id: u64,
    order: u64,
    snapshot: SurfaceSnapshot,
    tx: mpsc::UnboundedSender<SurfaceInbound>,
}

#[derive(Default)]
struct EmbeddedHub {
    next_id: AtomicU64,
    inner: Mutex<EmbeddedInner>,
}

#[derive(Default)]
struct EmbeddedInner {
    surfaces: HashMap<String, SurfaceRecord>,
    focused_surface: Option<String>,
    controllers: HashMap<u64, mpsc::UnboundedSender<ControllerOutbound>>,
}

impl EmbeddedHub {
    fn choose_active(inner: &EmbeddedInner) -> Option<String> {
        if let Some(focused) = &inner.focused_surface
            && inner.surfaces.contains_key(focused)
        {
            return Some(focused.clone());
        }
        inner
            .surfaces
            .values()
            .max_by_key(|r| (r.snapshot.mode == EditorMode::On, r.order))
            .map(|r| r.snapshot.surface.clone())
    }

    fn build_hub_state_locked(inner: &EmbeddedInner) -> ControllerOutbound {
        let active_surface = Self::choose_active(inner);
        let mut surfaces: Vec<(u64, SurfaceSnapshot)> = inner
            .surfaces
            .values()
            .map(|r| (r.order, r.snapshot.clone()))
            .collect();
        surfaces.sort_by_key(|(ord, _)| *ord);
        ControllerOutbound::HubState {
            hub: "creo-inspector".into(),
            active_surface,
            surfaces: surfaces.into_iter().map(|(_, s)| s).collect(),
            lanes: Vec::new(),
            active_lane: None,
        }
    }

    fn broadcast_hub_state(inner: &EmbeddedInner) {
        let msg = Self::build_hub_state_locked(inner);
        for tx in inner.controllers.values() {
            let _ = tx.send(msg.clone());
        }
    }

    fn broadcast_surface_event(inner: &EmbeddedInner, surface: &str, event: &SurfaceOutbound) {
        let msg = ControllerOutbound::SurfaceEvent {
            surface: surface.to_string(),
            event: event.clone(),
        };
        for tx in inner.controllers.values() {
            let _ = tx.send(msg.clone());
        }
    }

    fn register_surface(
        &self,
        app: String,
        surface: String,
        tx: mpsc::UnboundedSender<SurfaceInbound>,
    ) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let mut inner = self.inner.lock().unwrap();
        inner.surfaces.insert(
            surface.clone(),
            SurfaceRecord {
                conn_id: id,
                order: id,
                snapshot: SurfaceSnapshot::new(surface, app),
                tx,
            },
        );
        Self::broadcast_hub_state(&inner);
        id
    }

    fn remove_surface(&self, surface: &str, conn_id: u64) {
        let mut inner = self.inner.lock().unwrap();
        if inner
            .surfaces
            .get(surface)
            .is_some_and(|r| r.conn_id == conn_id)
        {
            inner.surfaces.remove(surface);
            if inner.focused_surface.as_deref() == Some(surface) {
                inner.focused_surface = None;
            }
            Self::broadcast_hub_state(&inner);
        }
    }

    fn apply_surface_event(&self, surface: &str, conn_id: u64, event: SurfaceOutbound) {
        let mut inner = self.inner.lock().unwrap();
        let mode_changed = matches!(event, SurfaceOutbound::Mode { .. });
        let Some(rec) = inner.surfaces.get_mut(surface) else {
            return;
        };
        if rec.conn_id != conn_id {
            return;
        }
        rec.snapshot.apply_event(event.clone());
        Self::broadcast_surface_event(&inner, surface, &event);
        if mode_changed {
            Self::broadcast_hub_state(&inner);
        }
    }

    fn register_controller(&self, tx: mpsc::UnboundedSender<ControllerOutbound>) -> u64 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let mut inner = self.inner.lock().unwrap();
        let initial = Self::build_hub_state_locked(&inner);
        let _ = tx.send(initial);
        inner.controllers.insert(id, tx);
        id
    }

    fn remove_controller(&self, id: u64) {
        self.inner.lock().unwrap().controllers.remove(&id);
    }

    fn handle_controller_cmd(&self, ctrl_id: Option<u64>, cmd: ControllerInbound) {
        let mut inner = self.inner.lock().unwrap();
        match cmd {
            ControllerInbound::Hello { .. } => {}
            ControllerInbound::Get => {
                let state = Self::build_hub_state_locked(&inner);
                if let Some(id) = ctrl_id {
                    if let Some(tx) = inner.controllers.get(&id) {
                        let _ = tx.send(state);
                    }
                } else {
                    Self::broadcast_hub_state(&inner);
                }
            }
            ControllerInbound::Focus { surface } => {
                if inner.surfaces.contains_key(&surface) {
                    inner.focused_surface = Some(surface);
                    Self::broadcast_hub_state(&inner);
                }
            }
            ControllerInbound::SurfaceCmd { surface, cmd } => {
                let Some(rec) = inner.surfaces.get_mut(&surface) else {
                    return;
                };
                match cmd {
                    SurfaceInbound::Set { id, value } => {
                        let Some(field) = rec.snapshot.fields.iter().find(|f| f.id == id).cloned()
                        else {
                            return;
                        };
                        let Ok(clamped) = coerce_and_clamp_field_value(&field, value) else {
                            return;
                        };
                        let stored =
                            if field.field_type == "trigger" && clamped == Value::Bool(true) {
                                let prev = rec
                                    .snapshot
                                    .values
                                    .get(&id)
                                    .and_then(Value::as_u64)
                                    .unwrap_or(0);
                                let next = prev.wrapping_add(1);
                                Value::from(if next == 0 { 1 } else { next })
                            } else {
                                clamped.clone()
                            };
                        rec.snapshot.values.insert(id.clone(), stored.clone());
                        let _ = rec.tx.send(SurfaceInbound::Set {
                            id: id.clone(),
                            value: clamped,
                        });
                        Self::broadcast_surface_event(
                            &inner,
                            &surface,
                            &SurfaceOutbound::Set { id, value: stored },
                        );
                    }
                    SurfaceInbound::Mode { mode } => {
                        rec.snapshot.mode = mode;
                        let _ = rec.tx.send(SurfaceInbound::Mode { mode });
                        Self::broadcast_surface_event(
                            &inner,
                            &surface,
                            &SurfaceOutbound::Mode { mode },
                        );
                        Self::broadcast_hub_state(&inner);
                    }
                    other => {
                        let _ = rec.tx.send(other);
                    }
                }
            }
            ControllerInbound::Review { .. } => {
                let ack = ControllerOutbound::ReviewAck {
                    ok: false,
                    delivered_to: None,
                    message_id: None,
                    error: Some(
                        "単体モード（vp-daemon 未接続）のため wire 配送はできません。「Markdown コピー」を使用してください".into(),
                    ),
                };
                if let Some(id) = ctrl_id
                    && let Some(tx) = inner.controllers.get(&id)
                {
                    let _ = tx.send(ack);
                }
            }
        }
    }
}

enum PeerKind {
    Surface { app: String, surface: String },
    Controller,
}

fn parse_first_hello(text: &str) -> Option<PeerKind> {
    let raw: Value = serde_json::from_str(text).ok()?;
    if raw.get("t")?.as_str()? != "hello" {
        return None;
    }
    if raw.get("v")?.as_u64()? != LINK_VERSION {
        return None;
    }
    if raw.get("role").and_then(Value::as_str) == Some("controller") {
        return Some(PeerKind::Controller);
    }
    let app = raw.get("app")?.as_str()?.to_string();
    let surface = raw.get("surface")?.as_str()?.to_string();
    Some(PeerKind::Surface { app, surface })
}

async fn handle_ws_connection(hub: Arc<EmbeddedHub>, stream: TcpStream, peer: SocketAddr) {
    let ws = match tokio_tungstenite::accept_hdr_async(
        stream,
        move |req: &Request, resp: Response| -> Result<Response, ErrorResponse> {
            let path = req.uri().path();
            if path != "/link" && path != "/" {
                let mut err = ErrorResponse::new(Some("Not Found".into()));
                *err.status_mut() = StatusCode::NOT_FOUND;
                return Err(err);
            }
            let origin = req.headers().get("Origin").and_then(|v| v.to_str().ok());
            if let Err(rej) = admit_loopback_origin(peer, origin) {
                let mut err = ErrorResponse::new(Some(format!("{rej:?}")));
                *err.status_mut() = StatusCode::FORBIDDEN;
                return Err(err);
            }
            Ok(resp)
        },
    )
    .await
    {
        Ok(ws) => ws,
        Err(_) => return,
    };

    let (mut sink, mut source) = ws.split();
    let first_msg = match tokio::time::timeout(Duration::from_secs(10), source.next()).await {
        Ok(Some(Ok(Message::Text(text)))) => text.to_string(),
        _ => return,
    };
    let Some(kind) = parse_first_hello(&first_msg) else {
        let _ = sink.close().await;
        return;
    };

    match kind {
        PeerKind::Surface { app, surface } => {
            let (tx, mut rx) = mpsc::unbounded_channel::<SurfaceInbound>();
            let conn_id = hub.register_surface(app, surface.clone(), tx);
            loop {
                tokio::select! {
                    inbound = source.next() => match inbound {
                        Some(Ok(Message::Text(text))) => {
                            if let Ok(ev) = serde_json::from_str::<SurfaceOutbound>(&text) {
                                hub.apply_surface_event(&surface, conn_id, ev);
                            }
                        }
                        Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                        _ => {}
                    },
                    outbound = rx.recv() => match outbound {
                        Some(cmd) => {
                            if let Ok(json) = serde_json::to_string(&cmd)
                                && sink.send(Message::Text(json.into())).await.is_err()
                            {
                                break;
                            }
                        }
                        None => break,
                    }
                }
            }
            hub.remove_surface(&surface, conn_id);
        }
        PeerKind::Controller => {
            let (tx, mut rx) = mpsc::unbounded_channel::<ControllerOutbound>();
            let ctrl_id = hub.register_controller(tx);
            loop {
                tokio::select! {
                    inbound = source.next() => match inbound {
                        Some(Ok(Message::Text(text))) => {
                            if let Ok(cmd) = serde_json::from_str::<ControllerInbound>(&text) {
                                hub.handle_controller_cmd(Some(ctrl_id), cmd);
                            }
                        }
                        Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                        _ => {}
                    },
                    outbound = rx.recv() => match outbound {
                        Some(ev) => {
                            if let Ok(json) = serde_json::to_string(&ev)
                                && sink.send(Message::Text(json.into())).await.is_err()
                            {
                                break;
                            }
                        }
                        None => break,
                    }
                }
            }
            hub.remove_controller(ctrl_id);
        }
    }
}

pub async fn spawn_standalone_server_on(
    addr: SocketAddr,
) -> anyhow::Result<(SocketAddr, tokio::task::JoinHandle<()>)> {
    let hub = Arc::new(EmbeddedHub::default());
    spawn_standalone_with_hub(addr, hub).await
}

async fn spawn_standalone_with_hub(
    addr: SocketAddr,
    hub: Arc<EmbeddedHub>,
) -> anyhow::Result<(SocketAddr, tokio::task::JoinHandle<()>)> {
    let listener = TcpListener::bind(addr).await?;
    let local_addr = listener.local_addr()?;
    let task = tokio::spawn(async move {
        while let Ok((stream, peer)) = listener.accept().await {
            let h = Arc::clone(&hub);
            tokio::spawn(handle_ws_connection(h, stream, peer));
        }
    });
    Ok((local_addr, task))
}

async fn spawn_dual_stack_standalone_with_hub(
    port: u16,
    hub: Arc<EmbeddedHub>,
) -> anyhow::Result<(u16, Vec<tokio::task::JoinHandle<()>>)> {
    let v4_addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let (bound_v4, v4_task) = spawn_standalone_with_hub(v4_addr, Arc::clone(&hub)).await?;
    let actual_port = bound_v4.port();
    let mut tasks = vec![v4_task];
    // Best-effort IPv6 loopback listener so `ws://localhost:<port>/link` (`::1`) also connects directly
    let v6_addr = SocketAddr::from((Ipv6Addr::LOCALHOST, actual_port));
    if let Ok((_, v6_task)) = spawn_standalone_with_hub(v6_addr, hub).await {
        tasks.push(v6_task);
    }
    Ok((actual_port, tasks))
}

type WsClientStream =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>;

enum PeerProbe {
    Connected {
        ws: Box<WsClientStream>,
        first_out: ControllerOutbound,
    },
    PortOccupiedNonController,
    PortFree,
}

async fn probe_controller_peer(port: u16) -> PeerProbe {
    if port == 0 {
        return PeerProbe::PortFree;
    }
    let candidates = [
        (
            SocketAddr::from((Ipv6Addr::LOCALHOST, port)),
            format!("ws://[::1]:{port}/link"),
        ),
        (
            SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            format!("ws://127.0.0.1:{port}/link"),
        ),
    ];
    let mut any_listening = false;

    for (tcp_addr, url) in candidates {
        // Quick TCP probe so we distinguish "nothing listening" from "occupied by non-controller"
        let tcp_ok = tokio::time::timeout(Duration::from_millis(300), TcpStream::connect(tcp_addr))
            .await
            .is_ok_and(|res| res.is_ok());
        if !tcp_ok {
            continue;
        }
        any_listening = true;

        let Ok(Ok((ws, _))) = tokio::time::timeout(
            Duration::from_millis(800),
            tokio_tungstenite::connect_async(&url),
        )
        .await
        else {
            continue;
        };
        let (mut sink, mut source) = ws.split();
        let hello = ControllerInbound::Hello {
            v: LINK_VERSION,
            role: "controller".into(),
            app: "Creo Inspector".into(),
            controller: format!("creo-inspector#{}", std::process::id()),
        };
        if sink
            .send(Message::Text(serde_json::to_string(&hello).unwrap().into()))
            .await
            .is_ok()
            && let Ok(Some(Ok(Message::Text(first_txt)))) =
                tokio::time::timeout(Duration::from_millis(800), source.next()).await
            && let Ok(first_out) = serde_json::from_str::<ControllerOutbound>(&first_txt)
            && let Ok(reunited) = sink.reunite(source)
        {
            return PeerProbe::Connected {
                ws: Box::new(reunited),
                first_out,
            };
        }
    }

    if any_listening {
        PeerProbe::PortOccupiedNonController
    } else {
        PeerProbe::PortFree
    }
}
fn apply_controller_outbound(view: &mut HubStateSnapshot, msg: ControllerOutbound) {
    match msg {
        ControllerOutbound::HubState {
            hub,
            active_surface,
            surfaces,
            lanes,
            active_lane,
        } => {
            view.hub_name = hub;
            view.active_surface = active_surface;
            view.surfaces = surfaces;
            view.lanes = lanes;
            view.active_lane = active_lane;
        }
        ControllerOutbound::SurfaceEvent { surface, event } => {
            if let Some(s) = view.surfaces.iter_mut().find(|s| s.surface == surface) {
                s.apply_event(event);
            }
        }
        ControllerOutbound::ReviewAck {
            ok,
            delivered_to,
            error,
            ..
        } => {
            view.last_review_status = Some(if ok {
                format!(
                    "✓ wire 送信完了 ({})",
                    delivered_to.unwrap_or_else(|| "lane".into())
                )
            } else {
                format!("✗ 送信失敗: {}", error.unwrap_or_else(|| "unknown".into()))
            });
        }
    }
}

/// Spawn the Hybrid Editor Link Hub.
///
/// Port isolation contract (`mem_1ChzvRXdc5qSWgbw5JhitX`):
/// - `:32000` (`DEFAULT_LINK_PORT`) is reserved exclusively for `vp daemon` (`LinkHub` + `/api/health`).
/// - When `preferred_port == DEFAULT_LINK_PORT`, `creo-inspector` probes `:32000` as a controller peer,
///   NEVER binds `:32000` itself, and hosts its standalone `EmbeddedHub` on `:32010` (`FALLBACK_LINK_PORT`)
///   while re-probing `:32000` every 3 seconds so it automatically joins `vp daemon` whenever `vp daemon` starts.
pub fn spawn_hybrid_hub(preferred_port: u16) -> HubHandle {
    let standalone_port = if preferred_port == DEFAULT_LINK_PORT {
        FALLBACK_LINK_PORT
    } else {
        preferred_port
    };
    spawn_hybrid_hub_with_standalone_port(preferred_port, standalone_port)
}

pub fn spawn_hybrid_hub_with_standalone_port(
    preferred_port: u16,
    standalone_port: u16,
) -> HubHandle {
    spawn_hybrid_hub_with_options(preferred_port, standalone_port, Duration::from_secs(3))
}

fn spawn_hybrid_hub_with_options(
    preferred_port: u16,
    standalone_port: u16,
    retry_interval: Duration,
) -> HubHandle {
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<ControllerInbound>();
    let (state_tx, state_rx) = watch::channel(HubStateSnapshot::default());

    std::thread::spawn(move || {
        let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
        else {
            return;
        };
        rt.block_on(async move {
            let fallback_hub = Arc::new(EmbeddedHub::default());
            let mut fallback_port: Option<u16> = None;
            let mut fallback_tasks: Vec<tokio::task::JoinHandle<()>> = Vec::new();
            let mut fallback_rx: Option<mpsc::UnboundedReceiver<ControllerOutbound>> = None;
            let mut fallback_ctrl_id: Option<u64> = None;

            loop {
                // 1. Always probe `vp daemon` / external LinkHub on `preferred_port` (`:32000`) FIRST.
                match probe_controller_peer(preferred_port).await {
                    PeerProbe::Connected { ws, first_out } => {
                        for t in fallback_tasks.drain(..) {
                            t.abort();
                        }
                        if let Some(cid) = fallback_ctrl_id.take() {
                            fallback_hub.remove_controller(cid);
                        }
                        fallback_rx = None;
                        fallback_port = None;

                        let (mut sink, mut source) = (*ws).split();
                        let mut snap = HubStateSnapshot {
                            mode: HubConnectionMode::VpControllerPeer {
                                port: preferred_port,
                            },
                            ..HubStateSnapshot::default()
                        };
                        apply_controller_outbound(&mut snap, first_out);
                        let _ = state_tx.send(snap.clone());

                        loop {
                            tokio::select! {
                                inbound = source.next() => match inbound {
                                    Some(Ok(Message::Text(txt))) => {
                                        if let Ok(out) = serde_json::from_str::<ControllerOutbound>(&txt) {
                                            apply_controller_outbound(&mut snap, out);
                                            let _ = state_tx.send(snap.clone());
                                        }
                                    }
                                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                                    _ => {}
                                },
                                cmd = cmd_rx.recv() => match cmd {
                                    Some(c) => {
                                        if let Ok(json) = serde_json::to_string(&c)
                                            && sink.send(Message::Text(json.into())).await.is_err()
                                        {
                                            break;
                                        }
                                    }
                                    None => return,
                                }
                            }
                        }
                        continue;
                    }
                    probe @ (PeerProbe::PortFree | PeerProbe::PortOccupiedNonController) => {
                        // Never bind `DEFAULT_LINK_PORT` (:32000); serve standalone EmbeddedHub on
                        // `standalone_port` (:32010) and continue probing `preferred_port` periodically.
                        if fallback_port.is_none() {
                            let fb_target = if preferred_port == standalone_port
                                && matches!(probe, PeerProbe::PortOccupiedNonController)
                            {
                                0
                            } else {
                                standalone_port
                            };
                            if let Ok((bound, tasks)) = spawn_dual_stack_standalone_with_hub(
                                fb_target,
                                Arc::clone(&fallback_hub),
                            )
                            .await
                            {
                                let (ltx, lrx) = mpsc::unbounded_channel();
                                fallback_ctrl_id = Some(fallback_hub.register_controller(ltx));
                                fallback_rx = Some(lrx);
                                fallback_port = Some(bound);
                                fallback_tasks = tasks;
                            }
                        }
                    }
                }

                let mut snap = state_tx.borrow().clone();
                snap.mode = if let Some(fp) = fallback_port {
                    HubConnectionMode::StandaloneServer { port: fp }
                } else {
                    HubConnectionMode::Disconnected {
                        reason: format!("localhost:{preferred_port} 接続待機中"),
                    }
                };
                let _ = state_tx.send(snap.clone());

                let retry_sleep = tokio::time::sleep(retry_interval);
                tokio::pin!(retry_sleep);
                loop {
                    tokio::select! {
                        () = &mut retry_sleep => break,
                        Some(out) = async {
                            match fallback_rx.as_mut() {
                                Some(rx) => rx.recv().await,
                                None => std::future::pending().await,
                            }
                        } => {
                            apply_controller_outbound(&mut snap, out);
                            let _ = state_tx.send(snap.clone());
                        }
                        cmd = cmd_rx.recv() => match cmd {
                            Some(c) => {
                                if fallback_ctrl_id.is_some() {
                                    fallback_hub.handle_controller_cmd(fallback_ctrl_id, c);
                                }
                            }
                            None => return,
                        }
                    }
                }
            }
        });
    });

    HubHandle { cmd_tx, state_rx }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{
        EditorMode, LinkField, LinkFieldConstraints, SurfaceInbound, SurfaceOutbound,
    };
    use futures_util::{SinkExt, StreamExt};
    use serde_json::json;
    use tokio_tungstenite::tungstenite::{Message, client::IntoClientRequest};

    #[tokio::test]
    async fn standalone_hub_accepts_surface_and_controller_clamps_set_and_rejects_bad_origin() {
        tokio::time::timeout(Duration::from_secs(10), async {
            let (addr, server_task) = spawn_standalone_server_on("127.0.0.1:0".parse().unwrap())
                .await
                .expect("bind");
            let url = format!("ws://{addr}/link");

            let mut evil_req = url.as_str().into_client_request().unwrap();
            evil_req
                .headers_mut()
                .insert("Origin", "https://evil.example".parse().unwrap());
            assert!(tokio_tungstenite::connect_async(evil_req).await.is_err());

            // Connect controller first so we deterministically observe surface registration & fields
            let (mut ctrl_ws, _) = tokio_tungstenite::connect_async(&url)
                .await
                .expect("ctrl ws");
            ctrl_ws
                .send(Message::Text(
                    serde_json::to_string(&ControllerInbound::Hello {
                        v: 1,
                        role: "controller".into(),
                        app: "Creo Inspector".into(),
                        controller: "test#1".into(),
                    })
                    .unwrap()
                    .into(),
                ))
                .await
                .unwrap();

            let init_txt = ctrl_ws.next().await.unwrap().unwrap().into_text().unwrap();
            let init_state: ControllerOutbound = serde_json::from_str(&init_txt).unwrap();
            assert!(matches!(init_state, ControllerOutbound::HubState { .. }));

            let mut surf_req = url.as_str().into_client_request().unwrap();
            surf_req
                .headers_mut()
                .insert("Origin", "https://localhost:13600".parse().unwrap());
            let (mut surf_ws, _) = tokio_tungstenite::connect_async(surf_req)
                .await
                .expect("surface ws");
            for msg in [
                SurfaceOutbound::Hello {
                    v: 1,
                    app: "creo-ui".into(),
                    surface: "site#1".into(),
                },
                SurfaceOutbound::Mode {
                    mode: EditorMode::On,
                },
                SurfaceOutbound::Fields {
                    fields: vec![LinkField {
                        id: "pad".into(),
                        label: "Pad".into(),
                        field_type: "number".into(),
                        semantic: "tool".into(),
                        scope: None,
                        group: None,
                        order: None,
                        role: None,
                        persistence: None,
                        constraints: Some(LinkFieldConstraints {
                            min: Some(0.0),
                            max: Some(20.0),
                            step: Some(1.0),
                            unit: None,
                            options: None,
                        }),
                        initial: json!(8.0),
                        css_var: Some("--_card__pad".into()),
                        short: None,
                        accent: None,
                        control_shape: None,
                        center_detent: None,
                    }],
                },
                SurfaceOutbound::Values {
                    values: serde_json::from_value(json!({ "pad": 8.0 })).unwrap(),
                },
            ] {
                surf_ws
                    .send(Message::Text(serde_json::to_string(&msg).unwrap().into()))
                    .await
                    .unwrap();
            }
            surf_ws.flush().await.unwrap();

            // Deterministically wait until Hub has applied both `Fields` and `Values`
            let mut saw_fields = false;
            let mut saw_values = false;
            while !(saw_fields && saw_values) {
                let raw = ctrl_ws.next().await.unwrap().unwrap().into_text().unwrap();
                match serde_json::from_str::<ControllerOutbound>(&raw).unwrap() {
                    ControllerOutbound::HubState { surfaces, .. } => {
                        if let Some(s) = surfaces.iter().find(|s| s.surface == "site#1") {
                            if s.fields.iter().any(|f| f.id == "pad") {
                                saw_fields = true;
                            }
                            if s.values.contains_key("pad") {
                                saw_values = true;
                            }
                        }
                    }
                    ControllerOutbound::SurfaceEvent { surface, event } if surface == "site#1" => {
                        match event {
                            SurfaceOutbound::Fields { fields }
                                if fields.iter().any(|f| f.id == "pad") =>
                            {
                                saw_fields = true;
                            }
                            SurfaceOutbound::Values { values } if values.contains_key("pad") => {
                                saw_values = true;
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }

            ctrl_ws
                .send(Message::Text(
                    serde_json::to_string(&ControllerInbound::SurfaceCmd {
                        surface: "site#1".into(),
                        cmd: SurfaceInbound::Set {
                            id: "pad".into(),
                            value: json!(99.0),
                        },
                    })
                    .unwrap()
                    .into(),
                ))
                .await
                .unwrap();

            let surf_in = surf_ws.next().await.unwrap().unwrap().into_text().unwrap();
            let cmd: SurfaceInbound = serde_json::from_str(&surf_in).unwrap();
            assert_eq!(
                cmd,
                SurfaceInbound::Set {
                    id: "pad".into(),
                    value: json!(20.0),
                }
            );

            server_task.abort();
        })
        .await
        .expect("standalone hub E2E timed out");
    }

    #[tokio::test]
    async fn hybrid_hub_prefers_ipv6_controller_peer_over_macos_ipv4_shadow_bind() {
        tokio::time::timeout(Duration::from_secs(10), async {
            // Simulate `vp daemon` listening ONLY on IPv6 `[::1]:<port>` (where macOS would still allow IPv4 `127.0.0.1:<port>` bind!)
            let Ok((v6_addr, v6_server)) =
                spawn_standalone_server_on(SocketAddr::from((Ipv6Addr::LOCALHOST, 0))).await
            else {
                // Skip only if host kernel completely disabled IPv6 loopback
                return;
            };
            let port = v6_addr.port();

            let mut handle = spawn_hybrid_hub(port);
            loop {
                handle.state_rx.changed().await.expect("state update");
                let snap = handle.state_rx.borrow().clone();
                if snap.mode != HubConnectionMode::Connecting {
                    assert_eq!(
                        snap.mode,
                        HubConnectionMode::VpControllerPeer { port },
                        "must join existing IPv6 LinkHub as controller peer instead of shadow-binding IPv4"
                    );
                    break;
                }
            }

            drop(handle);
            v6_server.abort();
        })
        .await
        .expect("hybrid hub IPv6 peer discovery timed out");
    }

    #[tokio::test]
    async fn standalone_hub_leaves_preferred_port_free_and_auto_joins_late_vp_daemon() {
        tokio::time::timeout(Duration::from_secs(10), async {
            let reserve_pref = TcpListener::bind("127.0.0.1:0").await.expect("bind pref");
            let preferred_port = reserve_pref.local_addr().unwrap().port();
            let reserve_standalone = TcpListener::bind("127.0.0.1:0")
                .await
                .expect("bind standalone");
            let standalone_port = reserve_standalone.local_addr().unwrap().port();
            drop(reserve_pref);
            drop(reserve_standalone);

            let mut handle = spawn_hybrid_hub_with_options(
                preferred_port,
                standalone_port,
                Duration::from_millis(60),
            );

            // 1. When `vp daemon` is absent on `preferred_port`, `creo-inspector` hosts its
            //    standalone EmbeddedHub on `standalone_port` (`:32010`) and NEVER binds `preferred_port`.
            loop {
                handle.state_rx.changed().await.expect("standalone state");
                let snap = handle.state_rx.borrow().clone();
                if snap.mode != HubConnectionMode::Connecting {
                    assert_eq!(
                        snap.mode,
                        HubConnectionMode::StandaloneServer {
                            port: standalone_port
                        }
                    );
                    break;
                }
            }

            // Prove `preferred_port` (`:32000` equivalent) remains completely unbound and available!
            let probe_bind = TcpListener::bind(("127.0.0.1", preferred_port))
                .await
                .expect("preferred_port must remain free for vp daemon");
            drop(probe_bind);

            // 2. Simulate `vp daemon` starting later on `preferred_port`.
            let (_vp_addr, vp_server) = spawn_standalone_server_on(SocketAddr::from((
                Ipv4Addr::LOCALHOST,
                preferred_port,
            )))
            .await
            .expect("late vp daemon bind");

            // 3. `creo-inspector` must tear down standalone `:32010` and auto-join `VpControllerPeer`.
            loop {
                handle.state_rx.changed().await.expect("peer join state");
                let snap = handle.state_rx.borrow().clone();
                if snap.mode
                    == (HubConnectionMode::VpControllerPeer {
                        port: preferred_port,
                    })
                {
                    break;
                }
            }

            drop(handle);
            vp_server.abort();
        })
        .await
        .expect("late vp daemon auto-join timed out");
    }
}
