import QtQuick 2.15
import QtQuick.Controls 2.15
import "components"

Item {
    id: page
    property string pageName: "tutorial"

    Column {
        anchors.fill: parent
        PageHeader {
            width: parent.width
            title: "NAT优化教程"
            subtitle: "内置教程 · " + backend.articles.length + " 篇"
            backVisible: true
            onBackClicked: root.navigate("home")
        }

        ListView {
            width: parent.width
            height: parent.height - 70
            clip: true
            model: backend.articles
            spacing: 10
            anchors.margins: 18

            delegate: Rectangle {
                width: ListView.view.width - 36
                height: 104
                anchors.horizontalCenter: parent.horizontalCenter
                radius: 14
                color: Theme.surface
                border.width: 1
                border.color: Theme.line

                Row {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 14
                    Image {
                        width: 64; height: 64
                        anchors.verticalCenter: parent.verticalCenter
                        source: backend.assetUrl(modelData.image)
                        fillMode: Image.PreserveAspectFit
                    }
                    Column {
                        width: parent.width - 130
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 5
                        Row {
                            spacing: 6
                            Text {
                                text: modelData.title
                                color: Theme.text
                                font.bold: true
                                font.pixelSize: 14
                                elide: Text.ElideRight
                                width: Math.min(parent.width, 260)
                            }
                        }
                        Text {
                            text: modelData.summary
                            color: Theme.text2
                            font.pixelSize: 11
                            wrapMode: Text.Wrap
                            width: parent.width
                            maximumLineCount: 2
                        }
                        Text { text: modelData.icon + "  点击查看详细内容"; color: Theme.primary; font.pixelSize: 10 }
                    }
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        text: "›"
                        color: Theme.text2
                        font.pixelSize: 24
                    }
                }
                MouseArea { anchors.fill: parent; onClicked: root.openArticle(modelData.filename) }
            }
        }
    }
}
