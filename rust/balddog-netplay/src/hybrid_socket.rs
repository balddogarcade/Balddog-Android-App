use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ggrs::{Message, NonBlockingSocket};

use crate::turn::TurnClient;
use crate::NetplayError;

pub const INITIAL_FALLBACK_TIMEOUT: Duration = Duration::from_millis(2800);
pub const MIDGAME_FAILOVER_TIMEOUT: Duration = Duration::from_millis(3500);
const RECV_BUF_SIZE: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeerRoute {
    Direct,
    TurnRelay,
}

#[derive(Debug, Clone)]
pub struct HybridPeerTarget {
    pub logical_addr: SocketAddr,
    pub relay_addr: Option<SocketAddr>,
}

struct PeerRouteState {
    relay_addr: Option<SocketAddr>,
    route: PeerRoute,
    ever_received_direct: bool,
    last_direct_rx: Instant,
    created_at: Instant,
}

impl PeerRouteState {
    fn new(target: &HybridPeerTarget, now: Instant) -> Self {
        Self {
            relay_addr: target.relay_addr,
            route: PeerRoute::Direct,
            ever_received_direct: false,
            last_direct_rx: now,
            created_at: now,
        }
    }

    fn evaluate_failover_with(
        &mut self,
        now: Instant,
        has_turn: bool,
        initial_fallback: Duration,
        midgame_failover: Duration,
    ) -> bool {
        if !has_turn || self.relay_addr.is_none() || self.route == PeerRoute::TurnRelay {
            return false;
        }
        let elapsed = if self.ever_received_direct {
            now.duration_since(self.last_direct_rx)
        } else {
            now.duration_since(self.created_at)
        };
        let threshold = if self.ever_received_direct {
            midgame_failover
        } else {
            initial_fallback
        };
        if elapsed >= threshold {
            self.route = PeerRoute::TurnRelay;
            return true;
        }
        false
    }

    #[cfg(test)]
    fn evaluate_failover(&mut self, now: Instant, has_turn: bool) -> bool {
        self.evaluate_failover_with(
            now,
            has_turn,
            INITIAL_FALLBACK_TIMEOUT,
            MIDGAME_FAILOVER_TIMEOUT,
        )
    }
}

/// Socket híbrido no-bloqueante para GGRS:
/// - Prioriza UDP directo (0 ms extra en Wi-Fi / LAN).
/// - Traduce transparentemente entre `logical_addr` (visto por GGRS) y `TurnClient::ChannelData`.
/// - Conmuta por par (`per-peer`) a los 2.8s iniciales, >3.5s de corte mid-game o auto-promoción simétrica.
pub struct HybridNetplaySocket {
    direct_socket: UdpSocket,
    turn_client: Option<TurnClient>,
    peers: HashMap<SocketAddr, PeerRouteState>,
    logical_by_relay: HashMap<SocketAddr, SocketAddr>,
    using_turn_flag: Arc<AtomicBool>,
    recv_buf: [u8; RECV_BUF_SIZE],
    initial_fallback: Duration,
    midgame_failover: Duration,
}

impl HybridNetplaySocket {
    pub fn bind(
        local_port: u16,
        targets: &[HybridPeerTarget],
        mut turn_client: Option<TurnClient>,
        using_turn_flag: Arc<AtomicBool>,
    ) -> Result<Self, NetplayError> {
        let direct_socket = UdpSocket::bind(("0.0.0.0", local_port)).map_err(|e| {
            NetplayError::Transport(format!("No se pudo abrir UDP {local_port}: {e}"))
        })?;
        direct_socket.set_nonblocking(true).map_err(|e| {
            NetplayError::Transport(format!("No se pudo configurar UDP no-bloqueante: {e}"))
        })?;

        let now = Instant::now();
        let mut peers = HashMap::with_capacity(targets.len());
        let mut logical_by_relay = HashMap::with_capacity(targets.len());

        for t in targets {
            peers.insert(t.logical_addr, PeerRouteState::new(t, now));
            if let Some(relay) = t.relay_addr {
                logical_by_relay.insert(relay, t.logical_addr);
                if let Some(ref mut tc) = turn_client {
                    // Pre-binding en t=0 para failover instantáneo
                    tc.bind_peer(relay);
                }
            }
        }

        using_turn_flag.store(false, Ordering::Release);

        Ok(Self {
            direct_socket,
            turn_client,
            peers,
            logical_by_relay,
            using_turn_flag,
            recv_buf: [0u8; RECV_BUF_SIZE],
            initial_fallback: INITIAL_FALLBACK_TIMEOUT,
            midgame_failover: MIDGAME_FAILOVER_TIMEOUT,
        })
    }

