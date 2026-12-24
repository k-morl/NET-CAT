#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Qt UI 后端：Rust core C ABI + 本地设置 / 历史 / 教程数据。"""
from __future__ import annotations

import ctypes
import html
import json
import os
import re
import threading
from datetime import datetime
from pathlib import Path

from PySide6.QtCore import QObject, QSettings, QUrl, Property, Signal, Slot

ROOT = Path(__file__).resolve().parent
DATA_DIR = ROOT / "data"
ARTICLE_DIR = ROOT / "assets" / "articles"
IMAGE_DIR = ROOT / "assets" / "images"
DATA_DIR.mkdir(parents=True, exist_ok=True)

ARTICLE_META = {
    "home-network-optimization": ("家庭宽带优化指南", "🏠", "从光猫、路由器到家庭组网的完整优化思路"),
    "nat3-optimization-guide": ("NAT3提升至NAT1教程", "⬆️", "端口受限锥到开放型的实操路径"),
    "nat4-optimization-guide": ("NAT4类型优化指南", "🐞", "对称型网络的可行优化方案"),
    "what-is-nat": ("什么是NAT类型？", "❓", "四种经典 NAT 与 RFC 5780 行为分类"),
    "nat-type-impact": ("NAT类型对打洞的影响", "🔁", "映射与过滤如何决定 P2P 连通率"),
    "Set-the-ONT-to-bridge": ("光猫改桥接指南", "🔌", "让路由器接管拨号，减少一层 NAT"),
    "console-nat-optimization-guide": ("游戏主机 NAT 类型与优化指南", "🎮", "PS / Xbox / Switch 联机优化"),
    "nat-game-latency-guide": ("不同 NAT 类型的游戏延迟实测", "⚡", "NAT 类型与联机延迟的实测关系"),
    "privacy-agreement": ("隐私协议与用户服务协议", "📄", "本地数据处理说明"),
}

TAG_IMAGE = {
    "home-network-optimization": "cat_cool_color.png",
    "nat3-optimization-guide": "cat_happy_color.png",
    "nat4-optimization-guide": "cat_crying_color_maofan.png",
    "what-is-nat": "cat_thinking_color.png",
    "nat-type-impact": "cat_surprised_color.png",
    "Set-the-ONT-to-bridge": "cat_love_color.png",
    "console-nat-optimization-guide": "cat_playing_color_maofan.png",
    "nat-game-latency-guide": "cat_eating_color_maofan.png",
    "privacy-agreement": "cat_sleeping_color.png",
}

KEY_MAP = {
    "NAT 类型": "natType",
    "映射行为": "mapping",
    "过滤行为": "filtering",
    "映射地址": "mapped",
    "本地地址": "local",
    "延迟": "latency",
    "协议": "protocol",
    "说明": "message",
}

# 映射行为中文名称
MAPPING_CN = {
    "Direct": "公网直连",
    "EndpointIndependent": "端点无关映射",
    "AddressDependent": "地址相关映射",
    "AddressAndPortDependent": "地址和端口相关映射",
    "UnsupportedServer": "服务器不支持",
    "Failed": "检测失败",
    "Unknown": "映射行为未知",
}

# 过滤行为中文名称
FILTERING_CN = {
    "EndpointIndependent": "端点无关过滤",
    "AddressDependent": "地址相关过滤",
    "AddressAndPortDependent": "地址和端口相关过滤",
    "UnsupportedServer": "服务器不支持",
    "Unknown": "过滤行为未知",
}


def rfc5780_evaluation(mapping: str, filtering: str):
    """返回 RFC 5780 行为的中文等级与评价。"""
    if mapping in ("UnsupportedServer",) or filtering in ("UnsupportedServer",):
        return "不支持", "当前 STUN 服务器不支持完整的 RFC 5780 行为检测。"
    if mapping == "Failed":
        return "检测失败", "映射行为测试未完成，请检查网络后重试。"
    if mapping == "Direct":
        return "公网直连", "设备直接使用公网地址，未检测到地址转换。"
    stable = mapping in ("Direct", "EndpointIndependent")
    if stable and filtering == "EndpointIndependent":
        return "开放型组合", "映射和过滤限制较少，端到端连接能力较好。"
    if stable:
        return "受限型组合", "映射较稳定，但入站流量会受到一定过滤限制。"
    return "严格型组合", "映射依赖目标地址或端口，端到端连接限制较多。"


