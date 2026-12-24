//! NET-CAT core 命令行入口：self-test / servers / classify / ipv6 / detect。

use netcat_core::ipv6;
use netcat_core::model::{FilteringBehavior, MappingBehavior};
use netcat_core::{best_local_ip, classify, detect, version, StunServer};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("help");

    match mode {
        "self-test" => {
            // 直接运行 lib 中的测试需要 cargo test；这里给等价的运行时自检入口
            println!("NET-CAT core v{} — 运行 `cargo test` 执行 10 个自检用例", version());
        }
        "servers" => {
            for s in StunServer::builtin() {
                println!("  {}", s);
            }
        }
        "classify" => {
            if args.len() >= 4 {
                let m = parse_mapping(&args[2]);
                let f = parse_filtering(&args[3]);
                if let (Some(m), Some(f)) = (m, f) {
                    let c = classify(Some(m), Some(f));
                    println!("{} -> {}", c, c.to_nat_type());
                } else {
                    println!("映射/过滤取值无效");
                }
            } else {
                println!("用法: classify <map> <filter>");
                println!("  map: direct|eii|ad|apd");
                println!("  filter: eii|ad|apd");
            }
        }
        "ipv6" => {
            let infos = ipv6::enumerate();
            println!("本机 IPv6 地址 ({}):", infos.len());
            for i in &infos {
                println!("  {}", i);
            }
            if infos.is_empty() {
                println!("  (未检测到 IPv6 地址)");
            }
        }
        "detect" => {
            let host = args.get(2).map(|s| s.as_str()).unwrap_or("stun.miwifi.com");
            let port = args
                .get(3)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(3478);
            let server = StunServer::custom(host, port);
            println!("目标: {}", server);
            println!("正在检测，请稍候...");
            let local = best_local_ip();
            let result = detect(&server, local.as_ref());
            println!("{}", result);
        }
        _ => {
            println!("NET-CAT core v{} — NAT/IPv6 检测内核", version());
            println!("  self-test              提示运行 cargo test");
            println!("  detect [host] [port]   对指定 STUN 服务器执行 NAT 检测");
            println!("  ipv6                   枚举本机 IPv6 并分类");
            println!("  servers                列出内置 STUN 服务器");
            println!("  classify <map> <filter> 查询 NAT 分类表");
        }
    }
}

fn parse_mapping(s: &str) -> Option<MappingBehavior> {
    match s.to_ascii_lowercase().as_str() {
        "direct" => Some(MappingBehavior::Direct),
        "eii" | "endpoint_independent" => Some(MappingBehavior::EndpointIndependent),
        "ad" | "address_dependent" => Some(MappingBehavior::AddressDependent),
        "apd" | "address_and_port_dependent" => Some(MappingBehavior::AddressAndPortDependent),
        _ => None,
    }
}

fn parse_filtering(s: &str) -> Option<FilteringBehavior> {
    match s.to_ascii_lowercase().as_str() {
        "eii" | "endpoint_independent" => Some(FilteringBehavior::EndpointIndependent),
        "ad" | "address_dependent" => Some(FilteringBehavior::AddressDependent),
        "apd" | "address_and_port_dependent" => Some(FilteringBehavior::AddressAndPortDependent),
        _ => None,
    }
}
