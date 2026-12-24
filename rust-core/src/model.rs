//! 数据模型：NAT 类型、行为枚举与地址对。
//! 保持与 Java engine 完全相同的语义（rawValue / shortName / 组合编号表）。

use std::fmt;

/// IP + 端口的不可变地址对（对应 Java Pair<String,Integer> 用法）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub ip: String,
    pub port: u16,
}

impl Address {
    pub fn new(ip: impl Into<String>, port: u16) -> Self {
        Self { ip: ip.into(), port }
    }

    /// 只比较 IP（对应 Java ipEquals）。
    pub fn ip_equals(&self, other: &Address) -> bool {
        self.ip == other.ip
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.ip, self.port)
    }
}

/// NAT 类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NatType {
    NoNat,
    FullCone,
    RestrictedCone,
    PortRestrictedCone,
    Symmetric,
    Unknown,
    Blocked,
}

impl NatType {
    pub fn raw_value(self) -> &'static str {
        match self {
            NatType::NoNat => "Open Internet",
            NatType::FullCone => "Full Cone",
            NatType::RestrictedCone => "Restricted Cone",
            NatType::PortRestrictedCone => "Port Restricted Cone",
            NatType::Symmetric => "Symmetric",
            NatType::Unknown => "Unknown",
            NatType::Blocked => "UDP Blocked",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            NatType::NoNat => "NAT0",
            NatType::FullCone => "NAT1",
            NatType::RestrictedCone => "NAT2",
            NatType::PortRestrictedCone => "NAT3",
            NatType::Symmetric => "NAT4",
            NatType::Unknown => "Unknown",
            NatType::Blocked => "Blocked",
        }
    }
}

impl fmt::Display for NatType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.short_name(), self.raw_value())
    }
}

/// NAT 映射行为。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappingBehavior {
    Direct,
    EndpointIndependent,
    AddressDependent,
    AddressAndPortDependent,
    UnsupportedServer,
    Failed,
    Unknown,
}

impl MappingBehavior {
    pub fn is_determined(self) -> bool {
        matches!(
            self,
            MappingBehavior::Direct
                | MappingBehavior::EndpointIndependent
                | MappingBehavior::AddressDependent
                | MappingBehavior::AddressAndPortDependent
        )
    }
}

/// NAT 过滤行为。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilteringBehavior {
    EndpointIndependent,
    AddressDependent,
    AddressAndPortDependent,
    UnsupportedServer,
    Unknown,
}

impl FilteringBehavior {
    pub fn is_determined(self) -> bool {
        matches!(
            self,
            FilteringBehavior::EndpointIndependent
                | FilteringBehavior::AddressDependent
                | FilteringBehavior::AddressAndPortDependent
        )
    }
}

/// 检测所用协议。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectionProtocol {
    Rfc3489,
    Rfc5780,
}

impl DetectionProtocol {
    pub fn display_name(self) -> &'static str {
        match self {
            DetectionProtocol::Rfc3489 => "RFC 3489",
            DetectionProtocol::Rfc5780 => "RFC 5780",
        }
    }
}

/// NAT 分类结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classification {
    pub combination: String,
    pub traditional: String,
}

impl Classification {
    pub fn to_nat_type(&self) -> NatType {
        match self.traditional.as_str() {
            "NAT0" => NatType::NoNat,
            "NAT1" => NatType::FullCone,
            "NAT2" => NatType::RestrictedCone,
            "NAT3" => NatType::PortRestrictedCone,
            "NAT4" => NatType::Symmetric,
            _ => NatType::Unknown,
        }
    }
}

impl fmt::Display for Classification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Classification{{combination={}, traditional={}}}",
            self.combination, self.traditional
        )
    }
}
