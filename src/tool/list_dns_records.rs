use rmcp::ErrorData as McpError;
use serde::Deserialize;
use serde_json::Value;

use crate::client::ApiClient;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct Params {
    /// Domain name (e.g. `example.com`).
    pub domain: String,
    /// Only records for this exact host, e.g. "www", or "@" for apex. Leave out for all.
    #[serde(default)]
    pub host: Option<String>,
}

pub async fn handle(client: &ApiClient, p: Params) -> Result<String, McpError> {
    let id = client.domain_id_by_name(&p.domain).await?;
    let path = format!("/domains/{id}/dns");
    let body = client.fetch_text(&path).await?;
    let Some(host) = p.host else {
        return Ok(body);
    };
    // Filtered here, as we want an exact match and the raw upstream JSON.
    let mut records: Vec<Value> = serde_json::from_str(&body)
        .map_err(|e| McpError::internal_error(format!("parsing {path}: {e}"), None))?;
    records.retain(|r| r.get("host").and_then(Value::as_str) == Some(host.as_str()));
    serde_json::to_string(&records)
        .map_err(|e| McpError::internal_error(format!("serializing {path}: {e}"), None))
}
