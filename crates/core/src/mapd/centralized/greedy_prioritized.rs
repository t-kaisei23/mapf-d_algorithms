use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::error::{MapfdError, Result};
use crate::mapd::{
    MapdEvent, MapdEventKind, MapdMetrics, MapdResult, MapdScenario, MapdSolution, MapdSolver,
    ScheduledTaskSource, Task, TaskOperation, TaskOutcome, TaskSource,
};
use crate::pathfinding::{ReservationTable, SpaceTimePlanner, shortest_distance_to_any};
use crate::simulation::MapdSimulation;

#[derive(Clone, Debug, Default)]
pub struct GreedyPrioritizedSolver {
    planner: SpaceTimePlanner,
}

impl MapdSolver for GreedyPrioritizedSolver {
    fn name(&self) -> &'static str {
        "greedy-prioritized"
    }

    fn solve(&self, scenario: &MapdScenario) -> Result<MapdSolution> {
        validate_scenario(scenario)?;
        let started = Instant::now();
        let mut source = ScheduledTaskSource::new(&scenario.task_schedule);
        let mut simulation = MapdSimulation::new(&scenario.agents);
        let mut pending = Vec::new();
        let mut events = Vec::new();
        let task_lookup = scenario
            .task_schedule
            .tasks
            .iter()
            .cloned()
            .map(|task| (task.id.clone(), task))
            .collect::<HashMap<_, _>>();
        let outcome_indices = scenario
            .task_schedule
            .tasks
            .iter()
            .enumerate()
            .map(|(index, task)| (task.id.clone(), index))
            .collect::<HashMap<_, _>>();
        let mut outcomes = scenario
            .task_schedule
            .tasks
            .iter()
            .map(|task| TaskOutcome {
                task_id: task.id.clone(),
                released_at: task.released_at,
                agent_id: None,
                assigned_at: None,
                picked_up_at: None,
                completed_at: None,
            })
            .collect::<Vec<_>>();
        let mut completed_tasks = 0usize;

        loop {
            for task in source.release(simulation.time) {
                events.push(MapdEvent {
                    time: simulation.time,
                    kind: MapdEventKind::TaskReleased {
                        task_id: task.id.clone(),
                    },
                });
                pending.push(task);
            }

            loop {
                let completed_now = process_stage_completions(
                    &mut simulation,
                    &task_lookup,
                    &outcome_indices,
                    &mut outcomes,
                    &mut events,
                )?;
                completed_tasks += completed_now;
                let assigned = self.assign_available_tasks(
                    scenario,
                    &mut simulation,
                    &mut pending,
                    &outcome_indices,
                    &mut outcomes,
                    &mut events,
                )?;
                if !assigned {
                    break;
                }
            }

            if completed_tasks == scenario.task_schedule.tasks.len() {
                return Ok(build_solution(
                    self.name(),
                    "solved",
                    None,
                    &scenario.task_schedule,
                    simulation,
                    events,
                    outcomes,
                    started.elapsed(),
                ));
            }

            if simulation.time >= scenario.max_time {
                return Ok(build_solution(
                    self.name(),
                    "unsolved",
                    Some(format!(
                        "maximum simulation time {} reached",
                        scenario.max_time
                    )),
                    &scenario.task_schedule,
                    simulation,
                    events,
                    outcomes,
                    started.elapsed(),
                ));
            }

            let any_busy = simulation.agents.iter().any(|agent| !agent.is_idle());
            if !any_busy && source.is_exhausted() && !pending.is_empty() {
                return Ok(build_solution(
                    self.name(),
                    "unsolved",
                    Some("no pending task can be assigned without conflict".to_owned()),
                    &scenario.task_schedule,
                    simulation,
                    events,
                    outcomes,
                    started.elapsed(),
                ));
            }

            simulation.advance(&scenario.map)?;
        }
    }
}

