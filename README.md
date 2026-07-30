# mapf-d_algorithms

Shared MAPF/MAPD research repository with:

- `Rust core` for shared domain types, MAPF/MAPD planning, simulation, and I/O
- `Rust CLI` for scenario execution
- `Python runner` for experiment orchestration and deterministic scenario generation

## ready to start
In this repository, you strongly recommended "mapf-visualizer" by KeisuKe Okumura.
Here is a link of repository, you should clone it and test in your local env.

https://github.com/Kei18/mapf-visualizer.git
## Quick start

```bash
cargo test
cargo run -p mapfd-cli -- solve-mapf --scenario scenarios/simple.json --solver prioritized --out results/simple
uv run python -m unittest discover python/tests
```

## MAPD demo

Generate the fixed-seed 8-agent/24-task scenario, solve it, and open the
trajectory with `mapf-visualizer`:

```bash
make mapd-demo
```

The steps are also available separately:

```bash
make generate-mapd-demo
make solve-mapd-demo
make visualize-mapd-demo
```

任意の実行結果は、結果ディレクトリを指定して可視化できます。

```bash
make visualize results/mapd_grid_10x10_8agents_24tasks
```

MAPD output contains:

- `stage.map`: exact map artifact for visualization
- `trajectory.txt`: mapf-visualizer compatible agent positions
- `tasks.json`: materialized task schedule
- `events.jsonl`: release, assignment, stage, and completion events
- `result.json`: solver status, task outcomes, and aggregate metrics

## Core modules

- `domain`: map, positions, agents, actions, and trajectories
- `pathfinding`: reusable space-time A* and reservation table
- `mapf`: static MAPF problems and solvers
- `mapd`: tasks, task sources, policies, and MAPD solvers
- `simulation`: step-based MAPD execution and collision validation
- `io`: MovingAI maps and MAPF/MAPD scenario documents