class NetCatBackend(QObject):
    detectionFinished = Signal("QVariantMap")
    detectionFailed = Signal(str)
    historyChanged = Signal()
    settingsChanged = Signal()

    def __init__(self, parent=None):
        super().__init__(parent)
        self._settings = QSettings(str(DATA_DIR / "settings.ini"), QSettings.IniFormat)
        self._history = []
        self._articles = self._build_articles()
        self._core = None
        self._core_error = ""
        self._load_core()
        self._load_history()
        self._detect_lock = threading.Lock()

    # ------------------------------ Rust core ------------------------------
    def _load_core(self):
        candidates = [
            ROOT.parent / "rust-core" / "target" / "release" / "netcat_core.dll",
            ROOT.parent / "rust-core" / "target" / "release" / "libnetcat_core.so",
            ROOT.parent / "rust-core" / "target" / "release" / "libnetcat_core.dylib",
            ROOT.parent / "rust-core" / "target" / "debug" / "netcat_core.dll",
        ]
        path = next((p for p in candidates if p.exists()), None)
        if path is None:
            self._core_error = "未找到 Rust core 动态库"
            return
        try:
            lib = ctypes.CDLL(str(path))
            lib.netcat_version.argtypes = [ctypes.POINTER(ctypes.c_ubyte), ctypes.c_size_t]
            lib.netcat_version.restype = ctypes.c_size_t
            lib.netcat_is_vip.restype = ctypes.c_bool
            lib.netcat_check_daily_limit.argtypes = [ctypes.c_int]
            lib.netcat_check_daily_limit.restype = ctypes.c_bool
            lib.netcat_detect_proto_into.argtypes = [
                ctypes.c_char_p,
                ctypes.c_uint16,
                ctypes.c_int,
                ctypes.POINTER(ctypes.c_ubyte),
                ctypes.c_size_t,
            ]
            lib.netcat_detect_proto_into.restype = ctypes.c_size_t
            lib.netcat_ipv6_classify_into.argtypes = [
                ctypes.c_char_p,
                ctypes.POINTER(ctypes.c_ubyte),
                ctypes.c_size_t,
            ]
            lib.netcat_ipv6_classify_into.restype = ctypes.c_size_t
            self._core = lib
            self._core_path = path
        except Exception as exc:
            self._core_error = str(exc)

    @staticmethod
    def _c_text(fn, *args) -> str:
        buf = (ctypes.c_ubyte * 8192)()
        n = fn(*args, buf, len(buf))
        return bytes(buf[:n]).decode("utf-8", "replace")

    def _parse_detect(self, raw: str) -> dict:
        fields = {}
        for line in raw.splitlines():
            if ":" not in line:
                continue
            key, value = line.split(":", 1)
            key = KEY_MAP.get(key.strip())
            if key:
                fields[key] = value.strip()
        mapped = fields.get("mapped", "null")
        local = fields.get("local", "null")
        mapped_ip, mapped_port = (mapped.rsplit(":", 1) + [""])[:2] if ":" in mapped else (mapped, "")
        local_ip, local_port = (local.rsplit(":", 1) + [""])[:2] if ":" in local else (local, "")
        if mapped_ip == "null":
            mapped_ip = ""
            mapped_port = ""
        if local_ip == "null":
            local_ip = ""
            local_port = ""
        latency = re.sub(r"\D", "", fields.get("latency", "0")) or "0"
        nat_full = fields.get("natType", "Unknown")
        nat_short = nat_full.split(" (")[0]
        mapping_raw = fields.get("mapping", "Unknown")
        filtering_raw = fields.get("filtering", "Unknown")
        mapping_cn = MAPPING_CN.get(mapping_raw, mapping_raw)
        filtering_cn = FILTERING_CN.get(filtering_raw, filtering_raw)
        protocol = fields.get("protocol", "")
        message = fields.get("message", "")

        # RFC5780 行为分类：以映射/过滤组合给出中文等级与评价，
        # 不再把无传统等价的组合 4~8 显示成 "Unknown" 报错。
        if "5780" in protocol:
            grade, evaluation = rfc5780_evaluation(mapping_raw, filtering_raw)
            nat_short = grade
            nat_full = evaluation
            message = evaluation

        return {
            "raw": raw,
            "natType": nat_short,
            "natFull": nat_full,
            "mapping": mapping_cn,
            "filtering": filtering_cn,
            "mappingRaw": mapping_raw,
            "filteringRaw": filtering_raw,
            "mappedIP": mapped_ip,
            "mappedPort": mapped_port,
            "localIP": local_ip,
            "localPort": local_port,
            "latency": latency,
            "protocol": protocol,
            "message": message,
        }

    @Slot(str, int, int)
    def startDetection(self, host: str, port: int, protocol: int):
        if not self._detect_lock.acquire(blocking=False):
            self.detectionFailed.emit("已有检测任务正在运行")
            return
        thread = threading.Thread(
            target=self._run_detect,
            args=(host or "stun.miwifi.com", int(port or 3478), int(protocol or 0)),
            daemon=True,
        )
        thread.start()

    def _run_detect(self, host: str, port: int, protocol: int):
        try:
            if self._core is None:
                raise RuntimeError(self._core_error or "Rust core 不可用")
            raw = self._c_text(
                self._core.netcat_detect_proto_into,
                host.encode("utf-8"),
                port,
                protocol,
            )
            result = self._parse_detect(raw)
            self._append_history(result)
            self.detectionFinished.emit(result)
        except Exception as exc:
            self.detectionFailed.emit(str(exc))
        finally:
            self._detect_lock.release()

    @Slot(str, result=str)
    def classifyIPv6(self, address: str) -> str:
        if self._core is None:
            return "Unknown||0"
        return self._c_text(self._core.netcat_ipv6_classify_into, address.encode("utf-8"))

    @Slot(result=str)
    def coreVersion(self) -> str:
        if self._core is None:
            return "unavailable"
        return self._c_text(self._core.netcat_version)

    @Slot(result=bool)
    def isVip(self) -> bool:
        return bool(self._core.netcat_is_vip()) if self._core else True

    @Slot(result=str)
    def corePath(self) -> str:
        return str(getattr(self, "_core_path", ""))

    # ------------------------------ Settings ------------------------------
    def _get(self, key: str, default):
        value = self._settings.value(key, defaultValue=default)
        return default if value is None else value

    def _set(self, key: str, value):
        self._settings.setValue(key, value)
        self._settings.sync()
        self.settingsChanged.emit()

    @Property(str, notify=settingsChanged)
    def theme(self) -> str:
        return str(self._get("theme", "light"))

    @theme.setter
    def theme(self, value: str):
        self._set("theme", value)

    @Slot(str)
    def setTheme(self, value: str):
        self._set("theme", value)

    @Property(str, notify=settingsChanged)
    def stunServer(self) -> str:
        return str(self._get("stunServer", "stun.miwifi.com:3478"))

    @stunServer.setter
    def stunServer(self, value: str):
        self._set("stunServer", value)

    @Slot(str)
    def setStunServer(self, value: str):
        self._set("stunServer", value)

    @Property(int, notify=settingsChanged)
    def protocol(self) -> int:
        return int(self._get("protocol", 0))

    @protocol.setter
    def protocol(self, value: int):
        self._set("protocol", int(value))

    @Slot(int)
    def setProtocol(self, value: int):
        self._set("protocol", int(value))

    @Property("QStringList", notify=settingsChanged)
    def tags(self):
        return list(self._get("tags", ["家里", "公司", "移动", "电信", "联通"]))

    @Slot(str, result=bool)
    def addTag(self, name: str) -> bool:
        name = (name or "").strip()
        tags = self.tags
        if not name or name in tags or len(tags) >= 12:
            return False
        self._set("tags", tags + [name])
        return True

    @Slot(str)
    def removeTag(self, name: str):
        tags = self.tags
        if name in tags:
            self._set("tags", [t for t in tags if t != name])

    # ------------------------------ History -------------------------------
    def _load_history(self):
        path = DATA_DIR / "history.json"
        if path.exists():
            try:
                self._history = json.loads(path.read_text(encoding="utf-8"))
            except Exception:
                self._history = []

    def _save_history(self):
        (DATA_DIR / "history.json").write_text(
            json.dumps(self._history, ensure_ascii=False, indent=2), encoding="utf-8"
        )
        self.historyChanged.emit()

    def _append_history(self, result: dict):
        record = dict(result)
        record["timestamp"] = datetime.now().strftime("%Y-%m-%d %H:%M:%S")
        self._history.insert(0, record)
        self._history = self._history[:100]
        self._save_history()

    @Property("QVariantList", notify=historyChanged)
    def history(self):
        return self._history

    @Slot(int)
    def deleteHistory(self, index: int):
        if 0 <= index < len(self._history):
            del self._history[index]
            self._save_history()

    @Slot()
    def clearHistory(self):
        self._history = []
        self._save_history()

    # ------------------------------ Articles ------------------------------
    def _build_articles(self):
        articles = []
        for filename, (title, icon, summary) in ARTICLE_META.items():
            path = ARTICLE_DIR / f"{filename}.md"
            if not path.exists():
                continue
            articles.append({
                "filename": filename,
                "title": title,
                "icon": icon,
                "summary": summary,
                "image": TAG_IMAGE.get(filename, "cat_happy_color.png"),
                "vip": filename in (
                    "home-network-optimization",
                    "console-nat-optimization-guide",
                    "nat3-optimization-guide",
                    "nat4-optimization-guide",
                ),
            })
        return articles

    @Property("QVariantList", constant=True)
    def articles(self):
        return self._articles

    @Slot(str, result=str)
    def articleHtml(self, filename: str) -> str:
        name = os.path.basename(filename)
        if not name.endswith(".md"):
            name += ".md"
        path = ARTICLE_DIR / name
        if not path.exists():
            return "<h3>文章不存在</h3>"
        text = path.read_text(encoding="utf-8", errors="replace")
        return self._markdown_to_html(text)

    @staticmethod
    def _markdown_to_html(text: str) -> str:
        lines = text.splitlines()
        if lines and lines[0].strip().startswith("# "):
            lines = lines[1:]  # 页面已单独显示标题，避免重复
        out = []
        in_list = False
        for raw in lines:
            line = raw.strip()
            if not line:
                if in_list:
                    out.append("</ul>")
                    in_list = False
                continue
            esc = html.escape(line)
            esc = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", esc)
            esc = re.sub(r"`(.+?)`", r"<code>\1</code>", esc)
            heading = re.match(r"^(#{1,6})\s+(.*)$", line)
            if heading:
                level = len(heading.group(1))
                out.append(f"<h{level}>{html.escape(heading.group(2))}</h{level}>")
            elif line.startswith(("- ", "* ")):
                if not in_list:
                    out.append("<ul>")
                    in_list = True
                out.append(f"<li>{esc[2:]}</li>")
            elif re.match(r"^\d+\.\s", line):
                if not in_list:
                    out.append("<ul>")
                    in_list = True
                out.append(f"<li>{esc}</li>")
            elif line.startswith("!["):
                continue
            else:
                if in_list:
                    out.append("</ul>")
                    in_list = False
                out.append(f"<p>{esc}</p>")
        if in_list:
            out.append("</ul>")
        return (
            "<style>body{color:#1C1C1E;font-family:'Microsoft YaHei',sans-serif;}"
            "h1{font-size:26px;margin:8px 0 18px;}h2{font-size:20px;margin:22px 0 10px;color:#007AFF;}"
            "h3{font-size:17px;margin:18px 0 8px;}p,li{font-size:14px;line-height:1.8;}"
            "code{background:#E8E8ED;padding:1px 5px;border-radius:4px;}</style>"
            + "".join(out)
        )

    # ------------------------------ Assets --------------------------------
    @Slot(str, result=QUrl)
    def assetUrl(self, name: str) -> QUrl:
        return QUrl.fromLocalFile(str(IMAGE_DIR / os.path.basename(name)))

    @Slot(str)
    def copyToClipboard(self, text: str):
        from PySide6.QtGui import QGuiApplication
        clipboard = QGuiApplication.clipboard()
        clipboard.setText(text)

    @Slot(dict, result=str)
    def shareText(self, result: dict) -> str:
        return (
            f"NET CAT 检测结果\n"
            f"NAT 类型：{result.get('natType', 'Unknown')}\n"
            f"公网地址：{result.get('mappedIP', '-')}:{result.get('mappedPort', '-')}\n"
            f"映射行为：{result.get('mapping', '-')}\n"
            f"过滤行为：{result.get('filtering', '-')}\n"
            f"延迟：{result.get('latency', '0')} ms\n"
            f"协议：{result.get('protocol', '-')}"
        )
