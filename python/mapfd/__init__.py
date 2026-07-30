from .runner import run_mapd_solver, run_solver


def generate_mapd_scenario(*args, **kwargs):
    from .scenario_generator import generate_mapd_scenario as generate

    return generate(*args, **kwargs)

__all__ = ["generate_mapd_scenario", "run_mapd_solver", "run_solver"]
