# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors


import argparse
import csv
import hashlib
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
BUILDS = ("release", "main")
MODES = ("version-literals", "version-slots")
CELLS = [
    ("short", 1, "auto", "Short answer, automatic model"),
    ("short", 8, "auto", "Short answer, automatic model"),
    ("short", 1, "explicit", "Short answer, explicit model"),
    ("short", 8, "explicit", "Short answer, explicit model"),
    ("short", 1, "fixed-system", "Short answer, explicit model and fixed system text"),
    ("resume", 8, "auto", "1 MiB saved history"),
    ("tools", 8, "auto", "Three tools"),
    ("tools-200", 8, "auto", "200 serial tools"),
]


def quantile_ms(values, percentile=95):
    ordered = sorted(values)
    return ordered[(percentile * len(ordered) + 99) // 100 - 1] / 1e6


def build_rows(path):
    tasks = defaultdict(list)
    with path.open(encoding="utf-8", newline="") as source:
        for row in csv.DictReader(source):
            tasks[row["workload"], int(row["parallel"]), row["configuration"], row["build"]].append(row)
    rows = [
        "| Workload | Parallel | Tasks per build | First request P95, 0.18.3 (ms) | First request P95, main (ms) | "
        "Task P95, 0.18.3 (ms) | Task P95, main (ms) |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for workload, parallel, mode, label in CELLS:
        samples = [tasks[workload, parallel, mode, build] for build in BUILDS]
        if not samples[0] or len(samples[0]) != len(samples[1]):
            raise ValueError(f"Incomplete matched benchmark cell: {workload}, {parallel}, {mode}")
        values = [quantile_ms(int(row[field]) for row in subject)
                  for field in ("first_request_ns", "wall_ns") for subject in samples]
        rows.append(f'| {label} | {parallel} | {len(samples[0])} | '
                    + " | ".join(f"{value:,.2f}" for value in values) + " |")
    catalog, after_catalog, tools = [], [], []
    for build in BUILDS:
        short = tasks["short", 1, "auto", build]
        catalog.append(quantile_ms((int(row["first_catalog_ns"]) for row in short), 50))
        after_catalog.append(quantile_ms((int(row["first_request_ns"]) - int(row["first_catalog_ns"])
                                          for row in short), 50))
        spans = [int(span) for row in tasks["tools-200", 8, "auto", build]
                 for span in row["tool_round_trip_ns"].split("|")]
        tools.append((len(spans), quantile_ms(spans)))
    phases = (f"The short-answer median from launch to catalog request was {catalog[0]:.2f} ms on 0.18.3 "
              f"and {catalog[1]:.2f} ms on main. From catalog request to the first Messages request "
              f"it was {after_catalog[0]:.2f} and {after_catalog[1]:.2f} ms.")
    tool_summary = (
        "In the controlled 200-call workload at eight-way concurrency, the single-tool P95 was "
        f"{tools[0][1]:.2f} ms on 0.18.3 ({tools[0][0]:,} round trips) and "
        f"{tools[1][1]:.2f} ms on main ({tools[1][0]:,} round trips)."
    )
    return {"build-rows": "\n".join(rows), "catalog": phases, "tools": tool_summary}


def probe_rows(path):
    readings = defaultdict(list)
    hashes = set()
    with path.open(encoding="utf-8", newline="") as source:
        for row in csv.DictReader(source):
            readings[row["mode"]].append(int(row["launch_to_request_ns"]))
            hashes.add(row["system_sha256"])
    if set(readings) != set(MODES) or len(hashes) != 1:
        raise ValueError("Probe data must contain both modes with the same system prompt")
    rows = ["| Template | Tasks | First request P50 (ms) | First request P95 (ms) |",
            "| --- | ---: | ---: | ---: |"]
    rows.extend(
        f'| {mode} | {len(readings[mode])} | {quantile_ms(readings[mode], 50):.2f} '
        f'| {quantile_ms(readings[mode]):.2f} |'
        for mode in MODES
    )
    return {"probe-rows": "\n".join(rows), "system-hash": f"Both variants emitted SHA-256 `{hashes.pop()}`."}


def main():
    parser = argparse.ArgumentParser(description="Recompute build-comparison.md from the archived CSVs.")
    parser.add_argument("--check", action="store_true", help="verify the report without rewriting")
    args = parser.parse_args()
    builds = HERE / "build-comparison.csv"
    probes = HERE / "version-probe.csv"
    hashes = ["| Artifact | SHA-256 |", "| --- | --- |"]
    hashes.extend(
        f'| {label} | `{hashlib.sha256(path.read_bytes()).hexdigest()}` |'
        for label, path in (("Build comparison CSV", builds), ("Version probe CSV", probes))
    )
    sections = build_rows(builds) | probe_rows(probes) | {"csv-hashes": "\n".join(hashes)}
    report = HERE / "build-comparison.md"
    original = report.read_text(encoding="utf-8")
    updated = original
    for key, body in sections.items():
        start = f'<!-- comparison:{key}:begin -->\n'
        end = f'\n<!-- comparison:{key}:end -->'
        before, _, rest = updated.partition(start)
        _, marker, after = rest.partition(end)
        if not marker:
            raise ValueError(f"Missing report markers for {key}")
        updated = before + start + body + end + after
    if args.check:
        if updated != original:
            raise SystemExit("Generated statistics in build-comparison.md are out of date")
    else:
        report.write_text(updated, encoding="utf-8")


if __name__ == "__main__":
    main()
