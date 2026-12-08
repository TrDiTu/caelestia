pragma ComponentBehavior: Bound

import org.kde.pipewire as Pipewire
import QtQuick
import Quickshell.Widgets
import Caelestia.Config
import Caelestia.Services
import qs.services

Item {
    id: root

    required property string address
    property bool active: true
    /// Shown until the first frame arrives, and whenever there is no stream.
    property url fallbackIcon: ""
    property real fallbackScale: 0.5
    property real sourceAspect: 16 / 9
    // Every PipeWire frame repaints the whole shell window the preview sits in
    /// (a fullscreen layer surface), so a live stream costs as much GPU as the
    /// previewed window's own frame rate: an overview of terminals, a browser
    /// and a chat client measured 107 repaints/s, ~47% of the iGPU, while
    /// standing still. Sampling a few frames a second keeps the thumbnail
    /// current at a fraction of that. The rate is PreviewClock.hz, shared so
    /// all previews refresh in the same repaint.

    readonly property bool hasStream: stream.available && root.hasSnapshot
    property bool hasSnapshot: false

    WindowStream {
        id: stream

        active: root.active && GlobalConfig.bar.livePreviews
        address: root.address

        onAvailableChanged: {
            if (!available) {
                root.hasSnapshot = false;
                sampler.capturing = false;
            }
        }
    }

    CachingIconImage {
        anchors.centerIn: parent
        implicitSize: Math.min(root.width, root.height) * root.fallbackScale
        source: root.fallbackIcon
        visible: !root.hasStream
        z: 0
    }

    // What is on screen: the last frame taken from the stream. It only changes
    // when scheduleUpdate() is called, so stream frames that arrive between
    // samples are never drawn.
    ShaderEffectSource {
        id: snapshot

        anchors.fill: pipewireItem
        sourceItem: pipewireItem
        hideSource: true
        live: false
        visible: root.hasStream
        z: 1
    }

    // Samples the stream: shows the source item (which resumes the PipeWire
    // stream, KPipeWire ties stream activity to visibility), copies the first
    // frame that arrives into `snapshot`, then hides it again so the stream
    // pauses and stops repainting the window until the next sample.
    Item {
        id: sampler

        property bool capturing: false

        function start(): void {
            if (!stream.available || capturing)
                return;
            capturing = true;
            giveUp.restart();
        }

        // Frames still to be swapped before the source may be hidden again.
        property int releaseAfter: 0

        function take(): void {
            if (!capturing)
                return;
            snapshot.scheduleUpdate();
            root.hasSnapshot = true;
            // The copy is made in the next frame the window renders. A frame may
            // already be in flight when this runs, so wait for two swaps, then
            // hide the source at once: every further stream frame would cost a
            // repaint of the whole shell window.
            releaseAfter = 2;
        }

        function release(): void {
            releaseAfter = 0;
            giveUp.stop();
            capturing = false;
        }

        readonly property bool subscribed: stream.available && root.visible

        onSubscribedChanged: {
            PreviewClock.users += subscribed ? 1 : -1;
            if (subscribed)
                start(); // first frame now, not on the next tick
        }
        Component.onDestruction: {
            if (subscribed)
                PreviewClock.users -= 1;
        }

        Connections {
            target: PreviewClock
            enabled: sampler.subscribed

            function onTick(): void {
                sampler.start();
            }
        }

        // A window that is not repainting sends no new frame when the stream
        // resumes; the snapshot is still current then, so just stop waiting.
        Timer {
            id: giveUp

            interval: 400
            onTriggered: sampler.release()
        }

        Connections {
            target: root.Window.window
            enabled: sampler.releaseAfter > 0

            function onFrameSwapped(): void {
                if (--sampler.releaseAfter <= 0)
                    sampler.release();
            }
        }
    }

    Pipewire.PipeWireSourceItem {
        id: pipewireItem

        readonly property real fitted: root.sourceAspect > (root.width / Math.max(1, root.height)) ? root.width / root.sourceAspect : root.height

        anchors.centerIn: parent
        height: fitted
        visible: stream.available && sampler.capturing
        width: fitted * root.sourceAspect
        z: 1

        onReadyChanged: {
            if (ready)
                sampler.take();
        }

        // objectSerial is the binding that works for an unprivileged client;
        // nodeId is deprecated upstream and needs PipeWire registry access this
        // shell does not have. Older KPipeWire only has the latter, so pick
        // whichever the installed version actually exposes.
        Component.onCompleted: {
            if ("objectSerial" in this)
                this.objectSerial = Qt.binding(() => stream.objectSerial);
            else if ("nodeId" in this)
                this.nodeId = Qt.binding(() => stream.nodeId);
        }
    }
}
