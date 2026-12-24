#include <QGuiApplication>
#include <QFontDatabase>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickWindow>
#include <QDebug>

#include "backend.h"

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    app.setApplicationName("NET-CAT");
    app.setOrganizationName("NET-CAT");

    int fontId = QFontDatabase::addApplicationFont(":/assets/fonts/msyh.ttc");
    if (fontId < 0) {
        qWarning() << "Failed to load bundled font, fallback to system CJK font";
    } else {
        app.setFont(QFont("Microsoft YaHei", 10));
    }

    QQmlApplicationEngine engine;
    NetCatBackend backend;
    engine.rootContext()->setContextProperty("backend", &backend);
    engine.rootContext()->setContextProperty("initialPage", "home");
    engine.rootContext()->setContextProperty("initialArticle", "");
    engine.load(QUrl("qrc:/qml/Main.qml"));
    if (engine.rootObjects().isEmpty()) {
        qCritical() << "Failed to load Main.qml";
        return -1;
    }
    return app.exec();
}
