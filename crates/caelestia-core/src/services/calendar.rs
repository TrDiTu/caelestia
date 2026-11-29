//! Bounded local `.ics` (`VEVENT`) calendar parser for `CalendarMonth`.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::CoreError;

const MAX_ICS_BYTES: u64 = 4 * 1024 * 1024;

/// Single calendar event parsed from an `.ics` `VEVENT` block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub summary: String,
    pub date_yyyymmdd: String,
}

/// Reads and queries local `.ics` calendar files safely.
pub struct CalendarService;

impl CalendarService {
    /// Parses `BEGIN:VEVENT ... END:VEVENT` blocks from an `.ics` string.
    #[must_use]
    pub fn parse_ics(raw: &str) -> Vec<CalendarEvent> {
        let mut events = Vec::new();
        let mut in_event = false;
        let mut summary = String::new();
        let mut date = String::new();

        for line in raw.lines().map(str::trim) {
            if line == "BEGIN:VEVENT" {
                in_event = true;
                summary.clear();
                date.clear();
            } else if line == "END:VEVENT" {
                if in_event && !summary.is_empty() && date.len() == 8 {
                    events.push(CalendarEvent {
                        summary: summary.clone(),
                        date_yyyymmdd: date.clone(),
                    });
                }
                in_event = false;
            } else if in_event {
                if let Some(val) = line.strip_prefix("SUMMARY:") {
                    summary = val.trim().to_string();
                } else if let Some((_, rhs)) = line.split_once(':')
                    && line.starts_with("DTSTART")
                {
                    let digits: String =
                        rhs.chars().take(8).filter(|c| c.is_ascii_digit()).collect();
                    if digits.len() == 8 {
                        date = digits;
                    }
                }
            }
        }
        events
    }

    /// Reads a bounded `.ics` file (<= 4 MiB) inside `allowed_base`.
    pub fn load_ics_file(
        path: &Path,
        allowed_base: &Path,
    ) -> Result<Vec<CalendarEvent>, CoreError> {
        let cand = path.canonicalize()?;
        let base = allowed_base.canonicalize()?;
        if !cand.starts_with(&base) {
            return Err(CoreError::Security(
                "calendar path escapes allowed directory".into(),
            ));
        }
        let meta = std::fs::metadata(&cand)?;
        if meta.len() > MAX_ICS_BYTES {
            return Err(CoreError::Security(
                "calendar file exceeds 4 MiB cap".into(),
            ));
        }
        let text = std::fs::read_to_string(&cand)?;
        Ok(Self::parse_ics(&text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ics_vevents() {
        let ics = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART;VALUE=DATE:20261130\nSUMMARY:Release\nEND:VEVENT\nEND:VCALENDAR\n";
        let ev = CalendarService::parse_ics(ics);
        assert_eq!(ev.len(), 1);
        assert_eq!(ev[0].date_yyyymmdd, "20261130");
        assert_eq!(ev[0].summary, "Release");
    }
}
