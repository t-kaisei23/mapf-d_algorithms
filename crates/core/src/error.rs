use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum MapfdError {
    #[error("io error at {path:?}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid map: {0}")]
    InvalidMap(String),
    #[error("invalid scenario: {0}")]
    InvalidScenario(String),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("solver failed: {0}")]
    Solver(String),
    #[error("unsupported solver: {0}")]
    UnsupportedSolver(String),
}

pub type Result<T> = std::result::Result<T, MapfdError>;

impl MapfdError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}

