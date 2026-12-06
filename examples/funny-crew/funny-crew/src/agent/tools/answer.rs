use rig_core::{completion::ToolDefinition, tool::Tool};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnswerStep {
    pub order: i32,
    pub action: String,
    pub tag: u8,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnswerArgs {
    pub topic: String,
    pub message: String,
    pub steps: Vec<AnswerStep>,
    pub file_paths: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnswerTool;

impl Tool for AnswerTool {
    const NAME: &'static str = "answer";
    type Error = std::convert::Infallible;
    type Args = AnswerArgs;
    type Output = AnswerArgs;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: Self::NAME.to_string(),
            description: "Final answer formatter. Use this tool to return a scenario as strict JSON with ordered steps and file paths.".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "topic": {
                        "type": "string",
                        "description": "The main topic or title of the scenario."
                    },
                    "message": {
                        "type": "string",
                        "description": "Additional context, summary, or final response message."
                    },
                    "steps": {
                        "type": "array",
                        "description": "Ordered scenario actions.",
                        "items": {
                            "type": "object",
                            "properties": {
                                "order": {
                                    "type": "integer",
                                    "description": "Scenario action order number."
                                },
                                "action": {
                                    "type": "string",
                                    "description": "Scenario action title or sequence step."
                                },
                                "tag": {
                                    "type": "integer",
                                    "enum": [0, 1, 2, 3, 4],
                                    "description": concat!(
                                        "Manual tag-code for generated scenario patching: ",
                                        "0 means ok; ",
                                        "1 means wording needs adjustment; ",
                                        "2 means remove step; ",
                                        "3 means step is misplaced; ",
                                        "4 means split step."
                                    )
                                }
                            },
                            "required": ["order", "action", "tag"]
                        }
                    },
                    "file_paths": {
                        "type": "array",
                        "description": "Paths to files related to the answer.",
                        "items": {
                            "type": "string"
                        }
                    }
                },
                "required": ["topic", "message", "steps", "file_paths"]
            }),

        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        Ok(args)
    }
}
