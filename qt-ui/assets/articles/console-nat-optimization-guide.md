# 游戏主机 NAT 类型与优化指南

PlayStation、Xbox 和 Nintendo Switch 都有自己的 NAT 检测功能，但它们的结果与 **Full Cone、Restricted Cone、Port Restricted Cone、Symmetric** 这四种传统分类并不是同一套标准。

三大平台更关心 **能否顺利连接其他玩家**，RFC 3489 则描述家庭网络底层的传统 NAT 类型。为了弄清它们之间的关系，我们让同一网络依次工作在 NAT0～NAT4，并分别运行三台主机的网络测试。

## 三大平台实测

### PlayStation

![PlayStation NAT3 实测](https://pic2.zhimg.com/v2-cb166d572e332d48385222ab98d6827b_1440w.jpg)

▲ Port Restricted Cone（NAT3）环境下，PlayStation 仍显示 Type 2。

- **NAT0 公网直连：Type 1**
- **NAT1 Full Cone：Type 2**
- **NAT2 Restricted Cone：Type 2**
- **NAT3 Port Restricted Cone：Type 2**
- **NAT4 Symmetric：Type 3**

PlayStation 可以通过 PPPoE 拨号直接获得公网地址，因此 NAT0 能够实际测试。结果也说明：**Type 2 并不等于网络受限**，只要经过家庭路由器，即使是 Full Cone，通常仍显示 Type 2。

### Xbox

![Xbox NAT3 实测](https://picx.zhimg.com/v2-02f18b02b7f699af0e2d5b086851fe47_1440w.jpg)

▲ Port Restricted Cone（NAT3）环境下，Xbox 显示 Moderate（中等）。

- **NAT0 公网直连：无法实测，预估 Open**
- **NAT1 Full Cone：Open**
- **NAT2 Restricted Cone：Open**
- **NAT3 Port Restricted Cone：Moderate**
- **NAT4 Symmetric：Strict**

Xbox 没有 PPPoE 拨号入口，无法让主机直接完成 NAT0 实测。按照连接开放程度，NAT0 的预估结果与 NAT1 相同，均为 **Open**。

### Nintendo Switch

![Switch NAT3 实测](https://pic2.zhimg.com/80/v2-bf01a0fceeb93d607fcfcc2ceecc4d95_1440w.webp)

▲ Port Restricted Cone（NAT3）环境下，Switch 实测为 B。

- **NAT0 公网直连：无法实测，预估 A**
- **NAT1 Full Cone：A**
- **NAT2 Restricted Cone：A**
- **NAT3 Port Restricted Cone：B/C**
- **NAT4 Symmetric：D/F**

Switch 同样没有 PPPoE 拨号入口，因此 NAT0 无法实际测试，按开放程度预估为 **A**。Switch 更看重实际 P2P 兼容性，同一种传统 NAT 也可能因路由器和运营商环境得到不同字母。

> 以上是同一测试条件下得到的近似对应关系，并非三家平台发布的官方换算标准。主机固件、路由器、运营商和对方玩家的网络都可能影响最终结果。

## 实测对应关系

![传统 NAT 与主机平台对应关系](ConsoleNATMappingTable)

NAT0 需要设备直接获得公网地址。PlayStation 可以通过拨号实测为 **Type 1**；Xbox 和 Switch 没有拨号入口，表中的 **Open\*** 与 **A\*** 是根据其开放程度与 NAT1 相当作出的预估。

正常家庭网络不必追求 PlayStation Type 1。更实际的目标是：**PlayStation Type 2、Xbox Open、Switch A 或 B**。只有平台结果严格，并且确实出现无法建房、邀请、语音或 P2P 联机问题时，才需要继续优化。

## PlayStation 优化要点

- **Type 2 通常无需优化。** 它表示通过路由器连接，是家庭网络最常见的正常结果。
- Type 3 或 Remote Play 失败时，先检查 **双重 NAT**，再检查 **公网 IPv4 和 UPnP**。
- PlayStation 官方说明 Remote Play 会使用 UDP 8572；只有该功能异常时，再针对它检查防火墙和端口。
- 不要为了 Type 1 把主机直接暴露到公网，它不会自动降低游戏服务器延迟。

## Xbox 优化要点

- **Open 是理想目标。** Moderate 若联机、语音和邀请正常，也不必反复修改网络。
- 出现 **Double NAT detected** 时，优先将光猫改桥接，或把下级路由器改成 AP 模式，只保留一层 NAT。
- 出现 **UPnP not successful** 时，更新路由器固件，重新开启 UPnP，并确认没有重复的手动端口规则。
- 家中有多台 Xbox 时优先使用 UPnP，不要把同一组固定端口同时转发给多台设备。

## Nintendo Switch 优化要点

- **A、B 都适合大多数联机。** Nintendo 官方把 A 视为最适合 P2P，B 也能兼容大多数类型。
- **C** 可能难以连接更严格的玩家；**D** 通常只能连接 A；**F** 基本无法完成 P2P 通信。
- Switch 的结果也受对方 NAT 影响，只连不上某一位好友时，双方都应测试网络。
- 优先处理双重 NAT、公网 IPv4 和 UPnP。Nintendo 官方排障可能在最后阶段建议 DMZ 或大范围端口转发，但这不应作为默认设置。
- NAT 已是 A/B 仍卡顿时，应检查 Wi-Fi、丢包和线路；有条件可使用底座网口。

## Steam 与 Steam Deck

**Steam 没有统一的 NAT Type 标签**，应按实际功能排查：

- 某款游戏无法建房或加入时，查看该游戏官方的服务器与端口要求。
- 语音、P2P 或 Remote Play 异常时，检查系统防火墙、双重 NAT、CGNAT 和 Valve 官方端口清单。
- 先允许 Steam 通过系统防火墙，再按故障配置最小端口范围，不要一次开放全部端口。
- Steam Deck 可先用扩展坞网线测试，排除 Wi-Fi 干扰后再判断 NAT。

## 通用优化顺序

1. **排除无线问题：** 用网线测试，并重启光猫、路由器和主机。
2. **消除 Double NAT：** 光猫桥接，或下级路由改 AP 模式。
3. **确认 CGNAT：** 对比路由器 WAN 地址和 My NAT 公网 IP。
4. **优先开启 UPnP：** 修改后重新检测主机和传统 NAT 类型。
5. **最后才做端口转发：** 只使用平台或具体游戏官方要求的端口。
6. **谨慎使用 DMZ：** 仅用于短期定位，测试后应关闭。

**每次只修改一项设置。** 同时观察传统 NAT 检测、主机网络测试和实际联机是否改善。NAT 类型改善但延迟不变是正常的：NAT 主要影响连接能否建立，延迟更多取决于线路、距离、拥塞和游戏服务器。

## 官方参考资料

- [PlayStation：设置互联网连接](https://www.playstation.com/en-us/support/connectivity/internet-connect-playstation/)
- [PlayStation：Remote Play 连接排障](https://www.playstation.com/en-us/support/games/ps4-remote-play-connection-troubleshooting/)
- [Xbox：Double NAT detected](https://support.xbox.com/en-US/help/hardware-network/connect-network/double-nat-detected)
- [Xbox：UPnP not successful](https://support.xbox.com/en-US/help/hardware-network/connect-network/upnp-not-successful)
- [Nintendo：NAT 相关排障](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22455/)
- [Nintendo：无法与其他玩家联机](https://en-americas-support.nintendo.com/app/answers/detail/a_id/22541/)
- [Steam：路由器排障](https://help.steampowered.com/en/faqs/view/46D2-B5B1-F0B9-B867)
- [Steam：所需端口](https://help.steampowered.com/en/faqs/view/2EA8-4D75-DA21-31EB)
