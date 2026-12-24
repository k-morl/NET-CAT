package net.cat.engine;

import net.cat.engine.ipv6.Ipv6Inspector;
import net.cat.engine.model.*;
import net.cat.engine.nat.NatClassifier;
import net.cat.engine.nat.NatDetector;
import net.cat.engine.stun.StunClient;
import net.cat.engine.stun.StunResult;
import net.cat.engine.stun.StunServer;

import java.util.List;

/** NET-CAT 命令行入口。 */
public final class Main {
    public static void main(String[] args) {
        String mode = args.length > 0 ? args[0] : "help";
        switch (mode) {
            case "self-test":
                selfTest();
                break;
            case "ipv6":
                ipv6();
                break;
            case "detect":
                detect(args.length > 1 ? args[1] : "stun.miwifi.com",
                       args.length > 2 ? Integer.parseInt(args[2]) : 3478);
                break;
            case "servers":
                for (StunServer s : StunServer.BUILTIN) System.out.println("  " + s);
                break;
            case "classify":
                if (args.length >= 3) {
                    MappingBehavior m = MappingBehavior.valueOf(args[1]);
                    FilteringBehavior f = FilteringBehavior.valueOf(args[2]);
                    NatClassifier.Classification c = NatClassifier.classify(m, f);
                    System.out.println(c + " -> " + c.toNATType());
                } else {
                    System.out.println("用法: classify <映射行为> <过滤行为>");
                }
                break;
            default:
                usage();
        }
    }

    private static void usage() {
        System.out.println("NET-CAT - NAT/IPv6 网络检测引擎");
        System.out.println("  self-test              运行内置算法自测（不依赖网络）");
        System.out.println("  detect [host] [port]   对指定 STUN 服务器执行 NAT 检测");
        System.out.println("  ipv6                   枚举本机 IPv6 并分类");
        System.out.println("  servers                列出内置 STUN 服务器");
        System.out.println("  classify <map> <filter> 查询 NAT 分类表");
    }

    private static void ipv6() {
        List<Ipv6Inspector.Ipv6Info> infos = Ipv6Inspector.enumerate();
        System.out.println("本机 IPv6 地址 (" + infos.size() + "):");
        for (Ipv6Inspector.Ipv6Info i : infos) System.out.println("  " + i);
        if (infos.isEmpty()) System.out.println("  (未检测到 IPv6 地址)");
    }

    private static void detect(String host, int port) {
        StunServer server = StunServer.custom(host, port);
        System.out.println("目标: " + server);
        System.out.println("正在检测，请稍候...");
        ResultShim.out(NatDetectorHolder.detect(server));
    }

    // 避免顶层导入冲突的轻量包装
    static final class NatDetectorHolder {
        static NatDetector.Result detect(StunServer s) {
            return new NatDetector().detect(s, NatDetector.getBestLocalIP());
        }
    }
    static final class ResultShim {
        static void out(NatDetector.Result r) { System.out.println(r); }
    }

    /** 不依赖网络的算法自测：验证 STUN 报文构造与 NAT 分类表。 */
    private static void selfTest() {
        int pass = 0, fail = 0;
        // 1) Binding Request 长度与魔数
        byte[] req = StunClient.createBindingRequest(false, false, null);
        if (req.length == 20 && req[0] == 0x00 && req[1] == 0x01
                && (req[4] & 0xFF) == 0x21 && (req[5] & 0xFF) == 0x12) {
            System.out.println("[PASS] STUN Binding Request 报文头");
            pass++;
        } else { System.out.println("[FAIL] STUN Binding Request 报文头"); fail++; }

        // 2) CHANGE-REQUEST 属性
        byte[] req2 = StunClient.createBindingRequest(true, true, new byte[12]);
        boolean changed = req2.length == 28 && (req2[20] & 0xFF) == 0x00
                && (req2[21] & 0xFF) == 0x03 && req2[27] == 6;
        if (changed) { System.out.println("[PASS] CHANGE-REQUEST(changeIP|changePort)"); pass++; }
        else { System.out.println("[FAIL] CHANGE-REQUEST(changeIP|changePort)"); fail++; }

        // 3) NAT 分类映射表
        pass += check("EII+EII -> NAT1",
              "NAT1", NatClassifier.classify(MappingBehavior.ENDPOINT_INDEPENDENT,
                                             FilteringBehavior.ENDPOINT_INDEPENDENT).getTraditionalClassification()) ? 1 : 0;
        pass += check("EII+AD -> NAT2",
              "NAT2", NatClassifier.classify(MappingBehavior.ENDPOINT_INDEPENDENT,
                                             FilteringBehavior.ADDRESS_DEPENDENT).getTraditionalClassification()) ? 1 : 0;
        pass += check("EII+APD -> NAT3",
              "NAT3", NatClassifier.classify(MappingBehavior.ENDPOINT_INDEPENDENT,
                                             FilteringBehavior.ADDRESS_AND_PORT_DEPENDENT).getTraditionalClassification()) ? 1 : 0;
        pass += check("APD+APD -> NAT4",
              "NAT4", NatClassifier.classify(MappingBehavior.ADDRESS_AND_PORT_DEPENDENT,
                                             FilteringBehavior.ADDRESS_AND_PORT_DEPENDENT).getTraditionalClassification()) ? 1 : 0;
        pass += check("DIRECT -> NAT0",
              "NAT0", NatClassifier.classify(MappingBehavior.DIRECT,
                                             FilteringBehavior.UNKNOWN).getTraditionalClassification()) ? 1 : 0;

        // 4) IPv6 运营商前缀
        Ipv6Inspector.Ipv6Info i = Ipv6Inspector.classify("240e:1234:5678::1");
        if ("中国电信".equals(i.isp)) { System.out.println("[PASS] IPv6 前缀 240e -> 中国电信"); pass++; }
        else { System.out.println("[FAIL] IPv6 前缀 240e -> 中国电信 (got " + i.isp + ")"); fail++; }

        int total = 8; // 2 STUN + 5 分类 + 1 IPv6
        System.out.println("\n结果: " + pass + " 通过, " + fail + " 失败 (共 " + total + ")");
        if (fail > 0) System.exit(1);
    }

    private static boolean check(String name, String expect, String actual) {
        if (expect.equals(actual)) { System.out.println("[PASS] " + name); return true; }
        System.out.println("[FAIL] " + name + " (期望 " + expect + ", 实际 " + actual + ")");
        return false;
    }
}
