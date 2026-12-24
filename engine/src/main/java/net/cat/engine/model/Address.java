package net.cat.engine.model;

/** IP + 端口的不可变地址对。 */
public final class Address {
    private final String ip;
    private final int port;

    public Address(String ip, int port) { this.ip = ip; this.port = port; }
    public String getIp() { return ip; }
    public int getPort() { return port; }

    public boolean ipEquals(Address o) {
        return o != null && ip != null && ip.equals(o.ip);
    }

    @Override
    public boolean equals(Object o) {
        if (this == o) return true;
        if (!(o instanceof Address)) return false;
        Address a = (Address) o;
        return port == a.port && (ip == null ? a.ip == null : ip.equals(a.ip));
    }

    @Override
    public int hashCode() { return 31 * (ip == null ? 0 : ip.hashCode()) + port; }

    @Override
    public String toString() { return ip + ":" + port; }
}
