#!/usr/bin/env bash
set -euo pipefail

repository=ghcr.io/busymoood/docker-ide

usage() {
  cat <<'EOF'
BusyGo — Run the Busyport devbox on Linux or macOS with Docker Desktop.

Usage: bash busygo.sh [COMMAND [ARGS...]]

Rust:
  rust                       Start or resume the Rust IDE and open Zsh.
  rust COMMAND [ARGS...]     Manage it with start, stop, restart, status, shell,
                             logs, update or recreate. DEVBOX_RUST_WORKSPACE
                             overrides DEVBOX_WORKSPACE for this profile.

Notes:
  note                       Start or resume the notes container and open Zsh.
  note COMMAND [ARGS...]     Manage notes separately with start, stop, restart,
                             status, shell, logs, update or recreate.
                             DEVBOX_NOTES_WORKSPACE is mounted at /notes.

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
  uninstall [--purge]        Stop and remove the container and its local image.
                             Use rust uninstall or note uninstall for one variant.
                             --purge also deletes that profile's named volumes.
  uninstall --all [--purge]  Uninstall all three profiles after confirmation.

First run:
  Make sure Docker works without sudo and install flock (util-linux on Linux,
  brew install flock on macOS). Then run busygo start and busygo shell.

  Environment variables override ~/.config/devbox/config and platform defaults.
  DEVBOX_WORKSPACE is mounted at /workspace. DEVBOX_HOST_HOME is mounted
  read-write at /host-home. On macOS their defaults are ~/devbox/workspaces
  and ~/devbox/host-share; on Linux they are /opt/devbox/workspaces and
  /home/ubuntu.

  DEVBOX_ENV_FILE supplies environment variables. It defaults to
  ~/Projects/.ai.env on Linux (which can be empty). On macOS, BusyGo uses
  ~/.config/devbox/.ai.env if present.

  On Linux, BusyGo forwards SSH_AUTH_SOCK when it points to an accessible
  socket. On macOS, set DEVBOX_SSH_AGENT=1 to use Docker Desktop's SSH agent.
  Use DEVBOX_SSH_AGENT=relay for a custom agent such as Bitwarden when the
  host-side Busyport relay is running.

  When BusyGo replaces the container, data in volumes and bind-mounted
  directories is kept. Changes elsewhere in the container are lost.
EOF
}

error() {
  printf 'Error: %s\n' "$*" >&2
  return 1
}

