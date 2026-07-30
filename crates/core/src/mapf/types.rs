use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::{AgentId, GridMap, Position, Trajectory};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapfAgentSpec {
    pub id: AgentId,
    pub start: Position,
    pub goal: Position,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapfScenario {
    pub map: GridMap,
    pub agents: Vec<MapfAgentSpec>,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapfMetrics {
    pub status: String,
    pub path_costs: Vec<usize>,
    pub sum_of_costs: usize,
    pub makespan: usize,
    pub runtime_ms: u128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapfSolution {
    pub solver_name: String,
    pub trajectory: Trajectory,
    pub metrics: MapfMetrics,
}
