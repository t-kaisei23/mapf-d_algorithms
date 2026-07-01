# Python Environment

The `python/` directory is managed with `uv`.

## Setup

```bash

uv sync
```

## Run tests

```bash
uv run python -m unittest discover tests
```

## Notes

- The package is intentionally thin and delegates execution to the Rust CLI.
- If needed, set `MAPFD_CLI_BINARY` to point at a custom `mapfd-cli` binary.
