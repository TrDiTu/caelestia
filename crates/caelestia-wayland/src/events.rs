//! Zero-polling `calloop::channel` wakeup handle for background IPC/config/D-Bus tasks.

#![forbid(unsafe_code)]

use calloop::channel::Sender;

/// Cloneable handle allowing background threads/tasks to wake the Wayland event loop.
#[derive(Debug)]
pub struct BridgeHandle<M> {
    tx: Sender<M>,
}

impl<M> Clone for BridgeHandle<M> {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
        }
    }
}

impl<M> BridgeHandle<M> {
    #[must_use]
    pub const fn new(tx: Sender<M>) -> Self {
        Self { tx }
    }

    /// Sends a message to [`crate::ShellProgram::update`] and wakes `calloop` immediately.
    pub fn send(&self, msg: M) -> bool {
        self.tx.send(msg).is_ok()
    }
}
