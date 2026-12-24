# NET-CAT

NET-CAT 是一个跨平台的 NAT / IPv6 网络检测工具。核心检测算法以 Rust 实现，提供 C ABI 与 JNI 接口；上层同时提供 Qt 6 (C++/QML) 安卓客户端、PySide6/QML 桌面预览界面，以及一份等价的纯 Java 参考引擎。

## 功能

- **NAT 类型检测**：同时支持 RFC 3489（经典 NAT0~4 类型）与 RFC 5780（映射行为 × 过滤行为组合）两套协议。
- **IPv6 检测**：IPv6 连通性、公网出口地址、运营商前缀归属与隐私/临时地址识别。
- **多服务器选择**：内置多个公共 STUN 服务器，可自定义主机与端口。
- **检测历史与教程**：本地记录检测结果，附带 NAT 与网络优化教程。

## 目录结构

```
NET-CAT/
├── rust-core/          # Rust 核心检测库（STUN / NAT / IPv6 算法，C ABI + JNI）
│   └── src/
│       ├── stun.rs     # STUN 报文构造与属性解析
│       ├── nat.rs      # NAT 行为分类与检测流程
│       ├── ipv6.rs     # IPv6 前缀分类与出口端点
│       ├── model.rs    # 数据模型与枚举
│       ├── ffi.rs      # C ABI 导出
│       └── jni.rs      # JNI 导出
├── engine/             # 纯 Java 参考引擎（仅 JDK 标准库，含 CLI 与自测）
├── qt-ui/              # PySide6 + QML 界面与资源
└── qt-android/         # Qt 6 C++ Android 客户端工程
```

## 算法说明

### STUN 报文

Binding Request 报文头为 `0x0001` + RFC 5389 魔数 `0x2112A442` + 12 字节事务 ID。RFC 5780 检测使用 `CHANGE-REQUEST(0x0003)` 属性，`changeIP` 为 bit2 (`0x4`)、`changePort` 为 bit1 (`0x2`)。

响应地址属性解析：

- `MAPPED-ADDRESS(0x0001)`：明文 IP 与端口。
- `XOR-MAPPED-ADDRESS(0x0020)`：端口与 `0xA442` 异或，IPv4 与 `0x2112A442` 异或，IPv6 与魔数加事务 ID 拼接后异或。
- `CHANGED-ADDRESS(0x802C)` / `OTHER-ADDRESS(0x802C)`：服务端备用地址，用于发起 change 请求。

### NAT 行为分类

RFC 5780 通过两组请求判定 NAT 行为：

1. **映射行为（Mapping）**：向服务器不同地址/端口发送请求，比较返回的映射地址是否变化，分为端点无关、地址相关、地址端口相关三档。
2. **过滤行为（Filtering）**：通过 `CHANGE-REQUEST` 让服务器从备用地址/端口回包，观察是否可达，同样分为三档。

映射行为 × 过滤行为共 9 种组合，映射到传统 NAT 类型（全锥形 / 受限锥形 / 端口受限锥形 / 对称型 / 公网直连）。RFC 3489 分支则直接给出 NAT0~4 的明确类型。

### IPv6 地址分类

按前缀识别运营商与地址属性：

| 前缀 | 归属 |
|---|---|
| `240e::/16` | 中国电信 |
| `2408::/16` | 中国联通 |
| `2409::/16` | 中国移动 |
| `2400::/16` | 中国联通 / 教育网 |
| `2401::/16` | 中国移动 |
| `2001:250::/32` | CSTNET |
| `2001:cc0::/32` | CERNET |

同时依据 `/64` 后缀与 EUI-64 特征区分全局单播地址与隐私/临时地址。

## 构建与运行

### Rust 核心

```bash
cd rust-core
cargo build --release
cargo test
```

### 纯 Java 引擎

```bash
cd engine
bash build/build.sh                    # 编译（JDK 21，输出 build/classes）
bash build/run.sh self-test            # 算法自测
bash build/run.sh detect stun.miwifi.com 3478   # 真实 NAT 检测
bash build/run.sh ipv6                 # 枚举本机 IPv6 并分类
```

### Qt 界面

```bash
cd qt-ui
pip install -r requirements.txt
python main.py
```

Android 客户端见 `qt-android/netcat.pro` 与 `qt-android/android/`。

## 许可证

本项目采用 GNU General Public License v3.0 (GPL-3.0) 开源，详见 [LICENSE](LICENSE)。
