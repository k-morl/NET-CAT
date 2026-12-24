import QtQuick 2.15
import QtQuick.Controls 2.15
import "components"

Item {
    id: page
    property string pageName: "history"

    Column {
        anchors.fill: parent
        PageHeader {
            width: parent.width
            title: "检测历史"
            subtitle: "最近 " + backend.history.length + " 条记录"
            backVisible: true
            onBackClicked: root.navigate("home")
        }

        Item {
            width: parent.width
            height: parent.height - 70

            ListView {
                anchors.fill: parent
                anchors.margins: 18
                clip: true
                model: backend.history
                spacing: 10

                delegate: Rectangle {
                    width: ListView.view.width
                    height: 112
                    radius: 14
                    color: Theme.surface
                    border.width: 1
                    border.color: Theme.line

                    Row {
                        anchors.fill: parent
                        anchors.margins: 14
                        spacing: 14

                        Rectangle {
                            width: 58
                            height: 58
                            radius: 12
                            color: (modelData.natType === "NAT1" || modelData.natType === "NAT0" ||
                                    modelData.natType === "公网直连" || modelData.natType === "开放型组合") ? Theme.greenSoft :
                                   (modelData.natType === "NAT2" || modelData.natType === "受限型组合") ? Theme.blueSoft :
                                   (modelData.natType === "NAT3" || modelData.natType === "严格型组合") ? Theme.orangeSoft :
                                   (modelData.natType === "NAT4" || modelData.natType === "Blocked" ||
                                    modelData.natType === "检测失败" || modelData.natType === "不支持") ? Theme.redSoft : Theme.purpleSoft
                            Text {
                                anchors.centerIn: parent
                                text: modelData.natType || "?"
                                color: (modelData.natType === "NAT4" || modelData.natType === "Blocked" ||
                                        modelData.natType === "检测失败" || modelData.natType === "不支持") ? Theme.red : Theme.primary
                                font.pixelSize: modelData.natType && modelData.natType.length > 4 ? 11 : 14
                                font.bold: true
                                wrapMode: Text.Wrap
                                width: parent.width - 6
                                horizontalAlignment: Text.AlignHCenter
                            }
                        }

                        Column {
                            width: parent.width - 150
                            spacing: 5
                            Text { text: modelData.timestamp; color: Theme.text2; font.pixelSize: 11 }
                            Text {
                                text: (modelData.mappedIP && modelData.mappedIP.length > 0)
                                      ? modelData.mappedIP + ":" + modelData.mappedPort : "未映射"
                                color: Theme.text
                                font.pixelSize: 14
                                font.bold: true
                            }
                            Text {
                                text: (modelData.protocol || "") + "  ·  " + modelData.mapping + " / " + modelData.filtering
                                color: Theme.text2
                                font.pixelSize: 11
                                elide: Text.ElideRight
                                width: parent.width
                            }
                            Text { text: "延迟 " + modelData.latency + " ms"; color: Theme.green; font.pixelSize: 11 }
                        }

                        Button {
                            text: "删除"
                            anchors.verticalCenter: parent.verticalCenter
                            onClicked: backend.deleteHistory(index)
                            background: Rectangle { radius: 8; color: Theme.surface2 }
                            contentItem: Text { text: parent.text; color: Theme.red; font.pixelSize: 11; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                        }
                    }
                }

                Label {
                    anchors.centerIn: parent
                    visible: backend.history.length === 0
                    text: "暂无检测记录\n开始检测后，记录会显示在这里"
                    color: Theme.text2
                    font.pixelSize: 14
                    horizontalAlignment: Text.AlignHCenter
                    lineHeight: 1.6
                }
            }

            Button {
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                anchors.margins: 24
                text: "清空记录"
                enabled: backend.history.length > 0
                onClicked: clearDialog.open()
                background: Rectangle { radius: 10; color: Theme.surface2; border.width: 1; border.color: Theme.line }
                contentItem: Text { text: parent.text; color: Theme.red; font.pixelSize: 12; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
            }
        }
    }

    Dialog {
        id: clearDialog
        anchors.centerIn: parent
        width: 320
        title: "清空记录"
        contentItem: Label { text: "确定要清空全部检测记录吗？"; color: Theme.text; wrapMode: Text.Wrap }
        standardButtons: Dialog.Ok | Dialog.Cancel
        onAccepted: backend.clearHistory()
    }
}
