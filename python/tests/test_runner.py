from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from mapfd import generate_mapd_scenario, run_mapd_solver, run_solver


class RunnerTest(unittest.TestCase):
    def test_runner_invokes_cli(self) -> None:
        repo_root = Path(__file__).resolve().parents[2]
        subprocess.run(["cargo", "build", "-p", "mapfd-cli"], cwd=repo_root, check=True)

        with tempfile.TemporaryDirectory() as tmp_dir:
            tmp_path = Path(tmp_dir)
            map_path = tmp_path / "tiny.map"
            scenario_path = tmp_path / "scenario.json"
            out_dir = tmp_path / "out"

            map_path.write_text("type octile\nheight 3\nwidth 3\nmap\n...\n...\n...\n")
            scenario = {
                "map": {"kind": "file", "path": str(map_path)},
                "agents": [
                    {
                        "id": "a0",
                        "start": {"x": 0, "y": 0},
                        "goal": {"x": 2, "y": 0},
                    }
                ],
            }
            scenario_path.write_text(json.dumps(scenario))

            result = run_solver(scenario_path, out_dir)

            self.assertTrue(result["trajectory_path"].exists())
            self.assertEqual(result["result"]["solver_name"], "prioritized")

    def test_generator_is_deterministic_and_mapd_runner_completes(self) -> None:
        repo_root = Path(__file__).resolve().parents[2]
        subprocess.run(["cargo", "build", "-p", "mapfd-cli"], cwd=repo_root, check=True)

        with tempfile.TemporaryDirectory() as tmp_dir:
            tmp_path = Path(tmp_dir)
            map_path = tmp_path / "stage.map"
            base_path = tmp_path / "base.json"
            first_path = tmp_path / "first.json"
            second_path = tmp_path / "second.json"
            out_dir = tmp_path / "out"
            map_path.write_text(
                "type octile\nheight 4\nwidth 6\nmap\n"
                "......\n......\n......\n......\n"
            )
            base_path.write_text(
                json.dumps(
                    {
                        "map": {"kind": "file", "path": "stage.map"},
                        "agents": [
                            {
                                "id": "a0",
                                "start": {"x": 0, "y": 0},
                                "goal": {"x": 5, "y": 0},
                            },
                            {
                                "id": "a1",
                                "start": {"x": 5, "y": 3},
                                "goal": {"x": 0, "y": 3},
                            },
                        ],
                    }
                )
            )

            generate_mapd_scenario(base_path, first_path, seed=7)
            generate_mapd_scenario(base_path, second_path, seed=7)
            self.assertEqual(first_path.read_text(), second_path.read_text())
            generated = json.loads(first_path.read_text())
            self.assertEqual(len(generated["task_source"]["tasks"]), 6)
            self.assertEqual(
                [task["released_at"] for task in generated["task_source"]["tasks"]],
                [0, 0, 10, 10, 20, 20],
            )

            result = run_mapd_solver(first_path, out_dir)
            self.assertEqual(result["result"]["status"], "solved")
            self.assertEqual(result["result"]["metrics"]["tasks_completed"], 6)
            self.assertTrue(result["events_path"].exists())


if __name__ == "__main__":
    unittest.main()