    pub fn using_turn_relay(&self) -> bool {
        self.using_turn_flag.load(Ordering::Acquire)
    }

    pub fn peer_route(&self, logical_addr: &SocketAddr) -> Option<PeerRoute> {
        self.peers.get(logical_addr).map(|p| p.route)
    }

    fn refresh_using_turn_flag(&self) {
        let any_turn = self.peers.values().any(|p| p.route == PeerRoute::TurnRelay);
        self.using_turn_flag.store(any_turn, Ordering::Release);
    }

    fn evaluate_all_failovers(&mut self, now: Instant) {
        let has_turn = self.turn_client.is_some();
        if !has_turn {
            return;
        }
        let mut changed = false;
        for peer in self.peers.values_mut() {
            if peer.evaluate_failover_with(
                now,
                has_turn,
                self.initial_fallback,
                self.midgame_failover,
            ) {
                changed = true;
            }
        }
        if changed {
            self.refresh_using_turn_flag();
        }
    }

    pub fn deallocate_turn(&self) {
        if let Some(ref tc) = self.turn_client {
            tc.deallocate();
        }
    }
}

impl NonBlockingSocket<SocketAddr> for HybridNetplaySocket {
    fn send_to(&mut self, msg: &Message, addr: &SocketAddr) {
        let Ok(bytes) = bincode::serialize(msg) else {
            return;
        };
        let now = Instant::now();
        self.evaluate_all_failovers(now);

        if let Some(peer) = self.peers.get(addr) {
            if peer.route == PeerRoute::TurnRelay {
                if let (Some(ref mut tc), Some(relay)) = (&mut self.turn_client, peer.relay_addr) {
                    if tc.send_to_peer(relay, &bytes) {
                        return;
                    }
                }
            }
        }
        let _ = self.direct_socket.send_to(&bytes, addr);
    }

