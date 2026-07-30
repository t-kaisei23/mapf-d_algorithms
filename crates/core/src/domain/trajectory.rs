use serde::{Deserialize, Serialize};

use crate::domain::Position;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Trajectory {
    pub steps: Vec<Vec<Position>>,
}

impl Trajectory {
    pub fn from_paths(paths: &[Vec<Position>]) -> Self {
        let horizon = paths.iter().map(Vec::len).max().unwrap_or(0);
        let mut steps = Vec::with_capacity(horizon);

        for time in 0..horizon {
            let positions = paths
                .iter()
                .map(|path| {
                    path.get(time)
                        .copied()
                        .unwrap_or_else(|| *path.last().expect("path should never be empty"))
                })
                .collect();
            steps.push(positions);
        }
        Self { steps }
    }

    pub fn to_visualizer_text(&self) -> String {
        self.steps
            .iter()
            .enumerate()
            .map(|(time, positions)| {
                let body = positions
                    .iter()
                    .map(|position| format!("({},{})", position.x, position.y))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{time}:{body}")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::Trajectory;
    use crate::domain::Position;

    #[test]
    fn visualizer_text_is_stable() {
        let trajectory = Trajectory {
            steps: vec![
                vec![Position { x: 0, y: 1 }, Position { x: 2, y: 3 }],
                vec![Position { x: 1, y: 1 }, Position { x: 2, y: 4 }],
            ],
        };

        assert_eq!(
            trajectory.to_visualizer_text(),
            "0:(0,1),(2,3)\n1:(1,1),(2,4)"
        );
    }
}
