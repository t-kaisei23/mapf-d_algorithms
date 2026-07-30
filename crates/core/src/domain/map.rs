use serde::{Deserialize, Serialize};

use crate::domain::Position;
use crate::error::{MapfdError, Result};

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
            position
                .y
                .checked_sub(1)
                .map(|y| Position { x: position.x, y }),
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
            position
                .x
                .checked_sub(1)
                .map(|x| Position { x, y: position.y }),
        ]
    }

    pub fn to_moving_ai_text(&self) -> String {
        let mut rows = Vec::with_capacity(self.height);
        for y in 0..self.height {
            let mut row = String::with_capacity(self.width);
            for x in 0..self.width {
                row.push(match self.cells[self.index(Position { x, y })] {
                    Cell::Open(ch) | Cell::Blocked(ch) => ch,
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

    fn index(&self, position: Position) -> usize {
        position.y * self.width + position.x
    }
}

fn classify_cell(ch: char) -> Cell {
    match ch {
        '.' | 'G' | 'S' => Cell::Open(ch),
        _ => Cell::Blocked(ch),
    }
}
