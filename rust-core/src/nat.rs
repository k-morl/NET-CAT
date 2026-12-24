//! NAT 行为分类与检测。

use crate::model::*;
use crate::stun::{request, StunServer};
use std::net::{SocketAddr, UdpSocket};

/// 映射行为 × 过滤行为 -> 传统 NAT0~NAT4 分类表。
/// 组合编号 when 分支顺序与 Java engine 完全一致。
pub fn classify(mapping: Option<MappingBehavior>, filtering: Option<FilteringBehavior>) -> Classification {
    let (mapping, filtering) = match (mapping, filtering) {
        (Some(m), Some(f)) => (m, f),
        _ => {
            return Classification {
                combination: "undetermined".into(),
                traditional: "undetermined".into(),
            }
        }
    };

    if mapping == MappingBehavior::Direct {
        return Classification {
            combination: "direct".into(),
            traditional: "NAT0".into(),
        };
    }

    let n: Option<u8> = match mapping {
        MappingBehavior::EndpointIndependent => match filtering {
            FilteringBehavior::EndpointIndependent => Some(1),
            FilteringBehavior::AddressDependent => Some(2),
            FilteringBehavior::AddressAndPortDependent => Some(3),
            _ => None,
        },
        MappingBehavior::AddressDependent => match filtering {
            FilteringBehavior::EndpointIndependent => Some(4),
            FilteringBehavior::AddressDependent => Some(5),
            FilteringBehavior::AddressAndPortDependent => Some(6),
            _ => None,
        },
        MappingBehavior::AddressAndPortDependent => match filtering {
            FilteringBehavior::EndpointIndependent => Some(7),
            FilteringBehavior::AddressDependent => Some(8),
            FilteringBehavior::AddressAndPortDependent => Some(9),
            _ => None,
        },
        _ => None,
    };

    let n = match n {
        Some(v) => v,
        None => {
            return Classification {
                combination: "undetermined".into(),
                traditional: "undetermined".into(),
            }
        }
    };

    let traditional = match n {
        1 => "NAT1",
        2 => "NAT2",
        3 => "NAT3",
        9 => "NAT4",
        _ => "no_direct_equivalent",
    };

    Classification {
        combination: n.to_string(),
        traditional: traditional.into(),
    }
}

/// 完整检测结果。
#[derive(Clone, Debug)]
pub struct DetectResult {
    pub nat_type: NatType,
    pub mapping: MappingBehavior,
    pub filtering: FilteringBehavior,
    pub protocol: Option<DetectionProtocol>,
    pub mapped_address: Option<Address>,
    pub local_address: Option<Address>,
    pub latency_ms: u32,
    pub message: String,
}

impl Default for DetectResult {
    fn default() -> Self {
        DetectResult {
            nat_type: NatType::Unknown,
            mapping: MappingBehavior::Unknown,
            filtering: FilteringBehavior::Unknown,
            protocol: None,
            mapped_address: None,
            local_address: None,
            latency_ms: 0,
            message: String::new(),
        }
    }
}

impl std::fmt::Display for DetectResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "NAT 类型: {}", self.nat_type)?;
        writeln!(f, "映射行为: {:?}", self.mapping)?;
        writeln!(f, "过滤行为: {:?}", self.filtering)?;
        writeln!(f, "映射地址: {}", self.mapped_address.as_ref().map(|a| a.to_string()).unwrap_or_else(|| "null".into()))?;
        writeln!(f, "本地地址: {}", self.local_address.as_ref().map(|a| a.to_string()).unwrap_or_else(|| "null".into()))?;
        writeln!(f, "延迟: {}ms", self.latency_ms)?;
        writeln!(f, "协议: {}", self.protocol.map(|p| p.display_name()).unwrap_or("none"))?;
        write!(f, "说明: {}", self.message)
    }
}

const TIMEOUT_MS: u64 = 6000;

