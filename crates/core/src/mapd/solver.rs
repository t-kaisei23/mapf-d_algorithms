use crate::error::Result;
use crate::mapd::{MapdScenario, MapdSolution};

pub trait MapdSolver {
    fn name(&self) -> &'static str;
    fn solve(&self, scenario: &MapdScenario) -> Result<MapdSolution>;
}
