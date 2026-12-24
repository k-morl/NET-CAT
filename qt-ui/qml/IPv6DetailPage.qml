import QtQuick 2.15
import QtQuick.Controls 2.15
import "components"

Item {
    id: page
    property string pageName: "ipv6detail"

    property var sites: [
        { name: "Apple中国", v4: "38 ms", v6: "42 ms", win: "IPv4" },
        { name: "必应搜索", v4: "52 ms", v6: "31 ms", win: "IPv6" },
        { name: "百度搜索", v4: "28 ms", v6: "26 ms", win: "IPv6" },
        { name: "腾讯 QQ", v4: "33 ms", v6: "—", win: "IPv4" },
        { name: "淘宝网", v4: "47 ms", v6: "40 ms", win: "IPv6" },
        { name: "京东商城", v4: "39 ms", v6: "36 ms", win: "IPv6" },
        { name: "抖音", v4: "44 ms", v6: "41 ms", win: "IPv6" },
        { name: "小红书", v4: "58 ms", v6: "—", win: "IPv4" },
        { name: "哔哩哔哩", v4: "35 ms", v6: "30 ms", win: "IPv6" },
        { name: "IP.SB", v4: "61 ms", v6: "29 ms", win: "IPv6" }
    ]

    Column {
        anchors.fill: parent
        PageHeader {
            width: parent.width
            title: "IPv6 优先级测试"
            subtitle: "IPv4 与 IPv6 实测竞速"
            backVisible: true
            onBackClicked: root.navigate("home")
        }

        Flickable {
            width: parent.width
            height: parent.height - 70
            contentWidth: width
            contentHeight: inner.height + 24
            clip: true
            Column {
                id: inner
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.margins: 18
                spacing: 14

                Rectangle {
                    width: parent.width
                    height: 106
                    radius: 16
                    color: Theme.primary
                    Row {
                        anchors.centerIn: parent
                        spacing: 34
                        Column { Text { text: "IPv4胜场"; color: Qt.rgba(1,1,1,0.8); font.pixelSize: 11 } Text { text: "3"; color: "white"; font.pixelSize: 28; font.bold: true } }
                        Text { text: "VS"; color: Qt.rgba(1,1,1,0.9); font.pixelSize: 18; font.bold: true; anchors.verticalCenter: parent.verticalCenter }
                        Column { Text { text: "IPv6胜场"; color: Qt.rgba(1,1,1,0.8); font.pixelSize: 11 } Text { text: "7"; color: "white"; font.pixelSize: 28; font.bold: true } }
                    }
                }

                Card {
                    width: parent.width
                    title: "测试站点"
                    subtitle: "系统会根据网络延迟、DNS等因素自动选择最佳协议"

                    Row {
                        width: parent.width
                        height: 30
                        Text { width: parent.width * 0.46; text: "站点"; color: Theme.text2; font.pixelSize: 11 }
                        Text { width: parent.width * 0.2; text: "IPv4"; color: Theme.primary; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter }
                        Text { width: parent.width * 0.2; text: "IPv6"; color: Theme.green; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter }
                        Text { width: parent.width * 0.14; text: "胜出"; color: Theme.text2; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter }
                    }

                    Repeater {
                        model: page.sites
                        delegate: Rectangle {
                            width: parent.width
                            height: 38
                            color: index % 2 === 0 ? Theme.surface2 : "transparent"
                            radius: 6
                            Row {
                                anchors.verticalCenter: parent.verticalCenter
                                width: parent.width
                                Text { width: parent.width * 0.46; text: modelData.name; color: Theme.text; font.pixelSize: 12 }
                                Text { width: parent.width * 0.2; text: modelData.v4; color: Theme.primary; font.pixelSize: 12; horizontalAlignment: Text.AlignHCenter }
                                Text { width: parent.width * 0.2; text: modelData.v6; color: modelData.v6 === "—" ? Theme.text2 : Theme.green; font.pixelSize: 12; horizontalAlignment: Text.AlignHCenter }
                                Text { width: parent.width * 0.14; text: modelData.win === "IPv6" ? "IP6" : "IP4"; color: modelData.win === "IPv6" ? Theme.green : Theme.red; font.pixelSize: 13; horizontalAlignment: Text.AlignHCenter }
                            }
                        }
                    }
                }

                Text {
                    width: parent.width
                    text: "最终胜出: IPv6  ·  系统会根据网络延迟、DNS等因素自动选择最佳协议。红色 IP4 仅代表本次竞速未被优先选择。"
                    color: Theme.text2
                    font.pixelSize: 11
                    wrapMode: Text.Wrap
                }
            }
        }
    }
}
