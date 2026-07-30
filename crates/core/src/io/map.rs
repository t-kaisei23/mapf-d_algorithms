use std::fs;
use std::path::Path;

use crate::domain::GridMap;
use crate::error::{MapfdError, Result};

pub fn load_map_file(path: &Path) -> Result<GridMap> {
    let content = fs::read_to_string(path).map_err(|source| MapfdError::io(path, source))?;
    parse_map_str(&content)
}

pub fn parse_map_str(content: &str) -> Result<GridMap> {
    let mut lines = content.lines();
    let map_type = lines
        .next()
        .ok_or_else(|| MapfdError::InvalidMap("missing type line".to_owned()))?;
    if !map_type.starts_with("type ") {
        return Err(MapfdError::InvalidMap(
            "type line must start with `type `".to_owned(),
        ));
    }

    let height = parse_header_value(
        lines
            .next()
            .ok_or_else(|| MapfdError::InvalidMap("missing height line".to_owned()))?,
        "height",
    )?;
    let width = parse_header_value(
        lines
            .next()
            .ok_or_else(|| MapfdError::InvalidMap("missing width line".to_owned()))?,
        "width",
    )?;
    if lines
        .next()
        .ok_or_else(|| MapfdError::InvalidMap("missing map sentinel".to_owned()))?
        != "map"
    {
        return Err(MapfdError::InvalidMap("expected `map` sentinel".to_owned()));
    }

    let mut rows = lines.map(ToOwned::to_owned).collect::<Vec<_>>();
    while rows.last().is_some_and(|row| row.is_empty()) {
        rows.pop();
    }
    GridMap::from_rows(&rows, width, height)
}

fn parse_header_value(line: &str, key: &str) -> Result<usize> {
    let (lhs, rhs) = line
        .split_once(' ')
        .ok_or_else(|| MapfdError::InvalidMap(format!("malformed header line: {line}")))?;
    if lhs != key {
        return Err(MapfdError::InvalidMap(format!(
            "expected `{key}` header, got `{lhs}`"
        )));
    }
    rhs.parse::<usize>()
        .map_err(|_| MapfdError::InvalidMap(format!("invalid integer value in line: {line}")))
}

#[cfg(test)]
mod tests {
    use super::parse_map_str;
    use crate::domain::Position;

    #[test]
    fn moving_ai_round_trip_is_stable() {
        let input = "type octile\nheight 2\nwidth 3\nmap\n.@.\n..@\n";
        let map = parse_map_str(input).expect("map should parse");
        assert!(map.is_traversable(Position { x: 0, y: 0 }));
        assert_eq!(map.to_moving_ai_text(), input);
    }
}
