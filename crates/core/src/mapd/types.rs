use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::{Action, AgentId, GridMap, Position, Trajectory};
use crate::mapd::{Task, TaskId, TaskOperation, TaskSchedule};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapdAgentSpec {
    pub id: AgentId,
    pub start: Position,
    #[serde(default = "default_capacity")]
    pub capacity: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapdScenario {
    pub map: GridMap,
    pub agents: Vec<MapdAgentSpec>,
    pub task_schedule: TaskSchedule,
    pub max_time: usize,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapdAgentState {
    pub id: AgentId,
    pub position: Position,
    pub capacity: usize,
    pub load: usize,
    #[serde(default)]
    pub current_task: Option<TaskId>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WorldState {
    pub time: usize,
    #[serde(default)]
    pub agents: Vec<MapdAgentState>,
    #[serde(default)]
    pub available_tasks: Vec<Task>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalObservation {
    pub time: usize,
    pub self_state: MapdAgentState,
    #[serde(default)]
    pub nearby_agents: Vec<MapdAgentState>,
    #[serde(default)]
    pub visible_tasks: Vec<Task>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapdEvent {
    pub time: usize,
    #[serde(flatten)]
    pub kind: MapdEventKind,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum MapdEventKind {
    TaskReleased {
        task_id: TaskId,
    },
    TaskAssigned {
        task_id: TaskId,
        agent_id: AgentId,
    },
    StageCompleted {
        task_id: TaskId,
        agent_id: AgentId,
        stage_index: usize,
        operation: TaskOperation,
        position: Position,
    },
    TaskCompleted {
        task_id: TaskId,
        agent_id: AgentId,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskOutcome {
    pub task_id: TaskId,
    pub released_at: usize,
    pub agent_id: Option<AgentId>,
    pub assigned_at: Option<usize>,
    pub picked_up_at: Option<usize>,
    pub completed_at: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapdMetrics {
    pub tasks_total: usize,
    pub tasks_completed: usize,
    pub makespan: usize,
    pub total_distance: usize,
    pub mean_service_time: Option<f64>,
    pub runtime_ms: u128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapdResult {
    pub solver_name: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<String>,
    pub metrics: MapdMetrics,
    pub task_outcomes: Vec<TaskOutcome>,
}

#[derive(Clone, Debug)]
pub struct MapdSolution {
    pub trajectory: Trajectory,
    pub tasks: TaskSchedule,
    pub events: Vec<MapdEvent>,
    pub result: MapdResult,
}

pub trait DecentralizedPolicy {
    fn name(&self) -> &'static str;
    fn next_action(&self, agent: &MapdAgentState, observation: &LocalObservation) -> Action;
}

fn default_capacity() -> usize {
    1
}
