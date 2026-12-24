import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15
import "components"

Item {
    id: page
    property string pageName: "home"
    property bool detecting: false
    property var lastResult: ({})

    function protocolName(p) { return p === 0 ? "RFC 3489" : "RFC 5780" }

    function onDetectFailed(msg) {
        detecting = false
        statusText.text = "检测失败：" + msg
    }

    function applyResult(result) {
        lastResult = result
        detecting = false
        statusText.text = "检测完成 · " + result.protocol
        natTypeText.text = result.natType
        natTypeText.font.pixelSize = result.natType.length > 4 ? 28 : 40
        natFullText.text = result.message || result.natFull
        mappedText.text = result.mappedIP && result.mappedIP.length > 0
            ? result.mappedIP + ":" + result.mappedPort : "—"
        latencyText.text = result.latency + " ms"
        mappingText.text = result.mapping
        filteringText.text = result.filtering
        localText.text = result.localIP && result.localIP.length > 0
            ? result.localIP + ":" + result.localPort : "—"
        messageText.text = result.message
        rawText.text = result.raw
        // 主卡片为蓝色背景，大字统一白色，避免与 Theme.primary 同色不可见
        natTypeText.color = "white"
    }

    function runDetect() {
        if (detecting) return
        detecting = true
        statusText.text = "正在检测 NAT 类型..."
        var parts = backend.stunServer.split(":")
        var host = parts[0] || "stun.miwifi.com"
        var port = parts.length > 1 ? parseInt(parts[1], 10) : 3478
        backend.startDetection(host, port, backend.protocol)
    }

    Component.onCompleted: {
        backend.detectionFinished.connect(applyResult)
        backend.detectionFailed.connect(onDetectFailed)
    }

    Component.onDestruction: {
        try { backend.detectionFinished.disconnect(applyResult) } catch (e) {}
        try { backend.detectionFailed.disconnect(onDetectFailed) } catch (e) {}
    }

    Flickable {
        anchors.fill: parent
        contentWidth: width
        contentHeight: contentCol.height + 36
        clip: true
        flickableDirection: Flickable.VerticalFlick

        Column {
            id: contentCol
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 20
            spacing: 16

            // ------------------------------ 顶部 ------------------------------
            RowLayout {
                width: parent.width
                spacing: 12

                Image {
                    source: backend.assetUrl("ic_launcher_final.png")
                    Layout.preferredWidth: 46
                    Layout.preferredHeight: 46
                    Layout.maximumWidth: 46
                    Layout.maximumHeight: 46
                    fillMode: Image.PreserveAspectFit
                }
                Column {
                    Layout.fillWidth: true
                    Text { text: "NET CAT"; color: Theme.text; font.pixelSize: 20; font.bold: true }
                    Text { text: "检测当前网络NAT类型及IPv6连接性"; color: Theme.text2; font.pixelSize: 11 }
                }
                Button {
                    text: "分享"
                    onClicked: sharePopup.open()
                    background: Rectangle { radius: 10; color: Theme.surface2 }
                    contentItem: Text { text: parent.text; color: Theme.primary; font.pixelSize: 13; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                }
            }

            // ---------------------------- 主检测卡片 --------------------------
            Rectangle {
                width: parent.width
                height: 210
                radius: 20
                color: Theme.primary
                clip: true

                Rectangle {
                    anchors.right: parent.right
                    anchors.rightMargin: -30
                    anchors.verticalCenter: parent.verticalCenter
                    width: 250
                    height: 250
                    radius: 125
                    color: Qt.rgba(1, 1, 1, 0.08)
                }
                Image {
                    source: backend.assetUrl("cat_happy_color.png")
                    anchors.right: parent.right
                    anchors.rightMargin: 4
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: -8
                    width: 120
                    height: 120
                    fillMode: Image.PreserveAspectFit
                    opacity: 0.95
                }

                Column {
                    anchors.left: parent.left
                    anchors.top: parent.top
                    anchors.margins: 22
                    spacing: 6
                    Text { text: "NAT 类型"; color: Qt.rgba(1,1,1,0.78); font.pixelSize: 12 }
                    Text {
                        id: natTypeText
                        text: "—"
                        color: "white"
                        font.pixelSize: 40
                        font.bold: true
                    }
                    Text {
                        id: natFullText
                        text: "点击开始检测"
                        color: Qt.rgba(1,1,1,0.78)
                        font.pixelSize: 13
                    }
                    Text {
                        id: statusText
                        text: "就绪"
                        color: Qt.rgba(1,1,1,0.9)
                        font.pixelSize: 12
                    }
                }

                Column {
                    anchors.left: parent.left
                    anchors.bottom: parent.bottom
                    anchors.margins: 22
                    spacing: 2
                    Text { text: "公网映射"; color: Qt.rgba(1,1,1,0.72); font.pixelSize: 11 }
                    Text { id: mappedText; text: "—"; color: "white"; font.pixelSize: 14; font.bold: true }
                }
                Column {
                    anchors.right: parent.right
                    anchors.rightMargin: 130
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 22
                    spacing: 2
                    Text { text: "往返延迟"; color: Qt.rgba(1,1,1,0.72); font.pixelSize: 11 }
                    Text { id: latencyText; text: "—"; color: "white"; font.pixelSize: 14; font.bold: true }
                }
            }

            // -------------------------- 协议与检测按钮 -----------------------
            Card {
                width: parent.width
                title: "检测设置"
                subtitle: "选择检测协议与 STUN 服务器"

                Row {
                    width: parent.width
                    spacing: 8
                    Repeater {
                        model: [
                            { p: 0, label: "RFC 3489 · 经典分类" },
                            { p: 1, label: "RFC 5780 · 行为分类" }
                        ]
                        delegate: Rectangle {
                            width: (parent.width - 8) / 2
                            height: 38
                            radius: 10
                            color: backend.protocol === modelData.p ? Theme.blueSoft : Theme.surface2
                            border.width: backend.protocol === modelData.p ? 2 : 1
                            border.color: backend.protocol === modelData.p ? Theme.primary : Theme.line
                            Text {
                                anchors.centerIn: parent
                                text: modelData.label
                                color: backend.protocol === modelData.p ? Theme.primary : Theme.text
                                font.pixelSize: 12
                                font.bold: backend.protocol === modelData.p
                            }
                            MouseArea {
                                anchors.fill: parent
                                onClicked: backend.setProtocol(modelData.p)
                            }
                        }
                    }
                }

                RowLayout {
                    width: parent.width
                    spacing: 8
                    Rectangle {
                        Layout.fillWidth: true
                        height: 38
                        radius: 10
                        color: Theme.surface2
                        border.width: 1
                        border.color: Theme.line
                        Text {
                            anchors.left: parent.left
                            anchors.leftMargin: 12
                            anchors.verticalCenter: parent.verticalCenter
                            text: backend.stunServer
                            color: Theme.text
                            font.pixelSize: 12
                        }
                        MouseArea { anchors.fill: parent; onClicked: serverPopup.open() }
                    }
                    PrimaryButton {
                        text: page.detecting ? "检测中" : "开始检测"
                        loading: page.detecting
                        onClicked: page.runDetect()
                    }
                }
            }

            // ------------------------------ 指标 ------------------------------
            Grid {
                width: parent.width
                columns: 2
                spacing: 10
                StatTile { width: (parent.width - 10) / 2; height: 72; label: "映射行为"; value: mappingText.text; glyph: "映"; accent: Theme.purple }
                StatTile { width: (parent.width - 10) / 2; height: 72; label: "过滤行为"; value: filteringText.text; glyph: "滤"; accent: Theme.orange }
                StatTile { width: (parent.width - 10) / 2; height: 72; label: "本地地址"; value: localText.text; glyph: "IP"; accent: Theme.green }
                StatTile { width: (parent.width - 10) / 2; height: 72; label: "检测协议"; value: protocolName(backend.protocol); glyph: "协"; accent: Theme.primary }
            }
            Text { id: mappingText; text: "—"; visible: false }
            Text { id: filteringText; text: "—"; visible: false }
            Text { id: localText; text: "—"; visible: false }
            Text { id: messageText; text: ""; visible: false }
            Text { id: rawText; text: ""; visible: false }

            // ------------------------------ IPv6 ------------------------------
            Card {
                width: parent.width
                title: "IPv6 状态"
                subtitle: "协议优先级与地址检测"

                RowLayout {
                    width: parent.width
                    spacing: 10
                    Rectangle {
                        Layout.fillWidth: true
                        height: 76
                        radius: 12
                        color: Theme.greenSoft
                        Column {
                            anchors.centerIn: parent
                            Text { text: "IPv6 可用"; color: Theme.green; font.bold: true; font.pixelSize: 14 }
                            Text { text: "2408:xxxx:xxxx::1"; color: Theme.text2; font.pixelSize: 11 }
                        }
                    }
                    Button {
                        text: "详细信息"
                        onClicked: root.navigate("ipv6")
                        background: Rectangle { radius: 10; color: Theme.surface2 }
                        contentItem: Text { text: parent.text; color: Theme.primary; font.pixelSize: 12; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                    }
                    Button {
                        text: "竞速测试"
                        onClicked: root.navigate("ipv6detail")
                        background: Rectangle { radius: 10; color: Theme.surface2 }
                        contentItem: Text { text: parent.text; color: Theme.primary; font.pixelSize: 12; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                    }
                }
            }

            // --------------------------- NAT 图解 -----------------------------
            Card {
                width: parent.width
                title: "NAT 四种类型"
                subtitle: "映射行为决定 P2P 穿透难度"

                Grid {
                    width: parent.width
                    columns: 4
                    spacing: 10
                    Repeater {
                        model: [
                            { t: "NAT1", f: "nat_diagram_fullcone.png", c: Theme.green },
                            { t: "NAT2", f: "nat_diagram_restrictedcone.png", c: Theme.primary },
                            { t: "NAT3", f: "nat_diagram_portrestrictedcone.png", c: Theme.orange },
                            { t: "NAT4", f: "nat_diagram_symmetric.png", c: Theme.red }
                        ]
                        delegate: Rectangle {
                            width: (parent.width - 30) / 4
                            height: 132
                            radius: 12
                            color: Theme.surface2
                            Image {
                                anchors.top: parent.top
                                anchors.horizontalCenter: parent.horizontalCenter
                                width: parent.width - 16
                                height: 92
                                source: backend.assetUrl(modelData.f)
                                fillMode: Image.PreserveAspectFit
                            }
                            Text {
                                anchors.bottom: parent.bottom
                                anchors.bottomMargin: 8
                                anchors.horizontalCenter: parent.horizontalCenter
                                text: modelData.t
                                color: modelData.c
                                font.bold: true
                                font.pixelSize: 13
                            }
                        }
                    }
                }
            }

            Card {
                width: parent.width
                title: "优化教程"
                subtitle: "内置 NAT 与网络优化教程"
                Column {
                    width: parent.width
                    spacing: 10
                    Repeater {
                        model: backend.articles.slice(0, 3)
                        delegate: Rectangle {
                            width: parent.width
                            height: 84
                            radius: 12
                            color: Theme.surface2
                            Row {
                                anchors.fill: parent
                                anchors.margins: 10
                                spacing: 10
                                Image {
                                    width: 56; height: 56
                                    anchors.verticalCenter: parent.verticalCenter
                                    source: backend.assetUrl(modelData.image)
                                    fillMode: Image.PreserveAspectFit
                                }
                                Column {
                                    width: parent.width - 66
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 4
                                    Text { text: modelData.title; color: Theme.text; font.bold: true; font.pixelSize: 13; elide: Text.ElideRight; width: parent.width }
                                    Text { text: modelData.summary; color: Theme.text2; font.pixelSize: 10; wrapMode: Text.Wrap; width: parent.width; maximumLineCount: 2 }
                                }
                            }
                            MouseArea { anchors.fill: parent; onClicked: root.openArticle(modelData.filename) }
                        }
                    }
                }
            }
        }
    }

    // ------------------------------ 弹层 ----------------------------------
    Popup {
        id: serverPopup
        anchors.centerIn: parent
        width: Math.min(420, parent.width - 40)
        height: 250
        modal: true
        dim: true
        Rectangle {
            anchors.fill: parent
            color: Theme.surface
            radius: 16
            Column {
                anchors.margins: 18
                anchors.fill: parent
                spacing: 12
                Text { text: "选择 STUN 服务器"; color: Theme.text; font.bold: true; font.pixelSize: 16 }
                Repeater {
                    model: ["stun.miwifi.com:3478", "stun.hot-chilli.net:3478", "stun.voipbuster.com:3478", "stun.stunprotocol.org:3478"]
                    delegate: Rectangle {
                        width: parent.width
                        height: 36
                        radius: 8
                        color: backend.stunServer === modelData ? Theme.blueSoft : Theme.surface2
                        Text { anchors.centerIn: parent; text: modelData; color: Theme.text; font.pixelSize: 12 }
                        MouseArea { anchors.fill: parent; onClicked: { backend.setStunServer(modelData); serverPopup.close() } }
                    }
                }
            }
        }
    }

    Popup {
        id: sharePopup
        anchors.centerIn: parent
        width: Math.min(380, parent.width - 40)
        height: 300
        modal: true
        dim: true
        Rectangle {
            anchors.fill: parent
            color: Theme.surface
            radius: 16
            Column {
                anchors.margins: 18
                anchors.fill: parent
                spacing: 10
                Text { text: "分享检测结果"; color: Theme.text; font.bold: true; font.pixelSize: 16 }
                Rectangle {
                    width: parent.width
                    height: 170
                    radius: 12
                    color: Theme.primary
                    Column {
                        anchors.margins: 16
                        anchors.fill: parent
                        Text { text: "NET CAT"; color: "white"; font.bold: true; font.pixelSize: 14 }
                        Text { text: "NAT 类型：" + (page.lastResult.natType || "—"); color: "white"; font.pixelSize: 22; font.bold: true }
                        Text { text: "公网：" + (page.lastResult.mappedIP || "—") + ":" + (page.lastResult.mappedPort || ""); color: "white"; font.pixelSize: 12 }
                        Text { text: "NET CAT 检测您的网络状态，精准而优雅"; color: Qt.rgba(1,1,1,0.8); font.pixelSize: 10 }
                    }
                }
                Button {
                    width: parent.width
                    text: "复制分享文本"
                    onClicked: backend.copyToClipboard(backend.shareText(page.lastResult))
                    background: Rectangle { radius: 10; color: Theme.blueSoft }
                    contentItem: Text { text: parent.text; color: Theme.primary; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; font.pixelSize: 12 }
                }
            }
        }
    }
}
