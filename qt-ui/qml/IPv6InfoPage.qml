import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15
import "components"

Item {
    id: page
    property string pageName: "ipv6"
    property var classified: ({})

    function classify() {
        var raw = backend.classifyIPv6(addressField.text)
        var parts = raw.split("|")
        classified = { category: parts[0] || "Unknown", isp: parts[1] || "", privacy: parts[2] === "1" }
    }

    Flickable {
        anchors.fill: parent
        contentWidth: width
        contentHeight: col.height + 30
        clip: true
        Column {
            id: col
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 18
            spacing: 14

            PageHeader {
                width: parent.width
                title: "IPv6 信息"
                subtitle: "地址分类与网络测试"
                backVisible: true
                onBackClicked: root.navigate("home")
            }

            Card {
                width: parent.width
                title: "公网 IPv6"
                subtitle: "输入地址后分类运营商与隐私类型"
                RowLayout {
                    width: parent.width
                    TextField {
                        id: addressField
                        Layout.fillWidth: true
                        text: "2408:1234:5678::1"
                        color: Theme.text
                        background: Rectangle { radius: 9; color: Theme.surface2; border.color: Theme.line }
                    }
                    Button {
                        text: "分类"
                        onClicked: page.classify()
                        background: Rectangle { radius: 9; color: Theme.blueSoft }
                        contentItem: Text { text: parent.text; color: Theme.primary; font.pixelSize: 12; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                    }
                }
                Grid {
                    width: parent.width
                    columns: 3
                    spacing: 8
                    StatTile { width: (parent.width - 16) / 3; height: 72; label: "分类"; value: classified.category || "—"; accent: Theme.primary }
                    StatTile { width: (parent.width - 16) / 3; height: 72; label: "运营商"; value: classified.isp || "—"; accent: Theme.green }
                    StatTile { width: (parent.width - 16) / 3; height: 72; label: "隐私地址"; value: classified.privacy ? "是" : "否"; accent: Theme.purple }
                }
            }

            Card {
                width: parent.width
                title: "IPv6 测试"
                subtitle: "连通性与优先级测试项"
                Grid {
                    width: parent.width
                    columns: 2
                    spacing: 10
                    Repeater {
                        model: [
                            { t: "公网 IPv6", v: "2408:xxxx:xxxx::1", c: Theme.green },
                            { t: "隐私 IPv6", v: "已检测", c: Theme.primary },
                            { t: "固定 IPv6", v: "未检测到", c: Theme.text2 },
                            { t: "本地链路", v: "fe80::xxxx", c: Theme.purple },
                            { t: "DNS 接入 IPv6", v: "通过", c: Theme.green },
                            { t: "大数据包传输", v: "正常", c: Theme.green }
                        ]
                        delegate: Rectangle {
                            width: (parent.width - 10) / 2
                            height: 62
                            radius: 11
                            color: Theme.surface2
                            Column {
                                anchors.centerIn: parent
                                Text { text: modelData.t; color: Theme.text2; font.pixelSize: 11 }
                                Text { text: modelData.v; color: modelData.c; font.pixelSize: 13; font.bold: true }
                            }
                        }
                    }
                }
            }

            Button {
                width: parent.width
                text: "查看 IPv4 / IPv6 竞速结果"
                onClicked: root.navigate("ipv6detail")
                background: Rectangle { radius: 10; color: Theme.blueSoft }
                contentItem: Text { text: parent.text; color: Theme.primary; font.pixelSize: 12; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
            }
        }
    }
}
