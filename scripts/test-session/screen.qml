// The information over the game during a test run: shows the lines of the file MCI_LIVE names.
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Wayland

ShellRoot {
    PanelWindow {
        id: win
        property string shown: ""
        property bool recording: false
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
        WlrLayershell.namespace: "mci-test-screen"
        exclusionMode: ExclusionMode.Ignore
        mask: Region {}
        anchors { top: true; left: true }
        margins { top: 8; left: 8 }
        implicitWidth: 560
        implicitHeight: Math.max(1, text.implicitHeight + 12)
        color: "transparent"
        Rectangle {
            anchors.fill: parent
            visible: win.shown !== ""
            color: "#a0000000"
            border.width: win.recording ? 3 : 0
            border.color: "#ff3030"
            Text {
                id: text
                x: 8; y: 6
                width: parent.width - 16
                wrapMode: Text.Wrap
                color: win.recording ? "#ffb0b0" : "#e8e8e8"
                font.family: "monospace"
                font.pixelSize: 15
                text: win.shown
            }
        }
        FileView {
            id: file
            path: Quickshell.env("MCI_LIVE")
            printErrors: false
            onLoaded: {
                const lines = file.text().trim().split("\n");
                win.recording = lines.some(l => l.startsWith("recording\tRECORDING"));
                win.shown = lines.map(l => { const i = l.indexOf("\t"); return l.slice(0, i).padEnd(10) + l.slice(i + 1); }).join("\n");
            }
            onLoadFailed: win.shown = ""
        }
        Timer { interval: 250; running: true; repeat: true; onTriggered: file.reload() }
    }
}
