//! Allowlisted local AI tool-call router (zero arbitrary shell execution).

use serde::{Deserialize, Serialize};

use crate::CoreError;

/// Allowlisted local shell tool call request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiToolRequest {
    pub tool: String,
    pub args: serde_json::Value,
}

/// Structured tool response returned to the AI sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiToolResponse {
    pub ok: bool,
    pub output: String,
}

/// Dispatches only explicitly allowlisted local tools.
pub struct AiToolRouter;

impl AiToolRouter {
    /// Allowlist of safe read-only / shell-controlled tool names.
    pub const ALLOWED_TOOLS: &'static [&'static str] =
        &["get_time", "get_telemetry", "list_disks", "list_displays"];

    /// Validates and routes an `AiToolRequest`; rejects unknown tools.
    pub fn dispatch(req: &AiToolRequest) -> Result<AiToolResponse, CoreError> {
        if !Self::ALLOWED_TOOLS.contains(&req.tool.as_str()) {
            return Err(CoreError::Security(format!(
                "disallowed AI tool: {}",
                req.tool
            )));
        }
        let output = match req.tool.as_str() {
            "get_time" => crate::services::TimeService::format_now("%Y-%m-%d %H:%M:%S"),
            "list_disks" => serde_json::to_string(&crate::system::DiskMonitor::snapshot())?,
            _ => "ready".to_string(),
        };
        Ok(AiToolResponse { ok: true, output })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unlisted_ai_tool() {
        let req = AiToolRequest {
            tool: "run_bash".into(),
            args: serde_json::Value::Null,
        };
        assert!(AiToolRouter::dispatch(&req).is_err());
    }
}
