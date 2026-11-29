//! Dedicated PipeWire thread using `MainLoopRc` + `pipewire::channel` for deadlock-free stop.

use std::sync::{Arc, Mutex, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::CoreError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioNode {
    pub id: u32,
    pub name: String,
    pub media_class: String,
}

/// Manages a background PipeWire `MainLoopRc` thread and wakes it cleanly on `Drop`.
pub struct PipeWireWorker {
    nodes: Arc<Mutex<Vec<AudioNode>>>,
    quit_tx: Option<pipewire::channel::Sender<()>>,
    handle: Option<JoinHandle<Result<(), String>>>,
}

impl PipeWireWorker {
    /// Starts the PipeWire worker thread and waits briefly for initial graph enumeration.
    pub fn start() -> Result<Self, CoreError> {
        pipewire::init();
        let nodes = Arc::new(Mutex::new(Vec::new()));
        let nodes_cb = Arc::clone(&nodes);

        let (ready_tx, ready_rx) = mpsc::channel();
        let (quit_tx, quit_rx) = pipewire::channel::channel::<()>();

        let handle = std::thread::Builder::new()
            .name("caelestia-pipewire".to_string())
            .spawn(move || -> Result<(), String> {
                let mainloop =
                    pipewire::main_loop::MainLoopRc::new(None).map_err(|e| e.to_string())?;
                let context = pipewire::context::ContextRc::new(&mainloop, None)
                    .map_err(|e| e.to_string())?;
                let core = context.connect_rc(None).map_err(|e| e.to_string())?;
                let registry = core.get_registry_rc().map_err(|e| e.to_string())?;

                let _listener = registry
                    .add_listener_local()
                    .global(move |global| {
                        if let Some(props) = global.props
                            && let Some(media_class) = props.get("media.class")
                            && (media_class.starts_with("Audio/")
                                || media_class.starts_with("Stream/"))
                        {
                            let name = props
                                .get("node.description")
                                .or_else(|| props.get("node.name"))
                                .unwrap_or("unknown")
                                .to_string();
                            if let Ok(mut guard) = nodes_cb.lock() {
                                guard.push(AudioNode {
                                    id: global.id,
                                    name,
                                    media_class: media_class.to_string(),
                                });
                            }
                        }
                    })
                    .register();

                let ml_weak = mainloop.downgrade();
                let _quit_recv = quit_rx.attach(mainloop.loop_(), move |_| {
                    if let Some(ml) = ml_weak.upgrade() {
                        ml.quit();
                    }
                });

                let _ = ready_tx.send(());
                mainloop.run();
                Ok(())
            })
            .map_err(|e| CoreError::PipeWire(e.to_string()))?;

        ready_rx
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| CoreError::PipeWire("PipeWire thread startup timeout".into()))?;

        Ok(Self {
            nodes,
            quit_tx: Some(quit_tx),
            handle: Some(handle),
        })
    }

    /// Returns a snapshot of discovered PipeWire audio nodes.
    #[must_use]
    pub fn snapshot_nodes(&self) -> Vec<AudioNode> {
        self.nodes
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    /// Signals the PipeWire `MainLoopRc` to quit and joins the worker thread.
    pub fn stop(&mut self) -> Result<(), CoreError> {
        if let Some(tx) = self.quit_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.handle.take() {
            let (done_tx, done_rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = done_tx.send(handle.join());
            });
            let joined = done_rx
                .recv_timeout(Duration::from_secs(2))
                .map_err(|_| CoreError::PipeWire("PipeWire thread stop timeout".into()))?;
            joined
                .map_err(|_| CoreError::PipeWire("PipeWire thread panicked".into()))?
                .map_err(CoreError::PipeWire)?;
        }
        Ok(())
    }
}

impl Drop for PipeWireWorker {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
