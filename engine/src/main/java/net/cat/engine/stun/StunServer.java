package net.cat.engine.stun;

/** STUN 服务器定义。 */
public final class StunServer {
    private final String name;
    private final String host;
    private final int port;
    private final boolean vip;

    public StunServer(String name, String host, int port, boolean vip) {
        this.name = name;
        this.host = host;
        this.port = port;
        this.vip = vip;
    }

    public String getName() { return name; }
    public String getHost() { return host; }
    public int getPort() { return port; }
    public boolean isVip() { return vip; }

    /** 内置服务器清单。 */
    public static final StunServer[] BUILTIN = {
        new StunServer("MiWifi(小米)", "stun.miwifi.com", 3478, false),
        new StunServer("Hot-Chilli", "stun.hot-chilli.net", 3478, false),
        new StunServer("VoIPBuster", "stun.voipbuster.com", 3478, false),
        new StunServer("Telnyx", "stun.telnyx.com", 3478, false),
        new StunServer("MaoFan(会员服)", "stun6.gou.fan", 3478, true),
    };

    public static StunServer custom(String host, int port) {
        return new StunServer("自定义", host, port, false);
    }

    @Override
    public String toString() { return name + " [" + host + ":" + port + "]"; }
}
