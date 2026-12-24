package net.cat.engine.ipv6;

/** IPv6 公网出口查询端点。 */
public final class Ipv6Endpoints {
    public static final String[] IPV4_ONLY = {
        "https://api.ip.sb/geoip",
        "https://ip.sb",
        "http://whois.pconline.com.cn/ipJson.jsp?json=true",
    };
    public static final String[] IPV6_ONLY = {
        "https://api-ipv6.ip.sb/ip",
        "https://api6.ipify.org",
        "https://6.ipw.cn",
        "http://6.ipw.cn",
        "http://api-ipv6.ip.sb/ip",
        "http://api6.ipify.org",
    };
    public static final String USER_AGENT =
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 "
        + "(KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36";
    private Ipv6Endpoints() {}
}
