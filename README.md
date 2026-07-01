# mapf-d_algorithms

Shared MAPF/MAPD research repository with:

- `Rust core` for domain types, parsing, planning, and trajectory generation
- `Rust CLI` for scenario execution
- `Python runner` for experiment orchestration

## Quick start

```bash
cargo test
cargo run -p mapfd-cli -- solve --scenario scenarios/simple.json --solver prioritized --out results/simple
python3 -m unittest discover python/tests
```
Or you can also use shortcut via make command described in makefile.
make exvi
The CLI writes:

- `trajectory.txt`: mapf-visualizer compatible output
- `result.json`: machine-readable metadata
- `map.map`: the map used for the run, copied or materialized for easy visualizer handoff
