use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use super::protocol::{
    build_allocate_request, build_channel_bind_request, build_create_permission_request,
    build_refresh_request, decode_channel_data, encode_channel_data, generate_transaction_id,
    StunMessage, TurnAuthContext, ATTR_DATA, ATTR_NONCE, ATTR_REALM, MSG_ALLOCATE_ERROR,
    MSG_ALLOCATE_RESPONSE, MSG_CHANNEL_BIND_ERROR, MSG_CHANNEL_BIND_RESPONSE,
    MSG_CREATE_PERMISSION_ERROR, MSG_CREATE_PERMISSION_RESPONSE, MSG_DATA_INDICATION,
    MSG_REFRESH_ERROR, MSG_REFRESH_RESPONSE,
};
use crate::NetplayError;

const ALLOCATE_MAX_ATTEMPTS: usize = 3;
const ALLOCATE_ATTEMPT_TIMEOUT: Duration = Duration::from_millis(1200);
const RENEW_INTERVAL: Duration = Duration::from_secs(240);
const RECV_BUF_SIZE: usize = 2048;

static TID_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct TurnConfig {
    pub server_host: String,
    pub server_port: u16,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone)]
struct BoundPeer {
    addr: SocketAddr,
    channel: u16,
    permission_ok: bool,
    channel_ok: bool,
}

#[derive(Debug, Clone, Copy)]
enum PendingOp {
    Refresh,
    CreatePermission(SocketAddr),
    ChannelBind(u16, SocketAddr),
}

pub struct TurnClient {
    socket: UdpSocket,
    server_addr: SocketAddr,
    username: String,
    password: String,
    realm: String,
    nonce: String,
    relayed_addr: SocketAddr,
    lifetime_secs: u32,
    last_renew: Instant,
    peers_by_addr: HashMap<SocketAddr, BoundPeer>,
    addr_by_channel: HashMap<u16, SocketAddr>,
    next_channel: u16,
    pending_txs: HashMap<[u8; 12], PendingOp>,
    recv_buf: [u8; RECV_BUF_SIZE],
    needs_reallocate: bool,
}

fn next_tid() -> [u8; 12] {
    let seq = TID_SEQ.fetch_add(1, Ordering::Relaxed);
    generate_transaction_id(seq)
}

/// Resuelve `host:port` priorizando IPv4 con fallback a IPv6.
pub fn resolve_turn_server_ipv4_first(host: &str, port: u16) -> Result<SocketAddr, NetplayError> {
    let addrs: Vec<SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|e| {
            NetplayError::Transport(format!("No se pudo resolver TURN {host}:{port}: {e}"))
        })?
        .collect();

    addrs
        .iter()
        .copied()
        .find(|a| a.is_ipv4())
        .or_else(|| addrs.into_iter().next())
        .ok_or_else(|| NetplayError::Transport(format!("Sin direcciones para TURN {host}:{port}")))
}

impl TurnClient {
    /// Crea un socket UDP dedicado y ejecuta `Allocate` contra el servidor TURN (hasta 3 intentos).
    pub fn allocate(cfg: &TurnConfig) -> Result<Self, NetplayError> {
        let server_addr = resolve_turn_server_ipv4_first(&cfg.server_host, cfg.server_port)?;
        let bind_addr = if server_addr.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        };
        let socket = UdpSocket::bind(bind_addr)
            .map_err(|e| NetplayError::Transport(format!("No se pudo abrir socket TURN: {e}")))?;
        socket
            .set_read_timeout(Some(ALLOCATE_ATTEMPT_TIMEOUT))
            .map_err(|e| NetplayError::Transport(format!("Error set_read_timeout TURN: {e}")))?;

        let mut realm = String::new();
        let mut nonce = String::new();
        let mut buf = [0u8; RECV_BUF_SIZE];

