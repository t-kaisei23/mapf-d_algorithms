use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::map::GridMap;

pub type AgentId = String;
pub type TaskId = String;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

impl Position {
    pub fn manhattan_distance(self, other: Self) -> usize {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSpec {
    pub id: AgentId,
    pub start: Position,
    pub goal: Position,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scenario {
    pub map: GridMap,
    pub agents: Vec<AgentSpec>,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trajectory {
    pub steps: Vec<Vec<Position>>,
}

impl Trajectory {
    pub fn to_visualizer_text(&self) -> String {
        self.steps
            .iter()
            .enumerate()
            .map(|(time, positions)| {
                let body = positions
                    .iter()
                    .map(|position| format!("({},{} )", position.x, position.y))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{time}:{}", body.replace(" ", ""))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Metrics {
    pub status: String,
    pub path_costs: Vec<usize>,
    pub sum_of_costs: usize,
    pub makespan: usize,
    pub runtime_ms: u128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Solution {
    pub solver_name: String,
    pub trajectory: Trajectory,
    pub metrics: Metrics,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub pickup: Position,
    pub delivery: Position,
    #[serde(default)]
    pub released_at: Option<usize>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TaskStream {
    #[serde(default)]
    pub tasks: Vec<Task>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentState {
    pub id: AgentId,
    pub position: Position,
    #[serde(default)]
    pub current_task: Option<TaskId>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WorldState {
    pub time: usize,
    #[serde(default)]
    pub agents: Vec<AgentState>,
    #[serde(default)]
    pub tasks: Vec<Task>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalObservation {
    pub time: usize,
    pub self_state: AgentState,
    #[serde(default)]
    pub nearby_agents: Vec<AgentState>,
    #[serde(default)]
    pub visible_tasks: Vec<Task>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Wait,
    MoveNorth,
    MoveSouth,
    MoveEast,
    MoveWest,
}

#[cfg(test)]
mod tests {
    use super::{Position, Trajectory};

    #[test]
    fn visualizer_text_is_stable() {
        let trajectory = Trajectory {
            steps: vec![
                vec![Position { x: 0, y: 1 }, Position { x: 2, y: 3 }],
                vec![Position { x: 1, y: 1 }, Position { x: 2, y: 4 }],
            ],
        };

        let actual = trajectory.to_visualizer_text();
        let expected = "0:(0,1),(2,3)\n1:(1,1),(2,4)";
        assert_eq!(actual, expected);
    }
}
