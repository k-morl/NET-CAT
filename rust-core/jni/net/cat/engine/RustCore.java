package net.cat.engine;

/**
 * Rust core 的 JNI 桥接层。
 * UI 与原检测逻辑完全不动；本类提供 Rust 引擎的直接调用入口，
 * 供后续接管检测后端或独立功能调用。
 */
public final class RustCore {
    static {
        System.loadLibrary("netcat_core");
    }

    private RustCore() {}

    /** core 版本。 */
    public static native String version();

    /** 会员状态（恒 true）。 */
    public static native boolean isVip();

    /** 每日次数是否放行。 */
    public static native boolean checkDailyLimit(int count);

    /** NAT 分类：mapping/filtering 整数编码 -> 0=NAT0..4=NAT4, -1=无等价。 */
    public static native int classify(int mapping, int filtering);

    /** 执行检测（自动协议），返回可读结果。host 可为 null 使用默认服务器。 */
    public static native String detect(String host, int port);

    /** 指定协议执行检测：0=RFC3489 1=RFC5780。 */
    public static native String detectWithProtocol(String host, int port, int protocol);

    /** IPv6 分类，返回 "category|isp|privacy"。 */
    public static native String ipv6Classify(String address);
}
