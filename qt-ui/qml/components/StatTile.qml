import QtQuick 2.15
import ".."

Rectangle {
    id: root
    property string label: ""
    property string value: ""
    property color accent: Theme.primary
    property string glyph: ""

    radius: 12
    color: Theme.surface2
    border.width: 1
    border.color: Theme.line

    Column {
        anchors.centerIn: parent
        spacing: 4
        Text {
            text: root.glyph
            visible: root.glyph.length > 0
            color: root.accent
            font.pixelSize: 16
            anchors.horizontalCenter: parent.horizontalCenter
        }
        Text {
            text: root.label
            color: Theme.text2
            font.pixelSize: 11
            anchors.horizontalCenter: parent.horizontalCenter
        }
        Text {
            text: root.value
            color: root.accent
            font.pixelSize: root.value.length > 6 ? 12 : 15
            font.bold: true
            anchors.horizontalCenter: parent.horizontalCenter
            elide: Text.ElideRight
            maximumLineCount: 1
            width: root.width - 16
            horizontalAlignment: Text.AlignHCenter
        }
    }
}
