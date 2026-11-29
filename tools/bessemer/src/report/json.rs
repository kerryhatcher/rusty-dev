//! JSON renderer.

use super::{RenderError, Report};

/// Render the report as pretty JSON with a trailing newline.
///
/// # Errors
/// Returns `RenderError` when the report cannot be serialized.
pub fn render(report: &Report) -> Result<String, RenderError> {
    let mut s = serde_json::to_string_pretty(report).map_err(|e| RenderError(e.to_string()))?;
    s.push('\n');
    Ok(s)
}
