pragma Singleton
import QtQuick 2.15

QtObject {
    property bool dark: false

    property color bg: dark ? "#000000" : "#F2F2F7"
    property color surface: dark ? "#1C1C1E" : "#FFFFFF"
    property color surface2: dark ? "#2C2C2E" : "#E9E9EE"
    property color line: dark ? "#3A3A3C" : "#E5E5EA"
    property color text: dark ? "#FFFFFF" : "#1C1C1E"
    property color text2: dark ? "#8E8E93" : "#6E6E73"
    property color primary: "#007AFF"
    property color green: "#34C759"
    property color purple: "#5856D6"
    property color orange: "#FF9F0A"
    property color red: "#FF3B30"
    property color blueSoft: dark ? "#123A63" : "#E5F1FF"
    property color greenSoft: dark ? "#123F2A" : "#E5F8EA"
    property color orangeSoft: dark ? "#4A3210" : "#FFF2DF"
    property color purpleSoft: dark ? "#312A58" : "#EEEAFE"
    property color redSoft: dark ? "#4A1F1D" : "#FFE9E8"
    property color shadow: dark ? "#55000000" : "#14000000"

    property int radius: 16
    property int pad: 18
}