impl GreedyPrioritizedSolver {
    #[allow(clippy::too_many_arguments)]
    fn assign_available_tasks(
        &self,
        scenario: &MapdScenario,
        simulation: &mut MapdSimulation,
        pending: &mut Vec<Task>,
        outcome_indices: &HashMap<String, usize>,
        outcomes: &mut [TaskOutcome],
        events: &mut Vec<MapdEvent>,
    ) -> Result<bool> {
        let mut assigned_any = false;
        let mut rejected_pairs = HashSet::new();

        loop {
            let mut candidates = Vec::new();
            for (agent_index, agent) in simulation.agents.iter().enumerate() {
                if !agent.is_idle() {
                    continue;
                }
                for (task_index, task) in pending.iter().enumerate() {
                    if rejected_pairs.contains(&(agent_index, task.id.clone()))
                        || required_capacity(task)? > agent.capacity
                    {
                        continue;
                    }
                    let first_target = task.stages[0].target.positions();
                    if let Some(distance) =
                        shortest_distance_to_any(&scenario.map, agent.position, first_target)
                    {
                        candidates.push((
                            distance,
                            agent_index,
                            task.released_at,
                            task.id.clone(),
                            task_index,
                        ));
                    }
                }
            }

            candidates.sort();
            let Some((_, agent_index, _, task_id, task_index)) = candidates.into_iter().next()
            else {
                break;
            };
            let task = pending[task_index].clone();
            let reservations = reservations_for(simulation, agent_index);
            let targets = task
                .stages
                .iter()
                .map(|stage| stage.target.positions().to_vec())
                .collect::<Vec<_>>();

            match self.planner.plan(
                &scenario.map,
                simulation.agents[agent_index].position,
                simulation.time,
                &targets,
                &reservations,
            ) {
                Ok(plan) => {
                    let agent_id = simulation.agents[agent_index].id.clone();
                    simulation.assign_plan(agent_index, task_id.clone(), plan);
                    let outcome_index = outcome_indices[&task_id];
                    outcomes[outcome_index].agent_id = Some(agent_id.clone());
                    outcomes[outcome_index].assigned_at = Some(simulation.time);
                    events.push(MapdEvent {
                        time: simulation.time,
                        kind: MapdEventKind::TaskAssigned {
                            task_id: task_id.clone(),
                            agent_id,
                        },
                    });
                    pending.remove(task_index);
                    assigned_any = true;
                    rejected_pairs.clear();
                }
                Err(_) => {
                    rejected_pairs.insert((agent_index, task_id));
                }
            }
        }
        Ok(assigned_any)
    }
}

fn process_stage_completions(
    simulation: &mut MapdSimulation,
    task_lookup: &HashMap<String, Task>,
    outcome_indices: &HashMap<String, usize>,
    outcomes: &mut [TaskOutcome],
    events: &mut Vec<MapdEvent>,
) -> Result<usize> {
    let mut completed = Vec::new();

    for agent_index in 0..simulation.agents.len() {
        let Some(task_id) = simulation.agents[agent_index].current_task.clone() else {
            continue;
        };
        let task = &task_lookup[&task_id];
        let agent_id = simulation.agents[agent_index].id.clone();
        let position = simulation.agents[agent_index].position;

        while simulation.agents[agent_index].next_stage_index < task.stages.len() {
            let stage_index = simulation.agents[agent_index].next_stage_index;
            let completion_time = simulation.agents[agent_index]
                .stage_completion_times
                .get(stage_index)
                .copied()
                .ok_or_else(|| {
                    MapfdError::Solver(format!(
                        "missing completion time for task `{task_id}` stage {stage_index}"
                    ))
                })?;
            if completion_time > simulation.time {
                break;
            }

            let operation = task.stages[stage_index].operation;
            events.push(MapdEvent {
                time: completion_time,
                kind: MapdEventKind::StageCompleted {
                    task_id: task_id.clone(),
                    agent_id: agent_id.clone(),
                    stage_index,
                    operation,
                    position,
                },
            });
            if operation == TaskOperation::Pickup {
                outcomes[outcome_indices[&task_id]]
                    .picked_up_at
                    .get_or_insert(completion_time);
            }
            simulation.agents[agent_index].next_stage_index += 1;
        }

        if simulation.agents[agent_index].next_stage_index == task.stages.len() {
            outcomes[outcome_indices[&task_id]].completed_at = Some(simulation.time);
            events.push(MapdEvent {
                time: simulation.time,
                kind: MapdEventKind::TaskCompleted {
                    task_id: task_id.clone(),
                    agent_id,
                },
            });
            completed.push(agent_index);
        }
    }

    for agent_index in completed.iter().copied() {
        simulation.clear_task(agent_index);
    }
    Ok(completed.len())
}

