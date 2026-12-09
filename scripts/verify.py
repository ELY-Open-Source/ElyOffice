#!/usr/bin/env python3
"""The gate: runs every check, fails if any did."""
import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib
from collections.abc import Iterable, Iterator
from pathlib import Path

root = Path(__file__).resolve().parents[1]
RULES = ("rules", "comments", "waits", "banners", "guides")


def steps(tree: Path) -> list[tuple[str, list[str]]]:
    """The scripted checks; the rules read `tree`."""
    checks = [(name, [f"tests/scripts/{name}.py", str(tree)]) for name in RULES]
    if tree == root:
        checks.append(("agent-text", ["scripts/agent-text.py", "--check"]))
    return checks


def ruled(tree: Path) -> list[str]:
    """The rule steps, only once `tree` passes the checkout guard."""
    spec = importlib.util.spec_from_file_location("rules", root / "tests/scripts/rules.py")
    rules = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(rules)
    why = rules.checkout(tree)
    if why:
        print(f"verify: rules: FAIL: {why}", flush=True)
        return ["rules"]
    return scripted(steps(tree))


def scripted(checks: list[tuple[str, list[str]]], env: dict[str, str] | None = None) -> list[str]:
    """Runs each script; the names of those that failed."""
    failed = []
    # The scripts print UTF-8; Windows pipes default to cp1252.
    env = {**(os.environ if env is None else env), "PYTHONUTF8": "1"}
    for name, (script, *args) in checks:
        print(f"verify: {name}", flush=True)
        if subprocess.run([sys.executable, str(root / script), *args], cwd=root, env=env).returncode != 0:
            failed.append(name)
    return failed


def formatted() -> bool:
    """`cargo fmt --check` over the workspace."""
    missing = [tool for tool in ("cargo", "rustfmt") if shutil.which(tool) is None]
    if missing:
        print(f"verify: format needs {' and '.join(missing)} on PATH")
        return False
    return subprocess.run([shutil.which("cargo"), "fmt", "--check"], cwd=root).returncode == 0


def cargo_env(env: dict[str, str]) -> dict[str, str]:
    """The environment with `env`; the caller's settings win."""
    env = dict(os.environ, **env)
    # Unset jobs: at most 19, not every core.
    env.setdefault("CARGO_BUILD_JOBS", str(min(19, os.cpu_count() or 1)))
    # huacnlee/cargo: worktrees building one crate collide.
    env.setdefault("CARGO_SHARE_WORKSPACE_UNITS", "0")
    # Its size cap removes other worktrees' units.
    env.setdefault("CARGO_BUILD_GC_MAX_SIZE", "none")
    # A shell's askpass would answer Git in ElyTree's tests.
    for name in ("SSH_ASKPASS", "GIT_ASKPASS"):
        env.pop(name, None)
    return env


