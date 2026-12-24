import QtQuick 2.15
import QtQuick.Controls 2.15
import "components"

Item {
    id: page
    property string pageName: "article"
    property string filename: ""

    function titleOf(name) {
        var list = backend.articles
        for (var i = 0; i < list.length; i++) {
            if (list[i].filename === name) return list[i].title
        }
        return "教程详情"
    }

    onFilenameChanged: {
        titleText.text = titleOf(filename)
        articleText.text = backend.articleHtml(filename)
        flick.contentY = 0
    }

    Column {
        anchors.fill: parent
        PageHeader {
            id: header
            width: parent.width
            title: "教程详情"
            subtitle: filename
            backVisible: true
            onBackClicked: stack.pop()
        }
        Text {
            id: titleText
            width: parent.width - 36
            anchors.horizontalCenter: parent.horizontalCenter
            topPadding: 10
            color: Theme.text
            font.pixelSize: 20
            font.bold: true
            wrapMode: Text.Wrap
        }
        Flickable {
            id: flick
            width: parent.width
            height: parent.height - header.height - titleText.height - 20
            contentWidth: width
            contentHeight: articleText.height + 24
            clip: true
            Text {
                id: articleText
                width: parent.width - 36
                anchors.horizontalCenter: parent.horizontalCenter
                textFormat: Text.RichText
                wrapMode: Text.Wrap
                color: Theme.text
                onLinkActivated: Qt.openUrlExternally(link)
            }
        }
    }
}
