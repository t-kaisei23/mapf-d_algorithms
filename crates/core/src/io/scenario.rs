use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::GridMap;
use crate::error::{MapfdError, Result};
use crate::io::load_map_file;
use crate::mapd::{MapdAgentSpec, MapdScenario, Task, TaskSchedule};
use crate::mapf::{MapfAgentSpec, MapfScenario};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapfScenarioDocument {
    pub map: MapSource,
    pub agents: Vec<MapfAgentSpec>,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapdScenarioDocument {
    pub map: MapSource,
    pub agents: Vec<MapdAgentSpec>,
    pub task_source: TaskSourceDocument,
    #[serde(default = "default_max_time")]
    pub max_time: usize,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TaskSourceDocument {
    Scheduled { tasks: Vec<Task> },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MapSource {
    File {
        path: String,
    },
    Inline {
        width: usize,
        height: usize,
        rows: Vec<String>,
    },
}

pub fn load_mapf_scenario_file(path: &Path) -> Result<(MapfScenarioDocument, MapfScenario)> {
    let content = fs::read_to_string(path).map_err(|source| MapfdError::io(path, source))?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let document: MapfScenarioDocument = serde_json::from_str(&content)?;
    let scenario = build_mapf_scenario(&document, base_dir)?;
    Ok((document, scenario))
}

pub fn load_mapd_scenario_file(path: &Path) -> Result<(MapdScenarioDocument, MapdScenario)> {
    let content = fs::read_to_string(path).map_err(|source| MapfdError::io(path, source))?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let document: MapdScenarioDocument = serde_json::from_str(&content)?;
    let scenario = build_mapd_scenario(&document, base_dir)?;
    Ok((document, scenario))
}

pub fn parse_mapf_scenario_str(content: &str, base_dir: &Path) -> Result<MapfScenario> {
    let document: MapfScenarioDocument = serde_json::from_str(content)?;
    build_mapf_scenario(&document, base_dir)
}

pub fn parse_mapd_scenario_str(content: &str, base_dir: &Path) -> Result<MapdScenario> {
    let document: MapdScenarioDocument = serde_json::from_str(content)?;
    build_mapd_scenario(&document, base_dir)
}

pub fn load_map_artifact_text(
    source: &MapSource,
    base_dir: &Path,
    map: &GridMap,
) -> Result<String> {
    match source {
        MapSource::File { path } => {
            let source_path = base_dir.join(path);
            fs::read_to_string(&source_path).map_err(|source| MapfdError::io(&source_path, source))
        }
        MapSource::Inline { .. } => Ok(map.to_moving_ai_text()),
    }
}

fn build_mapf_scenario(document: &MapfScenarioDocument, base_dir: &Path) -> Result<MapfScenario> {
    Ok(MapfScenario {
        map: load_map_source(&document.map, base_dir)?,
        agents: document.agents.clone(),
        metadata: document.metadata.clone(),
    })
}

fn build_mapd_scenario(document: &MapdScenarioDocument, base_dir: &Path) -> Result<MapdScenario> {
    let task_schedule = match &document.task_source {
        TaskSourceDocument::Scheduled { tasks } => TaskSchedule {
            tasks: tasks.clone(),
        },
    };
    Ok(MapdScenario {
        map: load_map_source(&document.map, base_dir)?,
        agents: document.agents.clone(),
        task_schedule,
        max_time: document.max_time,
        metadata: document.metadata.clone(),
    })
}

fn load_map_source(source: &MapSource, base_dir: &Path) -> Result<GridMap> {
    match source {
        MapSource::File { path } => load_map_file(&base_dir.join(path)),
        MapSource::Inline {
            width,
            height,
            rows,
        } => GridMap::from_rows(rows, *width, *height),
    }
}

fn default_max_time() -> usize {
    10_000
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{parse_mapd_scenario_str, parse_mapf_scenario_str};

    #[test]
    fn parses_inline_mapf_scenario() {
        let input = r#"{
          "map": {"kind":"inline","width":3,"height":2,"rows":["...",".@."]},
          "agents":[{"id":"a0","start":{"x":0,"y":0},"goal":{"x":2,"y":0}}]
        }"#;
        let scenario =
            parse_mapf_scenario_str(input, Path::new(".")).expect("scenario should parse");
        assert_eq!(scenario.agents[0].id, "a0");
    }

    #[test]
    fn parses_scheduled_mapd_scenario() {
        let input = r#"{
          "map": {"kind":"inline","width":3,"height":2,"rows":["...","..."]},
          "agents":[{"id":"a0","start":{"x":0,"y":0}}],
          "task_source":{"kind":"scheduled","tasks":[{
            "id":"t0",
            "released_at":0,
            "stages":[
              {"operation":"pickup","target":{"kind":"fixed","position":{"x":1,"y":0}}},
              {"operation":"delivery","target":{"kind":"fixed","position":{"x":2,"y":0}}}
            ]
          }]}
        }"#;
        let scenario =
            parse_mapd_scenario_str(input, Path::new(".")).expect("scenario should parse");
        assert_eq!(scenario.task_schedule.tasks.len(), 1);
        assert_eq!(scenario.max_time, 10_000);
    }
}
