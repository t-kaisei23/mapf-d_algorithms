use mapfd_core::{
    GridMap, MapfAgentSpec, MapfScenario, MapfSolver, Position, PrioritizedPlanningSolver,
};

fn inline_map(rows: &[&str]) -> GridMap {
    GridMap::from_rows(
        &rows.iter().map(|row| (*row).to_owned()).collect::<Vec<_>>(),
        rows[0].len(),
        rows.len(),
    )
    .expect("map should parse")
}

#[test]
fn solves_corridor_swap_case() {
    let scenario = MapfScenario {
        map: inline_map(&["...", "..."]),
        agents: vec![
            MapfAgentSpec {
                id: "a0".to_owned(),
                start: Position { x: 0, y: 0 },
                goal: Position { x: 2, y: 0 },
            },
            MapfAgentSpec {
                id: "a1".to_owned(),
                start: Position { x: 2, y: 0 },
                goal: Position { x: 0, y: 0 },
            },
        ],
        metadata: Default::default(),
    };

    let solution = PrioritizedPlanningSolver::default()
        .solve(&scenario)
        .expect("swap case should solve");

    assert_eq!(solution.trajectory.steps.first().expect("step 0").len(), 2);
    assert_eq!(
        solution.trajectory.steps.last().expect("last step")[0],
        Position { x: 2, y: 0 }
    );
    assert_eq!(
        solution.trajectory.steps.last().expect("last step")[1],
        Position { x: 0, y: 0 }
    );
}

#[test]
fn rejects_blocked_goal() {
    let scenario = MapfScenario {
        map: inline_map(&["...", ".@.", "..."]),
        agents: vec![MapfAgentSpec {
            id: "a0".to_owned(),
            start: Position { x: 0, y: 0 },
            goal: Position { x: 1, y: 1 },
        }],
        metadata: Default::default(),
    };

    let error = PrioritizedPlanningSolver::default()
        .solve(&scenario)
        .expect_err("blocked goal should fail");

    assert!(error.to_string().contains("goal is blocked"));
}
