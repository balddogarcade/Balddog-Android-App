use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use hmac::{Hmac, KeyInit, Mac};
use md5::{Digest as Md5Digest, Md5};
use sha1::Sha1;

type HmacSha1 = Hmac<Sha1>;

pub const STUN_MAGIC_COOKIE: u32 = 0x2112_A442;
pub const STUN_MAGIC_COOKIE_BYTES: [u8; 4] = [0x21, 0x12, 0xA4, 0x42];

// STUN / TURN Message Types (RFC 5389 / RFC 5766)
pub const MSG_ALLOCATE_REQUEST: u16 = 0x0003;
pub const MSG_ALLOCATE_RESPONSE: u16 = 0x0103;
pub const MSG_ALLOCATE_ERROR: u16 = 0x0113;

pub const MSG_REFRESH_REQUEST: u16 = 0x0004;
pub const MSG_REFRESH_RESPONSE: u16 = 0x0104;
pub const MSG_REFRESH_ERROR: u16 = 0x0114;

pub const MSG_DATA_INDICATION: u16 = 0x0017;

pub const MSG_CREATE_PERMISSION_REQUEST: u16 = 0x0008;
pub const MSG_CREATE_PERMISSION_RESPONSE: u16 = 0x0108;
pub const MSG_CREATE_PERMISSION_ERROR: u16 = 0x0118;

pub const MSG_CHANNEL_BIND_REQUEST: u16 = 0x0009;
pub const MSG_CHANNEL_BIND_RESPONSE: u16 = 0x0109;
pub const MSG_CHANNEL_BIND_ERROR: u16 = 0x0119;

// STUN / TURN Attribute Types
pub const ATTR_USERNAME: u16 = 0x0006;
pub const ATTR_MESSAGE_INTEGRITY: u16 = 0x0008;
pub const ATTR_ERROR_CODE: u16 = 0x0009;
pub const ATTR_CHANNEL_NUMBER: u16 = 0x000C;
pub const ATTR_LIFETIME: u16 = 0x000D;
pub const ATTR_XOR_PEER_ADDRESS: u16 = 0x0012;
pub const ATTR_DATA: u16 = 0x0013;
pub const ATTR_REALM: u16 = 0x0014;
pub const ATTR_NONCE: u16 = 0x0015;
pub const ATTR_XOR_RELAYED_ADDRESS: u16 = 0x0016;
pub const ATTR_REQUESTED_TRANSPORT: u16 = 0x0019;
pub const ATTR_XOR_MAPPED_ADDRESS: u16 = 0x0020;

