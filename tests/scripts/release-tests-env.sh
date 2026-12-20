#!/usr/bin/env bash
# release-tests.sh gives cargo no caller's askpass.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/clone/scripts" "$work/clone/tests/scripts" "$work/bin"
cp "$root/scripts/release-tests.sh" "$work/clone/scripts/"
printf '#!/usr/bin/env bash\n' >"$work/clone/tests/scripts/vendor-tests.sh"
printf '#!/usr/bin/env bash\nshift\n"$@"\n' >"$work/bin/dbus-run-session"
cat >"$work/bin/cargo" <<STUB
#!/usr/bin/env bash
case \$1 in
  metadata) echo '{"target_directory": "$work/target"}' ;;
  test) echo "test SSH_ASKPASS=\${SSH_ASKPASS-unset} GIT_ASKPASS=\${GIT_ASKPASS-unset}" >>"$work/log" ;;
esac
STUB
chmod +x "$work/bin/cargo" "$work/bin/dbus-run-session" "$work/clone/tests/scripts/vendor-tests.sh" "$work/clone/scripts/release-tests.sh"
PATH=$work/bin:$PATH SSH_ASKPASS=askpass GIT_ASKPASS=askpass "$work/clone/scripts/release-tests.sh" >"$work/out" 2>&1 || fail "release-tests.sh failed: $(cat "$work/out")"
said=$(cat "$work/log" 2>/dev/null || true)
[ "$said" = "test SSH_ASKPASS=unset GIT_ASKPASS=unset" ] || fail "cargo test saw: ${said:-no call}"
echo "PASS: release-tests.sh runs cargo test without the caller's SSH_ASKPASS and GIT_ASKPASS"
