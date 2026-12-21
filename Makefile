.PHONY: dev dev-update

dev:
	bash .devcontainer/up.sh
	devcontainer exec --workspace-folder . zsh

dev-update:
	bash .devcontainer/up.sh --remove-existing-container --build-no-cache
