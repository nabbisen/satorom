#!/usr/bin/env python3
"""Run one heavy command without taking the machine away from its user.

    tools/heavy.py -- cargo test -p satorom-domain

The command runs at the lowest CPU and I/O priority and with at most half of
the cores. Before it starts, this script waits until no other heavy work is
running. While it runs, the script watches the temperature of the CPU: when
the CPU gets too hot the command is paused, and it goes on when the CPU has
cooled down. At the end the script reports how long the command took and how
hot the CPU got.

When other work keeps the machine busy for a long time, a small command can
still run beside it: `--beside` uses an eighth of the cores only and does
not wait for the other work to end. The temperature is watched all the same.

Nothing here is needed on a build server. `tools/gate.py` uses this script
only on a developer's machine.
"""

from __future__ import annotations

import argparse
import contextlib
import glob
import os
import shutil
import signal
import subprocess
import sys
import time

PAUSE_AT_CELSIUS = 85.0
RESUME_BELOW_CELSIUS = 70.0
POLL_SECONDS = 5.0
CPU_SENSORS = ("k10temp", "zenpower", "coretemp", "cpu_thermal")


def cpu_temperature() -> float | None:
    """The hottest reading of the CPU sensors in degrees Celsius, if any."""
    hottest = None
    for device in glob.glob("/sys/class/hwmon/hwmon*"):
        try:
            with open(os.path.join(device, "name"), encoding="ascii") as name:
                if name.read().strip() not in CPU_SENSORS:
                    continue
        except OSError:
            continue
        for reading in glob.glob(os.path.join(device, "temp*_input")):
            try:
                with open(reading, encoding="ascii") as value:
                    celsius = int(value.read().strip()) / 1000.0
            except (OSError, ValueError):
                continue
            hottest = celsius if hottest is None else max(hottest, celsius)
    return hottest


def load_average() -> float | None:
    """The load average of the last minute, if the system reports one."""
    try:
        return os.getloadavg()[0]
    except OSError:
        return None


def half_the_cores() -> int:
    return max(1, (os.cpu_count() or 2) // 2)


def say(message: str) -> None:
    # A terminal that has closed takes nothing, and that must not end the
    # guard: what it runs would be left stopped, or unwatched.
    with contextlib.suppress(OSError):
        print(f"heavy: {message}", file=sys.stderr, flush=True)


def wait_until_quiet(busy_load: float | None, give_up_after: float) -> bool:
    """Wait until the machine is cool and no other heavy work is running."""
    started = time.monotonic()
    told = False
    while True:
        load = load_average()
        celsius = cpu_temperature()
        too_busy = busy_load is not None and load is not None and load >= busy_load
        too_hot = celsius is not None and celsius >= PAUSE_AT_CELSIUS
        if not too_busy and not too_hot:
            return True
        if time.monotonic() - started > give_up_after:
            return False
        if not told:
            reasons = []
            if too_busy:
                reasons.append(f"load {load:.1f} (other heavy work is running)")
            if too_hot:
                reasons.append(f"CPU at {celsius:.0f} °C")
            say("waiting: " + ", ".join(reasons))
            told = True
        time.sleep(POLL_SECONDS * 3)


def polite(command: list[str]) -> list[str]:
    """The command at the lowest CPU and I/O priority."""
    prefix: list[str] = []
    if shutil.which("ionice"):
        prefix += ["ionice", "-c", "3"]
    if shutil.which("nice"):
        prefix += ["nice", "-n", "19"]
    return prefix + command


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument(
        "--busy-load",
        type=float,
        default=max(2.0, (os.cpu_count() or 2) / 4),
        help="do not start while the load average is at or above this (default: a quarter of the cores)",
    )
    parser.add_argument(
        "--give-up-after",
        type=float,
        default=3600.0,
        metavar="SECONDS",
        help="stop waiting for a quiet machine after this long (default: 3600)",
    )
    parser.add_argument(
        "--jobs",
        type=int,
        help="the number of build jobs and test threads "
        "(default: half of the cores, or an eighth of them with --beside)",
    )
    parser.add_argument(
        "--beside",
        action="store_true",
        help="do not wait for other work to end; for a small command with few jobs",
    )
    parser.add_argument("command", nargs=argparse.REMAINDER, help="the command, after `--`")
    arguments = parser.parse_args()
    # Beside other work a command gets a quarter of what it may use alone.
    most = max(1, half_the_cores() // 4) if arguments.beside else half_the_cores()
    if arguments.jobs is None:
        arguments.jobs = most
    if arguments.jobs < 1 or arguments.jobs > half_the_cores():
        parser.error(f"--jobs must be between 1 and {half_the_cores()}, half of the cores")
    if arguments.jobs > most:
        parser.error(f"--beside allows at most {most} jobs")
    command = arguments.command[1:] if arguments.command[:1] == ["--"] else arguments.command
    if not command:
        parser.error("no command given")

    busy_load = None if arguments.beside else arguments.busy_load
    if not wait_until_quiet(busy_load, arguments.give_up_after):
        say("the machine did not become quiet; nothing was run")
        return 75

    environment = dict(os.environ)
    jobs = str(arguments.jobs)
    environment["CARGO_BUILD_JOBS"] = jobs
    environment["RUST_TEST_THREADS"] = jobs

    started = time.monotonic()
    peak = cpu_temperature()
    paused_for = 0.0
    # A session of its own, so that the command and everything that it starts
    # can be paused together.
    process = subprocess.Popen(polite(command), env=environment, start_new_session=True)

    def forward(signum: int, _frame: object) -> None:
        try:
            os.killpg(process.pid, signal.SIGCONT)
            os.killpg(process.pid, signum)
        except ProcessLookupError:
            pass

    # The command has a session of its own, so a signal of the terminal, a
    # closing one among them, reaches this script alone.
    for each in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(each, forward)

    paused_since = None
    while True:
        try:
            status = process.wait(timeout=POLL_SECONDS)
            break
        except subprocess.TimeoutExpired:
            pass
        celsius = cpu_temperature()
        if celsius is None:
            continue
        peak = celsius if peak is None else max(peak, celsius)
        try:
            if paused_since is None and celsius >= PAUSE_AT_CELSIUS:
                os.killpg(process.pid, signal.SIGSTOP)
                paused_since = time.monotonic()
                say(f"CPU at {celsius:.0f} °C: paused until it is below {RESUME_BELOW_CELSIUS:.0f} °C")
            elif paused_since is not None and celsius < RESUME_BELOW_CELSIUS:
                os.killpg(process.pid, signal.SIGCONT)
                paused_for += time.monotonic() - paused_since
                paused_since = None
                say(f"CPU at {celsius:.0f} °C: going on")
        except ProcessLookupError:
            pass

    took = time.monotonic() - started
    summary = f"took {took:.0f} s"
    if paused_for:
        summary += f" (of which paused {paused_for:.0f} s)"
    if peak is not None:
        summary += f", peak CPU temperature {peak:.0f} °C"
    say(summary)
    return status if status >= 0 else 128 - status


if __name__ == "__main__":
    sys.exit(main())
