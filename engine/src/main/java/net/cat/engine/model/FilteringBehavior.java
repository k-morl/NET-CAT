package net.cat.engine.model;

/** NAT 过滤行为。 */
public enum FilteringBehavior {
    ENDPOINT_INDEPENDENT,
    ADDRESS_DEPENDENT,
    ADDRESS_AND_PORT_DEPENDENT,
    UNSUPPORTED_SERVER,
    UNKNOWN;

    public boolean isDetermined() {
        return this == ENDPOINT_INDEPENDENT || this == ADDRESS_DEPENDENT
                || this == ADDRESS_AND_PORT_DEPENDENT;
    }
}