pub const TRANSPORT_UDP: u8 = 17;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnErrorCode {
    pub code: u16,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StunAttribute {
    pub attr_type: u16,
    pub value: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StunMessage {
    pub msg_type: u16,
    pub transaction_id: [u8; 12],
    pub attributes: Vec<StunAttribute>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelDataHeader {
    pub channel_number: u16,
    pub length: u16,
}

#[derive(Debug, Clone)]
pub struct TurnAuthContext<'a> {
    pub username: &'a str,
    pub realm: &'a str,
    pub nonce: &'a str,
    pub password: &'a str,
}

/// Calcula la clave Long-Term Credential de RFC 5389: MD5(username ":" realm ":" password).
pub fn compute_long_term_key(username: &str, realm: &str, password: &str) -> [u8; 16] {
    let mut hasher = Md5::new();
    hasher.update(username.as_bytes());
    hasher.update(b":");
    hasher.update(realm.as_bytes());
    hasher.update(b":");
    hasher.update(password.as_bytes());
    hasher.finalize().into()
}

pub fn generate_transaction_id(seq: u64) -> [u8; 12] {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5A5A_1234_9876_CAFE);
    let mut tid = [0u8; 12];
    tid[..8].copy_from_slice(&nanos.to_be_bytes());
    tid[8..12].copy_from_slice(&(seq as u32).to_be_bytes());
    tid
}

fn pad4(len: usize) -> usize {
    (len + 3) & !3
}

pub fn encode_xor_addr(addr: SocketAddr, transaction_id: &[u8; 12]) -> Vec<u8> {
    let port_xored = addr.port() ^ ((STUN_MAGIC_COOKIE >> 16) as u16);
    match addr.ip() {
        IpAddr::V4(v4) => {
            let mut out = Vec::with_capacity(8);
            out.push(0x00);
            out.push(0x01); // IPv4
            out.extend_from_slice(&port_xored.to_be_bytes());
            let ip_u32 = u32::from(v4) ^ STUN_MAGIC_COOKIE;
            out.extend_from_slice(&ip_u32.to_be_bytes());
            out
        }
        IpAddr::V6(v6) => {
            let mut out = Vec::with_capacity(20);
            out.push(0x00);
            out.push(0x02); // IPv6
            out.extend_from_slice(&port_xored.to_be_bytes());
            let mut octets = v6.octets();
            for i in 0..4 {
                octets[i] ^= STUN_MAGIC_COOKIE_BYTES[i];
            }
            for i in 0..12 {
                octets[4 + i] ^= transaction_id[i];
            }
            out.extend_from_slice(&octets);
            out
        }
    }
}

pub fn decode_xor_addr(val: &[u8], transaction_id: &[u8; 12]) -> Option<SocketAddr> {
    if val.len() < 4 {
        return None;
    }
    let family = val[1];
    let xport = u16::from_be_bytes([val[2], val[3]]);
    let port = xport ^ ((STUN_MAGIC_COOKIE >> 16) as u16);
    match family {
        0x01 if val.len() >= 8 => {
            let xip = u32::from_be_bytes([val[4], val[5], val[6], val[7]]);
            let ip = Ipv4Addr::from(xip ^ STUN_MAGIC_COOKIE);
            Some(SocketAddr::new(IpAddr::V4(ip), port))
        }
        0x02 if val.len() >= 20 => {
            let mut octets = [0u8; 16];
            octets.copy_from_slice(&val[4..20]);
            for i in 0..4 {
                octets[i] ^= STUN_MAGIC_COOKIE_BYTES[i];
            }
            for i in 0..12 {
                octets[4 + i] ^= transaction_id[i];
            }
            Some(SocketAddr::new(IpAddr::V6(Ipv6Addr::from(octets)), port))
        }
        _ => None,
    }
}

impl StunMessage {
    pub fn new(msg_type: u16, transaction_id: [u8; 12]) -> Self {
        Self {
            msg_type,
            transaction_id,
            attributes: Vec::new(),
        }
    }

    pub fn push_attr(&mut self, attr_type: u16, value: Vec<u8>) {
        self.attributes.push(StunAttribute { attr_type, value });
    }

    pub fn encode(&self, auth: Option<&TurnAuthContext<'_>>) -> Vec<u8> {
        let mut attrs_bytes = Vec::new();
        for attr in &self.attributes {
            write_attr(&mut attrs_bytes, attr.attr_type, &attr.value);
        }

        if let Some(ctx) = auth {
            write_attr(&mut attrs_bytes, ATTR_USERNAME, ctx.username.as_bytes());
            write_attr(&mut attrs_bytes, ATTR_REALM, ctx.realm.as_bytes());
            write_attr(&mut attrs_bytes, ATTR_NONCE, ctx.nonce.as_bytes());

            // RFC 5389: la longitud en el header durante el cálculo HMAC debe incluir el atributo MESSAGE-INTEGRITY (24 bytes).
            let len_with_mi = (attrs_bytes.len() + 24) as u16;
            let mut buf = Vec::with_capacity(20 + attrs_bytes.len() + 24);
            buf.extend_from_slice(&self.msg_type.to_be_bytes());
            buf.extend_from_slice(&len_with_mi.to_be_bytes());
            buf.extend_from_slice(&STUN_MAGIC_COOKIE_BYTES);
            buf.extend_from_slice(&self.transaction_id);
            buf.extend_from_slice(&attrs_bytes);

            let key = compute_long_term_key(ctx.username, ctx.realm, ctx.password);
            let mut mac = HmacSha1::new_from_slice(&key).expect("HMAC accepts any key size");
            mac.update(&buf);
            let digest: [u8; 20] = mac.finalize().into_bytes().into();

            write_attr(&mut buf, ATTR_MESSAGE_INTEGRITY, &digest);
            buf
        } else {
            let mut buf = Vec::with_capacity(20 + attrs_bytes.len());
            buf.extend_from_slice(&self.msg_type.to_be_bytes());
            buf.extend_from_slice(&(attrs_bytes.len() as u16).to_be_bytes());
            buf.extend_from_slice(&STUN_MAGIC_COOKIE_BYTES);
            buf.extend_from_slice(&self.transaction_id);
            buf.extend_from_slice(&attrs_bytes);
            buf
        }
    }

    pub fn decode(pkt: &[u8]) -> Option<Self> {
        if pkt.len() < 20 {
            return None;
        }
        // Los mensajes STUN siempre tienen los 2 bits más significativos en 00.
        if (pkt[0] & 0xC0) != 0 {
            return None;
        }
        if pkt[4..8] != STUN_MAGIC_COOKIE_BYTES {
            return None;
        }
        let msg_type = u16::from_be_bytes([pkt[0], pkt[1]]);
        let msg_len = u16::from_be_bytes([pkt[2], pkt[3]]) as usize;
        if pkt.len() < 20 + msg_len {
            return None;
        }

        let mut transaction_id = [0u8; 12];
        transaction_id.copy_from_slice(&pkt[8..20]);

        let mut attributes = Vec::new();
        let mut offset = 20;
        let end = 20 + msg_len;
        while offset + 4 <= end {
            let attr_type = u16::from_be_bytes([pkt[offset], pkt[offset + 1]]);
            let attr_len = u16::from_be_bytes([pkt[offset + 2], pkt[offset + 3]]) as usize;
            offset += 4;
            if offset + attr_len > end {
                return None;
            }
            attributes.push(StunAttribute {
                attr_type,
                value: pkt[offset..offset + attr_len].to_vec(),
            });
            offset += pad4(attr_len);
        }

        Some(Self {
            msg_type,
            transaction_id,
            attributes,
        })
    }

    pub fn attr(&self, attr_type: u16) -> Option<&[u8]> {
        self.attributes
            .iter()
            .find(|a| a.attr_type == attr_type)
            .map(|a| a.value.as_slice())
    }

    pub fn attr_str(&self, attr_type: u16) -> Option<String> {
        self.attr(attr_type)
            .and_then(|b| std::str::from_utf8(b).ok())
            .map(|s| s.to_string())
    }

    pub fn error_code(&self) -> Option<TurnErrorCode> {
        let val = self.attr(ATTR_ERROR_CODE)?;
        if val.len() < 4 {
            return None;
        }
        let class = (val[2] & 0x07) as u16;
        let number = val[3] as u16;
        let reason = std::str::from_utf8(&val[4..]).unwrap_or("").to_string();
        Some(TurnErrorCode {
            code: class * 100 + number,
            reason,
        })
    }

    pub fn lifetime_secs(&self) -> Option<u32> {
        let val = self.attr(ATTR_LIFETIME)?;
        if val.len() < 4 {
            return None;
        }
        Some(u32::from_be_bytes([val[0], val[1], val[2], val[3]]))
    }

    pub fn xor_relayed_addr(&self) -> Option<SocketAddr> {
        decode_xor_addr(self.attr(ATTR_XOR_RELAYED_ADDRESS)?, &self.transaction_id)
    }

    pub fn xor_peer_addr(&self) -> Option<SocketAddr> {
        decode_xor_addr(self.attr(ATTR_XOR_PEER_ADDRESS)?, &self.transaction_id)
    }
}

fn write_attr(buf: &mut Vec<u8>, attr_type: u16, value: &[u8]) {
    buf.extend_from_slice(&attr_type.to_be_bytes());
    buf.extend_from_slice(&(value.len() as u16).to_be_bytes());
    buf.extend_from_slice(value);
    let pad = pad4(value.len()) - value.len();
    for _ in 0..pad {
        buf.push(0);
    }
}

pub fn build_allocate_request(
    transaction_id: [u8; 12],
    auth: Option<&TurnAuthContext<'_>>,
) -> Vec<u8> {
    let mut msg = StunMessage::new(MSG_ALLOCATE_REQUEST, transaction_id);
    msg.push_attr(ATTR_REQUESTED_TRANSPORT, vec![TRANSPORT_UDP, 0, 0, 0]);
    msg.encode(auth)
}

pub fn build_refresh_request(
    transaction_id: [u8; 12],
    lifetime_secs: u32,
    auth: &TurnAuthContext<'_>,
) -> Vec<u8> {
    let mut msg = StunMessage::new(MSG_REFRESH_REQUEST, transaction_id);
    msg.push_attr(ATTR_LIFETIME, lifetime_secs.to_be_bytes().to_vec());
    msg.encode(Some(auth))
}

pub fn build_create_permission_request(
    transaction_id: [u8; 12],
    peer_addr: SocketAddr,
    auth: &TurnAuthContext<'_>,
) -> Vec<u8> {
    let mut msg = StunMessage::new(MSG_CREATE_PERMISSION_REQUEST, transaction_id);
    msg.push_attr(
        ATTR_XOR_PEER_ADDRESS,
        encode_xor_addr(peer_addr, &transaction_id),
    );
    msg.encode(Some(auth))
}

pub fn build_channel_bind_request(
    transaction_id: [u8; 12],
    channel_number: u16,
    peer_addr: SocketAddr,
    auth: &TurnAuthContext<'_>,
) -> Vec<u8> {
    let mut msg = StunMessage::new(MSG_CHANNEL_BIND_REQUEST, transaction_id);
    let mut ch_val = Vec::with_capacity(4);
    ch_val.extend_from_slice(&channel_number.to_be_bytes());
    ch_val.extend_from_slice(&[0u8, 0u8]);
    msg.push_attr(ATTR_CHANNEL_NUMBER, ch_val);
    msg.push_attr(
        ATTR_XOR_PEER_ADDRESS,
        encode_xor_addr(peer_addr, &transaction_id),
    );
    msg.encode(Some(auth))
}

pub fn encode_channel_data(channel_number: u16, payload: &[u8]) -> Vec<u8> {
    let total_len = 4 + pad4(payload.len());
    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(&channel_number.to_be_bytes());
    out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    out.extend_from_slice(payload);
    while out.len() < total_len {
        out.push(0);
    }
    out
}

pub fn decode_channel_data(pkt: &[u8]) -> Option<(ChannelDataHeader, &[u8])> {
    if pkt.len() < 4 {
        return None;
    }
    let ch = u16::from_be_bytes([pkt[0], pkt[1]]);
    if !(0x4000..=0x7FFF).contains(&ch) {
        return None;
    }
    let len = u16::from_be_bytes([pkt[2], pkt[3]]) as usize;
    if pkt.len() < 4 + len {
        return None;
    }
    Some((
        ChannelDataHeader {
            channel_number: ch,
            length: len as u16,
        },
        &pkt[4..4 + len],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_term_key_matches_rfc5389_vector() {
        // MD5("evtj:h6vY:example.org:VOkJxbRl1RmTxUk/WvJxBt")
        let key = compute_long_term_key("evtj:h6vY", "example.org", "VOkJxbRl1RmTxUk/WvJxBt");
        assert_eq!(
            key,
            [
                0x4e, 0xfa, 0x51, 0x8a, 0x03, 0x44, 0x1a, 0x50, 0xe6, 0xa7, 0xcf, 0xc8, 0xd9, 0x36,
                0xf0, 0x74
            ]
        );
    }

    #[test]
    fn xor_addr_roundtrip_ipv4_and_ipv6() {
        let tid = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
        let v4: SocketAddr = "172.68.10.2:49152".parse().unwrap();
        let enc4 = encode_xor_addr(v4, &tid);
        assert_eq!(decode_xor_addr(&enc4, &tid), Some(v4));

        let v6: SocketAddr = "[2001:db8::1]:3478".parse().unwrap();
        let enc6 = encode_xor_addr(v6, &tid);
        assert_eq!(decode_xor_addr(&enc6, &tid), Some(v6));
    }

    #[test]
    fn allocate_request_with_auth_decodes_and_includes_message_integrity() {
        let tid = [0xAA; 12];
        let auth = TurnAuthContext {
            username: "user1",
            realm: "cloudflare.com",
            nonce: "nonce123",
            password: "secret",
        };
        let pkt = build_allocate_request(tid, Some(&auth));
        let decoded = StunMessage::decode(&pkt).expect("valid STUN packet");
        assert_eq!(decoded.msg_type, MSG_ALLOCATE_REQUEST);
        assert_eq!(decoded.transaction_id, tid);
        assert_eq!(decoded.attr_str(ATTR_USERNAME).as_deref(), Some("user1"));
        assert_eq!(
            decoded.attr_str(ATTR_REALM).as_deref(),
            Some("cloudflare.com")
        );
        assert_eq!(decoded.attr_str(ATTR_NONCE).as_deref(), Some("nonce123"));
        assert_eq!(
            decoded.attr(ATTR_MESSAGE_INTEGRITY).map(|b| b.len()),
            Some(20)
        );
    }

    #[test]
    fn channel_data_roundtrip_and_padding() {
        let payload = [0x11, 0x22, 0x33, 0x44, 0x55]; // 5 bytes -> padded to 8
        let encoded = encode_channel_data(0x4000, &payload);
        assert_eq!(encoded.len(), 4 + 8);
        let (hdr, decoded_payload) = decode_channel_data(&encoded).expect("valid ChannelData");
        assert_eq!(hdr.channel_number, 0x4000);
        assert_eq!(hdr.length, 5);
        assert_eq!(decoded_payload, &payload);
    }

    #[test]
    fn data_indication_decodes_xor_peer_and_data() {
        let tid = [0x22; 12];
        let peer: SocketAddr = "198.51.100.42:50000".parse().unwrap();
        let mut msg = StunMessage::new(MSG_DATA_INDICATION, tid);
        msg.push_attr(ATTR_XOR_PEER_ADDRESS, encode_xor_addr(peer, &tid));
        msg.push_attr(ATTR_DATA, b"hello-ggrs".to_vec());
        let raw = msg.encode(None);
        let decoded = StunMessage::decode(&raw).expect("valid Data Indication");
        assert_eq!(decoded.xor_peer_addr(), Some(peer));
        assert_eq!(decoded.attr(ATTR_DATA), Some(b"hello-ggrs".as_slice()));
    }
}
