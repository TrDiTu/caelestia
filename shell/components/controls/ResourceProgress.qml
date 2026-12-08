import QtQuick
import Caelestia.Config
import qs.components

// A CircularProgress for a resource reading that refreshes every second or so
// (CPU, memory, storage, GPU).
//
// Animating every refresh kept the shell window repainting at the panel's
// refresh rate for ~270 ms of each second (~40 frames/s on a 144 Hz panel)
// even when the reading moved by a fraction of a percent, which no one can
// see on the arc. Changes below `animateThreshold` now jump instead; larger
// ones still animate.
CircularProgress {
    id: root

    /// The reading, 0..1. Use this instead of `value`.
    required property real source
    /// Smallest change, as a fraction of the full arc, that animates.
    property real animateThreshold: 0.03

    property bool _animate: false

    function _apply(): void {
        const v = isNaN(root.source) ? 0 : root.source;
        // Decide before writing: the Behavior reads `enabled` when clampedVal changes.
        root._animate = Math.abs(v - root.value) >= root.animateThreshold;
        root.value = v;
    }

    onSourceChanged: _apply()
    Component.onCompleted: {
        root._animate = false;
        root.value = isNaN(root.source) ? 0 : root.source;
    }

    Behavior on clampedVal {
        enabled: root._animate

        Anim {}
    }
}
