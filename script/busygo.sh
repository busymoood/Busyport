#!/usr/bin/env bash
set -euo pipefail

name=devbox
repository=ghcr.io/busymoood/docker-ide
workspace=${DEVBOX_WORKSPACE:-/opt/devbox/workspaces}
host_home=${DEVBOX_HOST_HOME:-/home/ubuntu}
env_file=${DEVBOX_ENV_FILE:-"$HOME/Projects/.ai.env"}
container_filter="name=^/${name}$"

usage() {
  cat <<'EOF'
BusyGo — Run the Busyport devbox on a Linux host.

Usage: bash busygo.sh [COMMAND [ARGS...]]

Manage the devbox:
  start                      Start the container, or create it from :latest.
                             This is the default when no command is given.
  stop                       Stop the container.
  restart                    Restart it with the same settings.
  status                     Show the container's image and status.
  shell [COMMAND [ARGS...]]  Open Zsh in /workspace, or run the given command.
  logs [OPTIONS]             Show Docker logs (example: logs -f --tail 100).
  help, -h, --help           Show this help.

Manage the image and configuration:
  update                     Pull the current tag and replace the container if
                             the image changed. Uses :latest on a fresh setup.
  switch TAG                 Pull and switch to TAG (example: switch dev-jfi).
  recreate                   Replace the container using the same image to
                             apply new settings or refresh SSH agent forwarding.

First run:
  On your Linux host, make sure Docker works without sudo and flock is
  installed (from util-linux). The environment file must be readable when
  the container is created; it can be empty.

    mkdir -p "$HOME/.config/devbox" "$HOME/devbox/workspaces"
    touch "$HOME/.config/devbox/.ai.env"
    chmod 600 "$HOME/.config/devbox/.ai.env"

    export DEVBOX_WORKSPACE="$HOME/devbox/workspaces"
    export DEVBOX_HOST_HOME="$HOME"
    export DEVBOX_ENV_FILE="$HOME/.config/devbox/.ai.env"

    bash busygo.sh start
    bash busygo.sh shell

  DEVBOX_WORKSPACE is mounted at /workspace. DEVBOX_HOST_HOME is mounted
  read-write at /host-home. DEVBOX_ENV_FILE supplies environment variables.
  Add the export lines to your host shell's startup file to reuse these paths
  in future sessions.

  If SSH_AUTH_SOCK points to an accessible socket when the container is
  created, BusyGo forwards your SSH agent.

  When BusyGo replaces the container, data in volumes and bind-mounted
  directories is kept. Changes elsewhere in the container are lost.
EOF
}

error() {
  printf 'Error: %s\n' "$*" >&2
  return 1
}

check_env_file() {
  [[ -f $env_file && -r $env_file ]] ||
    error "environment file not found or unreadable: $env_file"
}

create_container() {
  local image=$1
  local -a ssh_options=()

  if [[ -S ${SSH_AUTH_SOCK:-} ]]; then
    ssh_options=(
      --mount "type=bind,source=$SSH_AUTH_SOCK,target=/ssh-agent"
      -e SSH_AUTH_SOCK=/ssh-agent
    )
  elif [[ -n ${SSH_AUTH_SOCK:-} ]]; then
    printf 'Skipping SSH agent forwarding: socket not found (%s).\n' "$SSH_AUTH_SOCK" >&2
  fi

  docker create --name "$name" --restart unless-stopped --pull never \
    -v devbox-local:/home/dev/.local \
    -v devbox-docker:/home/dev/.docker \
    -v /var/run/docker.sock:/var/run/docker.sock \
    -v "$workspace:/workspace" \
    -v "$host_home:/host-home" \
    --env-file "$env_file" \
    "${ssh_options[@]}" \
    "$image" sleep infinity
}

create_and_start() {
  local new_id
  new_id=$(create_container "$1") || return 1
  if ! docker start "$new_id" >/dev/null; then
    docker rm -f "$new_id" >/dev/null ||
      printf 'Could not remove container %s.\n' "$new_id" >&2
    return 1
  fi
}

