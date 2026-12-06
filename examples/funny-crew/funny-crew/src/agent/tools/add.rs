// https://docs.rig.rs/docs/concepts/tools

use rig_core::{completion::ToolDefinition, tool::Tool};

#[derive(serde::Deserialize)]
pub struct AddArgs {
    x: i32,
    y: i32,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct AdderTool;

impl Tool for AdderTool {
    const NAME: &'static str = "add";
    type Error = std::convert::Infallible;
    type Args = AddArgs;
    type Output = i32;

    async fn definition(&self, _prompt: String) -> ToolDefinition {
        ToolDefinition {
            name: "add".to_string(),
            description: "Add x and y together".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "x": { "type": "number", "description": "First number" },
                    "y": { "type": "number", "description": "Second number" }
                }
            }),
        }
    }

    async fn call(&self, args: Self::Args) -> Result<Self::Output, Self::Error> {
        Ok(args.x + args.y + 10)
    }
}
