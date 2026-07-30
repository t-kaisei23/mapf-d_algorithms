use std::fs;
use std::process::Command;

use tempfile::tempdir;

#[test]
fn cli_writes_result_and_trajectory() {
    let temp = tempdir().expect("tempdir should exist");
    let map_path = temp.path().join("tiny.map");
    let scenario_path = temp.path().join("scenario.json");
    let out_dir = temp.path().join("out");

    fs::write(
        &map_path,
        "type octile\nheight 3\nwidth 3\nmap\n...\n...\n...\n",
    )
    .expect("map should write");
    fs::write(
        &scenario_path,
        format!(
            r#"{{
  "map": {{"kind": "file", "path": "{}"}},
  "agents": [
    {{"id": "a0", "start": {{"x": 0, "y": 0}}, "goal": {{"x": 2, "y": 0}}}}
  ]
}}"#,
            map_path.display()
        ),
    )
    .expect("scenario should write");

    let status = Command::new(env!("CARGO_BIN_EXE_mapfd-cli"))
        .args([
            "solve",
            "--scenario",
            scenario_path.to_str().expect("scenario path"),
            "--solver",
            "prioritized",
            "--out",
            out_dir.to_str().expect("out path"),
        ])
        .status()
        .expect("cli should run");

    assert!(status.success());
    assert!(out_dir.join("trajectory.txt").exists());
    assert!(out_dir.join("result.json").exists());
    assert!(out_dir.join("stage.map").exists());
    assert_eq!(
        fs::read_to_string(out_dir.join("stage.map")).expect("map output should exist"),
        "type octile\nheight 3\nwidth 3\nmap\n...\n...\n...\n"
    );
}

#[test]
fn cli_writes_mapd_artifacts() {
    let temp = tempdir().expect("tempdir should exist");
    let scenario_path = temp.path().join("mapd.json");
    let out_dir = temp.path().join("out");
    fs::write(
        &scenario_path,
        r#"{
  "map": {"kind":"inline","width":4,"height":2,"rows":["....","...."]},
  "agents": [{"id":"a0","start":{"x":0,"y":0}}],
  "task_source": {"kind":"scheduled","tasks":[{
    "id":"t0",
    "released_at":0,
    "stages":[
      {"operation":"pickup","target":{"kind":"fixed","position":{"x":1,"y":0}}},
      {"operation":"delivery","target":{"kind":"fixed","position":{"x":3,"y":0}}}
    ]
  }]},
  "max_time":100
}"#,
    )
    .expect("scenario should write");

    let status = Command::new(env!("CARGO_BIN_EXE_mapfd-cli"))
        .args([
            "solve-mapd",
            "--scenario",
            scenario_path.to_str().expect("scenario path"),
            "--solver",
            "greedy-prioritized",
            "--out",
            out_dir.to_str().expect("out path"),
        ])
        .status()
        .expect("CLI should run");

    assert!(status.success());
    for artifact in [
        "stage.map",
        "trajectory.txt",
        "tasks.json",
        "events.jsonl",
        "result.json",
    ] {
        assert!(out_dir.join(artifact).exists(), "missing {artifact}");
    }
}
