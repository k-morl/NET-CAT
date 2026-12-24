package net.cat.engine.nat;

import net.cat.engine.model.*;

/**
 * NAT 行为分类器：把映射行为 × 过滤行为映射到传统 NAT0~NAT4 分类。
 * 依据 RFC 5780 映射行为与过滤行为组合分类。
 *
 * 关键判定（与原实现一致）：
 *   DIRECT                                   -> NAT0
 *   endpoint-independent + endpoint-independent -> NAT1
 *   endpoint-independent + address-dependent   -> NAT2
 *   endpoint-independent + addr+port-dependent -> NAT3
 *   addr+port-dependent    + addr+port-dependent -> NAT4
 *   其余组合 -> no_direct_equivalent（无传统等价类型）
 */
public final class NatClassifier {

    public static final class Classification {
        private final String combination;          // 1~9 的组合编号
        private final String traditionalClassification; // NAT0~NAT4 / 其他
        public Classification(String combination, String traditionalClassification) {
            this.combination = combination;
            this.traditionalClassification = traditionalClassification;
        }
        public String getCombination() { return combination; }
        public String getTraditionalClassification() { return traditionalClassification; }

        /** 把传统分类转成 NATType 枚举。 */
        public NATType toNATType() {
            switch (traditionalClassification) {
                case "NAT0": return NATType.NO_NAT;
                case "NAT1": return NATType.FULL_CONE;
                case "NAT2": return NATType.RESTRICTED_CONE;
                case "NAT3": return NATType.PORT_RESTRICTED_CONE;
                case "NAT4": return NATType.SYMMETRIC;
                default: return NATType.UNKNOWN;
            }
        }

        @Override
        public String toString() {
            return "Classification{combination=" + combination
                    + ", traditional=" + traditionalClassification + '}';
        }
    }

    public static Classification classify(MappingBehavior mapping, FilteringBehavior filtering) {
        if (mapping == null || filtering == null) {
            return new Classification("undetermined", "undetermined");
        }
        if (mapping == MappingBehavior.DIRECT) {
            return new Classification("direct", "NAT0");
        }
        // 组合编号表
        int n;
        if (mapping == MappingBehavior.ENDPOINT_INDEPENDENT) {
            if (filtering == FilteringBehavior.ENDPOINT_INDEPENDENT) n = 1;
            else if (filtering == FilteringBehavior.ADDRESS_DEPENDENT) n = 2;
            else if (filtering == FilteringBehavior.ADDRESS_AND_PORT_DEPENDENT) n = 3;
            else return new Classification("undetermined", "undetermined");
        } else if (mapping == MappingBehavior.ADDRESS_DEPENDENT) {
            if (filtering == FilteringBehavior.ENDPOINT_INDEPENDENT) n = 4;
            else if (filtering == FilteringBehavior.ADDRESS_DEPENDENT) n = 5;
            else if (filtering == FilteringBehavior.ADDRESS_AND_PORT_DEPENDENT) n = 6;
            else return new Classification("undetermined", "undetermined");
        } else if (mapping == MappingBehavior.ADDRESS_AND_PORT_DEPENDENT) {
            if (filtering == FilteringBehavior.ENDPOINT_INDEPENDENT) n = 7;
            else if (filtering == FilteringBehavior.ADDRESS_DEPENDENT) n = 8;
            else if (filtering == FilteringBehavior.ADDRESS_AND_PORT_DEPENDENT) n = 9;
            else return new Classification("undetermined", "undetermined");
        } else {
            return new Classification("undetermined", "undetermined");
        }

        String traditional;
        switch (n) {
            case 1: traditional = "NAT1"; break;
            case 2: traditional = "NAT2"; break;
            case 3: traditional = "NAT3"; break;
            case 9: traditional = "NAT4"; break;
            default: traditional = "no_direct_equivalent";
        }
        return new Classification(String.valueOf(n), traditional);
    }
}
