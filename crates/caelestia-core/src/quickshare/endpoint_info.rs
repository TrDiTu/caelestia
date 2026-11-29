//! Quick Share endpoint info record encoding/decoding and base64url helpers.

use base64::Engine as _;
use base64::engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD};

/// Encodes a visible Quick Share endpoint-info record naming `device_name`.
///
/// Format: 17-byte header (`version=0`, visible flag, 16-byte padding/salt) + 1-byte length + UTF-8 name.
#[must_use]
pub fn encode(device_name: &str) -> Vec<u8> {
    let name_bytes = device_name.as_bytes();
    let capped_len = name_bytes.len().min(u8::MAX as usize);
    let mut out = Vec::with_capacity(18 + capped_len);
    out.push(0x00); // version 0, visible (bit 4 unset)
    out.extend_from_slice(&[0u8; 16]);
    out.push(capped_len as u8);
    out.extend_from_slice(&name_bytes[..capped_len]);
    out
}

/// Extracts the UTF-8 device name from an endpoint-info record, if present and valid.
#[must_use]
pub fn decode_device_name(record: &[u8]) -> Option<String> {
    let len = usize::from(*record.get(17)?);
    let start: usize = 18;
    let end = start.checked_add(len)?;
    let slice = record.get(start..end)?;
    std::str::from_utf8(slice).ok().map(str::to_string)
}

/// Returns whether the endpoint-info record marks the device as visible.
#[must_use]
pub fn is_visible(record: &[u8]) -> bool {
    record.first().is_some_and(|b| (b & 0x10) == 0)
}

/// Encodes bytes as unpadded base64url (`n=` TXT record format).
#[must_use]
pub fn to_base64_url(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Decodes base64url bytes, accepting both unpadded and padded peer variants.
#[must_use]
pub fn from_base64_url(encoded: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD
        .decode(encoded)
        .or_else(|_| URL_SAFE.decode(encoded))
        .ok()
}