    fn receive_all_messages(&mut self) -> Vec<(SocketAddr, Message)> {
        let now = Instant::now();
        let mut out = Vec::new();

        // 1. Drenar socket UDP directo
        loop {
            match self.direct_socket.recv_from(&mut self.recv_buf) {
                Ok((n, src)) => {
                    if let Ok(msg) = bincode::deserialize::<Message>(&self.recv_buf[..n]) {
                        if let Some(peer) = self.peers.get_mut(&src) {
                            peer.ever_received_direct = true;
                            peer.last_direct_rx = now;
                        }
                        out.push((src, msg));
                    }
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        // 2. Drenar TurnClient (recepción dual + auto-promoción simétrica + mantenimiento 240s)
        let mut promoted = false;
        if let Some(ref mut tc) = self.turn_client {
            tc.tick_maintenance();
            if tc.needs_reallocate() {
                let cfg = tc.config();
                if let Ok(mut fresh) = TurnClient::allocate(&cfg) {
                    for p in self.peers.values() {
                        if let Some(relay) = p.relay_addr {
                            fresh.bind_peer(relay);
                        }
                    }
                    *tc = fresh;
                }
            }
            for (from_relay, data) in tc.poll_recv() {
                let Some(&logical_addr) = self.logical_by_relay.get(&from_relay) else {
                    continue;
                };
                if let Ok(msg) = bincode::deserialize::<Message>(&data) {
                    if let Some(peer) = self.peers.get_mut(&logical_addr) {
                        // Auto-promoción simétrica si aún no recibimos directo
                        if peer.route == PeerRoute::Direct && !peer.ever_received_direct {
                            peer.route = PeerRoute::TurnRelay;
                            promoted = true;
                        }
                    }
                    out.push((logical_addr, msg));
                }
            }
        }
        if promoted {
            self.refresh_using_turn_flag();
        }

        self.evaluate_all_failovers(now);
        out
    }
}

impl Drop for HybridNetplaySocket {
    fn drop(&mut self) {
        self.deallocate_turn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_peer_state(
        _logical: &str,
        relay: Option<&str>,
        created_ago: Duration,
    ) -> PeerRouteState {
        let now = Instant::now();
        PeerRouteState {
            relay_addr: relay.map(|s| s.parse().unwrap()),
            route: PeerRoute::Direct,
            ever_received_direct: false,
            last_direct_rx: now - created_ago,
            created_at: now - created_ago,
        }
    }

    #[test]
    fn wifi_direct_never_switches_to_turn_when_packets_arrive() {
        let now = Instant::now();
        let mut peer = make_peer_state(
            "192.168.0.4:7000",
            Some("104.30.136.31:37218"),
            Duration::from_secs(10),
        );
        peer.ever_received_direct = true;
        peer.last_direct_rx = now - Duration::from_millis(50);

        assert!(!peer.evaluate_failover(now, true));
        assert_eq!(peer.route, PeerRoute::Direct);
    }

    #[test]
    fn cgnat_switches_to_turn_after_initial_2800ms_silence() {
        let now = Instant::now();
        let mut peer_early = make_peer_state(
            "200.1.2.3:7000",
            Some("104.30.136.31:37218"),
            Duration::from_millis(2000),
        );
        assert!(!peer_early.evaluate_failover(now, true));
        assert_eq!(peer_early.route, PeerRoute::Direct);

        let mut peer_expired = make_peer_state(
            "200.1.2.3:7000",
            Some("104.30.136.31:37218"),
            Duration::from_millis(2850),
        );
        assert!(peer_expired.evaluate_failover(now, true));
        assert_eq!(peer_expired.route, PeerRoute::TurnRelay);
    }

    #[test]
    fn midgame_failover_switches_after_3500ms_drop() {
        let now = Instant::now();
        let mut peer = make_peer_state(
            "200.1.2.3:7000",
            Some("104.30.136.31:37218"),
            Duration::from_secs(30),
        );
        peer.ever_received_direct = true;
        peer.last_direct_rx = now - Duration::from_millis(3000);
        assert!(!peer.evaluate_failover(now, true));
        assert_eq!(peer.route, PeerRoute::Direct);

        peer.last_direct_rx = now - Duration::from_millis(3600);
        assert!(peer.evaluate_failover(now, true));
        assert_eq!(peer.route, PeerRoute::TurnRelay);
    }

    #[test]
    fn mixed_3p_room_keeps_wifi_direct_and_switches_cgnat_peer_only() {
        let now = Instant::now();
        let mut peer_wifi = make_peer_state(
            "192.168.0.5:7000",
            Some("104.30.136.30:40000"),
            Duration::from_secs(5),
        );
        peer_wifi.ever_received_direct = true;
        peer_wifi.last_direct_rx = now - Duration::from_millis(16);

        let mut peer_mobile = make_peer_state(
            "190.55.12.9:7000",
            Some("104.30.136.31:40001"),
            Duration::from_secs(5),
        );

        assert!(!peer_wifi.evaluate_failover(now, true));
        assert!(peer_mobile.evaluate_failover(now, true));
        assert_eq!(peer_wifi.route, PeerRoute::Direct);
        assert_eq!(peer_mobile.route, PeerRoute::TurnRelay);
    }

    #[test]
    fn hybrid_socket_exchanges_direct_ggrs_packets_without_turn() {
        let flag_a = Arc::new(AtomicBool::new(false));
        let flag_b = Arc::new(AtomicBool::new(false));

        let mut sock_a = HybridNetplaySocket::bind(
            0,
            &[HybridPeerTarget {
                logical_addr: "127.0.0.1:49812".parse().unwrap(),
                relay_addr: None,
            }],
            None,
            flag_a,
        )
        .unwrap();
        let port_a = sock_a.direct_socket.local_addr().unwrap().port();
        drop(sock_a);

        // Bind both sockets on ephemeral ports and exchange via raw direct_socket
        let raw_a = UdpSocket::bind("127.0.0.1:0").unwrap();
        let raw_b = UdpSocket::bind("127.0.0.1:0").unwrap();
        let addr_a = raw_a.local_addr().unwrap();
        let addr_b = raw_b.local_addr().unwrap();
        drop(raw_a);
        drop(raw_b);
        let _ = port_a;

        sock_a = HybridNetplaySocket::bind(
            addr_a.port(),
            &[HybridPeerTarget {
                logical_addr: addr_b,
                relay_addr: None,
            }],
            None,
            flag_b,
        )
        .unwrap();
        let mut sock_b = HybridNetplaySocket::bind(
            addr_b.port(),
            &[HybridPeerTarget {
                logical_addr: addr_a,
                relay_addr: None,
            }],
            None,
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap();

        let _ = sock_a.receive_all_messages();
        let _ = sock_b.receive_all_messages();
        assert!(!sock_a.using_turn_relay());
        assert_eq!(sock_a.peer_route(&addr_b), Some(PeerRoute::Direct));
    }
}
