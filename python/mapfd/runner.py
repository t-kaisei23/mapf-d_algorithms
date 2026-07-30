from __future__ import annotations

import json
import os
import subprocess
from pathlib import Path
from typing import Any


def _repo_root() -> Path:
    return Path(__file__).resolve().parents[2]


def _default_binary() -> Path:
    override = os.environ.get("MAPFD_CLI_BINARY")
    if override:
        return Path(override)
    return _repo_root() / "target" / "debug" / "mapfd-cli"


def run_solver(
    scenario_path: str | Path,
    out_dir: str | Path,
    solver: str = "prioritized",
    binary: str | Path | None = None,
) -> dict[str, Any]:
    scenario_path = Path(scenario_path)
    out_dir = Path(out_dir)
    binary_path = Path(binary) if binary is not None else _default_binary()

    command = [
        str(binary_path),
        "solve-mapf",
        "--scenario",
        str(scenario_path),
        "--solver",
        solver,
        "--out",
        str(out_dir),
    ]
    subprocess.run(command, check=True)

    result_path = out_dir / "result.json"
    trajectory_path = out_dir / "trajectory.txt"
    result = json.loads(result_path.read_text())
    return {
        "result_path": result_path,
        "trajectory_path": trajectory_path,
        "map_path": out_dir / "stage.map",
        "result": result,
    }


def run_mapd_solver(
    scenario_path: str | Path,
    out_dir: str | Path,
    solver: str = "greedy-prioritized",
    binary: str | Path | None = None,
) -> dict[str, Any]:
    scenario_path = Path(scenario_path)
    out_dir = Path(out_dir)
    binary_path = Path(binary) if binary is not None else _default_binary()

    command = [
        str(binary_path),
        "solve-mapd",
        "--scenario",
        str(scenario_path),
        "--solver",
        solver,
        "--out",
        str(out_dir),
    ]
    subprocess.run(command, check=True)

    result_path = out_dir / "result.json"
    return {
        "result_path": result_path,
        "trajectory_path": out_dir / "trajectory.txt",
        "map_path": out_dir / "stage.map",
        "tasks_path": out_dir / "tasks.json",
        "events_path": out_dir / "events.jsonl",
        "result": json.loads(result_path.read_text()),
    }
