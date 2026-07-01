use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::time::Instant;

use crate::error::{MapfdError, Result};
use crate::map::GridMap;
use crate::reservation::ReservationTable;
use crate::traits::MapfSolver;
use crate::types::{AgentSpec, Metrics, Position, Scenario, Solution, Trajectory};

#[derive(Clone, Debug)]
pub struct PrioritizedPlanningSolver {
    horizon_padding: usize,
}

impl Default for PrioritizedPlanningSolver {
    fn default() -> Self {
        Self { horizon_padding: 16 }
    }
}

impl MapfSolver for PrioritizedPlanningSolver {
    fn name(&self) -> &'static str {
        "prioritized"
    }

    fn solve(&self, scenario: &Scenario) -> Result<Solution> {
        validate_scenario(scenario)?;
        let started = Instant::now();
        let mut reservations = ReservationTable::default();
        let mut paths = Vec::with_capacity(scenario.agents.len());

        for agent in &scenario.agents {
            let path = plan_single_agent(agent, &scenario.map, &reservations, self.horizon_padding)
                .map_err(|error| {
                    MapfdError::Solver(format!("agent `{}` could not be planned: {error}", agent.id))
                })?;
            reservations.reserve_path(&path);
            paths.push(path);
        }

        let path_costs = paths.iter().map(|path| path.len().saturating_sub(1)).collect::<Vec<_>>();
        let makespan = path_costs.iter().copied().max().unwrap_or(0);
        let sum_of_costs = path_costs.iter().sum();
        let trajectory = build_trajectory(&paths);
        let runtime_ms = started.elapsed().as_millis();

        Ok(Solution {
            solver_name: self.name().to_owned(),
            trajectory,
            metrics: Metrics {
                status: "solved".to_owned(),
                path_costs,
                sum_of_costs,
                makespan,
                runtime_ms,
            },
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SearchState {
    position: Position,
    time: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpenNode {
    f_score: usize,
    g_score: usize,
    state: SearchState,
}

impl Ord for OpenNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f_score
            .cmp(&self.f_score)
            .then_with(|| other.g_score.cmp(&self.g_score))
            .then_with(|| other.state.time.cmp(&self.state.time))
    }
}

impl PartialOrd for OpenNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn validate_scenario(scenario: &Scenario) -> Result<()> {
    let mut seen_agent_ids = HashSet::with_capacity(scenario.agents.len());
    let mut seen_starts = HashSet::with_capacity(scenario.agents.len());

    for agent in &scenario.agents {
        if !scenario.map.in_bounds(agent.start) || !scenario.map.is_traversable(agent.start) {
            return Err(MapfdError::InvalidScenario(format!(
                "agent `{}` start is blocked or out of bounds",
                agent.id
            )));
        }
        if !scenario.map.in_bounds(agent.goal) || !scenario.map.is_traversable(agent.goal) {
            return Err(MapfdError::InvalidScenario(format!(
                "agent `{}` goal is blocked or out of bounds",
                agent.id
            )));
        }
        if !seen_agent_ids.insert(agent.id.clone()) {
            return Err(MapfdError::InvalidScenario(format!("duplicate agent id `{}`", agent.id)));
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

fn plan_single_agent(
    agent: &AgentSpec,
    map: &GridMap,
    reservations: &ReservationTable,
    horizon_padding: usize,
) -> Result<Vec<Position>> {
    let start_state = SearchState {
        position: agent.start,
        time: 0,
    };
    let max_time = reservations.latest_time() + (map.width * map.height) + horizon_padding;
    let mut open = BinaryHeap::new();
    let mut best_cost = HashMap::new();
    let mut came_from = HashMap::new();

    best_cost.insert(start_state, 0usize);
    open.push(OpenNode {
        f_score: agent.start.manhattan_distance(agent.goal),
        g_score: 0,
        state: start_state,
    });

    while let Some(node) = open.pop() {
        let state = node.state;
        if node.g_score > *best_cost.get(&state).unwrap_or(&usize::MAX) {
            continue;
        }

        if state.position == agent.goal && reservations.can_rest_at(agent.goal, state.time) {
            return Ok(reconstruct_path(state, &came_from));
        }

        if state.time >= max_time {
            continue;
        }

        for next_position in next_positions(map, state.position) {
            let next_time = state.time + 1;
            if reservations.is_vertex_reserved(next_position, next_time) {
                continue;
            }
            if reservations.has_edge_conflict(state.position, next_position, state.time) {
                continue;
            }

            let next_state = SearchState {
                position: next_position,
                time: next_time,
            };
            let next_g = node.g_score + 1;
            let previous_best = best_cost.get(&next_state).copied().unwrap_or(usize::MAX);
            if next_g >= previous_best {
                continue;
            }

            best_cost.insert(next_state, next_g);
            came_from.insert(next_state, state);
            let heuristic = next_position.manhattan_distance(agent.goal);
            open.push(OpenNode {
                f_score: next_g + heuristic,
                g_score: next_g,
                state: next_state,
            });
        }
    }

    Err(MapfdError::Solver(format!(
        "no path found within time horizon for agent `{}`",
        agent.id
    )))
}

fn next_positions(map: &GridMap, position: Position) -> Vec<Position> {
    let mut positions = vec![position];
    positions.extend(
        map.cardinal_neighbors(position)
            .into_iter()
            .flatten()
            .filter(|neighbor| map.is_traversable(*neighbor)),
    );
    positions
}

fn reconstruct_path(
    mut state: SearchState,
    came_from: &HashMap<SearchState, SearchState>,
) -> Vec<Position> {
    let mut path = vec![state.position];
    while let Some(previous) = came_from.get(&state).copied() {
        state = previous;
        path.push(state.position);
    }
    path.reverse();
    path
}

fn build_trajectory(paths: &[Vec<Position>]) -> Trajectory {
    let horizon = paths.iter().map(Vec::len).max().unwrap_or(0);
    let mut steps = Vec::with_capacity(horizon);

    for time in 0..horizon {
        let mut positions = Vec::with_capacity(paths.len());
        for path in paths {
            let position = path
                .get(time)
                .copied()
                .unwrap_or_else(|| *path.last().expect("path should never be empty"));
            positions.push(position);
        }
        steps.push(positions);
    }

    Trajectory { steps }
}

#[cfg(test)]
mod tests {
    use crate::map::GridMap;
    use crate::reservation::ReservationTable;
    use crate::types::{AgentSpec, Position, Scenario};

    use super::{PrioritizedPlanningSolver, build_trajectory, plan_single_agent};
    use crate::traits::MapfSolver;

    fn open_map(width: usize, height: usize) -> GridMap {
        let rows = (0..height).map(|_| ".".repeat(width)).collect::<Vec<_>>();
        GridMap::from_rows(&rows, width, height).expect("open map should parse")
    }

    #[test]
    fn single_agent_astar_finds_path() {
        let map = open_map(4, 4);
        let agent = AgentSpec {
            id: "a0".to_owned(),
            start: Position { x: 0, y: 0 },
            goal: Position { x: 3, y: 0 },
        };
        let path = plan_single_agent(&agent, &map, &ReservationTable::default(), 8)
            .expect("path should exist");
        assert_eq!(path.first().copied(), Some(agent.start));
        assert_eq!(path.last().copied(), Some(agent.goal));
    }

    #[test]
    fn prioritized_solver_solves_simple_case() {
        let map = open_map(5, 5);
        let scenario = Scenario {
            map,
            agents: vec![
                AgentSpec {
                    id: "a0".to_owned(),
                    start: Position { x: 0, y: 0 },
                    goal: Position { x: 4, y: 0 },
                },
                AgentSpec {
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

    #[test]
    fn trajectory_holds_agents_at_goal() {
        let trajectory = build_trajectory(&[
            vec![Position { x: 0, y: 0 }, Position { x: 1, y: 0 }],
            vec![
                Position { x: 0, y: 1 },
                Position { x: 0, y: 2 },
                Position { x: 0, y: 3 },
            ],
        ]);

        assert_eq!(trajectory.steps.len(), 3);
        assert_eq!(trajectory.steps[2][0], Position { x: 1, y: 0 });
    }
}

