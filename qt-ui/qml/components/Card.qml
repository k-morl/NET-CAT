import QtQuick 2.15
import ".."

Rectangle {
    id: root
    property alias title: titleText.text
    property alias subtitle: subtitleText.text
    property alias content: contentCol.data
    property bool showHeader: titleText.text.length > 0
    default property alias unused: contentCol.data

    radius: Theme.radius
    height: Math.max(contentCol.height + Theme.pad * 2, 58)
    color: Theme.surface
    border.width: 1
    border.color: Theme.line

    Rectangle {
        anchors.fill: parent
        radius: parent.radius
        color: Theme.shadow
        z: -1
        anchors.margins: 2
    }

    Column {
        id: contentCol
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.margins: Theme.pad
        spacing: 10

        Column {
            visible: root.showHeader
            spacing: 2
            width: parent.width
            Text {
                id: titleText
                color: Theme.text
                font.pixelSize: 16
                font.bold: true
            }
            Text {
                id: subtitleText
                visible: text.length > 0
                color: Theme.text2
                font.pixelSize: 12
                wrapMode: Text.Wrap
                width: parent.width
            }
        }
    }
}
