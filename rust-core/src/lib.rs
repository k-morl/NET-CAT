//! NET-CAT core：NAT / STUN / IPv6 检测引擎。
//! 纯 Rust 实现，无 UI 依赖，可编到 Android / 桌面 / WASM。

pub mod ffi;
pub mod jni;
pub mod ipv6;
pub mod model;
pub mod nat;
pub mod stun;

pub use model::*;
pub use nat::{best_local_ip, classify, detect, detect_ex, DetectResult};
pub use stun::{create_binding_request, is_matching_response, parse_attributes, request, StunResult, StunServer};

/// 会员状态：所有功能完整可用，恒返回 true。
pub fn is_vip() -> bool {
    true
}

/// 每日次数限制：不设上限，恒放行。
pub fn check_daily_limit(_count: i32) -> bool {
    true
}

/// core 版本号。
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str, cond: bool, pass: &mut u32, fail: &mut u32) {
        if cond {
            println!("[PASS] {}", name);
            *pass += 1;
        } else {
            println!("[FAIL] {}", name);
            *fail += 1;
        }
    }

    #[test]
    fn self_test() {
        let mut pass = 0u32;
        let mut fail = 0u32;

        // 1) Binding Request 报文头（无 CHANGE 属性，长度应为 20）
        let req = create_binding_request(false, false, Some(&[0u8; 12]));
        check(
            "STUN Binding Request 报文头",
            req.len() == 20
                && req[0] == 0x00
                && req[1] == 0x01
                && req[4] == 0x21
                && req[5] == 0x12,
            &mut pass,
            &mut fail,
        );

        // 2) CHANGE-REQUEST(changeIP|changePort)：长度 28，类型 0x0003，flag=6
        let req2 = create_binding_request(true, true, Some(&[0u8; 12]));
        check(
            "CHANGE-REQUEST(changeIP|changePort)",
            req2.len() == 28
                && req2[20] == 0x00
                && req2[21] == 0x03
                && req2[27] == 6,
            &mut pass,
            &mut fail,
        );

        // 3~7) NAT 分类映射表
        let cases: &[(&str, MappingBehavior, FilteringBehavior, &str)] = &[
            ("EII+EII -> NAT1", MappingBehavior::EndpointIndependent, FilteringBehavior::EndpointIndependent, "NAT1"),
            ("EII+AD -> NAT2", MappingBehavior::EndpointIndependent, FilteringBehavior::AddressDependent, "NAT2"),
            ("EII+APD -> NAT3", MappingBehavior::EndpointIndependent, FilteringBehavior::AddressAndPortDependent, "NAT3"),
            ("APD+APD -> NAT4", MappingBehavior::AddressAndPortDependent, FilteringBehavior::AddressAndPortDependent, "NAT4"),
            ("DIRECT -> NAT0", MappingBehavior::Direct, FilteringBehavior::Unknown, "NAT0"),
        ];
        for (name, m, f, expect) in cases {
            let got = classify(Some(*m), Some(*f));
            check(name, got.traditional == *expect, &mut pass, &mut fail);
        }

        // 8) IPv6 运营商前缀
        let info = ipv6::classify(Some("240e:1234:5678::1"));
        check(
            "IPv6 前缀 240e -> 中国电信",
            info.isp.as_deref() == Some("中国电信"),
            &mut pass,
            &mut fail,
        );

        println!("\n结果: {} 通过, {} 失败 (共 8)", pass, fail);
        assert_eq!(fail, 0, "self-test 存在失败用例");
    }

    #[test]
    fn xor_mapped_address_parsing() {
        // 构造一个 Binding Success + XOR-MAPPED-ADDRESS 的手工响应
        // mapped: 58.240.250.84:53041
        let ip: u32 = 58 << 24 | 240 << 16 | 250 << 8 | 84;
        let xor_ip = ip ^ 0x2112_A442;
        let port: u16 = 53041;
        let xor_port = port ^ 0xA442;
        let mut data = vec![0u8; 28];
        data[0..2].copy_from_slice(&0x0101u16.to_be_bytes());
        data[2..4].copy_from_slice(&8u16.to_be_bytes());
        data[4..8].copy_from_slice(&0x2112_A442u32.to_be_bytes());
        data[8..20].fill(0);
        data[20..22].copy_from_slice(&0x0020u16.to_be_bytes()); // XOR-MAPPED
        data[22..24].copy_from_slice(&8u16.to_be_bytes());
        data[24] = 0;
        data[25] = 1; // IPv4
        data[26..28].copy_from_slice(&xor_port.to_be_bytes());
        let mut full = vec![0u8; 32];
        full[..28].copy_from_slice(&data);
        full[28..32].copy_from_slice(&xor_ip.to_be_bytes());

        let parsed = parse_attributes(&full);
        let mapped = parsed.mapped.expect("应解析出映射地址");
        assert_eq!(mapped.ip, "58.240.250.84");
        assert_eq!(mapped.port, 53041);
    }

    #[test]
    fn membership_unlocked() {
        assert!(is_vip());
        assert!(check_daily_limit(999));
    }
}
