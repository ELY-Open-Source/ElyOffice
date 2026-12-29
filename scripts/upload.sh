#!/usr/bin/env bash
# Usage: upload.sh <os> <tag> <commit> [<folder> <sha256 of its SHA256SUMS>]
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
export PYTHONUTF8=1
# Each script that needs a secret is given it.
export -n ELY_RELEASE_TOKEN ELY_UPDATE_KEY
# Nothing here uses gh; no child may see its token.
unset GH_TOKEN GITHUB_TOKEN
os=${1:?macos, windows, linux or linux-arm64}
tag=${2:?the release tag, such as v0.1.3}
sha=${3:?the commit the packages were built from}
: "${ELY_RELEASE_TOKEN:?the GitHub token that uploads}"
: "${ELY_UPDATE_KEY:?the release key that signs update manifests}"
cd "$root"
version=$(awk -F'"' '/^version = / { print $2; exit }' Cargo.toml)
head=$(git rev-parse HEAD)
[ "$tag" = "v$version" ] && [ "$head" = "$sha" ] || {
  echo "upload.sh: this checkout is v$version at $head, not $tag at $sha" >&2
  exit 1
}
ELY_RELEASE_TOKEN=$ELY_RELEASE_TOKEN scripts/pr-passed.sh "$sha"
repo=ELY-Open-Source/ElyOffice
api=https://api.github.com/repos/$repo
auth=(-H "Authorization: Bearer $ELY_RELEASE_TOKEN" -H "Accept: application/vnd.github+json" -H "X-GitHub-Api-Version: 2022-11-28")
dist=$root/dist
platform=$os-x86_64
case $os in
  macos) platform=macos-$(uname -m | sed s/arm64/aarch64/) ;;
  windows | linux | linux-arm64)
    [ "$os" != linux-arm64 ] || platform=linux-aarch64
    # Built elsewhere: the hash comes from that build's own log.
    from=$(cd "${4:?the folder with the packages}" && pwd)
    wanted=${5:?the SHA-256 of its SHA256SUMS}
    got=$(shasum -a 256 "$from/SHA256SUMS" | cut -d ' ' -f 1)
    [ "$got" = "$wanted" ] || {
      echo "upload.sh: $from/SHA256SUMS has sha256 $got, not $wanted" >&2
      exit 1
    }
    # Its first line names the system and the commit.
    system=${os%-arm64}
    read -r _ built at <"$from/SHA256SUMS"
    [ "$built" = "$system" ] && [ "$at" = "$sha" ] || {
      echo "upload.sh: $from holds $built from $at, not $system from $sha" >&2
      exit 1
    }
    sums=$(tail -n +2 "$from/SHA256SUMS")
    rm -rf "$dist"
    mkdir "$dist"
    while IFS= read -r line; do
      # 64 digits, a space, then a space or star.
      name=${line:66}
      [[ $name =~ ^[A-Za-z0-9][A-Za-z0-9._+-]*$ ]] || {
        echo "upload.sh: SHA256SUMS names '$name', not a plain file" >&2
        exit 1
      }
      cp "$from/$name" "$dist/"
    done <<<"$sums"
    (cd "$dist" && shasum -a 256 -c <(echo "$sums"))
    # The pinned source is the same on every machine.
    if [ "$os" = linux ]; then packaging/source.sh "$dist"; fi
    ;;
  *)
    echo "upload.sh: no release for $os" >&2
    exit 1
    ;;
esac