fn resolve(host: &str, port: u16) -> std::io::Result<SocketAddr> {
    use std::net::ToSocketAddrs;
    let addrs = (host, port).to_socket_addrs()?;
    // 优先 IPv4，与 Java InetAddress.getByName 在双栈下的实际行为一致
    addrs
        .into_iter()
        .find(|a| a.is_ipv4())
        .or_else(|| (host, port).to_socket_addrs().ok().and_then(|v| v.into_iter().next()))
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "DNS 无结果"))
}

/// 执行检测，显式指定协议。
/// RFC3489 -> 经典 Test I/II/III 判定 NAT0~4；RFC5780 -> 行为分类。
pub fn detect_ex(
    server: &StunServer,
    local_address: Option<&Address>,
    protocol: DetectionProtocol,
) -> DetectResult {
    // RFC3489 显式选择：直接走经典路径，不探测 OTHER-ADDRESS 行为
    if protocol == DetectionProtocol::Rfc3489 {
        return detect_classic_ex(server, local_address);
    }
    // RFC5780 显式选择：强制走行为测定路径
    detect_rfc5780(server, local_address)
}

/// 自动检测：优先 RFC5780 行为测定，服务器不支持时回退 RFC3489。
pub fn detect(server: &StunServer, local_address: Option<&Address>) -> DetectResult {
    detect_rfc5780(server, local_address)
}

/// RFC5780 行为测定路径（原 detect 主体）。
fn detect_rfc5780(server: &StunServer, local_address: Option<&Address>) -> DetectResult {
    let mut r = DetectResult::default();
    r.local_address = local_address.cloned();

    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => {
            r.nat_type = NatType::Blocked;
            r.message = format!("网络异常: {}", e);
            return r;
        }
    };

    let addr = match resolve(&server.host, server.port) {
        Ok(a) => a,
        Err(e) => {
            r.nat_type = NatType::Blocked;
            r.message = format!("网络异常: {}", e);
            return r;
        }
    };

    // 步骤1：基础绑定请求
    let first = match request(&socket, addr, false, false, Some(TIMEOUT_MS)) {
        Ok(Some(v)) => v,
        Ok(None) => {
            r.nat_type = NatType::Blocked;
            r.message = "UDP 被阻断或 STUN 无响应".into();
            return r;
        }
        Err(e) => {
            r.nat_type = NatType::Blocked;
            r.message = format!("网络异常: {}", e);
            return r;
        }
    };

    let mapped = match first.mapped.clone() {
        Some(m) => m,
        None => {
            r.nat_type = NatType::Blocked;
            r.message = "UDP 被阻断或 STUN 无响应".into();
            return r;
        }
    };
    r.mapped_address = Some(mapped.clone());
    r.latency_ms = first.latency_ms;

    // 无 NAT 判定：本机地址与映射地址 IP+端口全等
    let direct = local_address
        .map(|l| l.ip == mapped.ip && l.port == mapped.port)
        .unwrap_or(false);
    if direct {
        r.mapping = MappingBehavior::Direct;
        r.nat_type = NatType::NoNat;
        r.protocol = Some(DetectionProtocol::Rfc5780);
        r.message = "设备直接使用公网地址，无 NAT".into();
        return r;
    }

    let other = first.changed.clone();
    if other.is_none() {
        return detect_classic(&socket, addr, &mut r, &first);
    }
    let other = other.unwrap();

    // 步骤2：过滤行为
    let changed = request(&socket, addr, true, true, Some(TIMEOUT_MS)).ok().flatten();
    r.protocol = Some(DetectionProtocol::Rfc5780);

    match changed {
        None => {
            r.filtering = FilteringBehavior::AddressAndPortDependent;
        }
        Some(c) if c.response_from == first.response_from => {
            r.filtering = FilteringBehavior::UnsupportedServer;
            r.message = "当前 STUN 服务器不支持 RFC 5780 完整检测".into();
            return r;
        }
        Some(_) => {
            let port_only = request(&socket, addr, false, true, Some(TIMEOUT_MS)).ok().flatten();
            r.filtering = if port_only.is_none() {
                FilteringBehavior::AddressDependent
            } else {
                FilteringBehavior::EndpointIndependent
            };
        }
    }

    // 步骤3：映射行为（向备用地址与端口各发一次请求）
    // 请求1：换 IP 不换端口 -> (other.ip, server.port)，检验目标 IP  dependence
    // 请求2：换 IP 且换端口 -> (other.ip, other.port)，检验目标端口 dependence
    let ip_only_addr = match resolve(&other.ip, server.port) {
        Ok(a) => a,
        Err(_) => {
            r.mapping = MappingBehavior::Failed;
            let c = classify(Some(r.mapping), Some(r.filtering));
            r.nat_type = c.to_nat_type();
            r.message = format!("RFC 5780 检测部分完成（组合 {}）", c.combination);
            return r;
        }
    };
    let ip_only_mapped = request(&socket, ip_only_addr, false, false, Some(TIMEOUT_MS))
        .ok()
        .flatten()
        .and_then(|v| v.mapped);
    let both_addr = resolve(&other.ip, other.port).ok();
    let both_mapped = both_addr
        .and_then(|a| request(&socket, a, false, false, Some(TIMEOUT_MS)).ok().flatten())
        .and_then(|v| v.mapped);
    r.mapping = match (ip_only_mapped, both_mapped) {
        (Some(a), Some(b)) => {
            if a == mapped && b == mapped {
                MappingBehavior::EndpointIndependent
            } else if a != mapped && b == a {
                MappingBehavior::AddressDependent
            } else {
                MappingBehavior::AddressAndPortDependent
            }
        }
        (Some(a), None) => {
            if a == mapped {
                MappingBehavior::EndpointIndependent
            } else {
                MappingBehavior::AddressDependent
            }
        }
        (None, Some(_)) => MappingBehavior::AddressAndPortDependent,
        (None, None) => MappingBehavior::Failed,
    };

    // 步骤4：综合分类
    let c = classify(Some(r.mapping), Some(r.filtering));
    r.nat_type = c.to_nat_type();
    let done = r.mapping.is_determined() && r.filtering.is_determined();
    r.message = format!(
        "RFC 5780 {}（组合 {}）",
        if done { "检测完成" } else { "检测部分完成" },
        c.combination
    );
    r
}

