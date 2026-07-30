use std::fs;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand, ValueEnum};
use mapfd_core::{
    GreedyPrioritizedSolver, MapdSolution, MapdSolver, MapfSolution, MapfSolver, MapfdError,
    PrioritizedPlanningSolver, load_map_artifact_text, load_mapd_scenario_file,
    load_mapf_scenario_file,
};

#[derive(Debug, Parser)]
#[command(name = "mapfd-cli")]
#[command(about = "MAPF/MAPD research CLI", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    #[command(name = "solve-mapf", visible_alias = "solve")]
    SolveMapf {
        #[arg(long)]
        scenario: PathBuf,
        #[arg(long, value_enum, default_value_t = MapfSolverName::Prioritized)]
        solver: MapfSolverName,
        #[arg(long)]
        out: PathBuf,
    },
    #[command(name = "solve-mapd")]
    SolveMapd {
        #[arg(long)]
        scenario: PathBuf,
        #[arg(long, value_enum, default_value_t = MapdSolverName::GreedyPrioritized)]
        solver: MapdSolverName,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum MapfSolverName {
    Prioritized,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum MapdSolverName {
    GreedyPrioritized,
}

fn main() -> std::result::Result<(), MapfdError> {
    match Cli::parse().command {
        Command::SolveMapf {
            scenario,
            solver,
            out,
        } => solve_mapf(&scenario, solver, &out),
        Command::SolveMapd {
            scenario,
            solver,
            out,
        } => solve_mapd(&scenario, solver, &out),
    }
}

fn solve_mapf(
    scenario_path: &Path,
    solver_name: MapfSolverName,
    out_dir: &Path,
) -> std::result::Result<(), MapfdError> {
    let (document, scenario) = load_mapf_scenario_file(scenario_path)?;
    let solution = match solver_name {
        MapfSolverName::Prioritized => PrioritizedPlanningSolver::default().solve(&scenario)?,
    };
    let map_text = load_map_artifact_text(
        &document.map,
        scenario_path.parent().unwrap_or_else(|| Path::new(".")),
        &scenario.map,
    )?;
    write_mapf_outputs(out_dir, &solution, &map_text)
}

fn solve_mapd(
    scenario_path: &Path,
    solver_name: MapdSolverName,
    out_dir: &Path,
) -> std::result::Result<(), MapfdError> {
    let (document, scenario) = load_mapd_scenario_file(scenario_path)?;
    let solution = match solver_name {
        MapdSolverName::GreedyPrioritized => GreedyPrioritizedSolver::default().solve(&scenario)?,
    };
    let map_text = load_map_artifact_text(
        &document.map,
        scenario_path.parent().unwrap_or_else(|| Path::new(".")),
        &scenario.map,
    )?;
    write_mapd_outputs(out_dir, &solution, &map_text)
}

fn write_mapf_outputs(
    out_dir: &Path,
    solution: &MapfSolution,
    map_text: &str,
) -> std::result::Result<(), MapfdError> {
    fs::create_dir_all(out_dir).map_err(|source| MapfdError::io(out_dir, source))?;
    write_text(
        &out_dir.join("trajectory.txt"),
        &solution.trajectory.to_visualizer_text(),
    )?;
    write_json(&out_dir.join("result.json"), solution)?;
    write_text(&out_dir.join("stage.map"), map_text)
}

fn write_mapd_outputs(
    out_dir: &Path,
    solution: &MapdSolution,
    map_text: &str,
) -> std::result::Result<(), MapfdError> {
    fs::create_dir_all(out_dir).map_err(|source| MapfdError::io(out_dir, source))?;
    write_text(
        &out_dir.join("trajectory.txt"),
        &solution.trajectory.to_visualizer_text(),
    )?;
    write_json(&out_dir.join("result.json"), &solution.result)?;
    write_json(&out_dir.join("tasks.json"), &solution.tasks)?;

    let mut event_lines = solution
        .events
        .iter()
        .map(serde_json::to_string)
        .collect::<std::result::Result<Vec<_>, _>>()?
        .join("\n");
    if !event_lines.is_empty() {
        event_lines.push('\n');
    }
    write_text(&out_dir.join("events.jsonl"), &event_lines)?;
    write_text(&out_dir.join("stage.map"), map_text)
}

fn write_json(path: &Path, value: &impl serde::Serialize) -> std::result::Result<(), MapfdError> {
    write_text(path, &serde_json::to_string_pretty(value)?)
}

fn write_text(path: &Path, contents: &str) -> std::result::Result<(), MapfdError> {
    fs::write(path, contents).map_err(|source| MapfdError::io(path, source))
}
