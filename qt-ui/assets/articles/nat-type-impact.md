# NAT类型对打洞的影响

在 P2P 组网、在线游戏或远程访问 NAS 时，NAT 类型决定了你的连接顺畅程度。

## 什么是 NAT 打洞？

NAT 打洞（Hole Punching）是一种允许位于 NAT 后面的两个端点建立直接点对点（P2P）连接的技术。


#### NAT打洞

NAT 打洞技术基本都是基于UDP协议的，STUN协议是一个专门帮助位于NAT后的网络设备进行点对点连接（打洞）的，要求如下：

![NAT类型打洞参考图](nat_compatibility_chart)


简单总结能实现点对点通信的条件：位于NAT后的设备，NAT类型要：**A＋B ≤ 6** 才可以实现NAT穿越。

## 核心法则解读

1. **Full Cone (NAT 1)**：最宽松。它可以轻易与任何类型的 NAT 建立连接。
2. **Restricted Cone (NAT 2)**：良好。兼容性仅次于 NAT 1，它可以与大多数 NAT 类型互通，体验非常接近 Full Cone。
3. **Port Restricted (NAT 3)**：一般。这是最常见的类型，能与 NAT 1、NAT 2 普通互通；但如果双方都是 NAT 3，则需要双方“同时打洞”才能成功；遇到 NAT 4 则极大概率失败。
4. **Symmetric (NAT 4)**：最严格。如果双方都是 NAT 4，则无法实现直接打洞，必须依靠服务器中转。





