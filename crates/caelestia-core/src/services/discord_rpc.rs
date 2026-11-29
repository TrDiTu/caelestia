//! Bounded Discord IPC Unix socket client (`$XDG_RUNTIME_DIR/discord-ipc-0`).

use std::path::PathBuf;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

use crate::CoreError;

const MAX_DISCORD_FRAME_BYTES: usize = 65_536;

/// Minimal Discord Rich Presence IPC client with bounded frame reads.
pub struct DiscordRpcClient;

impl DiscordRpcClient {
    /// Resolves `$XDG_RUNTIME_DIR/discord-ipc-0`.
    pub fn default_socket_path() -> Result<PathBuf, CoreError> {
        let dir = dirs::runtime_dir().ok_or(CoreError::MissingEnv("XDG_RUNTIME_DIR"))?;
        Ok(dir.join("discord-ipc-0"))
    }

    /// Encodes a Discord IPC frame (`opcode: u32 LE`, `len: u32 LE`, `payload`).
    pub fn encode_frame(opcode: u32, payload_json: &str) -> Result<Vec<u8>, CoreError> {
        let bytes = payload_json.as_bytes();
        if bytes.len() > MAX_DISCORD_FRAME_BYTES {
            return Err(CoreError::Security(
                "discord IPC frame exceeds 64 KiB".into(),
            ));
        }
        let mut buf = Vec::with_capacity(8 + bytes.len());
        buf.extend_from_slice(&opcode.to_le_bytes());
        buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        buf.extend_from_slice(bytes);
        Ok(buf)
    }

    /// Sends a bounded handshake frame and reads at most `64 KiB` from the Discord socket.
    pub async fn ping_handshake(
        socket_path: &std::path::Path,
        client_id: &str,
    ) -> Result<String, CoreError> {
        let mut stream = UnixStream::connect(socket_path).await?;
        let payload = serde_json::json!({ "v": 1, "client_id": client_id }).to_string();
        let frame = Self::encode_frame(0, &payload)?;
        stream.write_all(&frame).await?;

        let mut hdr = [0u8; 8];
        stream.read_exact(&mut hdr).await?;
        let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
        if len > MAX_DISCORD_FRAME_BYTES {
            return Err(CoreError::Security(
                "discord IPC response exceeded 64 KiB".into(),
            ));
        }
        let mut body = vec![0u8; len];
        stream.read_exact(&mut body).await?;
        Ok(String::from_utf8_lossy(&body).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_oversized_discord_frame() {
        let huge = "x".repeat(70_000);
        assert!(DiscordRpcClient::encode_frame(1, &huge).is_err());
    }
}