fn reservations_for(simulation: &MapdSimulation, excluded_agent_index: usize) -> ReservationTable {
    let mut reservations = ReservationTable::default();
    for (agent_index, agent) in simulation.agents.iter().enumerate() {
        if agent_index != excluded_agent_index {
            reservations.reserve_path_at(simulation.time, &agent.future_path(simulation.time));
        }
    }
    reservations
}

fn required_capacity(task: &Task) -> Result<usize> {
    let mut load = 0usize;
    let mut maximum = 0usize;
    for stage in &task.stages {
        match stage.operation {
            TaskOperation::Pickup => {
                load = load.saturating_add(stage.quantity);
                maximum = maximum.max(load);
            }
            TaskOperation::Delivery => {
                load = load.checked_sub(stage.quantity).ok_or_else(|| {
                    MapfdError::InvalidScenario(format!(
                        "task `{}` delivers more load than it picked up",
                        task.id
                    ))
                })?;
            }
            TaskOperation::Visit => {}
        }
    }
    if load != 0 {
        return Err(MapfdError::InvalidScenario(format!(
            "task `{}` finishes with undelivered load",
            task.id
        )));
    }
    Ok(maximum)
}

fn validate_scenario(scenario: &MapdScenario) -> Result<()> {
    if scenario.agents.is_empty() {
        return Err(MapfdError::InvalidScenario(
            "MAPD scenario must contain at least one agent".to_owned(),
        ));
    }
    if scenario.max_time == 0 {
        return Err(MapfdError::InvalidScenario(
            "max_time must be greater than zero".to_owned(),
        ));
    }

    let mut agent_ids = HashSet::new();
    let mut starts = HashSet::new();
    for agent in &scenario.agents {
        if !scenario.map.is_traversable(agent.start) {
            return Err(MapfdError::InvalidScenario(format!(
                "agent `{}` start is blocked or out of bounds",
                agent.id
            )));
        }
        if agent.capacity == 0 {
            return Err(MapfdError::InvalidScenario(format!(
                "agent `{}` capacity must be positive",
                agent.id
            )));
        }
        if !agent_ids.insert(agent.id.clone()) {
            return Err(MapfdError::InvalidScenario(format!(
                "duplicate agent id `{}`",
                agent.id
            )));
        }
        if !starts.insert(agent.start) {
            return Err(MapfdError::InvalidScenario(format!(
                "duplicate start position at ({},{})",
                agent.start.x, agent.start.y
            )));
        }
    }

    let mut task_ids = HashSet::new();
    for task in &scenario.task_schedule.tasks {
        if !task_ids.insert(task.id.clone()) {
            return Err(MapfdError::InvalidScenario(format!(
                "duplicate task id `{}`",
                task.id
            )));
        }
        if task.stages.is_empty() {
            return Err(MapfdError::InvalidScenario(format!(
                "task `{}` must contain at least one stage",
                task.id
            )));
        }
        if task.constraints.required_agents != 1 {
            return Err(MapfdError::InvalidScenario(format!(
                "task `{}` requires {} agents; greedy-prioritized supports exactly one",
                task.id, task.constraints.required_agents
            )));
        }
        if task.constraints.priority != 0 {
            return Err(MapfdError::InvalidScenario(format!(
                "task `{}` uses priority; greedy-prioritized does not support task priorities",
                task.id
            )));
        }
        if task.constraints.deadline.is_some() {
            return Err(MapfdError::InvalidScenario(format!(
                "task `{}` uses a deadline; greedy-prioritized does not support deadlines",
                task.id
            )));
        }
        for (stage_index, stage) in task.stages.iter().enumerate() {
            if stage.service_time != 0 {
                return Err(MapfdError::InvalidScenario(format!(
                    "task `{}` stage {stage_index} uses service_time; greedy-prioritized supports zero only",
                    task.id
                )));
            }
            if stage.target.positions().is_empty()
                || stage
                    .target
                    .positions()
                    .iter()
                    .any(|position| !scenario.map.is_traversable(*position))
            {
                return Err(MapfdError::InvalidScenario(format!(
                    "task `{}` stage {stage_index} has no valid target positions",
                    task.id
                )));
            }
        }
        required_capacity(task)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn build_solution(
    solver_name: &str,
    status: &str,
    failure_reason: Option<String>,
    schedule: &crate::mapd::TaskSchedule,
    simulation: MapdSimulation,
    events: Vec<MapdEvent>,
    outcomes: Vec<TaskOutcome>,
    runtime: Duration,
) -> MapdSolution {
    let completed_service_times = outcomes
        .iter()
        .filter_map(|outcome| {
            outcome
                .completed_at
                .map(|completed| completed - outcome.released_at)
        })
        .collect::<Vec<_>>();
    let tasks_completed = completed_service_times.len();
    let mean_service_time = (!completed_service_times.is_empty()).then(|| {
        completed_service_times.iter().sum::<usize>() as f64 / completed_service_times.len() as f64
    });

    MapdSolution {
        trajectory: simulation.trajectory(),
        tasks: schedule.clone(),
        events,
        result: MapdResult {
            solver_name: solver_name.to_owned(),
            status: status.to_owned(),
            failure_reason,
            metrics: MapdMetrics {
                tasks_total: schedule.tasks.len(),
                tasks_completed,
                makespan: simulation.time,
                total_distance: simulation.total_distance(),
                mean_service_time,
                runtime_ms: runtime.as_millis(),
            },
            task_outcomes: outcomes,
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::{GridMap, Position};
    use crate::mapd::{
        GreedyPrioritizedSolver, MapdAgentSpec, MapdScenario, MapdSolver, Task, TaskConstraints,
        TaskOperation, TaskSchedule, TaskStage, TaskTarget,
    };

    #[test]
    fn completes_released_pickup_delivery_tasks_without_collisions() {
        let scenario = MapdScenario {
            map: GridMap::from_rows(&vec![".....".to_owned(); 3], 5, 3).expect("map should parse"),
            agents: vec![
                MapdAgentSpec {
                    id: "a0".to_owned(),
                    start: Position { x: 0, y: 0 },
                    capacity: 1,
                },
                MapdAgentSpec {
                    id: "a1".to_owned(),
                    start: Position { x: 4, y: 2 },
                    capacity: 1,
                },
            ],
            task_schedule: TaskSchedule {
                tasks: vec![
                    task("t0", 0, Position { x: 1, y: 0 }, Position { x: 4, y: 0 }),
                    task("t1", 2, Position { x: 3, y: 2 }, Position { x: 0, y: 2 }),
                ],
            },
            max_time: 100,
            metadata: Default::default(),
        };

        let solution = GreedyPrioritizedSolver::default()
            .solve(&scenario)
            .expect("solver should run");
        assert_eq!(solution.result.status, "solved");
        assert_eq!(solution.result.metrics.tasks_completed, 2);
        assert!(solution.events.iter().any(|event| {
            matches!(
                event.kind,
                crate::mapd::MapdEventKind::StageCompleted { .. }
            )
        }));
    }

    fn task(id: &str, released_at: usize, pickup: Position, delivery: Position) -> Task {
        Task {
            id: id.to_owned(),
            released_at,
            stages: vec![
                TaskStage {
                    operation: TaskOperation::Pickup,
                    target: TaskTarget::Fixed { position: pickup },
                    service_time: 0,
                    quantity: 1,
                },
                TaskStage {
                    operation: TaskOperation::Delivery,
                    target: TaskTarget::Fixed { position: delivery },
                    service_time: 0,
                    quantity: 1,
                },
            ],
            constraints: TaskConstraints::default(),
            metadata: Default::default(),
        }
    }
}
