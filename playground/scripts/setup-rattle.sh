#!/usr/bin/env bash
# Fetches Rattle at a pinned commit into $RATTLE_HOME and bootstraps its compiler.
#
#   scripts/setup-rattle.sh --fetch-only   # clone only (fast; run on container create)
#   scripts/setup-rattle.sh                # clone if needed, then bootstrap (4-6 h native, longer under Rosetta)
#
# Needs 32 GiB of memory for the container (Docker Desktop > Settings > Resources)
# and about 10-15 GB of free disk. The result is $RATTLE_HOME/rattle/build/rattle.
set -euo pipefail

RATTLE_HOME=${RATTLE_HOME:-/opt/rattle}
RATTLE_COMMIT=${RATTLE_COMMIT:-3237c1496bb7566637d2bacf51c67d8c984d4e56}
LOG=$RATTLE_HOME/bootstrap.log

if [ ! -d "$RATTLE_HOME/.git" ]; then
  echo "Fetching anthropics/rattle at $RATTLE_COMMIT into $RATTLE_HOME"
  git init -q "$RATTLE_HOME"
  git -C "$RATTLE_HOME" remote add origin https://github.com/anthropics/rattle.git
  git -C "$RATTLE_HOME" fetch -q --depth 1 origin "$RATTLE_COMMIT"
  git -C "$RATTLE_HOME" checkout -q FETCH_HEAD
fi

if [ "${1:-}" = "--fetch-only" ]; then
  if [ -x "$RATTLE_HOME/rattle/build/rattle" ]; then
    echo "Rattle compiler is ready: $RATTLE_HOME/rattle/build/rattle"
  else
    echo "Rattle source is ready. Build the compiler with: scripts/setup-rattle.sh  (takes hours)"
  fi
  exit 0
fi

if [ -x "$RATTLE_HOME/rattle/build/rattle" ]; then
  echo "Already built: $RATTLE_HOME/rattle/build/rattle"
  exit 0
fi

mem_gib=$(( $(awk '/MemTotal/ {print $2}' /proc/meminfo) / 1024 / 1024 ))
if [ "$mem_gib" -lt 30 ]; then
  echo "warning: this container has ${mem_gib} GiB of memory; the bootstrap asks for 32 GiB." >&2
  echo "         Raise it in Docker Desktop > Settings > Resources, or set RATTLE_FORCE=1 to try anyway." >&2
  [ "${RATTLE_FORCE:-}" = 1 ] || exit 1
fi

cd "$RATTLE_HOME/rattle"
echo "Bootstrapping; logging to $LOG (a healthy run can be silent for an hour)"
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
SECONDS=0
./bootstrap.sh 2>&1 | while IFS= read -r line; do printf '[%s] %s\n' "$(date +%H:%M:%S)" "$line"; done | tee "$LOG"
echo "Done in $((SECONDS / 3600))h $((SECONDS % 3600 / 60))m: $RATTLE_HOME/rattle/build/rattle" | tee -a "$LOG"
