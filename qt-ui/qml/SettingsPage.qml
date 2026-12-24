import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15
import "components"

Item {
    id: page
    property string pageName: "settings"

    Flickable {
        anchors.fill: parent
        contentWidth: width
        contentHeight: col.height + 32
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
                title: "设置"
                subtitle: "会员、检测与外观"
                backVisible: true
                onBackClicked: root.navigate("home")
            }

            // ------------------------------ 会员卡 ----------------------------
            Rectangle {
                width: parent.width
                height: 150
                radius: 18
                color: Theme.purple
                Row {
                    anchors.fill: parent
                    anchors.margins: 18
                    spacing: 16
                    Image {
                        width: 88; height: 88
                        source: backend.assetUrl("cat_love_color.png")
                        fillMode: Image.PreserveAspectFit
                        anchors.verticalCenter: parent.verticalCenter
                    }
                    Column {
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 5
                        Text { text: "永久会员 · 已解锁"; color: "white"; font.pixelSize: 19; font.bold: true }
                        Text { text: "无限次检测 · VIP 专属服务器 · 无限自定义标签"; color: Qt.rgba(1,1,1,0.85); font.pixelSize: 11 }
                        Text { text: "NetCat Core " + backend.coreVersion(); color: Qt.rgba(1,1,1,0.7); font.pixelSize: 10 }
                    }
                }
            }

            // ------------------------------ 外观 ------------------------------
            Card {
                width: parent.width
                title: "外观主题"
                subtitle: "切换应用配色"
                Row {
                    width: parent.width
                    spacing: 8
                    Repeater {
                        model: [
                            { key: "light", label: "浅色模式" },
                            { key: "dark", label: "深色模式" },
                            { key: "system", label: "跟随系统" }
                        ]
                        delegate: Rectangle {
                            width: (parent.width - 16) / 3
                            height: 36
                            radius: 9
                            color: backend.theme === modelData.key ? Theme.blueSoft : Theme.surface2
                            border.width: backend.theme === modelData.key ? 2 : 1
                            border.color: backend.theme === modelData.key ? Theme.primary : Theme.line
                            Text {
                                anchors.centerIn: parent
                                text: modelData.label
                                color: backend.theme === modelData.key ? Theme.primary : Theme.text
                                font.pixelSize: 11
                            }
                            MouseArea { anchors.fill: parent; onClicked: backend.setTheme(modelData.key) }
                        }
                    }
                }
            }

            // ---------------------------- 检测配置 ----------------------------
            Card {
                width: parent.width
                title: "检测配置"
                subtitle: "默认协议与 STUN 服务器"

                Text { text: "默认协议"; color: Theme.text2; font.pixelSize: 11 }
                Row {
                    width: parent.width
                    spacing: 8
                    Button {
                        text: "RFC 3489"
                        checked: backend.protocol === 0
                        onClicked: backend.setProtocol(0)
                        background: Rectangle { radius: 9; color: parent.checked ? Theme.blueSoft : Theme.surface2; border.color: parent.checked ? Theme.primary : Theme.line }
                        contentItem: Text { text: parent.text; color: parent.checked ? Theme.primary : Theme.text; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                    }
                    Button {
                        text: "RFC 5780"
                        checked: backend.protocol === 1
                        onClicked: backend.setProtocol(1)
                        background: Rectangle { radius: 9; color: parent.checked ? Theme.blueSoft : Theme.surface2; border.color: parent.checked ? Theme.primary : Theme.line }
                        contentItem: Text { text: parent.text; color: parent.checked ? Theme.primary : Theme.text; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                    }
                }

                Text { text: "STUN 服务器"; color: Theme.text2; font.pixelSize: 11 }
                TextField {
                    id: stunField
                    width: parent.width
                    text: backend.stunServer
                    color: Theme.text
                    placeholderText: "stun.example.com:3478"
                    background: Rectangle { radius: 9; color: Theme.surface2; border.color: Theme.line; border.width: 1 }
                    onEditingFinished: backend.setStunServer(text)
                }
            }

            // ---------------------------- 标签管理 ----------------------------
            Card {
                width: parent.width
                title: "标签管理"
                subtitle: "为常用网络添加自定义标签"

                Flow {
                    width: parent.width
                    spacing: 8
                    Repeater {
                        model: backend.tags
                        delegate: Rectangle {
                            radius: 14
                            color: Theme.blueSoft
                            height: 30
                            property string tagName: modelData
                            Row {
                                anchors.centerIn: parent
                                spacing: 4
                                Text { text: modelData; color: Theme.primary; font.pixelSize: 11 }
                                Text { text: "删"; color: Theme.text2; font.pixelSize: 10 }
                            }
                            MouseArea { anchors.fill: parent; onClicked: backend.removeTag(modelData) }
                        }
                    }
                }
                Button {
                    text: "新增标签"
                    onClicked: tagDialog.open()
                    background: Rectangle { radius: 9; color: Theme.greenSoft }
                    contentItem: Text { text: parent.text; color: Theme.green; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                }
            }

            // ---------------------------- 公众号登录 -------------------------
            Card {
                width: parent.width
                title: "微信公众号登录"
                subtitle: "登录后自动同步网站会员，换机或重装也能恢复"

                Row {
                    width: parent.width
                    spacing: 14
                    Image {
                        width: 96; height: 96
                        source: backend.assetUrl("maodianfan_qr.png")
                        fillMode: Image.PreserveAspectFit
                    }
                    Column {
                        width: parent.width - 110
                        spacing: 6
                        Text { text: "微信扫码关注「猫点饭」"; color: Theme.text; font.pixelSize: 13; font.bold: true }
                        Text { text: "关注后发送「验证码」获取密码"; color: Theme.text2; font.pixelSize: 11; wrapMode: Text.Wrap }
                        Button {
                            text: "复制公众号名称"
                            onClicked: backend.copyToClipboard("猫点饭")
                            background: Rectangle { radius: 9; color: Theme.surface2 }
                            contentItem: Text { text: parent.text; color: Theme.primary; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                        }
                    }
                }
            }

            Card {
                width: parent.width
                title: "关于"
                subtitle: "NET-CAT Qt 版 · Rust 检测核心"
                Button {
                    text: "查看隐私协议"
                    onClicked: root.openArticle("privacy-agreement")
                    background: Rectangle { radius: 9; color: Theme.surface2 }
                    contentItem: Text { text: parent.text; color: Theme.primary; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                }
            }
        }
    }

    Dialog {
        id: tagDialog
        anchors.centerIn: parent
        width: 320
        title: "新增标签"
        contentItem: Column {
            spacing: 8
            TextField {
                id: tagField
                width: 280
                placeholderText: "例如：宿舍、办公室"
                color: Theme.text
                background: Rectangle { radius: 8; color: Theme.surface2; border.color: Theme.line }
            }
        }
        standardButtons: Dialog.Ok | Dialog.Cancel
        onAccepted: {
            backend.addTag(tagField.text)
            tagField.text = ""
        }
    }
}
