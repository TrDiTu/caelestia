//! Authenticated Unix-domain JSON-RPC IPC (`$XDG_RUNTIME_DIR/caelestia-shell.sock`).
//!
//! Enforces `0700` parent dir, `0600` socket permissions, `SO_PEERCRED` UID match via `rustix`,
//! and a strict `64 KiB` frame cap.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use rustix::process::getuid;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};

use crate::CoreError;

pub const MAX_IPC_FRAME_BYTES: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum IpcRequest {
    Ping,
    Status,
    Quit,
    ListCommands,
    Call {
        target: String,
        method: String,
        #[serde(default)]
        args: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IpcResponse {
    pub ok: bool,
    pub payload: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl IpcResponse {
    #[must_use]
    pub fn ok(payload: serde_json::Value) -> Self {
        Self {
            ok: true,
            payload,
            error: None,
        }
    }

    #[must_use]
    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            ok: false,
            payload: serde_json::Value::Null,
            error: Some(msg.into()),
        }
    }
}

pub struct IpcServer {
    listener: UnixListener,
    socket_path: PathBuf,
}

impl IpcServer {
    /// Resolves `$XDG_RUNTIME_DIR/caelestia-shell.sock`.
    pub fn default_socket_path() -> Result<PathBuf, CoreError> {
        let runtime = std::env::var("XDG_RUNTIME_DIR")
            .map_err(|_| CoreError::MissingEnv("XDG_RUNTIME_DIR"))?;
        Ok(PathBuf::from(runtime).join("caelestia-shell.sock"))
    }

    /// Verifies `0700` parent directory ownership/mode, binds socket, and sets `0600` permissions.
    pub fn bind(socket_path: impl AsRef<Path>) -> Result<Self, CoreError> {
        let socket_path = socket_path.as_ref().to_path_buf();
        let parent = socket_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or_else(|| CoreError::InvalidInput("invalid IPC socket path".into()))?;

        if !parent.exists() {
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(parent)?;
        }

        let parent_meta = fs::metadata(parent)?;
        let my_uid = getuid().as_raw();
        if parent_meta.uid() != my_uid {
            return Err(CoreError::Security(
                "IPC socket parent directory is not owned by current user".into(),
            ));
        }
        if (parent_meta.mode() & 0o077) != 0 {
            return Err(CoreError::Security(
                "IPC socket parent directory has group/other permissions (must be 0700)".into(),
            ));
        }

        if socket_path.exists() {
            let _ = fs::remove_file(&socket_path);
        }

        let listener = UnixListener::bind(&socket_path)?;
        fs::set_permissions(&socket_path, fs::Permissions::from_mode(0o600))?;

        Ok(Self {
            listener,
            socket_path,
        })
    }

    #[must_use]
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// Accepts a connection and enforces `SO_PEERCRED` UID == current UID before returning.
    pub async fn accept_verified(&self) -> Result<UnixStream, CoreError> {
        let (stream, _) = self.listener.accept().await?;
        let cred = stream
            .peer_cred()
            .map_err(|e| CoreError::Security(format!("SO_PEERCRED failed: {e}")))?;
        let my_uid = getuid().as_raw();
        if cred.uid() != my_uid {
            return Err(CoreError::Security(format!(
                "unauthorized IPC peer uid {} (expected {my_uid})",
                cred.uid()
            )));
        }
        Ok(stream)
    }

    /// Reads one JSON-line `IpcRequest`, enforces `64 KiB` cap, invokes `handler`, and replies.
    pub async fn serve_one<F>(&self, mut handler: F) -> Result<(), CoreError>
    where
        F: FnMut(IpcRequest) -> IpcResponse,
    {
        let mut stream = self.accept_verified().await?;
        let req: IpcRequest = read_bounded_json(&mut stream).await?;
        let resp = handler(req);
        write_json_line(&mut stream, &resp).await
    }
}

impl Drop for IpcServer {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.socket_path);
    }
}

pub struct IpcClient;

impl IpcClient {
    /// Connects to `socket_path`, sends one `IpcRequest`, and reads the bounded `IpcResponse`.
    pub async fn send(socket_path: &Path, request: &IpcRequest) -> Result<IpcResponse, CoreError> {
        let mut stream = UnixStream::connect(socket_path).await?;
        write_json_line(&mut stream, request).await?;
        read_bounded_json(&mut stream).await
    }
}

async fn read_bounded_json<T: serde::de::DeserializeOwned>(
    stream: &mut UnixStream,
) -> Result<T, CoreError> {
    let limited = stream.take((MAX_IPC_FRAME_BYTES as u64) + 1);
    let mut reader = BufReader::new(limited);
    let mut line = String::new();
    let n = reader.read_line(&mut line).await?;
    if n == 0 {
        return Err(CoreError::InvalidInput("empty IPC message".into()));
    }
    if n > MAX_IPC_FRAME_BYTES {
        return Err(CoreError::Security("IPC frame exceeds 64 KiB limit".into()));
    }
    Ok(serde_json::from_str(line.trim_end())?)
}

async fn write_json_line<T: Serialize>(
    stream: &mut UnixStream,
    value: &T,
) -> Result<(), CoreError> {
    let mut bytes = serde_json::to_vec(value)?;
    if bytes.len() >= MAX_IPC_FRAME_BYTES {
        return Err(CoreError::InvalidInput(
            "IPC response exceeds 64 KiB limit".into(),
        ));
    }
    bytes.push(b'\n');
    stream.write_all(&bytes).await?;
    stream.flush().await?;
    Ok(())
}
