use serde::{Deserialize, Serialize};

pub type AgentId = String;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Wait,
    MoveNorth,
    MoveSouth,
    MoveEast,
    MoveWest,
}
