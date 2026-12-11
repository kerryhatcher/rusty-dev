#!/usr/bin/env python3
"""Compare Bessemer stdout-only and stdout plus a JSON file on a fixed corpus."""
import csv
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import time

if len(sys.argv) != 2:
    sys.exit("Usage: python3 examples/bessemer-benchmark/run.py PATH_TO_BESSEMER")

binary = Path(sys.argv[1]).resolve(strict=True)
fixtures = Path(__file__).resolve().parents[2] / "tools/bessemer/tests/fixtures"
corpus = ("good-l3", "bad-l0", "nested-repo")

writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(("run", "fixture", "mode", "elapsed_ms", "peak_rss_kib"))
with tempfile.TemporaryDirectory() as directory:
    report = Path(directory) / "report.json"
    timing = Path(directory) / "timing"
    for run in range(21):
        for fixture in corpus:
            outcomes = {}
            modes = ("stdout", "stdout-and-file")
            for mode in modes if run % 2 == 0 else reversed(modes):
                command = [
                    "/usr/bin/time", "-q", "-f", "%M", "-o", str(timing),
                    str(binary), str(fixtures / fixture), "--target-level", "2",
                    "--format", "json",
                ]
                if mode == "stdout-and-file":
                    command.extend(["-o", str(report)])
                start = time.perf_counter_ns()
                result = subprocess.run(command, capture_output=True, check=False)
                elapsed = (time.perf_counter_ns() - start) / 1_000_000
                if result.returncode not in (0, 1):
                    sys.exit(result.stderr.decode(errors="replace"))
                parsed = json.loads(result.stdout)
                outcomes[mode] = (result.returncode, parsed)
                if mode == "stdout-and-file" and json.loads(report.read_text()) != parsed:
                    sys.exit(f"Written report differs from stdout for {fixture}")
                if run:
                    writer.writerow((run, fixture, mode, f"{elapsed:.3f}", timing.read_text().strip()))
            if outcomes["stdout"] != outcomes["stdout-and-file"]:
                sys.exit(f"Findings or exit status changed for {fixture}")
