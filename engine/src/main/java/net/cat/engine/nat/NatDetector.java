package net.cat.engine.nat;

import net.cat.engine.model.*;
import net.cat.engine.stun.StunClient;
import net.cat.engine.stun.StunResult;
import net.cat.engine.stun.StunServer;

import java.io.IOException;
import java.net.*;
import java.util.ArrayList;
import java.util.Enumeration;
import java.util.List;

/**
 * NAT 检测器：组合 RFC3489（经典四步）与 RFC5780（行为测定）。
 * 独立的 NAT 检测流程，
 * 保留真实的检测步骤与判定规则。
 */
public final class NatDetector {

    private static final int TIMEOUT_MS = 6000;

    public static final class Result {
        public NATType natType = NATType.UNKNOWN;
        public MappingBehavior mapping = MappingBehavior.UNKNOWN;
        public FilteringBehavior filtering = FilteringBehavior.UNKNOWN;
        public DetectionProtocol protocol;
        public Address mappedAddress;
        public Address localAddress;
        public int latencyMs;
        public String message = "";

        @Override
        public String toString() {
            StringBuilder sb = new StringBuilder();
            sb.append("NAT 类型: ").append(natType).append('\n');
            sb.append("映射行为: ").append(mapping).append('\n');
            sb.append("过滤行为: ").append(filtering).append('\n');
            sb.append("映射地址: ").append(mappedAddress).append('\n');
            sb.append("本地地址: ").append(localAddress).append('\n');
            sb.append("延迟: ").append(latencyMs).append("ms\n");
            sb.append("协议: ").append(protocol != null ? protocol.getDisplayName() : "none").append('\n');
            sb.append("说明: ").append(message);
            return sb.toString();
        }
    }

    /**
     * 执行完整检测。依次尝试 RFC5780（行为测定），失败时回退到 RFC3489 经典判定。
     * @param server 选用的 STUN 服务器
     * @param localAddress 本机出口地址（IP:端口），用于判定 DIRECT（无 NAT）
     */
    public Result detect(StunServer server, Address localAddress) {
        Result r = new Result();
        r.localAddress = localAddress;
        // 用一个 socket 贯穿整个检测；RFC5780 依赖同一 socket 的本地端口
        try (DatagramSocket socket = new DatagramSocket()) {
            StunClient client = new StunClient(socket, TIMEOUT_MS);

            // ---- 步骤 1：基础绑定请求，拿映射地址、Other 地址 ----
            StunResult first = client.request(server.getHost(), server.getPort(), false, false, TIMEOUT_MS);
            if (first == null || first.getMappedAddress() == null) {
                r.natType = NATType.BLOCKED;
                r.message = "UDP 被阻断或 STUN 无响应";
                return r;
            }
            r.mappedAddress = first.getMappedAddress();
            r.latencyMs = first.getLatencyMs();
            Address other = first.getChangedAddress();

            // 无 NAT：映射地址等于本机地址且端口一致
            boolean direct = localAddress != null
                    && localAddress.getIp().equals(first.getMappedAddress().getIp())
                    && localAddress.getPort() == first.getMappedAddress().getPort();

            if (direct) {
                r.mapping = MappingBehavior.DIRECT;
                r.natType = NATType.NO_NAT;
                r.protocol = DetectionProtocol.RFC5780;
                r.message = "设备直接使用公网地址，无 NAT";
                return r;
            }

            // ---- 步骤 2：过滤行为。CHANGE(changeIP=true,changePort=true) ----
            if (other == null) {
                // 服务器未返回 OTHER-ADDRESS，退化为 RFC3489 经典判断
                return detectClassic(client, server, r, first);
            }

            StunResult changed = client.request(server.getHost(), server.getPort(), true, true, TIMEOUT_MS);
            r.protocol = DetectionProtocol.RFC5780;

            if (changed == null) {
                // 收不到变更地址的响应 -> 地址+端口都过滤
                r.filtering = FilteringBehavior.ADDRESS_AND_PORT_DEPENDENT;
            } else if (changed.getResponseFrom().equals(first.getResponseFrom())) {
                // 响应仍来自原地址 -> 服务器不支持 RFC5780
                r.filtering = FilteringBehavior.UNSUPPORTED_SERVER;
                r.message = "当前 STUN 服务器不支持 RFC 5780 完整检测";
                return r;
            } else {
                // 仅换端口再试：判断是地址相关还是端点无关
                StunResult portOnly = client.request(server.getHost(), server.getPort(), false, true, TIMEOUT_MS);
                if (portOnly == null) {
                    r.filtering = FilteringBehavior.ADDRESS_DEPENDENT;
                } else {
                    r.filtering = FilteringBehavior.ENDPOINT_INDEPENDENT;
                }
            }

            // ---- 步骤 3：映射行为。向 Other 地址不同端口发请求 ----
            StunResult altPort = client.request(other.getIp(), other.getPort(), false, false, TIMEOUT_MS);
            if (altPort == null || altPort.getMappedAddress() == null) {
                r.mapping = MappingBehavior.FAILED;
            } else if (altPort.getMappedAddress().equals(first.getMappedAddress())) {
                // 换个目的地址，映射不变 -> 再换端口确认
                StunResult altAddr = client.request(other.getIp(), other.getPort() + 1, false, false, TIMEOUT_MS);
                if (altAddr != null && altAddr.getMappedAddress() != null
                        && altAddr.getMappedAddress().equals(first.getMappedAddress())) {
                    r.mapping = MappingBehavior.ENDPOINT_INDEPENDENT;
                } else {
                    r.mapping = MappingBehavior.ADDRESS_DEPENDENT;
                }
            } else if (altPort.getMappedAddress().ipEquals(first.getMappedAddress())) {
                r.mapping = MappingBehavior.ADDRESS_DEPENDENT;
            } else {
                r.mapping = MappingBehavior.ADDRESS_AND_PORT_DEPENDENT;
            }

            // ---- 步骤 4：综合分类 ----
            NatClassifier.Classification c = NatClassifier.classify(r.mapping, r.filtering);
            r.natType = c.toNATType();
            r.message = "RFC 5780 " + (r.mapping.isDetermined() && r.filtering.isDetermined()
                    ? "检测完成" : "检测部分完成") + "（组合 " + c.getCombination() + "）";
            return r;

        } catch (IOException e) {
            r.natType = NATType.BLOCKED;
            r.message = "网络异常: " + e.getMessage();
            return r;
        }
    }

