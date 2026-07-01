use std::fs;
use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use mapfd_core::traits::MapfSolver;
use mapfd_core::{
    MapSource, MapfdError, PrioritizedPlanningSolver, ScenarioDocument, Solution, load_scenario_file,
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
    Solve {
        #[arg(long)]
        scenario: PathBuf,
        #[arg(long, value_enum, default_value_t = SolverName::Prioritized)]
        solver: SolverName,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum SolverName {
    Prioritized,
}

fn main() -> std::result::Result<(), MapfdError> {
    let cli = Cli::parse();
    match cli.command {
        Command::Solve {
            scenario,
            solver,
            out,
        } => solve_command(scenario, solver, out),
    }
}

fn solve_command(
    scenario_path: PathBuf,
    solver_name: SolverName,
    out_dir: PathBuf,
) -> std::result::Result<(), MapfdError> {
    let scenario_document = load_scenario_document(&scenario_path)?;
    let scenario = load_scenario_file(&scenario_path)?;
    let solution = match solver_name {
        SolverName::Prioritized => PrioritizedPlanningSolver::default().solve(&scenario)?,
    };

    fs::create_dir_all(&out_dir).map_err(|source| MapfdError::io(&out_dir, source))?;
    write_outputs(
        &out_dir,
        &solution,
        &scenario_document.map,
        &scenario.map.to_moving_ai_text(),
        scenario_path.parent().unwrap_or(std::path::Path::new(".")),
    )?;
    Ok(())
}

fn load_scenario_document(path: &PathBuf) -> std::result::Result<ScenarioDocument, MapfdError> {
    let content = fs::read_to_string(path).map_err(|source| MapfdError::io(path, source))?;
    serde_json::from_str(&content).map_err(Into::into)
}

fn write_outputs(
    out_dir: &PathBuf,
    solution: &Solution,
    map_source: &MapSource,
    map_text: &str,
    scenario_base_dir: &std::path::Path,
) -> std::result::Result<(), MapfdError> {
    let trajectory_path = out_dir.join("trajectory.txt");
    let result_path = out_dir.join("result.json");
    let map_path = out_dir.join("stage.map");

    fs::write(&trajectory_path, solution.trajectory.to_visualizer_text())
        .map_err(|source| MapfdError::io(&trajectory_path, source))?;

    let result_json = serde_json::to_string_pretty(&solution)?;
    fs::write(&result_path, result_json).map_err(|source| MapfdError::io(&result_path, source))?;
    write_map_artifact(&map_path, map_source, map_text, scenario_base_dir)?;

    Ok(())
}

fn write_map_artifact(
    out_path: &PathBuf,
    map_source: &MapSource,
    map_text: &str,
    scenario_base_dir: &std::path::Path,
) -> std::result::Result<(), MapfdError> {
    match map_source {
        MapSource::File { path } => {
            let source_path = scenario_base_dir.join(path);
            let contents = fs::read_to_string(&source_path).map_err(|source| MapfdError::io(&source_path, source))?;
            fs::write(out_path, contents).map_err(|source| MapfdError::io(out_path, source))?;
        }
        MapSource::Inline { .. } => {
            fs::write(out_path, map_text).map_err(|source| MapfdError::io(out_path, source))?;
        }
    }
    Ok(())
}
