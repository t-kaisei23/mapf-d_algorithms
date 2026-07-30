use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::Position;

pub type TaskId = String;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub released_at: usize,
    pub stages: Vec<TaskStage>,
    #[serde(default)]
    pub constraints: TaskConstraints,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskStage {
    pub operation: TaskOperation,
    pub target: TaskTarget,
    #[serde(default)]
    pub service_time: usize,
    #[serde(default = "default_quantity")]
    pub quantity: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskOperation {
    Pickup,
    Delivery,
    Visit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TaskTarget {
    Fixed { position: Position },
    AnyOf { positions: Vec<Position> },
}

impl TaskTarget {
    pub fn positions(&self) -> &[Position] {
        match self {
            Self::Fixed { position } => std::slice::from_ref(position),
            Self::AnyOf { positions } => positions,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskConstraints {
    #[serde(default)]
    pub deadline: Option<usize>,
    #[serde(default)]
    pub priority: i32,
    #[serde(default = "default_required_agents")]
    pub required_agents: usize,
}

impl Default for TaskConstraints {
    fn default() -> Self {
        Self {
            deadline: None,
            priority: 0,
            required_agents: 1,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskSchedule {
    #[serde(default)]
    pub tasks: Vec<Task>,
}

fn default_quantity() -> usize {
    1
}

fn default_required_agents() -> usize {
    1
}