        for _attempt in 0..ALLOCATE_MAX_ATTEMPTS {
            let tid1 = next_tid();
            let req1 = if realm.is_empty() || nonce.is_empty() {
                build_allocate_request(tid1, None)
            } else {
                let auth = TurnAuthContext {
                    username: &cfg.username,
                    realm: &realm,
                    nonce: &nonce,
                    password: &cfg.password,
                };
                build_allocate_request(tid1, Some(&auth))
            };

            if socket.send_to(&req1, server_addr).is_err() {
                continue;
            }

            let Ok((n, _)) = socket.recv_from(&mut buf) else {
                continue;
            };
            let Some(msg1) = StunMessage::decode(&buf[..n]) else {
                continue;
            };
            if msg1.transaction_id != tid1 {
                continue;
            }

            if msg1.msg_type == MSG_ALLOCATE_RESPONSE {
                if let Some(relayed) = msg1.xor_relayed_addr() {
                    let lifetime = msg1.lifetime_secs().unwrap_or(600);
                    let _ = socket.set_nonblocking(true);
                    return Ok(Self::from_allocated(
                        socket,
                        server_addr,
                        cfg,
                        realm,
                        nonce,
                        relayed,
                        lifetime,
                    ));
                }
            }

            if msg1.msg_type == MSG_ALLOCATE_ERROR {
                if let Some(err) = msg1.error_code() {
                    if err.code == 401 || err.code == 438 {
                        if let Some(r) = msg1.attr_str(ATTR_REALM) {
                            realm = r;
                        }
                        if let Some(nc) = msg1.attr_str(ATTR_NONCE) {
                            nonce = nc;
                        }
                        if realm.is_empty() || nonce.is_empty() {
                            continue;
                        }
                        // Reintento autenticado inmediato dentro del mismo intento
                        let tid2 = next_tid();
                        let auth = TurnAuthContext {
                            username: &cfg.username,
                            realm: &realm,
                            nonce: &nonce,
                            password: &cfg.password,
                        };
                        let req2 = build_allocate_request(tid2, Some(&auth));
                        if socket.send_to(&req2, server_addr).is_err() {
                            continue;
                        }
                        if let Ok((n2, _)) = socket.recv_from(&mut buf) {
                            if let Some(msg2) = StunMessage::decode(&buf[..n2]) {
                                if msg2.transaction_id == tid2
                                    && msg2.msg_type == MSG_ALLOCATE_RESPONSE
                                {
                                    if let Some(relayed) = msg2.xor_relayed_addr() {
                                        let lifetime = msg2.lifetime_secs().unwrap_or(600);
                                        let _ = socket.set_nonblocking(true);
                                        return Ok(Self::from_allocated(
                                            socket,
                                            server_addr,
                                            cfg,
                                            realm,
                                            nonce,
                                            relayed,
                                            lifetime,
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Err(NetplayError::Transport(
            "Cloudflare TURN Allocate agotó los 3 reintentos".into(),
        ))
    }

    fn from_allocated(
        socket: UdpSocket,
        server_addr: SocketAddr,
        cfg: &TurnConfig,
        realm: String,
        nonce: String,
        relayed_addr: SocketAddr,
        lifetime_secs: u32,
    ) -> Self {
        Self {
            socket,
            server_addr,
            username: cfg.username.clone(),
            password: cfg.password.clone(),
            realm,
            nonce,
            relayed_addr,
            lifetime_secs,
            last_renew: Instant::now(),
            peers_by_addr: HashMap::new(),
            addr_by_channel: HashMap::new(),
            next_channel: 0x4000,
            pending_txs: HashMap::new(),
            recv_buf: [0u8; RECV_BUF_SIZE],
            needs_reallocate: false,
        }
    }

    pub fn relayed_addr(&self) -> SocketAddr {
        self.relayed_addr
    }

    pub fn config(&self) -> TurnConfig {
        TurnConfig {
            server_host: self.server_addr.ip().to_string(),
            server_port: self.server_addr.port(),
            username: self.username.clone(),
            password: self.password.clone(),
        }
    }

    pub fn needs_reallocate(&self) -> bool {
        self.needs_reallocate
    }

    /// Registra un par autorizado y envía `CreatePermission` + `ChannelBind` en background (no-bloqueante).
    pub fn bind_peer(&mut self, peer_addr: SocketAddr) -> u16 {
        if let Some(existing) = self.peers_by_addr.get(&peer_addr) {
            return existing.channel;
        }
        let ch = self.next_channel;
        if self.next_channel < 0x7FFF {
            self.next_channel += 1;
        }
        self.peers_by_addr.insert(
            peer_addr,
            BoundPeer {
                addr: peer_addr,
                channel: ch,
                permission_ok: false,
                channel_ok: false,
            },
        );
        self.addr_by_channel.insert(ch, peer_addr);
        self.send_permission_and_bind(peer_addr, ch);
        ch
    }

    fn auth_ctx(&self) -> TurnAuthContext<'_> {
        TurnAuthContext {
            username: &self.username,
            realm: &self.realm,
            nonce: &self.nonce,
            password: &self.password,
        }
    }

    fn send_permission_and_bind(&mut self, peer_addr: SocketAddr, ch: u16) {
        let tid_perm = next_tid();
        let pkt_perm = {
            let auth = self.auth_ctx();
            build_create_permission_request(tid_perm, peer_addr, &auth)
        };
        if let Err(e) = self.socket.send_to(&pkt_perm, self.server_addr) {
            if e.kind() != ErrorKind::WouldBlock {
                self.needs_reallocate = true;
            }
        } else {
            self.pending_txs
                .insert(tid_perm, PendingOp::CreatePermission(peer_addr));
        }

        let tid_bind = next_tid();
        let pkt_bind = {
            let auth = self.auth_ctx();
            build_channel_bind_request(tid_bind, ch, peer_addr, &auth)
        };
        if let Err(e) = self.socket.send_to(&pkt_bind, self.server_addr) {
            if e.kind() != ErrorKind::WouldBlock {
                self.needs_reallocate = true;
            }
        } else {
            self.pending_txs
                .insert(tid_bind, PendingOp::ChannelBind(ch, peer_addr));
        }
    }

    /// Mantiene viva la asignación (`Refresh` + `Permission` + `ChannelBind`) cada ~240s sin bloquear.
    pub fn tick_maintenance(&mut self) {
        let renew_every =
            Duration::from_secs((self.lifetime_secs / 2).max(60) as u64).min(RENEW_INTERVAL);
        if self.last_renew.elapsed() < renew_every {
            return;
        }
        self.last_renew = Instant::now();

        let tid = next_tid();
        let pkt = {
            let auth = self.auth_ctx();
            build_refresh_request(tid, 600, &auth)
        };
        if let Err(e) = self.socket.send_to(&pkt, self.server_addr) {
            if e.kind() != ErrorKind::WouldBlock {
                self.needs_reallocate = true;
            }
        } else {
            self.pending_txs.insert(tid, PendingOp::Refresh);
        }

        let peers: Vec<(SocketAddr, u16)> = self
            .peers_by_addr
            .values()
            .map(|p| (p.addr, p.channel))
            .collect();
        for (addr, ch) in peers {
            self.send_permission_and_bind(addr, ch);
        }
    }

    /// Envía un payload al par autorizado usando `ChannelData`.
    pub fn send_to_peer(&mut self, peer_addr: SocketAddr, payload: &[u8]) -> bool {
        let ch = self.bind_peer(peer_addr);
        let frame = encode_channel_data(ch, payload);
        match self.socket.send_to(&frame, self.server_addr) {
            Ok(_) => true,
            Err(e) if e.kind() == ErrorKind::WouldBlock => false,
            Err(_) => {
                self.needs_reallocate = true;
                false
            }
        }
    }

    /// Lee paquetes no-bloqueantes (`ChannelData`, `Data Indication` y respuestas de control STUN/TURN).
    pub fn poll_recv(&mut self) -> Vec<(SocketAddr, Vec<u8>)> {
        let mut out = Vec::new();
        loop {
            let (n, _) = match self.socket.recv_from(&mut self.recv_buf) {
                Ok(res) => res,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => {
                    self.needs_reallocate = true;
                    break;
                }
            };
            let pkt = self.recv_buf[..n].to_vec();

            if let Some((hdr, data)) = decode_channel_data(&pkt) {
                if let Some(&peer_addr) = self.addr_by_channel.get(&hdr.channel_number) {
                    out.push((peer_addr, data.to_vec()));
                }
                continue;
            }

            if let Some(msg) = StunMessage::decode(&pkt) {
                if msg.msg_type == MSG_DATA_INDICATION {
                    if let (Some(peer), Some(data)) = (msg.xor_peer_addr(), msg.attr(ATTR_DATA)) {
                        if self.peers_by_addr.contains_key(&peer) {
                            out.push((peer, data.to_vec()));
                        }
                    }
                    continue;
                }
                self.handle_control_message(&msg);
            }
        }
        out
    }

    fn handle_control_message(&mut self, msg: &StunMessage) {
        let Some(op) = self.pending_txs.remove(&msg.transaction_id) else {
            return;
        };
        match msg.msg_type {
            MSG_REFRESH_RESPONSE => {
                if let Some(lt) = msg.lifetime_secs() {
                    self.lifetime_secs = lt.max(60);
                }
            }
            MSG_CREATE_PERMISSION_RESPONSE => {
                if let PendingOp::CreatePermission(addr) = op {
                    if let Some(p) = self.peers_by_addr.get_mut(&addr) {
                        p.permission_ok = true;
                    }
                }
            }
            MSG_CHANNEL_BIND_RESPONSE => {
                if let PendingOp::ChannelBind(_, addr) = op {
                    if let Some(p) = self.peers_by_addr.get_mut(&addr) {
                        p.channel_ok = true;
                    }
                }
            }
            MSG_REFRESH_ERROR | MSG_CREATE_PERMISSION_ERROR | MSG_CHANNEL_BIND_ERROR => {
                if let Some(err) = msg.error_code() {
                    if err.code == 438 {
                        // 438 Stale Nonce: actualizar nonce y reintentar sin cortar ChannelData
                        if let Some(nc) = msg.attr_str(ATTR_NONCE) {
                            self.nonce = nc;
                        }
                        if let Some(r) = msg.attr_str(ATTR_REALM) {
                            self.realm = r;
                        }
                        match op {
                            PendingOp::Refresh => {
                                let tid = next_tid();
                                let pkt = {
                                    let auth = self.auth_ctx();
                                    build_refresh_request(tid, 600, &auth)
                                };
                                if self.socket.send_to(&pkt, self.server_addr).is_ok() {
                                    self.pending_txs.insert(tid, PendingOp::Refresh);
                                }
                            }
                            PendingOp::CreatePermission(addr) => {
                                let tid = next_tid();
                                let pkt = {
                                    let auth = self.auth_ctx();
                                    build_create_permission_request(tid, addr, &auth)
                                };
                                if self.socket.send_to(&pkt, self.server_addr).is_ok() {
                                    self.pending_txs
                                        .insert(tid, PendingOp::CreatePermission(addr));
                                }
                            }
                            PendingOp::ChannelBind(ch, addr) => {
                                let tid = next_tid();
                                let pkt = {
                                    let auth = self.auth_ctx();
                                    build_channel_bind_request(tid, ch, addr, &auth)
                                };
                                if self.socket.send_to(&pkt, self.server_addr).is_ok() {
                                    self.pending_txs
                                        .insert(tid, PendingOp::ChannelBind(ch, addr));
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// Libera la asignación en el servidor TURN (`Refresh(lifetime = 0)`) de forma best-effort.
    pub fn deallocate(&self) {
        if self.realm.is_empty() || self.nonce.is_empty() {
            return;
        }
        let tid = next_tid();
        let auth = self.auth_ctx();
        let pkt = build_refresh_request(tid, 0, &auth);
        let _ = self.socket.send_to(&pkt, self.server_addr);
    }
}
