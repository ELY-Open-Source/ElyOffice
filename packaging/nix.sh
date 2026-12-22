#!/usr/bin/env bash
# nix.sh <tag>: nix/release.json from that release's Linux manifest.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
tag=${1:?the release tag}
# ELY_NIX_DOWNLOAD replaces the release URL; tests use it.
download=${ELY_NIX_DOWNLOAD:-https://github.com/ELY-Open-Source/ElyOffice/releases/download}/$tag
manifest=$(mktemp)
trap 'rm -f "$manifest"' EXIT
curl -fsSL -o "$manifest" "$download/ely-office-linux-x86_64.json"
python3 - "$tag" "$manifest" "$root/packaging/apps.tsv" "$root/nix/release.json" <<'EOF'
import json, sys
tag, manifest, table, out = sys.argv[1:]
manifest = json.load(open(manifest))
if "v" + manifest["version"] != tag:
    sys.exit(f"nix.sh: the manifest is {manifest['version']}, not {tag}")
rows = [row.split("\t") for row in open(table, encoding="utf-8").read().splitlines()]
release = {"version": tag[1:], **manifest["assets"]["linux-x86_64"]}
release["apps"] = {row[0]: {"name": row[1], "license": row[4]} for row in rows if row[3] == "1"}
with open(out, "w", encoding="utf-8", newline="\n") as file:
    file.write(json.dumps(release, indent=2) + "\n")
print(out)
EOF