/// RFC3489 经典路径（显式选择）：Test I 基础绑定 + Test II CHANGE 响应判定。
/// RFC3489 分支直接给出 NAT0~4 的明确类型，不做行为组合。
fn detect_classic_ex(server: &StunServer, local_address: Option<&Address>) -> DetectResult {
    let mut r = DetectResult::default();
    r.local_address = local_address.cloned();
    r.protocol = Some(DetectionProtocol::Rfc3489);

    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(e) => {
            r.nat_type = NatType::Blocked;
            r.message = format!("网络异常: {}", e);
            return r;
        }
    };
    let addr = match resolve(&server.host, server.port) {
        Ok(a) => a,
        Err(e) => {
            r.nat_type = NatType::Blocked;
            r.message = format!("网络异常: {}", e);
            return r;
        }
    };

    // Test I：基础绑定请求，取映射地址
    let first = match request(&socket, addr, false, false, Some(TIMEOUT_MS)) {
        Ok(Some(v)) => v,
        Ok(None) => {
            r.nat_type = NatType::Blocked;
            r.message = "RFC 3489：UDP 被阻断或 STUN 无响应".into();
            return r;
        }
        Err(e) => {
            r.nat_type = NatType::Blocked;
            r.message = format!("网络异常: {}", e);
            return r;
        }
    };
    let mapped = match first.mapped.clone() {
        Some(m) => m,
        None => {
            r.nat_type = NatType::Blocked;
            r.message = "RFC 3489：响应缺少 XOR-MAPPED-ADDRESS".into();
            return r;
        }
    };
    r.mapped_address = Some(mapped.clone());
    r.latency_ms = first.latency_ms;

    // Test I 判定：映射地址与本机相同 -> 公网直连
    let direct = local_address
        .map(|l| l.ip == mapped.ip)
        .unwrap_or(false);
    if direct {
        r.nat_type = NatType::NoNat;
        r.message = "RFC 3489：公网直连，无 NAT".into();
        return r;
    }

    // Test II：CHANGE-REQUEST(changeIP+changePort)，从另一地址收响应 -> Full Cone
    let changed = request(&socket, addr, true, true, Some(TIMEOUT_MS)).ok().flatten();
    match changed {
        None => {
            // Test II 无响应：端口/地址受限，用 Test III（向 changed address 发请求）区分对称
            let other = first.changed.clone();
            let symmetric = match other {
                Some(o) => match resolve(&o.ip, o.port) {
                    Ok(oa) => match request(&socket, oa, false, false, Some(TIMEOUT_MS)).ok().flatten() {
                        Some(v) => v.mapped.as_ref().map(|m| *m != mapped).unwrap_or(true),
                        None => true,
                    },
                    Err(_) => true,
                },
                None => true,
            };
            if symmetric {
                r.nat_type = NatType::Symmetric;
                r.message = "RFC 3489：映射随目标变化或被阻断，对称 NAT".into();
            } else {
                r.nat_type = NatType::PortRestrictedCone;
                r.message = "RFC 3489：CHANGE 无响应但映射稳定，端口受限锥".into();
            }
        }
        Some(c) => {
            if c.response_from == first.response_from {
                // 服务器未从其他地址回包，不支持经典判定
                r.nat_type = NatType::Unknown;
                r.message = "RFC 3489：STUN 服务器未从备用地址响应，无法完成经典判定".into();
            } else {
                r.nat_type = NatType::FullCone;
                r.message = "RFC 3489：可从其他地址收到响应，全锥 NAT".into();
            }
        }
    }
    r
}