prepare_notes() {
  local save=false
  if [[ -z ${DEVBOX_NOTES_WORKSPACE:-} ]]; then
    [[ -t 0 ]] || error 'set DEVBOX_NOTES_WORKSPACE to your notes directory.'
    read -r -p 'Absolute path to your notes repository: ' DEVBOX_NOTES_WORKSPACE
    save=true
  fi
  workspace=$DEVBOX_NOTES_WORKSPACE
  if [[ $workspace != /* || ! -d $workspace || $workspace == *$'\n'* ]]; then
    error "expected an existing absolute notes directory: $workspace"
    return 1
  fi
  if [[ $save == true ]]; then
    mkdir -p "${config%/*}"
    printf '\nDEVBOX_NOTES_WORKSPACE=%s\n' "$workspace" >> "$config"
  fi
}

prepare_container() {
  if [[ $profile == note ]]; then
    prepare_notes
  elif [[ -f $env_file && -r $env_file ]]; then
    env_options=(--env-file "$env_file")
  elif [[ $host_os != Darwin || -n ${DEVBOX_ENV_FILE:-} || -e $env_file || -L $env_file ]]; then
    error "environment file not found or unreadable: $env_file"
    return 1
  fi

  if [[ $host_os == Darwin ]]; then
    if [[ $profile != note ]]; then
      mkdir -p "$workspace" "$host_home" || return 1
    fi
    case "${DEVBOX_SSH_AGENT:-}" in
      1)
        local agent_socket=/run/host-services/ssh-auth.sock
        ssh_options=(
          --mount "type=bind,source=$agent_socket,target=$agent_socket"
          -e "SSH_AUTH_SOCK=$agent_socket"
        )
        ;;
      relay)
        ssh_options=(-e DEVBOX_SSH_RELAY=1 -e SSH_AUTH_SOCK=/tmp/ssh-agent.sock)
        ;;
    esac
  elif [[ -S ${SSH_AUTH_SOCK:-} ]]; then
    ssh_options=(
      --mount "type=bind,source=$SSH_AUTH_SOCK,target=/ssh-agent"
      -e SSH_AUTH_SOCK=/ssh-agent
    )
  elif [[ -n ${SSH_AUTH_SOCK:-} ]]; then
    printf 'Skipping SSH agent forwarding: socket not found (%s).\n' "$SSH_AUTH_SOCK" >&2
  fi
}

create_container() {
  local image=$1
  local rust_mounts=()

  # With nounset, macOS Bash 3.2 needs guarded expansions for empty arrays.
  if [[ $profile == note ]]; then
    docker create --name "$name" --restart unless-stopped --pull never \
      -v devbox-note-local:/home/dev/.local \
      --mount "type=bind,source=$workspace,target=/notes" \
      ${ssh_options[@]+"${ssh_options[@]}"} \
      "$image" sleep infinity
    return
  fi
  if [[ $profile == rust ]]; then
    rust_mounts=(
      -v devbox-rust-toolchains:/home/dev/.rustup
      -v devbox-rust-registry:/home/dev/.cargo/registry
      -v devbox-rust-git:/home/dev/.cargo/git
    )
  fi
  docker create --name "$name" --restart unless-stopped --pull never \
    -v "$name-local:/home/dev/.local" \
    -v "$name-docker:/home/dev/.docker" \
    ${rust_mounts[@]+"${rust_mounts[@]}"} \
    -v /var/run/docker.sock:/var/run/docker.sock \
    -v "$workspace:/workspace" \
    -v "$host_home:/host-home" \
    ${env_options[@]+"${env_options[@]}"} \
    ${ssh_options[@]+"${ssh_options[@]}"} \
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
  prepare_container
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

open_shell() {
  local exec_options=(-i)
  if (( $# == 0 )); then
    set -- zsh
  fi
  if [[ -t 0 && -t 1 ]]; then
    exec_options+=(-t)
  fi
  exec docker exec "${exec_options[@]}" -w "$workdir" "$name" "$@"
}

lock_changes() {
  local dir="$HOME/.config/devbox" previous_umask
  command -v flock >/dev/null || error 'flock is required (util-linux on Linux; brew install flock on macOS).'
  # Keep the inode stable across installations and atomic executable updates.
  previous_umask=$(umask)
  umask 077
  mkdir -p "$dir"
  exec 9>>"$dir/busygo.lock"
  umask "$previous_umask"
  flock -n 9 || error 'another command is already running.'
}

# Collect the full plan before prompting or stopping any container.
plan_uninstall() {
  local name=$1 image="$repository:$2" id info image_id='' local_id volume
  shift 2
  id=$(docker container ls -aq --no-trunc --filter "name=^/${name}$")
  if [[ -n $id ]]; then
    info=$(docker container inspect --format '{{.Config.Image}} {{.Image}}' "$id")
    read -r image image_id <<< "$info"
    [[ $image == "$repository:"* ]] || error "refusing to remove $name: unexpected image $image"
    printf 'Container: %s (%s)\n' "$name" "$image"
    containers+=("$id")
  fi

  local_id=$(docker image ls --no-trunc --format '{{.ID}}' "$image")
  if [[ -n $local_id ]]; then
    if [[ -n $image_id && $local_id != "$image_id" ]]; then
      printf 'Keeping %s: the tag now points to a different image.\n' "$image"
    else
      printf 'Local image: %s\n' "$image"
      images+=("$image")
      image_ids+=("$local_id")
    fi
  fi
  if [[ $purge == true ]]; then
    for volume in "$@"; do
      if [[ $'\n'$existing_volumes$'\n' == *$'\n'"$volume"$'\n'* ]]; then
        printf 'Delete volume: %s\n' "$volume"
        volumes+=("$volume")
      fi
    done
  fi
}

uninstall() {
  local all=false purge=false option existing_volumes='' reply='' id running i image users volume failed=0
  local containers=() images=() image_ids=() volumes=()
  for option in "$@"; do
    case "$option" in
      --all) [[ $profile == ide ]] || error '--all requires busygo uninstall'; all=true ;;
      --purge) purge=true ;;
      *) error "unknown uninstall option: $option" ;;
    esac
  done
  lock_changes
  if [[ $purge == true ]]; then existing_volumes=$(docker volume ls -q); fi
  if [[ $profile == ide ]]; then plan_uninstall devbox latest devbox-local devbox-docker; fi
  if [[ $profile == rust || $all == true ]]; then
    plan_uninstall devbox-rust rust devbox-rust-{local,docker,toolchains,registry,git}
  fi
  if [[ $profile == note || $all == true ]]; then plan_uninstall devbox-note notes devbox-note-local; fi
  if (( ${#containers[@]} + ${#images[@]} + ${#volumes[@]} == 0 )); then
    echo 'Nothing to uninstall.'
    return 0
  fi
  echo 'Host files are preserved. Unsaved work and container-only changes will be lost.'
  if [[ $purge == true ]]; then
    printf 'Permanently delete the listed resources, including volume data? Type PURGE: '
    if ! read -r reply || [[ $reply != PURGE ]]; then echo 'Cancelled.'; return 0; fi
  else
    printf 'Keep persistent volumes and uninstall? [y/N] '
    if ! read -r reply || [[ $reply != [yY] && $reply != yes ]]; then echo 'Cancelled.'; return 0; fi
  fi

  for id in ${containers[@]+"${containers[@]}"}; do
    running=$(docker container inspect --format '{{.State.Running}}' "$id")
    if [[ $running == true ]]; then docker stop "$id" >/dev/null; fi
    docker rm "$id" >/dev/null
  done
  for ((i=0; i<${#images[@]}; i++)); do
    image=${images[i]}
    users=$(docker container ls -aq --filter "ancestor=${image_ids[i]}")
    if [[ -n $users || $(docker image inspect --format '{{.Id}}' "$image") != "${image_ids[i]}" ]]; then
      printf 'Keeping %s: in use or tag changed.\n' "$image"
    else
      docker image rm "$image" || failed=1
    fi
  done
  for volume in ${volumes[@]+"${volumes[@]}"}; do
    docker volume rm "$volume" || failed=1
  done
  if (( failed )); then error 'Some resources could not be removed. Check the Docker errors above.'; fi
  echo 'Uninstall complete.'
}

profile=ide
name=devbox
workdir=/workspace
default_tag=latest
connect=false
if [[ ${1:-} == note || ${1:-} == rust ]]; then
  profile=$1
  shift
  name=devbox-$profile
  if [[ $profile == note ]]; then
    workdir=/notes
    default_tag=notes
  else
    default_tag=rust
  fi
  if (( $# == 0 )); then connect=true; fi
fi
container_filter="name=^/${name}$"
command=${1:-start}
if (( $# > 0 )); then
  shift
fi

case "$command" in
  help|-h|--help)
    usage
    exit 0
    ;;
  uninstall)
    uninstall "$@"
    exit 0
    ;;
  switch)
    if [[ $profile == rust || ${1:-} == rust || ${1:-} == rust-* ]]; then
      error 'use busygo rust to run the dedicated Rust image.'
    fi
    if [[ $profile == note || ${1:-} == notes || ${1:-} == notes-* ]]; then
      error 'use busygo note to run the dedicated notes image.'
    fi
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

# Treat paths as literal data, never as shell commands.
config="$HOME/.config/devbox/config"
if [[ -f $config ]]; then
  while IFS= read -r line || [[ -n $line ]]; do
    case "$line" in
      DEVBOX_WORKSPACE=*) DEVBOX_WORKSPACE=${DEVBOX_WORKSPACE:-${line#*=}} ;;
      DEVBOX_RUST_WORKSPACE=*) DEVBOX_RUST_WORKSPACE=${DEVBOX_RUST_WORKSPACE:-${line#*=}} ;;
      DEVBOX_NOTES_WORKSPACE=*) DEVBOX_NOTES_WORKSPACE=${DEVBOX_NOTES_WORKSPACE:-${line#*=}} ;;
      DEVBOX_HOST_HOME=*) DEVBOX_HOST_HOME=${DEVBOX_HOST_HOME:-${line#*=}} ;;
      DEVBOX_ENV_FILE=*) DEVBOX_ENV_FILE=${DEVBOX_ENV_FILE:-${line#*=}} ;;
    esac
  done < "$config"
fi

host_os=$(uname -s)
if [[ $host_os == Darwin ]]; then
  workspace=${DEVBOX_WORKSPACE:-"$HOME/devbox/workspaces"}
  host_home=${DEVBOX_HOST_HOME:-"$HOME/devbox/host-share"}
  env_file=${DEVBOX_ENV_FILE:-"$HOME/.config/devbox/.ai.env"}
else
  workspace=${DEVBOX_WORKSPACE:-/opt/devbox/workspaces}
  host_home=${DEVBOX_HOST_HOME:-/home/ubuntu}
  env_file=${DEVBOX_ENV_FILE:-"$HOME/Projects/.ai.env"}
fi
if [[ $profile == rust ]]; then
  workspace=${DEVBOX_RUST_WORKSPACE:-$workspace}
  [[ $workspace == /* ]] || error 'DEVBOX_RUST_WORKSPACE must be an absolute path.'
fi
env_options=()
ssh_options=()

case "$command" in
  start|stop|restart|update|switch|recreate)
    lock_changes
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
      prepare_container
      image="$repository:$default_tag"
      if ! docker image inspect "$image" >/dev/null 2>&1; then
        docker pull "$image"
      fi
      create_and_start "$image"
      printf 'Started %s with %s.\n' "$name" "$image"
    fi
    if [[ $connect == true ]]; then
      exec 9<&-
      open_shell
    fi
    ;;
  update|switch|recreate)
    image="$repository:$default_tag"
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
      shell) open_shell "$@" ;;
    esac
    ;;
esac

