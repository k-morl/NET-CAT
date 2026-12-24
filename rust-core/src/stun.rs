//! STUN 客户端：RFC 3489 / RFC 5780 报文构造与解析。
//! 逐字节移植自 engine/stun/StunClient.java，常量、字节序、属性对齐完全一致。

use crate::model::Address;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

pub const MAGIC_COOKIE: u32 = 0x2112_A442;
const MAGIC_COOKIE_XOR_PORT: u16 = 0xA442;
const BINDING_REQUEST: u16 = 0x0001;
const BINDING_SUCCESS: u16 = 0x0101;
const ATTR_MAPPED_ADDRESS: u16 = 0x0001;
const ATTR_CHANGE_REQUEST: u16 = 0x0003;
const ATTR_XOR_MAPPED_ADDRESS: u16 = 0x0020;
const ATTR_CHANGED_ADDRESS: u16 = 0x802C;
const FAMILY_IPV4: u8 = 1;

/// STUN 服务器。
#[derive(Clone, Debug)]
pub struct StunServer {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub vip: bool,
}

impl StunServer {
    pub fn new(name: &str, host: &str, port: u16, vip: bool) -> Self {
        StunServer {
            name: name.to_string(),
            host: host.to_string(),
            port,
            vip,
        }
    }

    pub fn custom(host: &str, port: u16) -> Self {
        Self::new("自定义", host, port, false)
    }

    /// 内置服务器清单。
    pub fn builtin() -> Vec<Self> {
        vec![
            Self::new("MiWifi(小米)", "stun.miwifi.com", 3478, false),
            Self::new("Hot-Chilli", "stun.hot-chilli.net", 3478, false),
            Self::new("VoIPBuster", "stun.voipbuster.com", 3478, false),
            Self::new("Telnyx", "stun.telnyx.com", 3478, false),
            Self::new("MaoFan(会员服)", "stun6.gou.fan", 3478, true),
        ]
    }
}

impl std::fmt::Display for StunServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} [{}:{}]", self.name, self.host, self.port)
    }
}

/// STUN 绑定响应结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StunResult {
    pub mapped: Option<Address>,
    pub changed: Option<Address>,
    pub response_from: Address,
    pub latency_ms: u32,
}

/// 属性解析结果。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    pub mapped: Option<Address>,
    pub changed: Option<Address>,
}

fn get_u16(data: &[u8], off: usize) -> u16 {
    u16::from_be_bytes([data[off], data[off + 1]])
}

