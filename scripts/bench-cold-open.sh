#!/bin/sh
set -eu

usage() {
    echo "Usage: sh scripts/bench-cold-open.sh"
    echo "Measure a release build on Wayland over 20 runs per result."
    echo "Set GSK_RENDERER=cairo to measure cairo as well as the default renderer."
}

case "${1-}" in
    -h|--help) usage; exit 0 ;;
esac
if [ "$#" -ne 0 ]; then
    usage >&2
    exit 2
fi

cd "$(dirname "$0")/.."
for command in hyperfine python3 dbus-run-session; do
    if ! command -v "$command" >/dev/null 2>&1; then
        echo "bench-cold-open: install $command and try again" >&2
        exit 1
    fi
done
if [ ! -x target/release/noir-launcher ]; then
    echo "bench-cold-open: run cargo build --release first" >&2
    exit 1
fi
if [ -z "${WAYLAND_DISPLAY:-}" ]; then
    echo "bench-cold-open: a Wayland session is required" >&2
    exit 1
fi

# Isolate application registration so an existing daemon is never toggled.
export GTK_A11Y=none
exec dbus-run-session --config-file=scripts/test-session.conf -- python3 - <<'PY'
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

BINARY = "./target/release/noir-launcher"
RUNS = 20
WARMUP = 3
TIMEOUT = 5


def report(label, metric, milliseconds):
    print(f"bench-cold-open: median {label} {metric}: {milliseconds:.1f} ms", flush=True)


def wait_for_line(daemon, output, prefix):
    deadline = time.monotonic() + TIMEOUT
    while time.monotonic() < deadline:
        line = output.readline()
        if line.startswith(prefix):
            return line
        if daemon.poll() is not None:
            raise RuntimeError(f"daemon exited with status {daemon.returncode}")
        if not line:
            time.sleep(0.002)
    raise RuntimeError(f"timed out waiting for {prefix.strip()}; check Wayland presentation support")


def measure_resident(env, path, label, shortcut):
    daemon_env = dict(env, NOIR_LAUNCHER_LOG="1", NOIR_LAUNCHER_FRAME_TIMING="1")
    with path.open("w") as log, path.open() as output:
        daemon = subprocess.Popen([BINARY], env=daemon_env, stderr=log)
        try:
            wait_for_line(daemon, output, "first-presented ")
            duration = []
            visible = []
            for index in range(WARMUP + RUNS):
                subprocess.run([BINARY], env=env, check=True, timeout=TIMEOUT)
                wait_for_line(daemon, output, "reindexed ")

                started = time.monotonic_ns()
                subprocess.run(shortcut, env=env, check=True, timeout=TIMEOUT)
                returned = time.monotonic_ns()
                line = wait_for_line(daemon, output, "first-presented ")
                presented = int(line.split()[1]) * 1000
                if presented < started:
                    raise RuntimeError("presentation timestamp precedes activation")
                if index >= WARMUP:
                    duration.append((returned - started) / 1_000_000)
                    visible.append((presented - started) / 1_000_000)

            report(label, "resident command", statistics.median(duration))
            report(label, "resident first frame", statistics.median(visible))
        finally:
            daemon.terminate()
            try:
                daemon.wait(timeout=TIMEOUT)
            except subprocess.TimeoutExpired:
                daemon.kill()
                daemon.wait()


def measure(env, folder, label):
    print(f"bench-cold-open: measuring {label} ({RUNS} runs, {WARMUP} warmups)", file=sys.stderr)
    result = folder / "cold.json"
    subprocess.run(
        ["hyperfine", "--runs", str(RUNS), "--warmup", str(WARMUP),
         "--style", "none", "--export-json", str(result),
         f"NOIR_LAUNCHER_BENCH=1 {BINARY}"],
        env=env, check=True, stdout=subprocess.DEVNULL, timeout=60,
    )
    report(label, "cold process", json.loads(result.read_text())["results"][0]["median"] * 1000)
    measure_resident(env, folder / "daemon.log", f"{label} binary", [BINARY])
    measure_resident(env, folder / "daemon.log", f"{label} D-Bus shortcut", ["sh", "scripts/toggle.sh"])


def main():
    env = dict(os.environ, GDK_BACKEND="wayland")
    for name in ("NOIR_LAUNCHER_BENCH", "NOIR_LAUNCHER_LOG", "NOIR_LAUNCHER_FRAME_TIMING"):
        env.pop(name, None)
    compare_cairo = env.pop("GSK_RENDERER", None) == "cairo"

    with tempfile.TemporaryDirectory(prefix="noir-launcher-bench-") as temp:
        folder = Path(temp)
        measure(env, folder, "default")
        if compare_cairo:
            measure(dict(env, GSK_RENDERER="cairo"), folder, "cairo")


try:
    main()
except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
    sys.exit(f"bench-cold-open: {error}")
except KeyboardInterrupt:
    sys.exit(130)
PY
