use std::collections::VecDeque;

use crate::mapd::{Task, TaskSchedule};

pub trait TaskSource {
    fn release(&mut self, time: usize) -> Vec<Task>;
    fn is_exhausted(&self) -> bool;
}

#[derive(Clone, Debug)]
pub struct ScheduledTaskSource {
    pending: VecDeque<Task>,
}

impl ScheduledTaskSource {
    pub fn new(schedule: &TaskSchedule) -> Self {
        let mut indexed = schedule
            .tasks
            .iter()
            .cloned()
            .enumerate()
            .collect::<Vec<_>>();
        indexed.sort_by_key(|(index, task)| (task.released_at, *index));
        Self {
            pending: indexed.into_iter().map(|(_, task)| task).collect(),
        }
    }
}

impl TaskSource for ScheduledTaskSource {
    fn release(&mut self, time: usize) -> Vec<Task> {
        let mut released = Vec::new();
        while self
            .pending
            .front()
            .is_some_and(|task| task.released_at <= time)
        {
            released.push(self.pending.pop_front().expect("front task should exist"));
        }
        released
    }

    fn is_exhausted(&self) -> bool {
        self.pending.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{ScheduledTaskSource, TaskSource};
    use crate::domain::Position;
    use crate::mapd::{Task, TaskConstraints, TaskOperation, TaskSchedule, TaskStage, TaskTarget};

    fn task(id: usize, released_at: usize) -> Task {
        Task {
            id: format!("t{id:02}"),
            released_at,
            stages: vec![TaskStage {
                operation: TaskOperation::Visit,
                target: TaskTarget::Fixed {
                    position: Position { x: id, y: 0 },
                },
                service_time: 0,
                quantity: 1,
            }],
            constraints: TaskConstraints::default(),
            metadata: Default::default(),
        }
    }

    #[test]
    fn releases_three_waves() {
        let schedule = TaskSchedule {
            tasks: (0..24).map(|index| task(index, (index / 8) * 10)).collect(),
        };
        let mut source = ScheduledTaskSource::new(&schedule);

        assert_eq!(source.release(0).len(), 8);
        assert!(source.release(9).is_empty());
        assert_eq!(source.release(10).len(), 8);
        assert_eq!(source.release(20).len(), 8);
        assert!(source.is_exhausted());
    }
}