/// RFC3489 经典回退（RFC5780 路径中服务器无 OTHER-ADDRESS 时）。
fn detect_classic(
    socket: &UdpSocket,
    addr: SocketAddr,
    r: &mut DetectResult,
    first: &crate::stun::StunResult,
) -> DetectResult {
    r.protocol = Some(DetectionProtocol::Rfc3489);
    let changed = request(socket, addr, true, true, Some(TIMEOUT_MS)).ok().flatten();
    match changed {
        None => {
            r.nat_type = NatType::Symmetric;
            r.message = "RFC 3489：CHANGE 请求无响应，判定为对称型或严格 NAT".into();
        }
        Some(c) => {
            let cm = c.mapped.clone();
            if cm.is_none() {
                r.nat_type = NatType::Symmetric;
                r.message = "RFC 3489：CHANGE 请求无响应，判定为对称型或严格 NAT".into();
            } else if cm != first.mapped {
                r.nat_type = NatType::Symmetric;
                r.message = "RFC 3489：映射地址随目标变化，对称 NAT".into();
            } else if c.response_from == first.response_from {
                r.nat_type = NatType::PortRestrictedCone;
                r.message = "RFC 3489：对称过滤，端口受限锥".into();
            } else {
                r.nat_type = NatType::FullCone;
                r.message = "RFC 3489：可从其他地址收到响应，全锥".into();
            }
        }
    }
    r.clone()
}

/// 获取本机第一个非回环 IPv4 地址。
pub fn best_local_ip() -> Option<Address> {
    // Linux/Android: 通过 UDP connect 到公网地址让内核选路并从 getsockname 读取出口 IP。
    // 这比枚举网卡更可靠，且不产生实际流量（UDP connect 不发包）。
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    s.connect("8.8.8.8:53").ok()?;
    let local = s.local_addr().ok()?;
    if let std::net::IpAddr::V4(ip) = local.ip() {
        if !ip.is_loopback() && !ip.is_link_local() {
            return Some(Address::new(ip.to_string(), 0));
        }
    }
    None
}
