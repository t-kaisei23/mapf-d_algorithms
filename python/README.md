# Python Environment

The `python/` directory is managed with `uv`.

## Setup

```bash

uv sync
```

## Run tests

```bash
uv run python -m unittest discover python/tests
```

## Generate a MAPD scenario

```bash
uv run python -m mapfd.scenario_generator \
  --base-scenario scenarios/grid_10x10_8agents.json \
  --out scenarios/mapd/grid_10x10_8agents_24tasks.json \
  --tasks-per-agent 3 \
  --seed 42
```

## Notes

- The package is intentionally thin and delegates execution to the Rust CLI.
- If needed, set `MAPFD_CLI_BINARY` to point at a custom `mapfd-cli` binary.