# Each manifest names this version, platform and tag's files.
for manifest in "$dist"/*.json; do
  [ -e "$manifest" ] || continue
  python3 -c 'import json, sys
m = json.load(open(sys.argv[1], encoding="utf-8"))
base = "https://github.com/ELY-Open-Source/ElyOffice/releases/download/%s/" % sys.argv[3]
if list(m["assets"]) != [sys.argv[4]]:
    sys.exit("upload.sh: %s is for %s, not %s" % (sys.argv[1], ", ".join(m["assets"]), sys.argv[4]))
bad = [a["url"] for a in m["assets"].values() if not a["url"].startswith(base)]
if m["version"] != sys.argv[2] or bad:
    sys.exit("upload.sh: %s says %s at %s, not %s under %s" % (sys.argv[1], m["version"], bad, sys.argv[2], base))' "$manifest" "$version" "$tag" "$platform"
done
# The apps take no manifest without its signature.
manifests=()
for manifest in "$dist"/*.json; do
  if [ -e "$manifest" ]; then manifests+=("$manifest"); fi
done
[ ${#manifests[@]} = 0 ] || ELY_UPDATE_KEY=$ELY_UPDATE_KEY packaging/sign.sh "${manifests[@]}"

# Before each write: tag and checkout still on this commit.
on_tag() {
  local at head
  at=$(curl -fsS "${auth[@]}" "$api/commits/refs/tags/$tag" | python3 -c 'import json, sys; print(json.load(sys.stdin)["sha"])' | tr -d '\r')
  head=$(git -C "$root" rev-parse HEAD)
  [ "$at" = "$sha" ] && [ "$head" = "$sha" ] || {
    echo "upload.sh: $tag is at $at and the checkout at $head, not $sha; nothing more is written" >&2
    exit 1
  }
}
# The tag's one draft, or nothing; releases/tags hides drafts.
draft() {
  local page got all=
  for ((page = 1; ; page++)); do
    # One line a page: its length, the tag's releases.
    got=$(curl -fsS "${auth[@]}" "$api/releases?per_page=100&page=$page" |
      python3 -c 'import json, sys
r = json.load(sys.stdin)
if not isinstance(r, list):
    sys.exit("upload.sh: the releases are no list")
print(len(r), *("%d:%s" % (x["id"], "draft" if x["draft"] else "public") for x in r if x["tag_name"] == sys.argv[1]))' "$tag" | tr -d '\r') &&
      [[ $got =~ ^[0-9]+(\ [0-9]+:(draft|public))*$ ]] || {
      echo "upload.sh: the releases cannot be read; nothing is uploaded" >&2
      return 1
    }
    [ "$got" != 0 ] || break
    all+=${got#"${got%% *}"}
  done
  [ -n "$all" ] || return 0
  [[ $all =~ ^\ ([0-9]+):draft$ ]] || {
    echo "upload.sh: $tag has$all, not one draft; nothing is uploaded" >&2
    return 1
  }
  echo "${BASH_REMATCH[1]}"
}
# Made by whichever platform comes first.
id=$(draft)
if [ -z "$id" ]; then
  on_tag
  body="{\"tag_name\": \"$tag\", \"target_commitish\": \"$sha\", \"name\": \"Ely Office $version\", \"draft\": true}"
  made=$(curl -fsS "${auth[@]}" -H "Content-Type: application/json" -d "$body" "$api/releases" |
    python3 -c 'import json, sys; print(json.load(sys.stdin)["id"])' | tr -d '\r')
  id=$(draft)
  [ "$id" = "$made" ] || {
    echo "upload.sh: made draft $made of $tag, the list has ${id:-none}; nothing is uploaded" >&2
    exit 1
  }
fi
# Before each upload: still this tag's draft, not published.
on_draft() {
  local now
  now=$(curl -fsS "${auth[@]}" "$api/releases/$id" |
    python3 -c 'import json, sys; r = json.load(sys.stdin); print(r["tag_name"], r["draft"])' | tr -d '\r')
  [ "$now" = "$tag True" ] || {
    echo "upload.sh: release $id is no longer the draft of $tag ($now); nothing more is uploaded" >&2
    exit 1
  }
}
names=()
for file in "$dist"/*; do
  [ -f "$file" ] || continue
  name=$(basename "$file")
  # Only x86_64 Linux publishes the source.
  if [ "$os" != linux ] && [[ $name == *-source.tar* ]]; then
    echo "upload.sh: $name is x86_64 Linux's to upload"
    continue
  fi
  names+=("$name")
done
# Asset names, states and digests, 100 per page; strip CRLF.
have=
for ((page = 1; ; page++)); do
  got=$(curl -fsS "${auth[@]}" "$api/releases/$id/assets?per_page=100&page=$page" |
    python3 -c 'import json, sys; print("\n".join("%s\t%s\t%s" % (a["name"], a["state"], a.get("digest") or "") for a in json.load(sys.stdin)))' | tr -d '\r')
  [ -n "$got" ] || break
  have+=$got$'\n'
done
# Never replace a published file; same bytes skip, others stop.
cd "$dist"
send=()
for name in "${names[@]}"; do
  old=$(awk -F'\t' -v name="$name" '$1 == name { print $2 " " $3 }' <<<"$have")
  if [ -z "$old" ]; then
    send+=("$name")
  elif [ "$old" = "uploaded sha256:$(python3 -c 'import hashlib, sys; print(hashlib.sha256(open(sys.argv[1], "rb").read()).hexdigest())' "$name")" ]; then
    echo "upload.sh: $name is already in $tag"
  else
    echo "upload.sh: $name is in $tag as $old, not these bytes; nothing is uploaded (a correction is by hand, docs/standing.md)" >&2
    exit 1
  fi
done
for name in ${send[@]+"${send[@]}"}; do
  on_tag
  on_draft
  echo "upload.sh: uploading $name"
  curl -fsS "${auth[@]}" -H "Content-Type: application/octet-stream" --data-binary "@$name" \
    "https://uploads.github.com/repos/$repo/releases/$id/assets?name=$name" >/dev/null
done
on_tag
echo "upload.sh: $os uploaded to $tag"
