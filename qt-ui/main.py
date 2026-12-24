#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""NET-CAT Qt UI 入口。"""
from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

from PySide6.QtCore import QUrl, Qt
from PySide6.QtGui import QFont, QFontDatabase, QGuiApplication, QIcon
from PySide6.QtQml import QQmlApplicationEngine
from PySide6.QtQuick import QQuickWindow
import shiboken6

from backend import NetCatBackend

ROOT = Path(__file__).resolve().parent
APP_BACKEND = None


def main() -> int:
    global APP_BACKEND
    parser = argparse.ArgumentParser(description="NET-CAT Qt UI")
    parser.add_argument("--screenshot", help="offscreen 截图输出路径")
    parser.add_argument("--page", default="home", help="截图页面: home/history/settings/tutorial/ipv6/ipv6detail/article")
    parser.add_argument("--article", default="what-is-nat", help="article 页面文件名")
    args = parser.parse_args()

    if args.screenshot:
        os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
    os.environ.setdefault("QT_QUICK_CONTROLS_STYLE", "Basic")

    QGuiApplication.setHighDpiScaleFactorRoundingPolicy(
        Qt.HighDpiScaleFactorRoundingPolicy.PassThrough
    )
    app = QGuiApplication(sys.argv)
    for font_file in (
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\simsun.ttc",
    ):
        if os.path.exists(font_file):
            QFontDatabase.addApplicationFont(font_file)
    app.setFont(QFont("Microsoft YaHei", 10))
    app.setApplicationName("NET-CAT")
    app.setApplicationDisplayName("NET CAT")

    icon_path = ROOT / "assets" / "images" / "ic_launcher_final.png"
    if icon_path.exists():
        app.setWindowIcon(QIcon(str(icon_path)))

    engine = QQmlApplicationEngine()
    engine.warnings.connect(lambda warnings: [print("QML:", w.toString(), file=sys.stderr) for w in warnings])
    engine.objectCreationFailed.connect(lambda obj: print("QML object failed:", obj, file=sys.stderr))
    backend = NetCatBackend()
    APP_BACKEND = backend
    ctx = engine.rootContext()
    ctx.setContextProperty("backend", backend)
    ctx.setContextProperty("initialPage", args.page)
    ctx.setContextProperty("initialArticle", args.article)
    ctx.setContextProperty("screenshotMode", bool(args.screenshot))
    qml_url = QUrl.fromLocalFile(str(ROOT / "qml" / "Main.qml"))
    engine.load(qml_url)

    if not engine.rootObjects():
        print("QML 加载失败", file=sys.stderr)
        return 1

    if args.screenshot:
        def grab():
            root = engine.rootObjects()[0]
            quick = shiboken6.wrapInstance(shiboken6.getCppPointer(root)[0], QQuickWindow)
            image = quick.grabWindow()
            image.save(args.screenshot)
            print(args.screenshot)
            app.quit()

        from PySide6.QtCore import QTimer
        QTimer.singleShot(1200, grab)

    return app.exec()


if __name__ == "__main__":
    raise SystemExit(main())
