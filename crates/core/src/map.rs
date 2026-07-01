use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{MapfdError, Result};
use crate::types::Position;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cell {
    Open(char),
    Blocked(char),
}

impl Cell {
    pub fn is_open(self) -> bool {
        matches!(self, Self::Open(_))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GridMap {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
}

impl GridMap {
    pub fn from_rows(rows: &[String], width: usize, height: usize) -> Result<Self> {
        if rows.len() != height {
            return Err(MapfdError::InvalidMap(format!(
                "row count mismatch: expected {height}, got {}",
                rows.len()
            )));
        }

        let mut cells = Vec::with_capacity(width * height);
        for (index, row) in rows.iter().enumerate() {
            let row_width = row.chars().count();
            if row_width != width {
                return Err(MapfdError::InvalidMap(format!(
                    "row {index} width mismatch: expected {width}, got {row_width}"
                )));
            }

            cells.extend(row.chars().map(classify_cell));
        }

        Ok(Self {
            width,
            height,
            cells,
        })
    }

    pub fn in_bounds(&self, position: Position) -> bool {
        position.x < self.width && position.y < self.height
    }

    pub fn is_traversable(&self, position: Position) -> bool {
        self.in_bounds(position) && self.cells[self.index(position)].is_open()
    }

    pub fn cardinal_neighbors(&self, position: Position) -> [Option<Position>; 4] {
        [
            position.y.checked_sub(1).map(|y| Position { x: position.x, y }),
            if position.y + 1 < self.height {
                Some(Position {
                    x: position.x,
                    y: position.y + 1,
                })
            } else {
                None
            },
            if position.x + 1 < self.width {
                Some(Position {
                    x: position.x + 1,
                    y: position.y,
                })
            } else {
                None
            },
            position.x.checked_sub(1).map(|x| Position { x, y: position.y }),
        ]
    }

    fn index(&self, position: Position) -> usize {
        position.y * self.width + position.x
    }

    pub fn to_moving_ai_text(&self) -> String {
        let mut rows = Vec::with_capacity(self.height);
        for y in 0..self.height {
            let mut row = String::with_capacity(self.width);
            for x in 0..self.width {
                row.push(match self.cells[self.index(Position { x, y })] {
                    Cell::Open(ch) => ch,
                    Cell::Blocked(ch) => ch,
                });
            }
            rows.push(row);
        }

        format!(
            "type octile\nheight {}\nwidth {}\nmap\n{}\n",
            self.height,
            self.width,
            rows.join("\n")
        )
    }
}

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
        return Err(MapfdError::InvalidMap("type line must start with `type `".to_owned()));
    }

    let height_line = lines
        .next()
        .ok_or_else(|| MapfdError::InvalidMap("missing height line".to_owned()))?;
    let height = parse_header_value(height_line, "height")?;

    let width_line = lines
        .next()
        .ok_or_else(|| MapfdError::InvalidMap("missing width line".to_owned()))?;
    let width = parse_header_value(width_line, "width")?;

    let map_line = lines
        .next()
        .ok_or_else(|| MapfdError::InvalidMap("missing map sentinel".to_owned()))?;
    if map_line != "map" {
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
        return Err(MapfdError::InvalidMap(format!("expected `{key}` header, got `{lhs}`")));
    }
    rhs.parse::<usize>()
        .map_err(|_| MapfdError::InvalidMap(format!("invalid integer value in line: {line}")))
}

fn classify_cell(ch: char) -> Cell {
    match ch {
        '.' | 'G' | 'S' => Cell::Open(ch),
        _ => Cell::Blocked(ch),
    }
}

#[cfg(test)]
mod tests {
    use super::{GridMap, parse_map_str};
    use crate::types::Position;

    #[test]
    fn parses_moving_ai_map() {
        let input = "type octile\nheight 3\nwidth 4\nmap\n....\n.@@.\n....\n";
        let map = parse_map_str(input).expect("map should parse");
        assert_eq!(map.width, 4);
        assert_eq!(map.height, 3);
        assert!(map.is_traversable(Position { x: 0, y: 0 }));
        assert!(!map.is_traversable(Position { x: 1, y: 1 }));
    }

    #[test]
    fn inline_map_rows_validate_shape() {
        let rows = vec!["..".to_owned(), "...".to_owned()];
        let error = GridMap::from_rows(&rows, 2, 2).expect_err("shape mismatch should fail");
        assert!(error.to_string().contains("width mismatch"));
    }

    #[test]
    fn moving_ai_round_trip_is_stable() {
        let input = "type octile\nheight 2\nwidth 3\nmap\n.@.\n..@\n";
        let map = parse_map_str(input).expect("map should parse");
        assert_eq!(map.to_moving_ai_text(), input);
    }
}
