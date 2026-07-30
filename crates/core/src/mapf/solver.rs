use crate::error::Result;
use crate::mapf::{MapfScenario, MapfSolution};

pub trait MapfSolver {
    fn name(&self) -> &'static str;
    fn solve(&self, scenario: &MapfScenario) -> Result<MapfSolution>;
}
