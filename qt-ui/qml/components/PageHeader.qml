import QtQuick 2.15
import QtQuick.Controls 2.15
import ".."

Item {
    id: root
    property alias title: titleText.text
    property alias subtitle: subtitleText.text
    property bool backVisible: false
    signal backClicked()

    height: 70

    Row {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        spacing: 10

        ToolButton {
            visible: root.backVisible
            width: 36
            height: 36
            text: "<"
            font.pixelSize: 22
            onClicked: root.backClicked()
        }

        Column {
            spacing: 2
            Text {
                id: titleText
                color: Theme.text
                font.pixelSize: 21
                font.bold: true
            }
            Text {
                id: subtitleText
                visible: text.length > 0
                color: Theme.text2
                font.pixelSize: 12
            }
        }
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: 1
        color: Theme.line
    }
}
