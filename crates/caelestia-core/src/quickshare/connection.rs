//! Quick Share TCP framing, timeouts, and strict path-traversal filename sanitization.

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::CoreError;

pub const MAX_WIRE_FRAME_BYTES: usize = 16 * 1024 * 1024;
pub const IO_TIMEOUT: Duration = Duration::from_secs(30);

/// Sanitizes an incoming Quick Share filename, rejecting traversal, separators, NUL, and control chars.
pub fn sanitize_receive_filename(raw: &str) -> Result<String, CoreError> {
    if raw.is_empty()
        || raw.contains('\0')
        || raw.contains('/')
        || raw.contains('\\')
        || raw.chars().any(char::is_control)
    {
        return Err(CoreError::Security(
            "rejected unsafe Quick Share filename".into(),
        ));
    }

    let name = Path::new(raw)
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| CoreError::Security("invalid UTF-8 filename".into()))?;

    if name.is_empty() || name == "." || name == ".." || name.starts_with("..") {
        return Err(CoreError::Security(
            "rejected dot/traversal Quick Share filename".into(),
        ));
    }

    Ok(name.to_string())
}

/// Resolves a sanitized filename inside `receive_dir`, verifying canonicalized containment.
pub fn resolve_safe_receive_path(
    receive_dir: &Path,
    raw_filename: &str,
) -> Result<PathBuf, CoreError> {
    let safe_name = sanitize_receive_filename(raw_filename)?;
    std::fs::create_dir_all(receive_dir)?;
    let canonical_base = receive_dir.canonicalize()?;
    let target = canonical_base.join(&safe_name);
    if target.parent() != Some(canonical_base.as_path()) || !target.starts_with(&canonical_base) {
        return Err(CoreError::Security(
            "Quick Share target escaped receive directory".into(),
        ));
    }
    Ok(target)
}

/// Writes a bounded big-endian length-prefixed frame with a 30s timeout.
pub async fn write_frame(stream: &mut TcpStream, payload: &[u8]) -> Result<(), CoreError> {
    if payload.len() > MAX_WIRE_FRAME_BYTES {
        return Err(CoreError::InvalidInput(
            "outbound Quick Share frame exceeds 16 MiB".into(),
        ));
    }
    let len = u32::try_from(payload.len())
        .map_err(|_| CoreError::InvalidInput("frame length overflow".into()))?;

    tokio::time::timeout(IO_TIMEOUT, async {
        stream.write_all(&len.to_be_bytes()).await?;
        stream.write_all(payload).await?;
        stream.flush().await?;
        Ok::<(), std::io::Error>(())
    })
    .await
    .map_err(|_| CoreError::Timeout("Quick Share write timeout".into()))??;
    Ok(())
}

/// Reads a bounded big-endian length-prefixed frame with a 30s timeout.
pub async fn read_frame(stream: &mut TcpStream) -> Result<Vec<u8>, CoreError> {
    tokio::time::timeout(IO_TIMEOUT, async {
        let mut len_buf = [0u8; 4];
        stream.read_exact(&mut len_buf).await?;
        let len = u32::from_be_bytes(len_buf) as usize;
        if len > MAX_WIRE_FRAME_BYTES {
            return Err(CoreError::Security(format!(
                "inbound Quick Share frame {len} bytes exceeds 16 MiB cap"
            )));
        }
        let mut buf = vec![0u8; len];
        stream.read_exact(&mut buf).await?;
        Ok(buf)
    })
    .await
    .map_err(|_| CoreError::Timeout("Quick Share read timeout".into()))?
}
