.PHONY: exvi

ARGS := $(wordlist 2,$(words $(MAKECMDGOALS)),$(MAKECMDGOALS))

exvi:
	@echo "solver = $(word 1,$(ARGS))"
	@echo "situation = $(word 2,$(ARGS))"
	cargo run -p mapfd-cli -- solve --scenario scenarios/$(word 2,$(ARGS)).json --solver $(word 1,$(ARGS)) --out results/$(word 2,$(ARGS))
	mapf-visualizer results/$(word 2,$(ARGS))/stage.map results/$(word 2,$(ARGS))/trajectory.txt
%:
	@: