//! IPv6 地址分类与公网出口查询端点。

/// 中国主要运营商 IPv6 前缀（顺序与 Java LinkedHashMap 一致）。
pub const ISP_PREFIXES: &[(&str, &str)] = &[
    ("240e:", "中国电信"),
    ("2408:", "中国联通"),
    ("2409:", "中国移动"),
    ("2400:", "中国联通/教育网"),
    ("2401:", "中国移动"),
    ("2001:250:", "中国科技网(CSTNET)"),
    ("2001:cc0:", "中国教育和科研网(CERNET)"),
];

/// IPv4-only 出口查询端点。
pub const IPV4_ONLY_ENDPOINTS: &[&str] = &[
    "https://api.ip.sb/geoip",
    "https://ip.sb",
    "http://whois.pconline.com.cn/ipJson.jsp?json=true",
];

/// IPv6-only 出口查询端点。
pub const IPV6_ONLY_ENDPOINTS: &[&str] = &[
    "https://api-ipv6.ip.sb/ip",
    "https://api6.ipify.org",
    "https://6.ipw.cn",
    "http://6.ipw.cn",
    "http://api-ipv6.ip.sb/ip",
    "http://api6.ipify.org",
];

pub const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ipv6Info {
    pub address: String,
    pub category: String,
    pub isp: Option<String>,
    pub privacy: bool,
}

impl std::fmt::Display for Ipv6Info {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}  [{}{}{}]",
            self.address,
            self.category,
            self.isp.as_ref().map(|s| format!(" / {}", s)).unwrap_or_default(),
            if self.privacy { " / 临时隐私地址" } else { "" }
        )
    }
}

/// 按前缀判定地址类别与运营商（逐条对应 Java classify）。
pub fn classify(address: Option<&str>) -> Ipv6Info {
    let address = match address {
        Some(a) => a,
        None => {
            return Ipv6Info {
                address: String::new(),
                category: "unknown".into(),
                isp: None,
                privacy: false,
            }
        }
    };
    let lower = address.to_ascii_lowercase();

    let category = if lower.starts_with("fe80") {
        "link-local"
    } else if lower.starts_with("fc") || lower.starts_with("fd") {
        "unique-local"
    } else if lower.starts_with("ff") {
        "multicast"
    } else if lower == "0:0:0:0:0:0:0:1" || lower == "::1" {
        "loopback"
    } else {
        "global"
    };

    let mut isp = None;
    if category == "global" {
        for (prefix, name) in ISP_PREFIXES {
            if lower.starts_with(prefix) {
                isp = Some((*name).to_string());
                break;
            }
        }
    }

    // EUI-64 含 "ff:fe" 标记；无此标记视为临时隐私地址
    let privacy = category == "global" && !lower.contains("ff:fe");

    Ipv6Info {
        address: address.to_string(),
        category: category.into(),
        isp,
        privacy,
    }
}

/// 枚举本机全部 IPv6 地址并分类。
pub fn enumerate() -> Vec<Ipv6Info> {
    let mut out = Vec::new();
    // Android/Linux: /proc/net/if_inet6 每行为 "地址 前缀长度 ... 接口名"
    if let Ok(text) = std::fs::read_to_string("/proc/net/if_inet6") {
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }
            let hex = parts[0];
            if hex.len() != 32 {
                continue;
            }
            // 把 32 位十六进制按 4 位分组转成标准 IPv6 文本
            let groups: Vec<String> = (0..8)
                .map(|i| hex[i * 4..i * 4 + 4].to_string())
                .collect();
            let ip = groups.join(":");
            out.push(classify(Some(&ip)));
        }
    }
    out
}
