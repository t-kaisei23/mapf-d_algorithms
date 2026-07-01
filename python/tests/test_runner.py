from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from mapfd import run_solver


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


if __name__ == "__main__":
    unittest.main()