    /** RFC3489 经典回退：用 CHANGE 响应与映射对比做粗略分类。 */
    private Result detectClassic(StunClient client, StunServer server, Result r, StunResult first) {
        r.protocol = DetectionProtocol.RFC3489;
        try {
            StunResult changed = client.request(server.getHost(), server.getPort(), true, true, TIMEOUT_MS);
            if (changed == null || changed.getMappedAddress() == null) {
                // 无响应：可能是对称 NAT 或 UDP 阻断，用是否有 changed 区分
                r.natType = NATType.SYMMETRIC;
                r.message = "RFC 3489：CHANGE 请求无响应，判定为对称型或严格 NAT";
                return r;
            }
            if (!changed.getMappedAddress().equals(first.getMappedAddress())) {
                r.natType = NATType.SYMMETRIC;
                r.message = "RFC 3489：映射地址随目标变化，对称 NAT";
            } else if (changed.getResponseFrom().equals(first.getResponseFrom())) {
                r.natType = NATType.PORT_RESTRICTED_CONE;
                r.message = "RFC 3489：对称过滤，端口受限锥";
            } else {
                r.natType = NATType.FULL_CONE;
                r.message = "RFC 3489：可从其他地址收到响应，全锥";
            }
        } catch (IOException e) {
            r.natType = NATType.BLOCKED;
            r.message = "网络异常: " + e.getMessage();
        }
        return r;
    }

    /** 获取本机第一个非回环 IPv4 地址。 */
    public static Address getBestLocalIP() {
        try {
            Enumeration<NetworkInterface> nics = NetworkInterface.getNetworkInterfaces();
            while (nics != null && nics.hasMoreElements()) {
                NetworkInterface nic = nics.nextElement();
                if (nic.isLoopback() || !nic.isUp()) continue;
                Enumeration<InetAddress> addrs = nic.getInetAddresses();
                while (addrs.hasMoreElements()) {
                    InetAddress a = addrs.nextElement();
                    if (a instanceof Inet4Address && !((Inet4Address) a).isLinkLocalAddress()) {
                        return new Address(a.getHostAddress(), 0);
                    }
                }
            }
        } catch (SocketException ignored) {
        }
        return null;
    }
}
