use crate::error::Result;
use crate::types::{Action, AgentState, LocalObservation, Scenario, Solution, WorldState};

pub trait MapfSolver {
    fn name(&self) -> &'static str;
    fn solve(&self, scenario: &Scenario) -> Result<Solution>;
}

pub trait DecentralizedPolicy {
    fn name(&self) -> &'static str;
    fn next_action(&self, agent: &AgentState, observation: &LocalObservation) -> Action;
}

pub trait Simulator {
    fn step(&mut self) -> Result<()>;
    fn world_state(&self) -> &WorldState;
}

