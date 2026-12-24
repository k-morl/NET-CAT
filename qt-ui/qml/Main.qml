import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

ApplicationWindow {
    id: root
    visible: true
    width: 430
    height: 900
    minimumWidth: 360
    minimumHeight: 640
    title: "NET CAT"
    color: Theme.bg

    property string currentPage: "home"

    function syncTheme() {
        Theme.dark = backend.theme === "dark"
    }

    function pageComponent(name) {
        switch (name) {
        case "home": return homeComp
        case "history": return historyComp
        case "settings": return settingsComp
        case "tutorial": return tutorialComp
        case "article": return articleComp
        case "ipv6": return ipv6Comp
        case "ipv6detail": return ipv6DetailComp
        default: return homeComp
        }
    }

    function navigate(name, props) {
        var comp = pageComponent(name)
        if (!comp) return
        stack.clear()
        stack.push(comp, props || {})
        root.currentPage = name
        Qt.callLater(function () { applyFont(stack.currentItem) })
    }

    function openArticle(filename) {
        stack.push(articleComp, { filename: filename })
        Qt.callLater(function () { applyFont(stack.currentItem) })
    }

    function applyFont(item) {
        if (!item) return
        try {
            if (item.font !== undefined) {
                var f = item.font
                f.family = "Microsoft YaHei"
                item.font = f
            }
        } catch (e) {}
        for (var i = 0; i < item.children.length; i++) {
            applyFont(item.children[i])
        }
    }

    function goHome() { navigate("home") }

    Component.onCompleted: {
        syncTheme()
        if (initialPage === "article") {
            navigate("article", { filename: initialArticle })
        } else {
            navigate(initialPage)
        }
    }

    Connections {
        target: backend
        function onSettingsChanged() { root.syncTheme() }
    }

    // ------------------------------ 内容区 --------------------------------
    StackView {
        id: stack
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: bottomNav.top
        clip: true
    }

    // ------------------ 底部导航 / 仿原版 Material3 NavigationBar ----------
    Rectangle {
        id: bottomNav
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: 74
        color: Theme.surface
        border.width: 1
        border.color: Theme.line

        Row {
            anchors.fill: parent
            anchors.topMargin: 6
            Repeater {
                model: [
                    { key: "home", label: "检测", glyph: "检" },
                    { key: "history", label: "历史", glyph: "史" },
                    { key: "tutorial", label: "教程", glyph: "教" },
                    { key: "settings", label: "设置", glyph: "设" }
                ]
                delegate: Item {
                    width: bottomNav.width / 4
                    height: bottomNav.height - 6
                    Column {
                        anchors.centerIn: parent
                        spacing: 3
                        Rectangle {
                            width: 56
                            height: 30
                            radius: 15
                            color: root.currentPage === modelData.key ? Theme.blueSoft : "transparent"
                            Text {
                                anchors.centerIn: parent
                                text: modelData.glyph
                                color: root.currentPage === modelData.key ? Theme.primary : Theme.text2
                                font.pixelSize: 16
                                font.bold: root.currentPage === modelData.key
                            }
                        }
                        Text {
                            text: modelData.label
                            color: root.currentPage === modelData.key ? Theme.primary : Theme.text2
                            font.pixelSize: 11
                            font.bold: root.currentPage === modelData.key
                            anchors.horizontalCenter: parent.horizontalCenter
                        }
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: root.navigate(modelData.key)
                    }
                }
            }
        }
    }

    // ------------------------------ 页面 ----------------------------------
    Component { id: homeComp; HomePage {} }
    Component { id: historyComp; HistoryPage {} }
    Component { id: settingsComp; SettingsPage {} }
    Component { id: tutorialComp; TutorialPage {} }
    Component { id: articleComp; ArticlePage {} }
    Component { id: ipv6Comp; IPv6InfoPage {} }
    Component { id: ipv6DetailComp; IPv6DetailPage {} }
}
