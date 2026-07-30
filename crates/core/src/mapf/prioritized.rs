use std::collections::HashSet;
use std::time::Instant;

use crate::domain::Trajectory;
use crate::error::{MapfdError, Result};
use crate::mapf::{MapfMetrics, MapfScenario, MapfSolution, MapfSolver};
use crate::pathfinding::{ReservationTable, SpaceTimePlanner};

#[derive(Clone, Debug, Default)]
pub struct PrioritizedPlanningSolver {
    planner: SpaceTimePlanner,
}

impl MapfSolver for PrioritizedPlanningSolver {
    fn name(&self) -> &'static str {
        "prioritized"
    }

    fn solve(&self, scenario: &MapfScenario) -> Result<MapfSolution> {
        validate_scenario(scenario)?;
        let started = Instant::now();
        let mut reservations = ReservationTable::default();
        let mut paths = Vec::with_capacity(scenario.agents.len());

        for agent in &scenario.agents {
            let plan = self
                .planner
                .plan(
                    &scenario.map,
                    agent.start,
                    0,
                    &[vec![agent.goal]],
                    &reservations,
                )
                .map_err(|error| {
                    MapfdError::Solver(format!(
                        "agent `{}` could not be planned: {error}",
                        agent.id
                    ))
                })?;
            reservations.reserve_path(&plan.positions);
            paths.push(plan.positions);
        }

        let path_costs = paths
            .iter()
            .map(|path| path.len().saturating_sub(1))
            .collect::<Vec<_>>();
        let makespan = path_costs.iter().copied().max().unwrap_or(0);

        Ok(MapfSolution {
            solver_name: self.name().to_owned(),
            trajectory: Trajectory::from_paths(&paths),
            metrics: MapfMetrics {
                status: "solved".to_owned(),
                sum_of_costs: path_costs.iter().sum(),
                path_costs,
                makespan,
                runtime_ms: started.elapsed().as_millis(),
            },
        })
    }
}

fn validate_scenario(scenario: &MapfScenario) -> Result<()> {
    if scenario.agents.is_empty() {
        return Err(MapfdError::InvalidScenario(
            "scenario must contain at least one agent".to_owned(),
        ));
    }

    let mut seen_agent_ids = HashSet::with_capacity(scenario.agents.len());
    let mut seen_starts = HashSet::with_capacity(scenario.agents.len());
    for agent in &scenario.agents {
        if !scenario.map.is_traversable(agent.start) {
            return Err(MapfdError::InvalidScenario(format!(
                "agent `{}` start is blocked or out of bounds",
                agent.id
            )));
        }
        if !scenario.map.is_traversable(agent.goal) {
            return Err(MapfdError::InvalidScenario(format!(
                "agent `{}` goal is blocked or out of bounds",
                agent.id
            )));
        }
        if !seen_agent_ids.insert(agent.id.clone()) {
            return Err(MapfdError::InvalidScenario(format!(
                "duplicate agent id `{}`",
                agent.id
            )));
        }
        if !seen_starts.insert(agent.start) {
            return Err(MapfdError::InvalidScenario(format!(
                "duplicate start position at ({},{})",
                agent.start.x, agent.start.y
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::domain::{GridMap, Position};
    use crate::mapf::{MapfAgentSpec, MapfScenario, MapfSolver, PrioritizedPlanningSolver};

    #[test]
    fn prioritized_solver_solves_simple_case() {
        let map = GridMap::from_rows(&vec![".....".to_owned(); 5], 5, 5).expect("map should parse");
        let scenario = MapfScenario {
            map,
            agents: vec![
                MapfAgentSpec {
                    id: "a0".to_owned(),
                    start: Position { x: 0, y: 0 },
                    goal: Position { x: 4, y: 0 },
                },
                MapfAgentSpec {
                    id: "a1".to_owned(),
                    start: Position { x: 4, y: 4 },
                    goal: Position { x: 0, y: 4 },
                },
            ],
            metadata: Default::default(),
        };

        let solution = PrioritizedPlanningSolver::default()
            .solve(&scenario)
            .expect("scenario should solve");
        assert_eq!(solution.metrics.status, "solved");
        assert_eq!(solution.trajectory.steps[0].len(), 2);
    }
}
