package net.cat.engine.model;

/** NAT 映射行为：端点无关 / 地址相关 / 地址端口相关。 */
public enum MappingBehavior {
    DIRECT,                      // 本机公网 IP，无 NAT
    ENDPOINT_INDEPENDENT,        // 端点无关映射
    ADDRESS_DEPENDENT,           // 地址相关映射
    ADDRESS_AND_PORT_DEPENDENT,  // 地址+端口相关映射
    UNSUPPORTED_SERVER,          // 服务器不支持 RFC5780
    FAILED,                      // 检测失败
    UNKNOWN;                     // 未检测

    public boolean isDetermined() {
        return this == DIRECT || this == ENDPOINT_INDEPENDENT
                || this == ADDRESS_DEPENDENT || this == ADDRESS_AND_PORT_DEPENDENT;
    }
}
