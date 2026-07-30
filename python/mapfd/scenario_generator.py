from __future__ import annotations

import argparse
import json
import os
import random
from pathlib import Path
from typing import Any


def generate_mapd_scenario(
    base_scenario_path: str | Path,
    output_path: str | Path,
    *,
    tasks_per_agent: int = 3,
    seed: int = 42,
    wave_interval: int = 10,
    max_time: int = 1000,
) -> Path:
    base_scenario_path = Path(base_scenario_path).resolve()
    output_path = Path(output_path).resolve()
    if tasks_per_agent <= 0:
        raise ValueError("tasks_per_agent must be positive")
    if wave_interval <= 0:
        raise ValueError("wave_interval must be positive")

    base = json.loads(base_scenario_path.read_text())
    agents = [
        {"id": agent["id"], "start": agent["start"], "capacity": 1}
        for agent in base["agents"]
    ]
    if not agents:
        raise ValueError("base scenario must contain at least one agent")

    map_source, traversable = _load_map(base["map"], base_scenario_path.parent)
    starts = {(agent["start"]["x"], agent["start"]["y"]) for agent in agents}
    candidates = sorted(traversable - starts)
    task_count = len(agents) * tasks_per_agent
    required_endpoints = task_count * 2
    if len(candidates) < required_endpoints:
        raise ValueError(
            f"map has {len(candidates)} candidate cells, "
            f"but {required_endpoints} unique task endpoints are required"
        )

    endpoints = random.Random(seed).sample(candidates, required_endpoints)
    tasks = []
    for index in range(task_count):
        tasks.append(
            {
                "id": f"t{index:03}",
                "released_at": (index // len(agents)) * wave_interval,
                "stages": [
                    _stage("pickup", endpoints[index * 2]),
                    _stage("delivery", endpoints[index * 2 + 1]),
                ],
            }
        )

    if map_source["kind"] == "file":
        absolute_map = (base_scenario_path.parent / map_source["path"]).resolve()
        map_source = {
            "kind": "file",
            "path": os.path.relpath(absolute_map, output_path.parent),
        }

    document: dict[str, Any] = {
        "map": map_source,
        "agents": agents,
        "task_source": {"kind": "scheduled", "tasks": tasks},
        "max_time": max_time,
        "metadata": {
            "name": f"{base_scenario_path.stem}_mapd_{task_count}tasks",
            "generator": {
                "base_scenario": os.path.relpath(
                    base_scenario_path, output_path.parent
                ),
                "seed": seed,
                "tasks_per_agent": tasks_per_agent,
                "wave_interval": wave_interval,
                "agent_count": len(agents),
                "task_count": task_count,
                "unique_task_endpoints": True,
            },
        },
    }
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(json.dumps(document, indent=2) + "\n")
    return output_path


def _stage(operation: str, position: tuple[int, int]) -> dict[str, Any]:
    return {
        "operation": operation,
        "target": {
            "kind": "fixed",
            "position": {"x": position[0], "y": position[1]},
        },
        "service_time": 0,
        "quantity": 1,
    }


def _load_map(
    source: dict[str, Any], scenario_dir: Path
) -> tuple[dict[str, Any], set[tuple[int, int]]]:
    if source["kind"] == "file":
        map_path = (scenario_dir / source["path"]).resolve()
        lines = map_path.read_text().splitlines()
        if len(lines) < 4 or lines[3] != "map":
            raise ValueError(f"invalid MovingAI map: {map_path}")
        width = int(lines[2].split()[1])
        height = int(lines[1].split()[1])
        rows = lines[4 : 4 + height]
    elif source["kind"] == "inline":
        width = source["width"]
        height = source["height"]
        rows = source["rows"]
    else:
        raise ValueError(f"unsupported map source: {source['kind']}")

    if len(rows) != height or any(len(row) != width for row in rows):
        raise ValueError("map dimensions do not match its rows")
    traversable = {
        (x, y)
        for y, row in enumerate(rows)
        for x, cell in enumerate(row)
        if cell in ".GS"
    }
    return dict(source), traversable


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Generate a deterministic MAPD scenario from a MAPF scenario"
    )
    parser.add_argument("--base-scenario", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--tasks-per-agent", default=3, type=int)
    parser.add_argument("--seed", default=42, type=int)
    parser.add_argument("--wave-interval", default=10, type=int)
    parser.add_argument("--max-time", default=1000, type=int)
    args = parser.parse_args()
    generated = generate_mapd_scenario(
        args.base_scenario,
        args.out,
        tasks_per_agent=args.tasks_per_agent,
        seed=args.seed,
        wave_interval=args.wave_interval,
        max_time=args.max_time,
    )
    print(generated)


if __name__ == "__main__":
    main()
