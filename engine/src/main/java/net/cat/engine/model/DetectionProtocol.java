package net.cat.engine.model;

/** 检测所用协议。 */
public enum DetectionProtocol {
    RFC3489("RFC 3489"),
    RFC5780("RFC 5780");

    private final String displayName;
    DetectionProtocol(String displayName) { this.displayName = displayName; }
    public String getDisplayName() { return displayName; }
}
