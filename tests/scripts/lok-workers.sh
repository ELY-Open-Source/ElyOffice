# Sourced: waits for the LOK workers an app's log started.

# macOS has python3 alone.
command -v python >/dev/null || python() { python3 "$@"; }

# True while process $1 runs; Windows pids are native.
lok_worker_alive() {
  if command -v cygpath >/dev/null; then
    tasklist //FI "PID eq $1" //NH 2>/dev/null | grep -qw "$1"
  else
    kill -0 "$1" 2>/dev/null
  fi
}

# Waits up to 30 s for log $1's workers.
lok_workers_gone() {
  local worker
  # None named: the log moved, as it once did.
  grep -q 'lok: worker process [0-9][0-9]* started' "$1" || {
    echo "FAIL: $1 names no LOK worker" >&2
    return 1
  }
  for worker in $(sed -n 's/.*lok: worker process \([0-9][0-9]*\) started.*/\1/p' "$1"); do
    for _ in $(seq 300); do
      lok_worker_alive "$worker" || continue 2
      sleep 0.1
    done
    echo "FAIL: LOK worker $worker still runs 30 s after its app" >&2
    return 1
  done
}

# Ends the idle engine app $2 left, by log $1.
idle_engine_gone() {
  local starter
  starter=$(sed -n 's/.*successor engine started as \([0-9][0-9]*\).*/\1/p' "$1" | tail -n 1)
  [ -n "$starter" ] || return 0
  # An engine stops only once started; over 180 s seen.
  for _ in $(seq 6000); do
    lok_worker_alive "$starter" || break
    sleep 0.1
  done
  if lok_worker_alive "$starter"; then
    echo "FAIL: engine starter $starter still runs 10 min after its app" >&2
    return 1
  fi
  "$2" engine stop
}

# Ends the engines app $2 left, by log $1.
lok_engines_gone() {
  local found=0
  # It ended before it logged, or started any.
  [ -e "$1" ] || return 0
  grep -q 'lok: worker process' "$1" || found=$?
  [ "$found" != 1 ] || return 0
  [ "$found" = 0 ] || return 1
  idle_engine_gone "$1" "$2" && lok_workers_gone "$1"
}
