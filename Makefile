.PHONY: dev dev-update help

dev: ## Start the dev container and open a Zsh shell
	bash .devcontainer/up.sh
	devcontainer exec --workspace-folder . zsh

dev-update: ## Rebuild the dev container without cache and recreate it
	bash .devcontainer/up.sh --remove-existing-container --build-no-cache

help: ## Show available commands
	@awk -F ':.*## ' '/^[a-zA-Z0-9_-]+:.*## / { printf "  make %-12s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)
