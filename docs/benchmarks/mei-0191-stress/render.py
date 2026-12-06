# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors


import argparse
import csv
import gzip
import hashlib
import json
import random
from bisect import bisect_right
from collections import Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
AGENTS = ("Mei", "Pi")


def nearest_rank(n, percentile=95):
    return (n * percentile + 99) // 100 - 1


def p95(points, draws):
    ordered = [sorted(cluster) for cluster in points]
    pooled = sorted(value for cluster in ordered for value in cluster)
    if not pooled:
        return None
    replicates = []
    for weights in draws:
        used = [(ordered[i], weight) for i, weight in weights if ordered[i]]
        count = sum(len(cluster) * weight for cluster, weight in used)
        if count == 0:
            continue
        rank = nearest_rank(count) + 1
        before, after = 0, len(pooled) - 1
        while before < after:
            index = (before + after) // 2
            value = pooled[index]
            cumulative = sum(weight * bisect_right(cluster, value) for cluster, weight in used)
            if cumulative < rank:
                before = index + 1
            else:
                after = index
        replicates.append(pooled[before])
    replicates.sort()
    interval = None
    if replicates:
        interval = [replicates[(len(replicates) * bound + 999) // 1000 - 1] for bound in (25, 975)]
    sampled_ranks = sorted({1, *(max(1, (p * len(pooled) + 199) // 200) for p in range(1, 201))})
    return {
        "n": len(pooled), "min_ns": pooled[0], "max_ns": pooled[-1],
        "p95_ns": pooled[nearest_rank(len(pooled))], "p95_percentile_sensitivity_ns": interval,
        "usable_draws": len(replicates),
        "ecdf_ranks_ns": [(rank, pooled[rank - 1]) for rank in sampled_ranks],
    }


def collect(manifest):
    rounds = manifest["run"]["rounds"]
    task_bounds = {}
    checks = defaultdict(dict)
    for file in ("run.py", "results.csv", "tool-round-trips.csv.gz", "common_run.py"):
        path = HERE / file if file != "common_run.py" else HERE.parent / HERE.name.removesuffix("-stress") / "run.py"
        if hashlib.sha256(path.read_bytes()).hexdigest() != manifest["input_hashes"][file]:
            raise ValueError(f"Input SHA-256 mismatch: {path.name}")
    with (HERE / "results.csv").open(encoding="utf-8", newline="") as raw:
        for row in csv.DictReader(raw):
            attempt = row["task_attempt_id"]
            if (row["metric"] in ("normal_completion", "functional", "contract", "requests")
                    and not row["missing_reason"]):
                checks[attempt][row["metric"]] = int(row["value"])
            if row["metric"] == "wall":
                if attempt in task_bounds:
                    raise ValueError(f"Duplicate wall observation: {attempt}")
                task_bounds[attempt] = row
    baseline = manifest["run"]["cells"]
    groups = {
        (calls, parallel, agent): {
            "attempted": 0, "verified": 0, "timeouts": 0,
            "wall": [[] for _ in range(rounds)], "tool": [[] for _ in range(rounds)],
        }
        for calls, parallel in baseline for agent in AGENTS
    }
    passed = {}
    for attempt, row in task_bounds.items():
        calls, parallel = int(row["workload"][6:]), int(row["case"][9:])
        number = int(row["round"][1:]) - 1
        group = groups[calls, parallel, row["agent"]]
        counts = checks[attempt]
        complete = row["failure_class"] == "none"
        if not 0 <= number < rounds:
            raise ValueError(f"Unexpected round: {row['round']}")
        if complete and (counts != {"normal_completion": 1, "functional": 1, "contract": 1, "requests": calls + 1}
                         or row["censored"] != "0" or row["missing_reason"]):
            raise ValueError(f"Verified task has incomplete outcomes: {attempt}")
        group["attempted"] += 1
        group["timeouts"] += int(row["censored"])
        wall = int(row["value"])
        if complete:
            group["verified"] += 1
            group["wall"][number].append(wall)
            passed[attempt] = (calls, wall, group["tool"][number])
    progress = defaultdict(int)
    with gzip.open(HERE / "tool-round-trips.csv.gz", "rt", encoding="utf-8", newline="") as raw:
        for event in csv.DictReader(raw):
            attempt = event["task_attempt_id"]
            if attempt not in task_bounds:
                raise ValueError(f"Unknown tool trace attempt: {attempt}")
            if attempt not in passed:
                continue
            calls, wall, samples = passed[attempt]
            call, start, end = (int(event[field]) for field in ("call", "response_start_ns", "next_request_ns"))
            progress[attempt] += 1
            if not (call == progress[attempt] <= calls and 0 <= start <= end <= wall):
                raise ValueError(f"Invalid tool span: {attempt}, call {call}")
            samples.append(end - start)
    for attempt, (calls, _, _) in passed.items():
        if progress[attempt] != calls:
            raise ValueError(f"Expected {calls} tool spans for {attempt}; got {progress[attempt]}")
    for (calls, parallel, agent), group in groups.items():
        if group["attempted"] != rounds * parallel:
            raise ValueError(f"{agent} {calls} calls at {parallel} parallel: incomplete schedule")
    return groups


def statistics(manifest, groups):
    plan = manifest["run"]["tool_ci"]
    rng = random.Random(plan["seed"])
    rounds = manifest["run"]["rounds"]
    block = plan["block_length_rounds"]
    draws = []
    for _ in range(plan["draws"]):
        starts = [rng.randrange(rounds) for _ in range(0, rounds, block)]
        draw = [(start + offset) % rounds for start in starts for offset in range(block)][:rounds]
        draws.append(tuple(sorted(Counter(draw).items())))
    return [
        dict(calls=calls, parallel=parallel, agent=agent, attempted=group["attempted"],
             verified=group["verified"], timeouts=group["timeouts"],
             task=p95(group["wall"], draws), tool=p95(group["tool"], draws))
        for (calls, parallel, agent), group in groups.items()
    ]


def metric(cell, key, scale):
    reading = cell[key]
    if reading is None:
        return "—"
    return f'{reading["p95_ns"] / scale:,.2f}'


def view_distribution(pair, key, scale, unit):
    readings = [cell[key] for cell in pair if cell[key] is not None]
    if not readings:
        return "<p>No verified observations.</p>"
    maximum = max(d["max_ns"] for d in readings) or 1
    coordinates = []
    for cell in pair:
        data = cell[key]
        if data is None:
            continue
        points = ["M38 128"]
        for rank, value in data["ecdf_ranks_ns"]:
            points.append(f'H{38 + 450 * value / maximum:.2f}V{128 - 110 * rank / data["n"]:.2f}')
        coordinates.append(f'<path class="{cell["agent"].lower()}" d="{"".join(points)}H488"/>')
    return ('<svg viewBox="0 0 515 157" role="img" aria-label="Empirical cumulative distribution. '
            'Mei solid and Pi dashed.">'
            '<path class="axis" d="M38 18V128H488"/>'
            '<text x="34" y="22" text-anchor="end">1</text><text x="34" y="132" text-anchor="end">0</text>'
            '<text x="38" y="148">0</text>'
            f'<text x="488" y="148" text-anchor="end">{maximum / scale:,.2f} {unit}</text>'
            f'{"".join(coordinates)}</svg>')


def report(cells, manifest):
    header = ("<thead><tr><th>Agent</th><th>Verified / attempted</th><th>Timeouts</th><th>Task P95 (s)</th>"
              "<th>Task 95% interval</th><th>Tool samples</th><th>Tool P95 (ms)</th>"
              "<th>Tool 95% interval</th></tr></thead>")
    sections = []
    for mei, pi in zip(cells[::2], cells[1::2], strict=True):
        def ci(cell, key, scale):
            reading = cell[key]
            endpoints = reading["p95_percentile_sensitivity_ns"] if reading else None
            return "—" if endpoints is None else "–".join(f"{value / scale:,.2f}" for value in endpoints)

        pair = (mei, pi)
        rows = []
        for cell in pair:
            values = [cell["agent"], f'{cell["verified"]}/{cell["attempted"]}', cell["timeouts"],
                      metric(cell, "task", 1e9), ci(cell, "task", 1e9),
                      f'{cell["tool"]["n"]:,}' if cell["tool"] else "0",
                      metric(cell, "tool", 1e6), ci(cell, "tool", 1e6)]
            rows.append("<tr>" + "".join(f"<td>{value}</td>" for value in values) + "</tr>")
        sections.append(f'<section><h2>{mei["calls"]} calls × {mei["parallel"]} parallel</h2>'
                        f'<div class="scroll"><table>{header}<tbody>{"".join(rows)}</tbody></table></div>'
                        f'<details><summary>Task wall time and tool round-trip distributions</summary>'
                        f'<div class="plots"><div><h3>Task wall time</h3>{view_distribution(pair, "task", 1e9, "s")}</div>'
                        f'<div><h3>Tool round trip</h3>{view_distribution(pair, "tool", 1e6, "ms")}</div></div></details></section>')
    revision = manifest["builds"]["Mei"]["revision"]
    pi_version = manifest["builds"]["Pi"]["version"]
    rounds = manifest["run"]["rounds"]
    return f"""<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Mei and Pi serial-tool P95</title>
<style>
:root {{color-scheme:light dark}}
body {{background:Canvas;color:CanvasText;font:16px/1.5 system-ui;margin:2rem auto;padding:0 1rem;max-width:70rem}}
p {{max-width:75ch}} a {{color:LinkText}} h1,h2,h3 {{line-height:1.15}} nav a {{display:inline-block;margin:.25rem .8rem .25rem 0}}
section {{margin:1.5rem 0 2rem}} details {{margin-top:.6rem}} summary {{cursor:pointer}}
.plots {{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,22rem),1fr));gap:1rem}}
svg {{width:100%}} svg path {{fill:none;stroke-width:1.5}} svg text {{fill:CanvasText;font-size:12px}}
.axis {{stroke:GrayText}} .mei {{stroke:CanvasText}} .pi {{stroke:LinkText;stroke-dasharray:5 3}}
.scroll {{overflow-x:auto}} table {{border-collapse:collapse;font-variant-numeric:tabular-nums}}
td,th {{padding:.32rem .45rem;border-bottom:1px solid GrayText;text-align:left;vertical-align:top}}
</style>
<main><h1>Mei and Pi serial-tool P95</h1>
<p>Mei 0.19.1 at <code>{revision[:10]}</code> and Pi {pi_version} each ran {rounds} interleaved rounds. Each task
started a fresh process and made 50, 100 or 200 successive tool calls against a scripted loopback provider.</p>
<nav aria-label="Measurement files"><a href="README.md">Method and reproduction</a><a href="results.csv">Task CSV</a>
<a href="tool-round-trips.csv.gz">Tool trace (gzip CSV)</a><a href="p95.json">P95 exports</a>
<a href="../mei-0191/report.html">Three-call benchmark</a></nav>
<p>Task P95 covers complete verified jobs. Tool P95 pools individual round trips from those jobs.
Intervals are 95% circular-block bootstrap sensitivities over whole rounds. Charts show sampled empirical ranks,
with a solid Mei line and a dashed Pi line. The results describe the measured host and configurations.</p>
<p>Per-request model, tool and queue decomposition is deferred. Tool round trips span a fixture response
write to the next complete request body.</p>
{"".join(sections)}</main></html>
"""


def main():
    parser = argparse.ArgumentParser(description='Verify the serial-tool trace and render the P95 exports and report.')
    parser.add_argument("--check", action="store_true", help="check every generated result without writing")
    args = parser.parse_args()
    manifest = json.loads((HERE / "manifest.json").read_text())
    cells = statistics(manifest, collect(manifest))
    artifacts = {HERE / "p95.json": json.dumps(cells, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
                 HERE / "report.html": report(cells, manifest)}
    for path, content in artifacts.items():
        if args.check:
            if path.read_text() != content:
                raise ValueError(f"Generated artifact is out of date: {path}")
        else:
            path.write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
