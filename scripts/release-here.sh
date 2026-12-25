#!/usr/bin/env bash
# Usage: release-here.sh <windows|linux> <tag>: one release end, stopped at 09:00.
set -euo pipefail

os=${1:-} tag=${2:-}
[[ $os =~ ^(windows|linux)$ && $tag =~ ^v[0-9.]+$ ]] || {
  echo "release-here.sh: give windows or linux, then the tag" >&2
  exit 1
}
here=$(cd "$(dirname "$0")/.." && pwd)
# Builds run from 01:00 to 09:00 in New York.
export TZ=EST5EDT,M3.2.0,M11.1.0
hour=$(date +%-H)
[ "$hour" -ge 1 ] && [ "$hour" -lt 9 ] || {
  echo "release-here.sh: it is $(date +%H:%M) in New York; releases build from 01:00 to 09:00" >&2
  exit 1
}
end=$(date -d 09:00 +%s)
unset TZ

# The caller's test settings must not reach a release build.
for name in $(compgen -e | grep -E '^(ELY_|CARGO_|RUSTFLAGS|RUSTUP_TOOLCHAIN)' | grep -vx CARGO_HOME); do unset "$name"; done
ELY_RELEASE_TOKEN=$(timeout 60 gh auth token)
# Another name for that token must not reach it either.
unset GH_TOKEN GITHUB_TOKEN
ELY_MICROSOFT_CLIENT_ID=$(sed -n 's/^ELY_MICROSOFT_CLIENT_ID=//p' "$here/cred.txt" | tr -d '\r')
ELY_UPDATE_KEY=$(tr -d '\r\n' <"$here/update-key.txt")
export ELY_RELEASE_TOKEN ELY_MICROSOFT_CLIENT_ID ELY_UPDATE_KEY

# shellcheck disable=SC2016 # Expanded by the shell that builds.
steps='set -euo pipefail
os=$1 tag=$2 dir=$HOME/ely-ci/ElyOffice url=https://github.com/ELY-Open-Source/ElyOffice.git
[ -d "$dir/.git" ] || git clone "$url" "$dir"
git -C "$dir" remote set-url origin "$url"
git -C "$dir" fetch --force --tags origin
git -C "$dir" checkout --force "refs/tags/$tag"
# Files unchanged since an older eol rule keep old endings.
stale() { git -C "$dir" ls-files --eol | awk -F"\t" "\$1 ~ /attr\/(-text|text=auto eol=lf) *\$/ { split(\$1, f, / +/); if (f[1] != \"i/\" substr(f[2], 3)) print \$2 }"; }
stale | (cd "$dir" && xargs -r -d "\n" rm -f --)
git -C "$dir" checkout --force -- .
[ -z "$(stale)" ] || { echo "CRLF still in the checkout:"; stale; exit 1; }
export ELY_SHARE=$HOME/Documents/Github/ElyOffice
"$dir/scripts/ci.sh" "$os" "$tag"'
# shellcheck disable=SC2016 # Counted where and when it builds.
until_end='left=$(($1 - $(date +%s))) steps=$2; shift 2
[ "$left" -gt 0 ] || { echo "it is past 09:00"; exit 124; }
exec timeout -k 120 "$left" bash -c "$steps" "$0" "$@"'
ubuntu=(wsl.exe -d Ubuntu-26.04 -e)
held=/tmp/ely-release.lock mark=ely-release-$os

# Whether this side still builds, even without its starter.
busy() {
  local seen
  if [ "$os" = linux ]; then
    ! MSYS_NO_PATHCONV=1 "${ubuntu[@]}" flock -n "$held" true
  else
    # A list without this very script is no answer: busy.
    seen=$(cat /proc/[0-9]*/cmdline 2>/dev/null | tr '\n\0' '\1\n') || true
    ! grep -qxF -- "$0" <<<"$seen" || grep -qxF "$mark" <<<"$seen"
  fi
}

mkdir -p "$HOME/ely-ci"
log=$HOME/ely-ci/$os-$tag.log mine=$HOME/ely-ci/$os.running
mkdir "$mine" 2>/dev/null || {
  echo "release-here.sh: $os is under way; if its script was killed, remove $mine" >&2
  exit 1
}
# Kept until the last line is written.
trap 'rmdir "$mine"' EXIT
if busy; then
  echo "release-here.sh: $os is already building" >&2
  exit 1
fi
echo "release-here.sh: $os $tag until 09:00, into $log" | tee "$log"
if [ "$os" = linux ]; then
  export WSLENV=ELY_RELEASE_TOKEN:ELY_MICROSOFT_CLIENT_ID:ELY_UPDATE_KEY
  # The build's processes hold it; busy only glances.
  MSYS_NO_PATHCONV=1 "${ubuntu[@]}" flock -w 30 "$held" bash -lc "$until_end" "$mark" "$end" "$steps" "$os" "$tag" </dev/null >>"$log" 2>&1 &
else
  # GNU tools first: System32 has its own find.
  export ELY_PATH="/usr/bin:/c/Program Files/CMake/bin"
  bash -c "$until_end" "$mark" "$end" "$steps" "$os" "$tag" </dev/null >>"$log" 2>&1 &
fi
code=0
wait $! || code=$?
# Stopped at the hour: 124, or 137 when forced.
echo "release-here.sh: $os $tag EXIT=$code" | tee -a "$log"
exit "$code"
