package net.cat.engine.model;

/**
 * NAT 类型枚举。
 * rawValue = 英文原始名，shortName = 界面短名 NAT0~NAT4。
 */
public enum NATType {
    NO_NAT("Open Internet", "NAT0"),
    FULL_CONE("Full Cone", "NAT1"),
    RESTRICTED_CONE("Restricted Cone", "NAT2"),
    PORT_RESTRICTED_CONE("Port Restricted Cone", "NAT3"),
    SYMMETRIC("Symmetric", "NAT4"),
    UNKNOWN("Unknown", "Unknown"),
    BLOCKED("UDP Blocked", "Blocked");

    private final String rawValue;
    private final String shortName;

    NATType(String rawValue, String shortName) {
        this.rawValue = rawValue;
        this.shortName = shortName;
    }

    public String getRawValue() { return rawValue; }
    public String getShortName() { return shortName; }

    @Override
    public String toString() { return shortName + " (" + rawValue + ")"; }
}
