package net.cat.engine.stun;

import net.cat.engine.model.Address;

import java.io.IOException;
import java.net.*;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.security.SecureRandom;
import java.util.Arrays;

/**
 * STUN 客户端，实现 RFC 3489 / RFC 5780 的核心报文处理。
 * 同步阻塞式 STUN 客户端，
 * 报文常量与解析逻辑保持逐字节一致。
 */
public final class StunClient {

    /* ---- RFC 5389 魔数：0x2112A442 ---- */
    public static final int MAGIC_COOKIE = 0x2112A442;
    private static final int MAGIC_COOKIE_XOR_PORT = 0xA442; // 554869826 & 0xFFFF
    private static final int BINDING_REQUEST = 0x0001;
    private static final short ATTR_MAPPED_ADDRESS = 1;
    private static final short ATTR_CHANGED_ADDRESS = (short) 0x802C; // 32812
    private static final short ATTR_XOR_MAPPED_ADDRESS = 0x0020; // 32
    private static final byte FAMILY_IPV4 = 1;

    private static final SecureRandom RANDOM = new SecureRandom();

    private final DatagramSocket socket;
    private final int defaultTimeoutMs;

    public StunClient(DatagramSocket socket, int defaultTimeoutMs) {
        this.socket = socket;
        this.defaultTimeoutMs = defaultTimeoutMs;
    }

    /**
     * 构造 Binding Request。changeIP/changePort 置位时写入 CHANGE-REQUEST(0x0003)。
     * 构造 Binding Request。
     */
    public static byte[] createBindingRequest(boolean changeIP, boolean changePort, byte[] suppliedTransactionId) {
        byte[] tx = suppliedTransactionId;
        if (tx == null) {
            tx = new byte[12];
            RANDOM.nextBytes(tx);
        }
        ByteBuffer buf = ByteBuffer.allocate(512).order(ByteOrder.BIG_ENDIAN);
        buf.putShort((short) BINDING_REQUEST); // 消息类型
        buf.putShort((short) 0);               // 消息长度，稍后回填
        buf.putInt(MAGIC_COOKIE);
        buf.put(tx);                           // 12 字节 transaction id
        int attrLen = 0;
        if (changeIP || changePort) {
            int flags = changeIP ? 4 : 0;
            if (changePort) flags |= 2;
            buf.putShort(ATTR_CHANGE_REQUEST);
            buf.putShort((short) 4);
            buf.putInt(flags);
            attrLen = 8;
        }
        buf.putShort(2, (short) attrLen); // 回填消息长度
        int pos = buf.position();
        return Arrays.copyOf(buf.array(), pos);
    }

    private static final short ATTR_CHANGE_REQUEST = 0x0003;

    /** 校验响应是否与请求事务 ID 匹配。 */
    public static boolean isMatchingResponse(byte[] data, byte[] transactionId) {
        if (data.length < 20) return false;
        if ((data[0] & 0xFF) != 0x01 || (data[1] & 0xFF) != 0x01) return false; // Binding Success
        byte[] cookie = {(byte) 0x21, (byte) 0x12, (byte) 0xA4, (byte) 0x42};
        for (int i = 0; i < 4; i++) if (data[4 + i] != cookie[i]) return false;
        if (transactionId == null || transactionId.length != 12) return false;
        for (int i = 0; i < 12; i++) if (data[8 + i] != transactionId[i]) return false;
        return true;
    }

    /**
     * 发送 Binding Request 并接收响应，返回映射/变更地址与 RTT。
     * 单次 RFC 5780 请求往返。
     */
    public StunResult request(String host, int port, boolean changeIP, boolean changePort, Integer timeoutMs) throws IOException {
        byte[] tx = new byte[12];
        RANDOM.nextBytes(tx);
        byte[] req = createBindingRequest(changeIP, changePort, tx);
        InetAddress target = InetAddress.getByName(host);
        long t0 = System.currentTimeMillis();
        socket.send(new DatagramPacket(req, req.length, target, port));
        int timeout = timeoutMs != null ? timeoutMs
                : ((changeIP && changePort) ? 6000 : 5000);
        socket.setSoTimeout(timeout);
        DatagramPacket resp = new DatagramPacket(new byte[2048], 2048);
        socket.receive(resp);
        int rtt = (int) (System.currentTimeMillis() - t0);
        byte[] data = Arrays.copyOfRange(resp.getData(), 0, resp.getLength());
        if (!isMatchingResponse(data, tx)) {
            return null; // 事务不匹配或不是成功响应
        }
        Parsed p = parseAttributes(data);
        Address from = new Address(resp.getAddress().getHostAddress(), resp.getPort());
        return new StunResult(p.mapped, p.changed, from, rtt);
    }

    /** 解析 STUN 属性：MAPPED / XOR-MAPPED / CHANGED / OTHER。 */
    public static Parsed parseAttributes(byte[] data) {
        Parsed out = new Parsed();
        if (data.length < 20) return out;
        ByteBuffer buf = ByteBuffer.wrap(data).order(ByteOrder.BIG_ENDIAN);
        short msgType = buf.getShort(0);
        if (msgType != (short) 0x0101) return out; // Binding Success Response
        int offset = 20;
        while (offset + 4 <= data.length) {
            int type = buf.getShort(offset) & 0xFFFF;
            int len = buf.getShort(offset + 2) & 0xFFFF;
            if (offset + 4 + len > data.length) break;
            if (len >= 8 && (data[offset + 5] & 0xFF) == FAMILY_IPV4) {
                int portField = buf.getShort(offset + 6) & 0xFFFF;
                int ipField = buf.getInt(offset + 8);
                if (type == ATTR_MAPPED_ADDRESS && out.mapped == null) {
                    out.mapped = new Address(plainIPv4(data, offset + 8), portField);
                } else if (type == ATTR_XOR_MAPPED_ADDRESS) {
                    // XOR-MAPPED-ADDRESS：端口 ^ (cookie>>>16)，IP ^ cookie
                    String ip = ipv4String(ipField ^ MAGIC_COOKIE);
                    out.mapped = new Address(ip, portField ^ MAGIC_COOKIE_XOR_PORT);
                } else if (type == ATTR_CHANGED_ADDRESS) {
                    out.changed = new Address(plainIPv4(data, offset + 8), portField);
                }
            }
            offset += (len + 7) & ~3; // 属性按 4 字节对齐
        }
        return out;
    }

    /** 解析结果容器。 */
    public static final class Parsed {
        public Address mapped;
        public Address changed;
    }

    private static String plainIPv4(byte[] data, int offset) {
        return (data[offset] & 0xFF) + "." + (data[offset + 1] & 0xFF) + "."
                + (data[offset + 2] & 0xFF) + "." + (data[offset + 3] & 0xFF);
    }

    private static String ipv4String(int value) {
        return String.format("%d.%d.%d.%d",
                (value >>> 24) & 0xFF, (value >>> 16) & 0xFF,
                (value >>> 8) & 0xFF, value & 0xFF);
    }

    public DatagramSocket getSocket() { return socket; }
}
