# Sourced: the huacnlee/cargo the Dockerfile pins.
fork_file=$(dirname "${BASH_SOURCE[0]}")/../packaging/linux/Dockerfile
fork_rev=$(sed -nE 's/.*--rev ([0-9a-f]{40}) cargo.*/\1/p' "$fork_file")
read -r fork_version fork_date < <(sed -nE 's|^# huacnlee/cargo ([0-9.-]+) of ([0-9-]{10});.*|\1 \2|p' "$fork_file")
if ! [[ $fork_rev =~ ^[0-9a-f]{40}$ && ${fork_date:-} =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]; then
  echo "cargo-fork.sh: no cargo revision and date in $fork_file" >&2
  exit 1
fi
# Whether version line $1 is that fork or newer.
fork_fits() {
  [[ $1 == *huacnlee/cargo* && $1 =~ \(([0-9a-f]{7,})\ ([0-9-]{10})\) ]] &&
    [[ $fork_rev == "${BASH_REMATCH[1]}"* || ${BASH_REMATCH[2]} > $fork_date ]]
}
# Whether folder $1 holds all of rustup, suffix $2.
rustup_whole() {
  local name
  "$1/rustup$2" --version || return 1
  # Each is rustup itself under another name, made in turn.
  for name in rustc rustdoc rustfmt cargo-fmt cargo-clippy clippy-driver; do
    cmp "$1/rustup$2" "$1/$name$2" && continue
    [[ -e $1/$name$2 && $name == *fmt ]] || return 1
    # One of its own: rustup-init never replaces these two.
    "$1/$name$2" --version || {
      echo "$1/$name$2 is not rustup's and does not run; repair or remove it" >&2
      exit 1
    }
  done
}
