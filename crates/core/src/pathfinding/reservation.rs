use std::collections::{HashMap, HashSet};

use crate::domain::Position;

#[derive(Clone, Debug, Default)]
pub struct ReservationTable {
    vertex: HashSet<(usize, Position)>,
    edges: HashSet<(usize, Position, Position)>,
    goal_locks: HashMap<Position, usize>,
    latest_time: usize,
}

impl ReservationTable {
    pub fn latest_time(&self) -> usize {
        self.latest_time
    }

    pub fn is_vertex_reserved(&self, position: Position, time: usize) -> bool {
        self.vertex.contains(&(time, position))
            || self
                .goal_locks
                .get(&position)
                .is_some_and(|lock_time| time >= *lock_time)
    }

    pub fn has_edge_conflict(&self, from: Position, to: Position, time: usize) -> bool {
        self.edges.contains(&(time, to, from))
    }

    pub fn can_rest_at(&self, position: Position, arrival_time: usize) -> bool {
        if self.goal_locks.contains_key(&position) {
            return false;
        }
        !(arrival_time..=self.latest_time).any(|time| self.vertex.contains(&(time, position)))
    }

    pub fn reserve_path(&mut self, path: &[Position]) {
        self.reserve_path_at(0, path);
    }

    pub fn reserve_path_at(&mut self, start_time: usize, path: &[Position]) {
        if path.is_empty() {
            return;
        }

        for (offset, position) in path.iter().copied().enumerate() {
            let time = start_time + offset;
            self.vertex.insert((time, position));
            self.latest_time = self.latest_time.max(time);
        }

        for (offset, window) in path.windows(2).enumerate() {
            self.edges
                .insert((start_time + offset, window[0], window[1]));
        }

        let final_time = start_time + path.len() - 1;
        self.goal_locks.insert(path[path.len() - 1], final_time);
        self.latest_time = self.latest_time.max(final_time);
    }
}

#[cfg(test)]
mod tests {
    use super::ReservationTable;
    use crate::domain::Position;

    #[test]
    fn detects_absolute_vertex_and_edge_reservations() {
        let path = vec![
            Position { x: 0, y: 0 },
            Position { x: 1, y: 0 },
            Position { x: 2, y: 0 },
        ];
        let mut table = ReservationTable::default();
        table.reserve_path_at(5, &path);

        assert!(table.is_vertex_reserved(Position { x: 1, y: 0 }, 6));
        assert!(table.has_edge_conflict(Position { x: 1, y: 0 }, Position { x: 0, y: 0 }, 5));
        assert!(!table.can_rest_at(Position { x: 2, y: 0 }, 7));
    }
}
