import QtQuick 2.15
import QtQuick.Controls 2.15
import ".."

Button {
    id: root
    property color accent: Theme.primary

    implicitWidth: 120
    implicitHeight: 42
    enabled: !root.loading
    property bool loading: false

    background: Rectangle {
        radius: 12
        color: root.down ? Qt.darker(root.accent, 1.12) : root.accent
        opacity: root.enabled ? 1 : 0.45
    }
    contentItem: Row {
        spacing: 8
        anchors.centerIn: parent
        BusyIndicator {
            visible: root.loading
            running: root.loading
            width: 18
            height: 18
            palette.dark: "white"
        }
        Text {
            text: root.text
            color: "white"
            font.pixelSize: 14
            font.bold: true
            anchors.verticalCenter: parent.verticalCenter
        }
    }
}
