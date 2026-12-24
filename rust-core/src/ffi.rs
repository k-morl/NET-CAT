//! C ABI 导出层：供 Android JNI / Qt FFI 调用。
//! 跨边界一律「调用方提供缓冲区」，Rust 不向外部传递自己分配的内存，
//! 彻底避免两边分配器不一致导致的释放崩溃。

use crate::model::{DetectionProtocol, FilteringBehavior, MappingBehavior};
use crate::{best_local_ip, classify, detect, detect_ex, ipv6, version, StunServer};
use std::ffi::CStr;
use std::os::raw::{c_char, c_int};
use std::ptr;

/// 把 rust 文本写入调用方缓冲区，返回写入字节数（含结尾 0 之前的数量）。
unsafe fn write_into(s: &str, buf: *mut u8, buf_len: usize) -> usize {
    if buf.is_null() || buf_len == 0 {
        return 0;
    }
    let bytes = s.as_bytes();
    let n = bytes.len().min(buf_len - 1);
    ptr::copy_nonoverlapping(bytes.as_ptr(), buf, n);
    *buf.add(n) = 0;
    n
}

/// 返回 core 版本号（静态字符串，无需释放）。
#[no_mangle]
pub extern "C" fn netcat_version(buf: *mut u8, buf_len: usize) -> usize {
    unsafe { write_into(version(), buf, buf_len) }
}

/// 会员状态（恒 true）。
#[no_mangle]
pub extern "C" fn netcat_is_vip() -> bool {
    crate::is_vip()
}

/// 每日次数是否放行（会员恒放行）。
#[no_mangle]
pub extern "C" fn netcat_check_daily_limit(count: c_int) -> bool {
    crate::check_daily_limit(count)
}

/// NAT 分类：映射/过滤行为的整数编码 -> 传统分类编号。
/// mapping: 0=Direct 1=EII 2=AD 3=APD；filtering: 0=EII 1=AD 2=APD
/// 返回: 0=NAT0 1=NAT1 2=NAT2 3=NAT3 4=NAT4 -1=无等价类型
#[no_mangle]
pub extern "C" fn netcat_classify(mapping: c_int, filtering: c_int) -> c_int {
    let m = match mapping {
        0 => Some(MappingBehavior::Direct),
        1 => Some(MappingBehavior::EndpointIndependent),
        2 => Some(MappingBehavior::AddressDependent),
        3 => Some(MappingBehavior::AddressAndPortDependent),
        _ => None,
    };
    let f = match filtering {
        0 => Some(FilteringBehavior::EndpointIndependent),
        1 => Some(FilteringBehavior::AddressDependent),
        2 => Some(FilteringBehavior::AddressAndPortDependent),
        _ => None,
    };
    match classify(m, f).traditional.as_str() {
        "NAT0" => 0,
        "NAT1" => 1,
        "NAT2" => 2,
        "NAT3" => 3,
        "NAT4" => 4,
        _ => -1,
    }
}

/// 执行完整 NAT 检测，结果写入调用方缓冲区。
/// host 为 null 时用默认服务器；返回写入字节数。
///
/// # Safety
/// host 若非空必须是以 0 结尾的 C 字符串；buf 至少 buf_len 字节。
#[no_mangle]
pub unsafe extern "C" fn netcat_detect_into(
    host: *const c_char,
    port: u16,
    buf: *mut u8,
    buf_len: usize,
) -> usize {
    let host_str = if host.is_null() {
        "stun.miwifi.com"
    } else {
        CStr::from_ptr(host).to_str().unwrap_or("stun.miwifi.com")
    };
    let server = StunServer::custom(host_str, port);
    let local = best_local_ip();
    let result = detect(&server, local.as_ref());
    write_into(&result.to_string(), buf, buf_len)
}

/// 指定协议执行检测，结果写入调用方缓冲区。
/// protocol: 0=RFC3489 1=RFC5780；其余值按自动(RFC5780)处理。
///
/// # Safety
/// host 若非空必须是以 0 结尾的 C 字符串；buf 至少 buf_len 字节。
#[no_mangle]
pub unsafe extern "C" fn netcat_detect_proto_into(
    host: *const c_char,
    port: u16,
    protocol: c_int,
    buf: *mut u8,
    buf_len: usize,
) -> usize {
    let host_str = if host.is_null() {
        "stun.miwifi.com"
    } else {
        CStr::from_ptr(host).to_str().unwrap_or("stun.miwifi.com")
    };
    let server = StunServer::custom(host_str, port);
    let local = best_local_ip();
    let p = if protocol == 0 {
        DetectionProtocol::Rfc3489
    } else {
        DetectionProtocol::Rfc5780
    };
    let result = detect_ex(&server, local.as_ref(), p);
    write_into(&result.to_string(), buf, buf_len)
}

/// 对 IPv6 地址分类，结果写入调用方缓冲区，格式 "category|isp|privacy"。
///
/// # Safety
/// address 若非空必须是以 0 结尾的 C 字符串；buf 至少 buf_len 字节。
#[no_mangle]
pub unsafe extern "C" fn netcat_ipv6_classify_into(
    address: *const c_char,
    buf: *mut u8,
    buf_len: usize,
) -> usize {
    let s = if address.is_null() {
        ""
    } else {
        CStr::from_ptr(address).to_str().unwrap_or("")
    };
    let info = ipv6::classify(Some(s));
    let text = format!(
        "{}|{}|{}",
        info.category,
        info.isp.unwrap_or_default(),
        if info.privacy { "1" } else { "0" }
    );
    write_into(&text, buf, buf_len)
}