fn get_u32(data: &[u8], off: usize) -> u32 {
    u32::from_be_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

fn ipv4_string(v: u32) -> String {
    let ip = Ipv4Addr::from(v);
    ip.to_string()
}

/// 生成 12 字节事务 ID（仅作事务标识，不参与加密）。
/// 无外部 RNG 依赖：单调时钟 + 栈地址 + 序号混合后过 xorshift。
fn generate_transaction_id() -> [u8; 12] {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);

    let anchor = 0u8;
    let mut seed = Instant::now().elapsed().as_nanos() as u64
        ^ (&anchor as *const u8 as usize as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ SEQ.fetch_add(1, Ordering::Relaxed).wrapping_mul(0x2545_F491_4F6C_DD1D);

    let mut t = [0u8; 12];
    for chunk in t.chunks_mut(8) {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let bytes = seed.to_le_bytes();
        chunk.copy_from_slice(&bytes[..chunk.len()]);
    }
    t
}

fn plain_ipv4(data: &[u8], off: usize) -> String {
    Ipv4Addr::new(data[off], data[off + 1], data[off + 2], data[off + 3]).to_string()
}

/// 构造 Binding Request。change_ip/change_port 置位时写 CHANGE-REQUEST(0x0003)。
/// transaction_id 为 None 时生成 12 字节随机 id。
pub fn create_binding_request(
    change_ip: bool,
    change_port: bool,
    transaction_id: Option<&[u8; 12]>,
) -> Vec<u8> {
    let tx: [u8; 12] = match transaction_id {
        Some(t) => *t,
        None => generate_transaction_id(),
    };

    let mut buf = vec![0u8; 512];
    buf[0..2].copy_from_slice(&BINDING_REQUEST.to_be_bytes());
    // buf[2..4] 消息长度稍后回填
    buf[4..8].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
    buf[8..20].copy_from_slice(&tx);

    let attr_len: usize = if change_ip || change_port {
        let mut flags: u32 = if change_ip { 4 } else { 0 };
        if change_port {
            flags |= 2;
        }
        buf[20..22].copy_from_slice(&ATTR_CHANGE_REQUEST.to_be_bytes());
        buf[22..24].copy_from_slice(&4u16.to_be_bytes());
        buf[24..28].copy_from_slice(&flags.to_be_bytes());
        8
    } else {
        0
    };

    // 回填消息长度（按 Java ByteBuffer.putShort(2, ...) 位置）
    buf[2..4].copy_from_slice(&(attr_len as u16).to_be_bytes());
    buf.truncate(20 + attr_len);
    buf
}

/// 校验响应事务 ID 与请求是否匹配。
pub fn is_matching_response(data: &[u8], transaction_id: &[u8; 12]) -> bool {
    if data.len() < 20 {
        return false;
    }
    if get_u16(data, 0) != BINDING_SUCCESS {
        return false;
    }
    if get_u32(data, 4) != MAGIC_COOKIE {
        return false;
    }
    data[8..20] == transaction_id[..]
}

/// 解析 STUN 属性：MAPPED / XOR-MAPPED / CHANGED / OTHER。
pub fn parse_attributes(data: &[u8]) -> Parsed {
    let mut out = Parsed::default();
    if data.len() < 20 {
        return out;
    }
    if get_u16(data, 0) != BINDING_SUCCESS {
        return out;
    }

    let mut offset = 20usize;
    while offset + 4 <= data.len() {
        let kind = get_u16(data, offset);
        let len = get_u16(data, offset + 2) as usize;
        if offset + 4 + len > data.len() {
            break;
        }
        // Java 条件 len>=8 && data[offset+5]==FAMILY_IPV4
        if len >= 8 && data[offset + 5] == FAMILY_IPV4 {
            let port_field = get_u16(data, offset + 6);
            let ip_field = get_u32(data, offset + 8);
            match kind {
                ATTR_MAPPED_ADDRESS if out.mapped.is_none() => {
                    out.mapped = Some(Address::new(plain_ipv4(data, offset + 8), port_field));
                }
                ATTR_XOR_MAPPED_ADDRESS => {
                    let ip = ipv4_string(ip_field ^ MAGIC_COOKIE);
                    out.mapped = Some(Address::new(
                        ip,
                        port_field ^ MAGIC_COOKIE_XOR_PORT,
                    ));
                }
                ATTR_CHANGED_ADDRESS => {
                    out.changed = Some(Address::new(plain_ipv4(data, offset + 8), port_field));
                }
                _ => {}
            }
        }
        // 属性 4 字节对齐 (len + 7) & ~3
        offset += (len + 7) & !3;
    }
    out
}

/// 用给定 socket 发送 Binding Request 并接收一次响应。
/// timeout_ms=None 时：CHANGE 双置位用 6000ms，否则 5000ms。
pub fn request(
    socket: &UdpSocket,
    target: SocketAddr,
    change_ip: bool,
    change_port: bool,
    timeout_ms: Option<u64>,
) -> std::io::Result<Option<StunResult>> {
    // 先生成事务 ID，再传给构造函数，以便收到响应后校验匹配
    let tx = generate_transaction_id();
    let req = create_binding_request(change_ip, change_port, Some(&tx));
    let timeout = timeout_ms.unwrap_or(if change_ip && change_port { 6000 } else { 5000 });
    socket.set_read_timeout(Some(Duration::from_millis(timeout)))?;

    let t0 = Instant::now();
    socket.send_to(&req, target)?;
    let mut resp = [0u8; 2048];
    let (n, from) = socket.recv_from(&mut resp)?;
    let latency = t0.elapsed().as_millis() as u32;

    let data = &resp[..n];
    if !is_matching_response(data, &tx) {
        return Ok(None);
    }

    let parsed = parse_attributes(data);
    Ok(Some(StunResult {
        mapped: parsed.mapped,
        changed: parsed.changed,
        response_from: Address::new(from.ip().to_string(), from.port()),
        latency_ms: latency,
    }))
}
