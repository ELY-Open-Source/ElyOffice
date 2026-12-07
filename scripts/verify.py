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


def engines() -> str | None:
    """Why the kernel is here, or None."""
    if os.environ.get("ELY_LOK_DIR"):
        return "ELY_LOK_DIR is set"
    built = "instdir/LibreOffice.app/Contents/Frameworks" if sys.platform == "darwin" else "instdir/program"
    if (root / "engines/lo-src" / built).is_dir():
        return f"engines/lo-src/{built} is present"
    return None


def tested() -> bool:
    """Workspace tests, as release-tests.sh with a kernel, else as pr.yml."""
    try:
        version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
        lines = (root / "tests/engine-crates.txt").read_text(encoding="utf-8").splitlines()
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError, KeyError, TypeError) as error:
        print(f"verify: test cannot read Cargo.toml or tests/engine-crates.txt: {type(error).__name__}: {error}")
        return False
    env = {"ELY_REQUIRE_ENGINES": "1", "RUST_TEST_THREADS": os.environ.get("RUST_TEST_THREADS", str(min(19, os.cpu_count() or 1)))}
    reason = engines()
    if reason is None:
        crates = [line.strip() for line in lines if line.strip() and not line.startswith("#")]
        git = shutil.which("git")
        if git is None:
            print("verify: test needs git on PATH for ely-tree")
            return False
        print(f"verify: test without engines (no built kernel in engines/lo-src, ELY_LOK_DIR unset): skips {', '.join(crates)}", flush=True)
        return cargo_ran("test", ["test", "--workspace", "--no-fail-fast", *[arg for name in crates for arg in ("--exclude", name)]], **env, ELY_GIT=git)
    print(f"verify: test with engines ({reason}): every crate, ELY_REQUIRE_ENGINES=1, a missing engine fails", flush=True)
    workers = ["build", "--bins", "-p", f"ely-lok@{version}", "-p", f"ely-pdf-worker@{version}"]
    if not cargo_ran("test", workers):
        return False
    meta = subprocess.run([shutil.which("cargo"), "metadata", "--no-deps", "--format-version", "1"], cwd=root, capture_output=True, text=True, encoding="utf-8")
    if meta.returncode != 0:
        print(f"verify: test cannot read cargo metadata: {meta.stderr.strip()}")
        return False
    # Test programs sit apart from the workers.
    bins = Path(json.loads(meta.stdout)["target_directory"]) / "debug"
    exe = ".exe" if os.name == "nt" else ""
    env |= {"ELY_LOK_WORKER": str(bins / f"ely-lok-worker{exe}"), "ELY_PDF_WORKER": str(bins / f"ely-pdf-worker{exe}")}
    if sys.platform.startswith("linux"):
        env["PKG_CONFIG_PATH"] = str(root / "engines/openssl/lib/pkgconfig")
    return cargo_ran("test", ["test", "--workspace", "--no-fail-fast"], **env)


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