replace_container() {
  local image=$1 old_running backup
  check_env_file
  if [[ -z $current_id ]]; then
    create_and_start "$image"
    return
  fi

  old_running=$(docker container inspect --format '{{.State.Running}}' "$current_id")
  backup="$name-backup-$current_id"
  if [[ $old_running == true ]]; then
    docker stop "$current_id" >/dev/null
  fi
  if ! docker rename "$current_id" "$backup"; then
    if [[ $old_running == true ]]; then
      docker start "$current_id" >/dev/null
    fi
    return 1
  fi

  if ! create_and_start "$image"; then
    if ! docker rename "$current_id" "$name"; then
      error "could not restore the previous container's name ($backup)."
      return 1
    fi
    if [[ $old_running == true ]]; then
      docker start "$current_id" >/dev/null
    fi
    printf 'The previous container was restored.\n' >&2
    return 1
  fi

  docker rm "$current_id" >/dev/null
}

command=${1:-start}
if (( $# > 0 )); then
  shift
fi

case "$command" in
  help|-h|--help)
    usage
    exit 0
    ;;
  switch)
    if [[ $# != 1 || ! ${1:-} =~ ^[a-zA-Z0-9_][a-zA-Z0-9_.-]{0,127}$ ]]; then
      error "usage: $0 switch TAG (e.g. dev-jfi)"
    fi
    ;;
  start|stop|restart|status|update|recreate)
    if (( $# != 0 )); then
      error "the $command command does not accept arguments."
    fi
    ;;
  shell|logs) ;;
  *) error "unknown command: $command (see $0 help)." ;;
esac

case "$command" in
  start|stop|restart|update|switch|recreate)
    # Allow only one command from this copy of the script to make changes at a time.
    command -v flock >/dev/null || error 'flock is required (util-linux package).'
    exec 9<"${BASH_SOURCE[0]}"
    flock -n 9 || error 'another command is already running.'
    ;;
esac

current_id=$(docker container ls -aq --filter "$container_filter")

case "$command" in
  status)
    if [[ -z $current_id ]]; then
      printf 'No %s container found.\n' "$name"
    else
      docker container ls -a --filter "$container_filter" \
        --format 'table {{.Names}}\t{{.Image}}\t{{.Status}}'
    fi
    ;;
  start)
    if [[ -n $current_id ]]; then
      docker start "$current_id"
    else
      check_env_file
      image="$repository:latest"
      if ! docker image inspect "$image" >/dev/null 2>&1; then
        docker pull "$image"
      fi
      create_and_start "$image"
      printf 'Started %s with %s.\n' "$name" "$image"
    fi
    ;;
  update|switch|recreate)
    image="$repository:latest"
    current_image=
    if [[ -n $current_id ]]; then
      current_image=$(docker container inspect --format '{{.Config.Image}}' "$current_id")
      image=$current_image
    fi

    case "$command" in
      switch) image="$repository:$1" ;;
      recreate)
        [[ -n $current_id ]] || error "no $name container found; run $0 start first."
        old_image_id=$(docker container inspect --format '{{.Image}}' "$current_id")
        if ! local_image_id=$(docker image inspect --format '{{.Id}}' "$image") ||
          [[ $local_image_id != "$old_image_id" ]]; then
          error "the local tag has changed; run $0 update to deploy the new image."
        fi
        ;;
    esac

    if [[ $command != recreate ]]; then
      docker pull "$image"
      if [[ -n $current_id && $image == "$current_image" ]]; then
        old_image_id=$(docker container inspect --format '{{.Image}}' "$current_id")
        new_image_id=$(docker image inspect --format '{{.Id}}' "$image")
        if [[ $old_image_id == "$new_image_id" ]]; then
          docker start "$current_id" >/dev/null
          printf '%s is already using the latest image for %s.\n' "$name" "$image"
          exit 0
        fi
      fi
    fi

    replace_container "$image"
    printf 'Started %s with %s.\n' "$name" "$image"
    ;;
  stop|restart|shell|logs)
    [[ -n $current_id ]] || error "no $name container found; run $0 start first."
    case "$command" in
      stop|restart) docker "$command" "$current_id" ;;
      logs) docker logs "$@" "$current_id" ;;
      shell)
        if (( $# == 0 )); then
          set -- zsh
        fi
        exec_options=(-i)
        if [[ -t 0 && -t 1 ]]; then
          exec_options+=(-t)
        fi
        exec docker exec "${exec_options[@]}" -w /workspace "$current_id" "$@"
        ;;
    esac
    ;;
esac

