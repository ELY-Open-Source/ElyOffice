#!/usr/bin/env python3
"""The gate: runs every check, fails if any did."""
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

root = Path(__file__).resolve().parents[1]
STEPS = (
    ("comments", ["tests/scripts/comments.py", str(root)]),
    ("waits", ["tests/scripts/waits.py", str(root)]),
    ("banners", ["tests/scripts/banners.py", str(root)]),
    ("guides", ["tests/scripts/guides.py", str(root)]),
    ("records", ["tests/scripts/records.py"]),
    ("agent-text", ["scripts/agent-text.py", "--check"]),
)


def formatted() -> bool:
    """`cargo fmt --check` over the workspace."""
    missing = [tool for tool in ("cargo", "rustfmt") if shutil.which(tool) is None]
    if missing:
        print(f"verify: format needs {' and '.join(missing)} on PATH")
        return False
    return subprocess.run([shutil.which("cargo"), "fmt", "--check"], cwd=root).returncode == 0


def cargo_ran(step: str, args: list[str], **env: str) -> bool:
    """Cargo with `args`; a missing cargo fails the step."""
    cargo = shutil.which("cargo")
    if cargo is None:
        print(f"verify: {step} needs cargo on PATH")
        return False
    env = dict(os.environ, **env)
    # Unset jobs: at most 19, not every core.
    env.setdefault("CARGO_BUILD_JOBS", str(min(19, os.cpu_count() or 1)))
    if args[0] != "test":
        return subprocess.run([cargo, *args], cwd=root, env=env).returncode == 0
    totals = {"passed": 0, "failed": 0, "ignored": 0}
    with subprocess.Popen([cargo, *args], cwd=root, env=env, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace") as tests:
        for line in tests.stdout:
            print(line, end="", flush=True)
            if line.startswith("test result:"):
                for count, kind in re.findall(r"(\d+) (passed|failed|ignored)", line):
                    totals[kind] += int(count)
    print(f"verify: cargo test: {totals['passed']} passed, {totals['failed']} failed, {totals['ignored']} ignored", flush=True)
    return tests.returncode == 0


def linted() -> bool:
    """Workspace clippy; any warning fails."""
    args = ["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]
    return cargo_ran("clippy", args, CARGO_CHECK_SHARED_DEPS="0")


def built() -> bool:
    """The two workers and every app in packaging/apps.tsv."""
    try:
        version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
        apps = [line.split("\t")[0] for line in (root / "packaging/apps.tsv").read_text(encoding="utf-8").splitlines() if line]
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError, KeyError, TypeError) as error:
        print(f"verify: build cannot read Cargo.toml or packaging/apps.tsv: {type(error).__name__}: {error}")
        return False
    # Versioned: some names clash with the library's.
    packages = [arg for name in ["ely-lok", "ely-pdf-worker", *apps] for arg in ("-p", f"{name}@{version}")]
    return cargo_ran("build", ["build", "--bins", *packages])


def kernel() -> str | None:
    """Why the LOK kernel is here, as install.rs finds it."""
    if os.environ.get("ELY_LOK_DIR"):
        return "ELY_LOK_DIR is set"
    built = "instdir/LibreOffice.app/Contents/Frameworks" if sys.platform == "darwin" else "instdir/program"
    library = {"darwin": "libmergedlo.dylib", "win32": "mergedlo.dll"}.get(sys.platform, "libmergedlo.so")
    if (root / "engines/lo-src" / built / library).is_file():
        return f"engines/lo-src/{built}/{library} is present"
    return None


def executables(version: str, package: str, env: dict[str, str]) -> dict[str, str] | None:
    """The package's binaries as cargo reports them, or None."""
    cargo = shutil.which("cargo")
    if cargo is None:
        print("verify: test needs cargo on PATH")
        return None
    env = dict(os.environ, **env)
    env.setdefault("CARGO_BUILD_JOBS", str(min(19, os.cpu_count() or 1)))
    command = [cargo, "build", "--bins", "-p", f"{package}@{version}", "--message-format=json-render-diagnostics"]
    run = subprocess.run(command, cwd=root, env=env, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    if run.returncode != 0:
        return None
    messages = [json.loads(line) for line in run.stdout.splitlines() if line.startswith("{")]
    return {m["target"]["name"]: m["executable"] for m in messages if m.get("reason") == "compiler-artifact" and m.get("executable")}


def tested() -> bool:
    """Workspace tests; each engine's group runs when it is here."""
    try:
        version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
        rows = [line.split() for line in (root / "tests/engine-crates.txt").read_text(encoding="utf-8").splitlines()]
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError, KeyError, TypeError) as error:
        print(f"verify: test cannot read Cargo.toml or tests/engine-crates.txt: {type(error).__name__}: {error}")
        return False
    groups = {"kernel": [], "pdf": []}
    for row in rows:
        if row and not row[0].startswith("#"):
            if len(row) != 2 or row[1] not in groups:
                print(f"verify: tests/engine-crates.txt: want `<package> kernel|pdf`, got {' '.join(row)!r}")
                return False
            groups[row[1]].append(row[0])
    git = shutil.which("git")
    if git is None:
        print("verify: test needs git on PATH for ely-tree")
        return False
    threads = os.environ.get("RUST_TEST_THREADS", str(min(19, os.cpu_count() or 1)))
    env = {"ELY_REQUIRE_ENGINES": "1", "RUST_TEST_THREADS": threads, "ELY_GIT": git}
    if sys.platform.startswith("linux"):
        env["PKG_CONFIG_PATH"] = str(root / "engines/openssl/lib/pkgconfig")
    excluded = []
    pdf = executables(version, "ely-pdf-worker", env)
    if pdf is None or "ely-pdf-worker" not in pdf:
        print(f"verify: test without the PDF worker (ely-pdf-worker did not build): skips {', '.join(groups['pdf'])}", flush=True)
        excluded += groups["pdf"]
    else:
        print(f"verify: test with the PDF worker (built at {pdf['ely-pdf-worker']}): runs {', '.join(groups['pdf'])}", flush=True)
        env["ELY_PDF_WORKER"] = pdf["ely-pdf-worker"]
    reason = kernel()
    if reason is None:
        print(f"verify: test without the LOK kernel (no ELY_LOK_DIR, no engines/lo-src kernel library): skips {', '.join(groups['kernel'])}", flush=True)
        excluded += groups["kernel"]
    else:
        lok = executables(version, "ely-lok", env)
        if lok is None or "ely-lok-worker" not in lok:
            print("verify: test has the LOK kernel but ely-lok-worker did not build")
            return False
        print(f"verify: test with the LOK kernel ({reason}; worker {lok['ely-lok-worker']}): runs {', '.join(groups['kernel'])}", flush=True)
        env["ELY_LOK_WORKER"] = lok["ely-lok-worker"]
    print("verify: test sets ELY_REQUIRE_ENGINES=1: a missing engine in a run group fails", flush=True)
    return cargo_ran("test", ["test", "--workspace", "--no-fail-fast", *[arg for name in excluded for arg in ("--exclude", name)]], **env)


def site_tested() -> bool:
    """The site's unit tests, as pr.yml runs them."""
    pnpm = shutil.which("pnpm")
    if pnpm is None:
        print("verify: site needs pnpm on PATH")
        return False
    if not (root / "site/node_modules").is_dir():
        print("verify: site has no node_modules: run `pnpm install --frozen-lockfile` in site/")
        return False
    return subprocess.run([pnpm, "test"], cwd=root / "site").returncode == 0


def perf_tested() -> bool:
    """tests/perf's unit tests, as pr.yml runs them."""
    command = [sys.executable, "-m", "unittest", "discover", "-p", "test_*.py"]
    return subprocess.run(command, cwd=root / "tests/perf").returncode == 0


failed = []
steps = (("format", formatted), ("clippy", linted), ("build", built), ("test", tested), ("site", site_tested), ("perf", perf_tested))
for name, step in steps:
    print(f"verify: {name}", flush=True)
    if not step():
        failed.append(name)
for name, (script, *args) in STEPS:
    print(f"verify: {name}", flush=True)
    if subprocess.run([sys.executable, str(root / script), *args], cwd=root).returncode != 0:
        failed.append(name)
if failed:
    print(f"verify: FAIL: {', '.join(failed)}")
    sys.exit(1)
print("verify: every check passed")
