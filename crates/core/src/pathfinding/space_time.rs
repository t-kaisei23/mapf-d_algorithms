use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

use crate::domain::{GridMap, Position};
use crate::error::{MapfdError, Result};
use crate::pathfinding::ReservationTable;

#[derive(Clone, Debug)]
pub struct PlannedPath {
    pub start_time: usize,
    pub positions: Vec<Position>,
    pub stage_completion_times: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct SpaceTimePlanner {
    horizon_padding: usize,
}

impl Default for SpaceTimePlanner {
    fn default() -> Self {
        Self {
            horizon_padding: 16,
        }
    }
}

impl SpaceTimePlanner {
    pub fn new(horizon_padding: usize) -> Self {
        Self { horizon_padding }
    }

    pub fn plan(
        &self,
        map: &GridMap,
        start: Position,
        start_time: usize,
        targets: &[Vec<Position>],
        reservations: &ReservationTable,
    ) -> Result<PlannedPath> {
        if targets.is_empty() {
            return Ok(PlannedPath {
                start_time,
                positions: vec![start],
                stage_completion_times: Vec::new(),
            });
        }
        if targets.iter().any(Vec::is_empty) {
            return Err(MapfdError::Solver(
                "route target cannot be empty".to_owned(),
            ));
        }

        let initial_target_index = advance_targets(start, 0, targets);
        let start_state = SearchState {
            position: start,
            time: start_time,
            target_index: initial_target_index,
        };
        let max_time = reservations
            .latest_time()
            .max(start_time)
            .saturating_add(map.width * map.height * (targets.len() + 1))
            .saturating_add(self.horizon_padding);
        let mut open = BinaryHeap::new();
        let mut best_cost = HashMap::new();
        let mut came_from = HashMap::new();

        best_cost.insert(start_state, 0usize);
        open.push(OpenNode {
            f_score: route_heuristic(start, initial_target_index, targets),
            g_score: 0,
            state: start_state,
        });

        while let Some(node) = open.pop() {
            let state = node.state;
            if node.g_score > *best_cost.get(&state).unwrap_or(&usize::MAX) {
                continue;
            }

            if state.target_index == targets.len()
                && reservations.can_rest_at(state.position, state.time)
            {
                let positions = reconstruct_path(state, &came_from);
                let stage_completion_times =
                    find_stage_completion_times(&positions, start_time, targets);
                return Ok(PlannedPath {
                    start_time,
                    positions,
                    stage_completion_times,
                });
            }

            if state.time >= max_time {
                continue;
            }

            for next_position in next_positions(map, state.position) {
                let next_time = state.time + 1;
                if reservations.is_vertex_reserved(next_position, next_time)
                    || reservations.has_edge_conflict(state.position, next_position, state.time)
                {
                    continue;
                }

                let next_target_index = advance_targets(next_position, state.target_index, targets);
                let next_state = SearchState {
                    position: next_position,
                    time: next_time,
                    target_index: next_target_index,
                };
                let next_g = node.g_score + 1;
                if next_g >= best_cost.get(&next_state).copied().unwrap_or(usize::MAX) {
                    continue;
                }

                best_cost.insert(next_state, next_g);
                came_from.insert(next_state, state);
                open.push(OpenNode {
                    f_score: next_g + route_heuristic(next_position, next_target_index, targets),
                    g_score: next_g,
                    state: next_state,
                });
            }
        }

        Err(MapfdError::Solver(
            "no route found within the time horizon".to_owned(),
        ))
    }
}

pub fn shortest_distance_to_any(
    map: &GridMap,
    start: Position,
    targets: &[Position],
) -> Option<usize> {
    let target_set = targets.iter().copied().collect::<HashSet<_>>();
    let mut queue = VecDeque::from([(start, 0usize)]);
    let mut visited = HashSet::from([start]);

    while let Some((position, distance)) = queue.pop_front() {
        if target_set.contains(&position) {
            return Some(distance);
        }
        for neighbor in map
            .cardinal_neighbors(position)
            .into_iter()
            .flatten()
            .filter(|position| map.is_traversable(*position))
        {
            if visited.insert(neighbor) {
                queue.push_back((neighbor, distance + 1));
            }
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SearchState {
    position: Position,
    time: usize,
    target_index: usize,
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
            .then_with(|| other.state.target_index.cmp(&self.state.target_index))
    }
}

impl PartialOrd for OpenNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn advance_targets(
    position: Position,
    mut target_index: usize,
    targets: &[Vec<Position>],
) -> usize {
    while target_index < targets.len() && targets[target_index].contains(&position) {
        target_index += 1;
    }
    target_index
}

fn route_heuristic(position: Position, target_index: usize, targets: &[Vec<Position>]) -> usize {
    if target_index == targets.len() {
        return 0;
    }

    let mut total = targets[target_index]
        .iter()
        .map(|target| position.manhattan_distance(*target))
        .min()
        .unwrap_or(0);
    for pair in targets[target_index..].windows(2) {
        total += pair[0]
            .iter()
            .flat_map(|from| pair[1].iter().map(move |to| from.manhattan_distance(*to)))
            .min()
            .unwrap_or(0);
    }
    total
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

fn find_stage_completion_times(
    positions: &[Position],
    start_time: usize,
    targets: &[Vec<Position>],
) -> Vec<usize> {
    let mut completion_times = Vec::with_capacity(targets.len());
    let mut target_index = 0;
    for (offset, position) in positions.iter().copied().enumerate() {
        while target_index < targets.len() && targets[target_index].contains(&position) {
            completion_times.push(start_time + offset);
            target_index += 1;
        }
    }
    completion_times
}

#[cfg(test)]
mod tests {
    use super::SpaceTimePlanner;
    use crate::domain::{GridMap, Position};
    use crate::pathfinding::ReservationTable;

    #[test]
    fn plans_through_ordered_targets() {
        let rows = vec!["....".to_owned(), "....".to_owned()];
        let map = GridMap::from_rows(&rows, 4, 2).expect("map should parse");
        let plan = SpaceTimePlanner::default()
            .plan(
                &map,
                Position { x: 0, y: 0 },
                5,
                &[vec![Position { x: 1, y: 0 }], vec![Position { x: 3, y: 0 }]],
                &ReservationTable::default(),
            )
            .expect("route should exist");

        assert_eq!(plan.positions.last(), Some(&Position { x: 3, y: 0 }));
        assert_eq!(plan.stage_completion_times, vec![6, 8]);
    }
}
