use rig_core::{completion::ToolDefinition, tool::Tool};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationStatus {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "not_ok")]
    NotOk,
}

#[derive(Deserialize, Serialize)]
pub struct StatusArgs {
    pub status: ValidationStatus,
    pub reason: String,
}

#[derive(Deserialize, Serialize)]
pub struct StatusTool;

impl Tool for StatusTool {
    const NAME: &'static str = "make_status";
    type Error = std::convert::Infallible;
    type Args = StatusArgs;
    type Output = StatusArgs;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: "Final validation answer formatter.".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "status": {
                        "type": "string",
                        "enum": ["ok", "not_ok"],
                        "description": "Validation result"
                    },
                    "reason": {
                        "type": "string",
                        "description": "Reason for the decision"
                    }
                },
                "required": ["status", "reason"]
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        Ok(StatusArgs {
            status: args.status,
            reason: args.reason,
        })
    }
}
