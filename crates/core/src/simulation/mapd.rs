use std::collections::HashSet;

use crate::domain::{AgentId, GridMap, Position, Trajectory};
use crate::error::{MapfdError, Result};
use crate::mapd::{MapdAgentSpec, TaskId};
use crate::pathfinding::PlannedPath;

#[derive(Clone, Debug)]
pub struct AgentExecution {
    pub id: AgentId,
    pub capacity: usize,
    pub position: Position,
    pub current_task: Option<TaskId>,
    pub path_start_time: usize,
    pub path: Vec<Position>,
    pub stage_completion_times: Vec<usize>,
    pub next_stage_index: usize,
}

impl AgentExecution {
    pub fn is_idle(&self) -> bool {
        self.current_task.is_none()
    }

    pub fn future_path(&self, time: usize) -> Vec<Position> {
        let offset = time.saturating_sub(self.path_start_time);
        if offset < self.path.len() {
            self.path[offset..].to_vec()
        } else {
            vec![self.position]
        }
    }
}

#[derive(Clone, Debug)]
pub struct MapdSimulation {
    pub time: usize,
    pub agents: Vec<AgentExecution>,
    history: Vec<Vec<Position>>,
    total_distance: usize,
}

impl MapdSimulation {
    pub fn new(agents: &[MapdAgentSpec]) -> Self {
        let executions = agents
            .iter()
            .map(|agent| AgentExecution {
                id: agent.id.clone(),
                capacity: agent.capacity,
                position: agent.start,
                current_task: None,
                path_start_time: 0,
                path: vec![agent.start],
                stage_completion_times: Vec::new(),
                next_stage_index: 0,
            })
            .collect::<Vec<_>>();
        let initial = executions.iter().map(|agent| agent.position).collect();
        Self {
            time: 0,
            agents: executions,
            history: vec![initial],
            total_distance: 0,
        }
    }

    pub fn assign_plan(&mut self, agent_index: usize, task_id: TaskId, plan: PlannedPath) {
        let agent = &mut self.agents[agent_index];
        agent.current_task = Some(task_id);
        agent.path_start_time = plan.start_time;
        agent.path = plan.positions;
        agent.stage_completion_times = plan.stage_completion_times;
        agent.next_stage_index = 0;
    }

    pub fn clear_task(&mut self, agent_index: usize) {
        let agent = &mut self.agents[agent_index];
        agent.current_task = None;
        agent.path_start_time = self.time;
        agent.path = vec![agent.position];
        agent.stage_completion_times.clear();
        agent.next_stage_index = 0;
    }

    pub fn advance(&mut self, map: &GridMap) -> Result<()> {
        let current = self
            .agents
            .iter()
            .map(|agent| agent.position)
            .collect::<Vec<_>>();
        let next_time = self.time + 1;
        let next = self
            .agents
            .iter()
            .map(|agent| {
                let offset = next_time.saturating_sub(agent.path_start_time);
                agent.path.get(offset).copied().unwrap_or(agent.position)
            })
            .collect::<Vec<_>>();

        validate_transition(map, &current, &next)?;
        for (agent, next_position) in self.agents.iter_mut().zip(next.iter().copied()) {
            if agent.position != next_position {
                self.total_distance += 1;
            }
            agent.position = next_position;
        }
        self.time = next_time;
        self.history.push(next);
        Ok(())
    }

    pub fn trajectory(&self) -> Trajectory {
        Trajectory {
            steps: self.history.clone(),
        }
    }

    pub fn total_distance(&self) -> usize {
        self.total_distance
    }
}

fn validate_transition(map: &GridMap, current: &[Position], next: &[Position]) -> Result<()> {
    if let Some(position) = next.iter().find(|position| !map.is_traversable(**position)) {
        return Err(MapfdError::Solver(format!(
            "agent moved to blocked or out-of-bounds position ({},{})",
            position.x, position.y
        )));
    }

    let mut occupied = HashSet::with_capacity(next.len());
    for position in next {
        if !occupied.insert(*position) {
            return Err(MapfdError::Solver(format!(
                "vertex collision at ({},{})",
                position.x, position.y
            )));
        }
    }

    for first in 0..current.len() {
        for second in (first + 1)..current.len() {
            if current[first] == next[second] && current[second] == next[first] {
                return Err(MapfdError::Solver(format!(
                    "edge-swap collision between agents {first} and {second}"
                )));
            }
        }
    }
    Ok(())
}
