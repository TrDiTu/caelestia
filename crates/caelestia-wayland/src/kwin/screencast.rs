//! KWin `zkde_screencast_unstable_v1` PipeWire stream handle with `Drop` cleanup.

#![forbid(unsafe_code)]

use wayland_protocols_plasma::screencast::v1::client::zkde_screencast_stream_unstable_v1::ZkdeScreencastStreamUnstableV1;

/// Owns a `ZkdeScreencastStreamUnstableV1` and closes it automatically on drop (`#201`/`#496` guard).
#[derive(Debug)]
pub struct ScreencastStreamHandle {
    stream: ZkdeScreencastStreamUnstableV1,
    pub node_id: Option<u32>,
    pub closed: bool,
}

impl ScreencastStreamHandle {
    #[must_use]
    pub const fn new(stream: ZkdeScreencastStreamUnstableV1) -> Self {
        Self {
            stream,
            node_id: None,
            closed: false,
        }
    }

    #[must_use]
    pub const fn raw(&self) -> &ZkdeScreencastStreamUnstableV1 {
        &self.stream
    }
}

impl Drop for ScreencastStreamHandle {
    fn drop(&mut self) {
        if !self.closed {
            self.stream.close();
            self.closed = true;
        }
    }
}
