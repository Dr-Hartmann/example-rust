use crate::StatusArgs;
use std::future::Future;

pub trait Assistant {
    fn prompt(&self, prompt: &str) -> impl Future<Output = anyhow::Result<String>>;
    // fn prompt_typed(&self, prompt: &str) -> impl Future<Output = anyhow::Result<Root>>;
}

pub trait Validator {
    fn validate(&self, input: &str, rules: &str) -> impl Future<Output = anyhow::Result<StatusArgs>>;
}

// pub trait Comparer {
//     fn compare(
//         &self,
//         old: &str,
//         new: &str,
//         rules: &str,
//     ) -> impl Future<Output = anyhow::Result<StatusArgs>>;
// }

// use schemars::JsonSchema;
// use serde::{Deserialize, Serialize};

// #[derive(Serialize, Deserialize, JsonSchema, Debug)]
// pub struct Step {
//     pub step_number: i32,
//     pub action: String,
//     pub tag: i32,
// }

// #[derive(Serialize, Deserialize, JsonSchema, Debug)]
// pub struct Root {
//     pub scenario: Vec<Step>,
//     pub file_paths: Vec<String>,
//     pub message: String,
// }
