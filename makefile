.PHONY: exvi visualize generate-mapd-demo solve-mapd-demo visualize-mapd-demo mapd-demo

ARGS := $(wordlist 2,$(words $(MAKECMDGOALS)),$(MAKECMDGOALS))
VISUALIZE_DIR := $(word 1,$(ARGS))

exvi:
	@echo "solver = $(word 1,$(ARGS))"
	@echo "situation = $(word 2,$(ARGS))"
	cargo run -p mapfd-cli -- solve --scenario scenarios/$(word 2,$(ARGS)).json --solver $(word 1,$(ARGS)) --out results/$(word 2,$(ARGS))
	mapf-visualizer results/$(word 2,$(ARGS))/stage.map results/$(word 2,$(ARGS))/trajectory.txt

visualize:
	@test -n "$(VISUALIZE_DIR)" || { echo "usage: make visualize <result-directory>" >&2; exit 2; }
	@test -f "$(VISUALIZE_DIR)/stage.map" || { echo "missing: $(VISUALIZE_DIR)/stage.map" >&2; exit 2; }
	@test -f "$(VISUALIZE_DIR)/trajectory.txt" || { echo "missing: $(VISUALIZE_DIR)/trajectory.txt" >&2; exit 2; }
	mapf-visualizer "$(VISUALIZE_DIR)/stage.map" "$(VISUALIZE_DIR)/trajectory.txt"

%:
	@:

MAPD_DEMO_SCENARIO := scenarios/mapd/grid_10x10_8agents_24tasks.json
MAPD_DEMO_RESULTS := results/mapd_grid_10x10_8agents_24tasks

generate-mapd-demo:
	uv run python -m mapfd.scenario_generator \
		--base-scenario scenarios/grid_10x10_8agents.json \
		--out $(MAPD_DEMO_SCENARIO) \
		--tasks-per-agent 3 \
		--seed 42 \
		--wave-interval 10

solve-mapd-demo:
	cargo run -p mapfd-cli -- solve-mapd \
		--scenario $(MAPD_DEMO_SCENARIO) \
		--solver greedy-prioritized \
		--out $(MAPD_DEMO_RESULTS)

visualize-mapd-demo:
	mapf-visualizer $(MAPD_DEMO_RESULTS)/stage.map $(MAPD_DEMO_RESULTS)/trajectory.txt

mapd-demo: generate-mapd-demo solve-mapd-demo visualize-mapd-demo