def cargo_ran(step: str, args: list[str], **env: str) -> bool:
    """Cargo with `args`; a missing cargo fails the step."""
    cargo = shutil.which("cargo")
    if cargo is None:
        print(f"verify: {step} needs cargo on PATH")
        return False
    env = cargo_env(env)
    if args[0] != "test":
        code = subprocess.run([cargo, *args], cwd=root, env=env).returncode
        print(f"verify: cargo {args[0]} exited {exit_code(code)}", flush=True)
        return code == 0
    totals = {"passed": 0, "failed": 0, "ignored": 0}
    unrun = []
    # Stderr too: cargo names a program it could not start.
    with subprocess.Popen([cargo, *args], cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace") as tests:
        for line in unstarted(tests.stdout, unrun):
            print(line, end="", flush=True)
            if line.startswith("test result:"):
                for count, kind in re.findall(r"(\d+) (passed|failed|ignored)", line):
                    totals[kind] += int(count)
    print(f"verify: cargo test: {totals['passed']} passed, {totals['failed']} failed, {totals['ignored']} ignored; exited {exit_code(tests.returncode)}", flush=True)
    for program, cause in unrun:
        print(f"verify: cargo {program}: {cause}", flush=True)
    return tests.returncode == 0


def unstarted(lines: Iterable[str], failures: list) -> Iterator[str]:
    """Passes `lines` on; notes unstarted programs and cargo's cause."""
    wait = None
    for line in lines:
        yield line
        text = line.strip()
        if line.startswith("  could not execute process"):
            failures.append([text, "cargo gave no cause"])
            wait = "caused"
        elif wait and not text:
            continue
        elif wait == "caused" and text == "Caused by:":
            wait = "cause"
        elif wait == "cause" and line.startswith("  "):
            failures[-1][1] = text
            wait = None
        else:
            wait = None


def exit_code(code: int) -> str:
    """The code, in hex too for a Windows status."""
    return f"{code} (0x{code & 0xFFFFFFFF:08X})" if code < 0 or code > 255 else str(code)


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
    env = cargo_env(env)
    command = [cargo, "build", "--bins", "-p", f"{package}@{version}", "--message-format=json-render-diagnostics"]
    run = subprocess.run(command, cwd=root, env=env, stdout=subprocess.PIPE, text=True, encoding="utf-8", errors="replace")
    if run.returncode != 0:
        return None
    messages = [json.loads(line) for line in run.stdout.splitlines() if line.startswith("{")]
    return {m["target"]["name"]: m["executable"] for m in messages if m.get("reason") == "compiler-artifact" and m.get("executable")}


def worker(version: str, package: str, binary: str, env: dict[str, str]) -> str | None:
    """The caller's worker, else the one cargo reports building."""
    variable = "ELY_LOK_WORKER" if package == "ely-lok" else "ELY_PDF_WORKER"
    if os.environ.get(variable):
        return os.environ[variable]
    built = executables(version, package, env)
    if built is None or binary not in built:
        print(f"verify: test: {package} did not build {binary}; see cargo above", flush=True)
        return None
    return built[binary]


def tested() -> bool:
    """Workspace tests; the kernel group only with a kernel."""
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
    # The caller's values win; these fill the gaps.
    env = {"RUST_TEST_THREADS": str(min(19, os.cpu_count() or 1))}
    if sys.platform.startswith("linux"):
        env["PKG_CONFIG_PATH"] = str(root / "engines/openssl/lib/pkgconfig")
    bundled = root / "engines/git" / ("cmd/git.exe" if os.name == "nt" else "bin/git")
    if not os.environ.get("ELY_GIT") and not bundled.is_file():
        git = shutil.which("git")
        if git is None:
            print(f"verify: test needs ELY_GIT, {bundled.relative_to(root)} or git on PATH for ely-tree")
            return False
        env["ELY_GIT"] = git
    env = {key: value for key, value in env.items() if not os.environ.get(key)}
    env["ELY_REQUIRE_ENGINES"] = "1"
    pdf = worker(version, "ely-pdf-worker", "ely-pdf-worker", env)
    if pdf is None:
        return False
    env["ELY_PDF_WORKER"] = pdf
    print(f"verify: test with the PDF worker ({pdf}): runs {', '.join(groups['pdf'])}", flush=True)
    excluded = []
    reason = kernel()
    if reason is None:
        print(f"verify: test without the LOK kernel (no ELY_LOK_DIR, no engines/lo-src kernel library): skips {', '.join(groups['kernel'])}", flush=True)
        excluded = groups["kernel"]
    else:
        lok = worker(version, "ely-lok", "ely-lok-worker", env)
        if lok is None:
            return False
        env["ELY_LOK_WORKER"] = lok
        print(f"verify: test with the LOK kernel ({reason}; worker {lok}): runs {', '.join(groups['kernel'])}", flush=True)
    print("verify: test sets ELY_REQUIRE_ENGINES=1: a missing engine in a run group fails", flush=True)
    return cargo_ran("test", ["test", "--workspace", "--no-fail-fast", *[arg for name in excluded for arg in ("--exclude", name)]], **env)


SAMPLE = "tests/fixtures/pdf/sizes.pdf"
DEADLINE = 120


def ran() -> bool:
    """ElyPDF opens a sample, draws its first page, then quits."""
    try:
        version = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError, KeyError, TypeError) as error:
        print(f"verify: run cannot read Cargo.toml: {type(error).__name__}: {error}")
        return False
    built = executables(version, "ely-pdf", {})
    if built is None or "ely-pdf" not in built:
        print("verify: run: ely-pdf did not build; see cargo above")
        return False
    with tempfile.TemporaryDirectory(prefix="ely-verify-") as temp:
        sample = Path(temp) / Path(SAMPLE).name
        shutil.copyfile(root / SAMPLE, sample)
        # Its own data folder: its own lock, door and log.
        data = Path(temp) / "data"
        env = dict(os.environ, ELY_DATA_ROOT=str(data), ELY_SMOKE="document", ELY_LOCALE="en", ELY_NO_DIALOG="1", ELY_LOG="info")
        began = time.monotonic()
        try:
            run = subprocess.run([built["ely-pdf"], str(sample)], cwd=temp, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=DEADLINE)
        except subprocess.TimeoutExpired:
            print(f"verify: run: ElyPDF did not draw {SAMPLE} and quit within {DEADLINE} s")
            return False
        took = round((time.monotonic() - began) * 1000)
        log = data / "ely-pdf/ely.log"
        logged = log.read_text(encoding="utf-8", errors="replace") if log.is_file() else ""
        checks = {
            "quit with 0": run.returncode == 0,
            f"opened {sample.name}": f"ely-pdf: opened {sample.name} " in logged,
            "drew its first tile": "pdf: first tile drawn" in logged,
            "quit after that frame": "document ElyPDF: the first tile drew" in run.stdout.splitlines(),
        }
        if all(checks.values()):
            print(f"verify: run: ElyPDF opened {SAMPLE}, drew its first page and quit in {took} ms")
            return True
        print(f"verify: run: ElyPDF failed: {', '.join(name for name, held in checks.items() if not held)} (exit {run.returncode})")
        print(run.stdout[-2000:], run.stderr[-2000:], *logged.splitlines()[-20:], sep="\n")
        return False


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


