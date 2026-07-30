use std::collections::HashSet;
use std::path::PathBuf;

use mapfd_core::{GreedyPrioritizedSolver, MapdEventKind, MapdSolver, load_mapd_scenario_file};

#[test]
fn solves_generated_eight_agent_twenty_four_task_sample() {
    let scenario_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../scenarios/mapd/grid_10x10_8agents_24tasks.json");
    let (_, scenario) =
        load_mapd_scenario_file(&scenario_path).expect("sample scenario should load");
    let solution = GreedyPrioritizedSolver::default()
        .solve(&scenario)
        .expect("sample solver should run");

    assert_eq!(
        scenario.task_schedule.tasks.len(),
        scenario.agents.len() * 3
    );
    assert_eq!(solution.result.status, "solved");
    assert_eq!(solution.result.metrics.tasks_completed, 24);
    assert_eq!(
        solution
            .events
            .iter()
            .filter(|event| matches!(event.kind, MapdEventKind::TaskCompleted { .. }))
            .count(),
        24
    );
    assert_collision_free(&solution.trajectory.steps);
}

fn assert_collision_free(steps: &[Vec<mapfd_core::Position>]) {
    for positions in steps {
        assert_eq!(
            positions.iter().collect::<HashSet<_>>().len(),
            positions.len(),
            "vertex collision in trajectory"
        );
    }
    for transition in steps.windows(2) {
        for first in 0..transition[0].len() {
            for second in (first + 1)..transition[0].len() {
                assert!(
                    transition[0][first] != transition[1][second]
                        || transition[0][second] != transition[1][first],
                    "edge-swap collision in trajectory"
                );
            }
        }
    }
}
