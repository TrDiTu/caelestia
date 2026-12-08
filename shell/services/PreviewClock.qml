pragma Singleton

import QtQuick
import Quickshell

// One clock for every live window preview (see WindowPreview.qml).
//
// Each preview sample makes the shell window repaint once. If every preview
// sampled on its own timer, an overview of ten windows would repaint 10x as
// often as one preview does; ticking them together lets all their new frames
// land in the same repaint.
Singleton {
    id: root

    /// Samples per second, shared by all previews.
    property real hz: 4
    /// Number of previews currently subscribed; the clock stops at zero.
    property int users: 0

    signal tick

    Timer {
        interval: Math.max(50, 1000 / Math.max(0.1, root.hz))
        repeat: true
        running: root.users > 0
        onTriggered: root.tick()
    }
}
