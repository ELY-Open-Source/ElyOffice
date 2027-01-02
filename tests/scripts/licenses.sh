#!/usr/bin/env bash
# What licence folders must hold, and when packing stops.
set -euo pipefail
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() { echo "FAIL: $*"; exit 1; }

# Below a crate's top folder too, but not its tests.
crate=$work/crate
mkdir -p "$crate"/{src/icons,assets/fonts,tests,inner,LICENSES}
echo top >"$crate/LICENSE-MIT"
echo whole >"$crate/LICENSES/MIT.txt"
echo icons >"$crate/src/icons/LICENSE"
echo font >"$crate/assets/fonts/Some-LICENSE.txt"
echo other >"$crate/assets/fonts/Other-LICENSE.txt"
touch "$crate/assets/fonts/Some-Bold.ttf" "$crate/assets/fonts/Other.ttf" "$crate/src/licenses.rs" "$crate/tests/LICENSE" "$crate/tests/Aside.ttf" \
  "$crate/inner/Cargo.toml" "$crate/inner/LICENSE"
told() { PYTHONPATH=packaging python3 -c '
import pathlib, sys, crates
at = pathlib.Path(sys.argv[1])
own, held, bare = crates.texts(at)
name = lambda paths: " ".join(path.relative_to(at).as_posix() for path in paths)
print(name(own), "|", name(held), "|", *(font.name for font in bare))' "$crate" | tr -d '\r'; }
[ "$(told)" = "LICENSE-MIT LICENSES/MIT.txt | assets/fonts/Other-LICENSE.txt assets/fonts/Some-LICENSE.txt src/icons/LICENSE |" ] || fail "the texts found: $(told)"
# Another family's text does not serve, nor an empty one.
: >"$crate/assets/fonts/Some-LICENSE.txt"
case $(told) in *"| Some-Bold.ttf") ;; *) fail "a font with no text passes: $(told)" ;; esac

# What the apps really link.
python3 packaging/crates.py ely-doc ely-lok >"$work/crates.txt" || fail "a crate or a font has no text"
for text in icons/LICENSE assets/fonts/Inter-LICENSE.txt assets/fonts/JetBrainsMono-LICENSE.txt assets/plex/IBMPlexSans-LICENSE.txt; do
  grep -qxF -- "--- $text" "$work/crates.txt" || fail "the component library's $text is left out"
done
for owner in "Lucide Icons and Contributors" "Cole Bemis" "The Inter Project Authors" "The JetBrains Mono Project Authors" "IBM Corp"; do
  grep -q "$owner" "$work/crates.txt" || fail "no word of $owner"
done
# KaTeX's fonts have a text, their crate another.
python3 packaging/crates.py ely-mark >"$work/mark.txt" || fail "ElyMark's texts"
awk '/^ratex-katex-fonts / { on = 1; next } on && /^=+$/ && length($0) == 78 && ++bars > 1 { exit } on' "$work/mark.txt" >"$work/katex.txt"
grep -qxF -- "--- MIT" "$work/katex.txt" || fail "ratex-katex-fonts lost its own MIT"
grep -qxF -- "--- fonts/OFL.txt" "$work/katex.txt" || fail "KaTeX's fonts lost their OFL"

# Bundled libraries, with a pretended rpm.
mkdir -p "$work"/{bin,lib,doc}
cat >"$work/bin/rpm" <<'RPM'
#!/usr/bin/env bash
case $* in
  *--whatprovides*libshown*) echo "shown-x 1.0 shown-1.0-3.src.rpm" ;;
  *--whatprovides*libxcb*) echo "libxcb ${XCB:-1.13.1} libxcb-${XCB:-1.13.1}-1.src.rpm" ;;
  *--whatprovides*) exit 1 ;;
  *-qa*) printf '%s\n' "shown-1.0-3.src.rpm shown" "shown-1.0-3.src.rpm shown-x" "libxcb-${XCB:-1.13.1}-1.src.rpm libxcb" ;;
  "-ql shown") printf '%s\n' "$DOCS/COPYING" /usr/lib64/libshown.so.1 ;;
esac
RPM
chmod +x "$work/bin/rpm"
echo shown >"$work/doc/COPYING"
libs() { rm -rf "$work/out"; DOCS=$work/doc PATH=$work/bin:$PATH packaging/linux/lib-licenses.sh "$work/lib" "$work/out" 2>"$work/err"; }
touch "$work/lib/libshown.so.1" "$work/lib/libxcb-xkb.so.1"
libs || fail "both have a text: $(cat "$work/err")"
cmp "$work/doc/COPYING" "$work/out/libraries/shown/COPYING" || fail "the system's text is not the one taken"
cmp packaging/licenses/linux/libxcb-1.13.1.txt "$work/out/libraries/libxcb/libxcb-1.13.1.txt" || fail "the kept text is not taken"
! XCB=1.14 libs || fail "another version took the kept text"
grep -q "libxcb-xkb.so.1 of libxcb 1.14 has no licence text" "$work/err" || fail "not named: $(cat "$work/err")"
# An empty text is none: the kept one serves.
: >"$work/doc/COPYING"
! libs || fail "an empty text passes"
echo shown >"$work/doc/COPYING"
touch "$work/lib/libstray.so"
! libs || fail "a library no package owns passes"
# package.sh asks for them, once linuxdeploy has bundled.
awk '/^"\$deploy" / { seen = 1 } /^"\$root\/packaging\/linux\/lib-licenses\.sh" / { if (seen) asked = 1 } END { exit !asked }' \
  packaging/linux/package.sh || fail "package.sh gathers no library's text"
echo "licenses: texts below a crate's top folder are taken, a font or a bundled library without one stops the packing"
