package net.cat.engine.stun;

import net.cat.engine.model.Address;

/** STUN 绑定响应结果：映射地址、Other/Changed 地址、响应来源、RTT。 */
public final class StunResult {
    private final Address mappedAddress;
    private final Address changedAddress;
    private final Address responseFrom;
    private final int latencyMs;

    public StunResult(Address mappedAddress, Address changedAddress, Address responseFrom, int latencyMs) {
        this.mappedAddress = mappedAddress;
        this.changedAddress = changedAddress;
        this.responseFrom = responseFrom;
        this.latencyMs = latencyMs;
    }

    public Address getMappedAddress() { return mappedAddress; }
    public Address getChangedAddress() { return changedAddress; }
    public Address getResponseFrom() { return responseFrom; }
    public int getLatencyMs() { return latencyMs; }

    @Override
    public String toString() {
        return "StunResult{mapped=" + mappedAddress + ", changed=" + changedAddress
                + ", from=" + responseFrom + ", rtt=" + latencyMs + "ms}";
    }
}
