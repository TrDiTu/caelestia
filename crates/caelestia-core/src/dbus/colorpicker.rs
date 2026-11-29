//! KWin ColorPicker (`org.kde.kwin.ColorPicker.pick`) and shell-free `wl-copy` clipboard helper.

use std::io::Write;
use std::process::{Command, Stdio};

use zbus::Connection;

use crate::CoreError;

/// Formats an RGB color tuple as `#RRGGBB` lowercase hex.
#[must_use]
pub fn format_rgb_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Unpacks KWin's `QRgb` (`0xAARRGGBB` `u32`) into `#rrggbb`.
#[must_use]
pub fn qrgb_to_hex(argb: u32) -> String {
    let r = ((argb >> 16) & 0xff) as u8;
    let g = ((argb >> 8) & 0xff) as u8;
    let b = (argb & 0xff) as u8;
    format_rgb_hex(r, g, b)
}

/// Invokes KWin's interactive color picker and returns the picked `#rrggbb` string.
pub async fn pick_kwin_color() -> Result<String, CoreError> {
    let conn = Connection::session().await?;
    let proxy = zbus::Proxy::new(
        &conn,
        "org.kde.KWin",
        "/ColorPicker",
        "org.kde.kwin.ColorPicker",
    )
    .await?;
    let argb: u32 = proxy.call("pick", &()).await?;
    Ok(qrgb_to_hex(argb))
}

/// Copies `text` to the Wayland clipboard via `wl-copy` stdin pipe (zero `sh -c`).
pub fn copy_to_clipboard(text: &str) -> Result<(), CoreError> {
    let mut child = Command::new("wl-copy").stdin(Stdio::piped()).spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes())?;
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(CoreError::Io(std::io::Error::other(format!(
            "wl-copy exited with {status}"
        ))));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_qrgb_to_hex() {
        assert_eq!(qrgb_to_hex(0xff_1a_2b_3c), "#1a2b3c");
        assert_eq!(qrgb_to_hex(0x00_ff_00_80), "#ff0080");
    }
}
