use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{MapfdError, Result};
use crate::map::{GridMap, load_map_file};
use crate::types::{AgentSpec, Scenario};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScenarioDocument {
    pub map: MapSource,
    pub agents: Vec<AgentSpec>,
    #[serde(default)]
    pub metadata: BTreeMap<String, Value>,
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

pub fn load_scenario_file(path: &Path) -> Result<Scenario> {
    let content = fs::read_to_string(path).map_err(|source| MapfdError::io(path, source))?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    parse_scenario_str(&content, base_dir)
}

pub fn parse_scenario_str(content: &str, base_dir: &Path) -> Result<Scenario> {
    let document: ScenarioDocument = serde_json::from_str(content)?;
    let map = load_map_source(&document.map, base_dir)?;
    if document.agents.is_empty() {
        return Err(MapfdError::InvalidScenario(
            "scenario must contain at least one agent".to_owned(),
        ));
    }

    Ok(Scenario {
        map,
        agents: document.agents,
        metadata: document.metadata,
    })
}

fn load_map_source(source: &MapSource, base_dir: &Path) -> Result<GridMap> {
    match source {
        MapSource::File { path } => {
            let map_path = base_dir.join(path);
            load_map_file(&map_path)
        }
        MapSource::Inline { width, height, rows } => GridMap::from_rows(rows, *width, *height),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::parse_scenario_str;

    #[test]
    fn parses_inline_scenario() {
        let input = r#"
        {
          "map": {
            "kind": "inline",
            "width": 3,
            "height": 3,
            "rows": ["...", ".@.", "..."]
          },
          "agents": [
            {"id": "a0", "start": {"x": 0, "y": 0}, "goal": {"x": 2, "y": 2}}
          ]
        }
        "#;

        let scenario = parse_scenario_str(input, Path::new(".")).expect("scenario should parse");
        assert_eq!(scenario.map.width, 3);
        assert_eq!(scenario.agents[0].id, "a0");
    }
}

