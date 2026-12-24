package net.cat.engine.ipv6;

import java.net.*;
import java.util.*;

/**
 * IPv6 地址检查器：本地枚举 IPv6、识别运营商前缀、隐私地址与 ULA。
 * 前缀表依据中国主要运营商 IPv6 地址分配
 * （"2400","2401","2408","2409","240e","2001:250","2001:cc0"）。
 */
public final class Ipv6Inspector {

    /** 中国主要运营商 IPv6 前缀。 */
    public static final Map<String, String> ISP_PREFIXES;
    static {
        Map<String, String> m = new LinkedHashMap<>();
        m.put("240e:", "中国电信");
        m.put("2408:", "中国联通");
        m.put("2409:", "中国移动");
        m.put("2400:", "中国联通/教育网");
        m.put("2401:", "中国移动");
        m.put("2001:250:", "中国科技网(CSTNET)");
        m.put("2001:cc0:", "中国教育和科研网(CERNET)");
        ISP_PREFIXES = Collections.unmodifiableMap(m);
    }

    public static final class Ipv6Info {
        public final String address;
        public final String category;   // global / unique-local / link-local / unknown
        public final String isp;
        public final boolean privacy;   // 是否为临时隐私地址

        public Ipv6Info(String address, String category, String isp, boolean privacy) {
            this.address = address;
            this.category = category;
            this.isp = isp;
            this.privacy = privacy;
        }

        @Override
        public String toString() {
            return address + "  [" + category + (isp == null ? "" : " / " + isp)
                    + (privacy ? " / 临时隐私地址" : "") + "]";
        }
    }

    /** 枚举本机全部 IPv6 地址并分类。 */
    public static List<Ipv6Info> enumerate() {
        List<Ipv6Info> out = new ArrayList<>();
        try {
            Enumeration<NetworkInterface> nics = NetworkInterface.getNetworkInterfaces();
            while (nics != null && nics.hasMoreElements()) {
                NetworkInterface nic = nics.nextElement();
                Enumeration<InetAddress> addrs = nic.getInetAddresses();
                while (addrs.hasMoreElements()) {
                    InetAddress a = addrs.nextElement();
                    if (!(a instanceof Inet6Address)) continue;
                    String ip = a.getHostAddress();
                    Ipv6Info info = classify(ip);
                    out.add(info);
                }
            }
        } catch (SocketException ignored) {
        }
        return out;
    }

    /** 按前缀判定地址类别与运营商。 */
    public static Ipv6Info classify(String address) {
        if (address == null) return new Ipv6Info("", "unknown", null, false);
        String lower = address.toLowerCase(Locale.ROOT);
        String category;
        if (lower.startsWith("fe80")) category = "link-local";
        else if (lower.startsWith("fc") || lower.startsWith("fd")) category = "unique-local";
        else if (lower.startsWith("ff")) category = "multicast";
        else if (lower.equals("0:0:0:0:0:0:0:1") || lower.equals("::1")) category = "loopback";
        else category = "global";

        String isp = null;
        if ("global".equals(category)) {
            for (Map.Entry<String, String> e : ISP_PREFIXES.entrySet()) {
                if (lower.startsWith(e.getKey())) { isp = e.getValue(); break; }
            }
        }
        // EUI-64 地址含 "ff:fe" 标记；隐私地址通常没有
        boolean privacy = "global".equals(category) && !lower.contains("ff:fe");
        return new Ipv6Info(address, category, isp, privacy);
    }
}