def staged(tree: Path) -> bool:
    """docs/test-map.md is tracked, with no unstaged change."""
    page = "docs/test-map.md"
    if subprocess.run(["git", "ls-files", "--error-unmatch", "--", page], cwd=tree, capture_output=True).returncode != 0:
        print(f"verify: {page} is not tracked; add it")
        return False
    code = subprocess.run(["git", "diff", "--quiet", "--", page], cwd=tree).returncode
    if code != 0:
        print(f"verify: {page} has unstaged changes; stage them" if code == 1 else f"verify: git diff exited {code}")
    return code == 0


def panics_listed() -> list[str]:
    """scripts/panics.py, its clippy under verify's cargo settings."""
    return scripted([("panics", ["scripts/panics.py"])], cargo_env({}))


def perf_tested() -> bool:
    """tests/perf's unit tests, as pr.yml runs them."""
    command = [sys.executable, "-m", "unittest", "discover", "-p", "test_*.py"]
    return subprocess.run(command, cwd=root / "tests/perf").returncode == 0


def main() -> None:
    """Every step, or `--rules [tree]` alone; exits 1 on failure."""
    if sys.argv[1:2] == ["--rules"]:
        tree = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else root
        failed = ruled(tree)
        if failed:
            print(f"verify: FAIL: {', '.join(failed)}")
            sys.exit(1)
        print("verify: every rule holds")
        return
    failed = []
    built_steps = (("format", formatted), ("clippy", linted), ("build", built), ("test", tested), ("run", ran), ("site", site_tested), ("perf", perf_tested))
    for name, step in built_steps:
        print(f"verify: {name}", flush=True)
        if not step():
            failed.append(name)
    failed += ruled(root)
    failed += scripted([
        ("records", ["tests/scripts/records.py"]),
        ("verify-env", ["tests/scripts/verify-env.py"]),
        ("compatibility", ["scripts/compatibility.py", "--check"]),
        ("test-map", ["scripts/test-map.py", "--check"]),
        ("test-map-check", ["tests/scripts/test-map-check.py"]),
    ])
    print("verify: test-map staged", flush=True)
    if not staged(root):
        failed.append("test-map staged")
    failed += panics_listed()
    if failed:
        print(f"verify: FAIL: {', '.join(failed)}")
        sys.exit(1)
    print("verify: every check passed")


if __name__ == "__main__":
    main()
