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
    assert!(out_dir.join("map.map").exists());
    assert_eq!(
        fs::read_to_string(out_dir.join("map.map")).expect("map output should exist"),
        "type octile\nheight 3\nwidth 3\nmap\n...\n...\n...\n"
    );
}
