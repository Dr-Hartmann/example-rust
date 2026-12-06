mod add;
mod answer;
mod status;

use add::AdderTool;
use answer::AnswerTool;
use status::StatusTool;
pub use status::{StatusArgs, ValidationStatus};

#[derive(Debug, Clone, serde::Deserialize, Eq, PartialEq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum ToolKind {
    Adder,
    Answer,
    Status,
    // TODO: передать от пользователя формат вывода
    // TODO: tools для создания задач, результатов,
    // let AgentTask = ...
    // let AgentResult = ...
}

use rig_core::tool::ToolDyn;
impl ToolKind {
    pub fn build(tools: &[ToolKind]) -> Vec<Box<dyn ToolDyn>> {
        let unique_types: std::collections::HashSet<_> = tools.iter().collect();

        unique_types
            .into_iter()
            .map(|t| match t {
                ToolKind::Adder => Box::new(AdderTool) as Box<dyn ToolDyn>,
                ToolKind::Answer => Box::new(AnswerTool) as Box<dyn ToolDyn>,
                ToolKind::Status => Box::new(StatusTool) as Box<dyn ToolDyn>,
            })
            .collect()
    }
}
