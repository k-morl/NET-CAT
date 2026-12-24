//! JNI 导出层：Java_net_cat_engine_RustCore_*
//! 使用 jni-sys 提供的标准 JNIEnv 函数表，签名由 javac -h 生成。
//! 见 jni/build/net_cat_engine_RustCore.h

use crate::model::DetectionProtocol;
use crate::{best_local_ip, classify, detect, detect_ex, ipv6, version, StunServer};
use jni_sys::{jboolean, jclass, jint, jstring, JNIEnv, JNI_FALSE, JNI_TRUE};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

/// 从 JNI jstring 读取为 Rust String（JNI 用修改版 UTF-8，这里按 UTF-8 处理）。
unsafe fn from_jstring(env: *mut JNIEnv, s: jstring) -> String {
    if s.is_null() {
        return String::new();
    }
    let get = (**env).v1_1.GetStringUTFChars;
    let release = (**env).v1_1.ReleaseStringUTFChars;
    let ptr = get(env, s, std::ptr::null_mut());
    if ptr.is_null() {
        return String::new();
    }
    let out = CStr::from_ptr(ptr).to_string_lossy().into_owned();
    release(env, s, ptr);
    out
}

/// Rust String -> JNI jstring。
unsafe fn to_jstring(env: *mut JNIEnv, s: &str) -> jstring {
    let new = (**env).v1_1.NewStringUTF;
    let c = CString::new(s).unwrap_or_else(|_| CString::new("").unwrap());
    new(env, c.as_ptr() as *const c_char)
}

#[no_mangle]
pub unsafe extern "C" fn Java_net_cat_engine_RustCore_version(
    env: *mut JNIEnv,
    _class: jclass,
) -> jstring {
    to_jstring(env, version())
}

#[no_mangle]
pub unsafe extern "C" fn Java_net_cat_engine_RustCore_isVip(
    _env: *mut JNIEnv,
    _class: jclass,
) -> jboolean {
    if crate::is_vip() { JNI_TRUE } else { JNI_FALSE }
}

#[no_mangle]
pub unsafe extern "C" fn Java_net_cat_engine_RustCore_checkDailyLimit(
    _env: *mut JNIEnv,
    _class: jclass,
    count: jint,
) -> jboolean {
    if crate::check_daily_limit(count) { JNI_TRUE } else { JNI_FALSE }
}

#[no_mangle]
pub unsafe extern "C" fn Java_net_cat_engine_RustCore_classify(
    _env: *mut JNIEnv,
    _class: jclass,
    mapping: jint,
    filtering: jint,
) -> jint {
    use crate::model::{FilteringBehavior, MappingBehavior};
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

#[no_mangle]
pub unsafe extern "C" fn Java_net_cat_engine_RustCore_detect(
    env: *mut JNIEnv,
    _class: jclass,
    host: jstring,
    port: jint,
) -> jstring {
    let host_str = if host.is_null() {
        "stun.miwifi.com".to_string()
    } else {
        from_jstring(env, host)
    };
    let server = StunServer::custom(&host_str, port as u16);
    let local = best_local_ip();
    let result = detect(&server, local.as_ref());
    to_jstring(env, &result.to_string())
}

/// 指定协议检测：protocol 0=RFC3489 1=RFC5780。
#[no_mangle]
pub unsafe extern "C" fn Java_net_cat_engine_RustCore_detectWithProtocol(
    env: *mut JNIEnv,
    _class: jclass,
    host: jstring,
    port: jint,
    protocol: jint,
) -> jstring {
    let host_str = if host.is_null() {
        "stun.miwifi.com".to_string()
    } else {
        from_jstring(env, host)
    };
    let server = StunServer::custom(&host_str, port as u16);
    let local = best_local_ip();
    let p = if protocol == 0 {
        DetectionProtocol::Rfc3489
    } else {
        DetectionProtocol::Rfc5780
    };
    let result = detect_ex(&server, local.as_ref(), p);
    to_jstring(env, &result.to_string())
}

#[no_mangle]
pub unsafe extern "C" fn Java_net_cat_engine_RustCore_ipv6Classify(
    env: *mut JNIEnv,
    _class: jclass,
    address: jstring,
) -> jstring {
    let s = if address.is_null() {
        String::new()
    } else {
        from_jstring(env, address)
    };
    let info = ipv6::classify(Some(&s));
    let text = format!(
        "{}|{}|{}",
        info.category,
        info.isp.unwrap_or_default(),
        if info.privacy { "1" } else { "0" }
    );
    to_jstring(env, &text)
}
