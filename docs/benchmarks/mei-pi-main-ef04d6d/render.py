# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors


import argparse
import hashlib
import html
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
WORKLOADS = {
    "short": "Short answer",
    "input": "64 KiB input",
    "resume": "1 MiB history resume",
    "tools": "Three tool calls",
    "memory": "Active memory",
}
METRICS = {
    ("launch_to_request", ""): ("Launch to first request", "ms", 1e6),
    ("wall", ""): ("Task wall time", "ms", 1e6),
    ("model_latency", ""): ("Fixture response preparation", "ms", 1e6),
    ("tool_latency", "first"): ("First tool round trip", "ms", 1e6),
    ("tool_latency", "later"): ("Later tool round trips", "ms", 1e6),
    ("batch_tasks_per_second", ""): ("Batch throughput", "tasks/s", 1),
    ("tree_pss", "active"): ("Active tree PSS", "MiB", 1),
}
OUTCOMES = ("normal_completion", "functional", "contract")


def unpack(key):
    values = [part.partition(":")[2] for part in key.split("|")]
    _, _, agent, _, workload, case, state, _, metric, _, _, _ = values
    return agent, (workload, int(case.removeprefix("parallel-")), metric, state)


def number(value, scale=1):
    return f"{value / scale:,.2f}"


def cv(cell):
    value = cell["cv"]
    if value is None:
        return "—"
    return f"{value:.2%}" if value < 0.005 else f"{value:.1%}"


def interval(cell, quantile, scale):
    entry = cell[f"{quantile}_ci"]
    ci = entry["bca"] or entry["percentile"]
    label = "" if entry["bca"] else " (percentile sensitivity)"
    return f'{number(ci["low"], scale)}–{number(ci["high"], scale)}{label}'


def grouped(data, name):
    result = {}
    for key, cell in data[name].items():
        agent, group = unpack(key)
        result.setdefault(group, {})[agent] = cell
    return result


def ecdf(cells, unit, scale):
    maximum = max(cell["max"] for cell in cells.values()) or 1
    paths = []
    for name, cell in cells.items():
        points = ["M38 128"]
        for index, value in enumerate(cell["ecdf"], 1):
            points.append(f'H{38 + 450 * value / maximum:.2f}V{128 - 110 * index / cell["n"]:.2f}')
        paths.append(f'<path class="{name.lower()}" d="{"".join(points)}H488"/>')
    return ('<svg viewBox="0 0 520 158" role="img" aria-label="Empirical cumulative distributions. '
            'Mei solid line, Pi dashed line.">'
            '<path class="axis" d="M38 18V128H488"/>'
            '<text x="34" y="22" text-anchor="end">1</text><text x="34" y="132" text-anchor="end">0</text>'
            '<text x="38" y="148">0</text>'
            f'<text x="488" y="148" text-anchor="end">{number(maximum, scale)} {unit}</text>'
            f'{"".join(paths)}</svg>')


def distribution(cells, metric, state, parallel):
    label, unit, scale = METRICS[metric, state]
    rows = []
    for agent in ("Mei", "Pi"):
        cell = cells[agent]
        values = [agent, cell["n"], number(cell["min"], scale), number(cell["p50"], scale),
                  interval(cell, "p50", scale), number(cell["p95"], scale), interval(cell, "p95", scale),
                  number(cell["max"], scale), cv(cell), f'{cell["split_half_ratio"]:.2f}×']
        rows.append("<tr>" + "".join(f"<td>{value}</td>" for value in values) + "</tr>")
    return (f'<details><summary>{label} ({unit}) · {parallel} parallel</summary>'
            f'{ecdf(cells, unit, scale)}<div class="scroll"><table>'
            '<thead><tr><th>Agent</th><th>n</th><th>Min</th><th>P50</th><th>95% interval</th>'
            '<th>P95</th><th>95% interval</th><th>Max</th><th>CV</th><th>Split-half</th></tr></thead>'
            f'<tbody>{"".join(rows)}</tbody></table></div></details>')


def report(cells, outcomes, manifest):
    sections = []
    for workload, label in WORKLOADS.items():
        cards = []
        for metric, state in METRICS:
            for parallel in (1, 4, 8):
                group = (workload, parallel, metric, state)
                if group in cells:
                    cards.append(distribution(cells[group], metric, state, parallel))
        sections.append(f'<section id="{workload}"><h2>{label}</h2>{"".join(cards)}</section>')
    outcome_rows = []
    for workload, parallel in manifest["run"]["cells"]:
        for outcome in OUTCOMES:
            values = []
            for agent in ("Mei", "Pi"):
                cell = outcomes[workload, parallel, outcome, ""][agent]
                values.append(f'{cell["successes"]}/{cell["eligible"]} '
                              f'({cell["timeout"]} timeout, {cell["infrastructure_excluded"]} infrastructure)')
            outcome_rows.append(f'<tr><td>{WORKLOADS[workload]}</td><td>{parallel}</td>'
                                f'<td>{outcome.replace("_", " ")}</td><td>{values[0]}</td><td>{values[1]}</td></tr>')
    outcome_table = "".join(outcome_rows)
    coverage = "".join(
        f'<tr><td>{row["series"]}</td><td>{row["status"]}</td>'
        f'<td>{html.escape(row["measured_by"] or row["reason"])}</td>'
        f'<td>{html.escape(row["reopen_when"] or "")}</td></tr>'
        for row in manifest["coverage"])
    revision = manifest["builds"]["Mei"]["revision"]
    pi_version = manifest["builds"]["Pi"]["version"]
    return f"""<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Mei from main and Pi {pi_version}</title>
<style>
:root {{color-scheme:light dark; --mei:#087f73; --pi:#9e4a1a;}}
@media (prefers-color-scheme:dark) {{:root {{--mei:#63d6c7; --pi:#ffb481;}}}}
body {{background:Canvas;color:CanvasText;font:16px/1.5 system-ui;margin:2rem auto;padding:0 1rem;max-width:70rem}}
p {{max-width:72ch}} a {{color:LinkText}} h1,h2 {{line-height:1.15}} nav a {{display:inline-block;margin:.25rem .8rem .25rem 0}}
details {{border-top:1px solid GrayText;padding:.55rem 0}} summary {{cursor:pointer}}
svg {{display:block;max-width:45rem;width:100%;margin:.4rem 0}} svg path {{fill:none;stroke-width:1.5}}
svg text {{fill:CanvasText;font-size:11px}} .axis {{stroke:GrayText}} .mei {{stroke:var(--mei)}} .pi {{stroke:var(--pi);stroke-dasharray:5 3}}
.scroll {{overflow-x:auto}} table {{border-collapse:collapse;font-variant-numeric:tabular-nums}}
td,th {{padding:.35rem .6rem;border-bottom:1px solid GrayText;text-align:left;vertical-align:top}}
</style>
<main><h1>Mei from main and Pi {pi_version}</h1>
<p>Headless release benchmark of Mei 0.19.1 at <code>{revision[:10]}</code> and Pi {pi_version}
on Linux x86-64, with a four-vCPU quota and 16 GiB memory limit. Both used the same scripted loopback provider
in 40 interleaved rounds.</p>
<nav aria-label="Evidence"><a href="README.md">Method and reproduction</a><a href="build-comparison.md">Startup diagnosis</a><a href="results.csv">Raw CSV</a><a href="exports.json">Canonical exports</a><a href="manifest.json">Manifest</a></nav>
<nav aria-label="Workloads"><a href="#short">Short answer</a><a href="#input">64 KiB input</a><a href="#resume">1 MiB resume</a><a href="#tools">Three tools</a><a href="#memory">Active memory</a><a href="#outcomes">Outcomes</a><a href="#coverage">Coverage</a></nav>
<p>Each chart shows the fraction of readings at or below each value. Mei uses a solid line and Pi uses a dashed line.
P50 and P95 use nearest ranks. CV is the sample standard deviation divided by the mean. Interval status and block sizes are recorded in the canonical exports.</p>
{"".join(sections)}
<section id="outcomes"><h2>Outcomes</h2><div class="scroll"><table>
<thead><tr><th>Workload</th><th>Parallel</th><th>Check</th><th>Mei passes / eligible</th><th>Pi passes / eligible</th></tr></thead>
<tbody>{outcome_table}</tbody></table></div></section>
<section id="coverage"><h2>Coverage and limits</h2>
<p>The round describes local harness behavior. Both builds and the fixture changed since the historical round.
Difference-in-differences is unavailable.</p><div class="scroll"><table>
<thead><tr><th>Series</th><th>Status</th><th>Reading or reason</th><th>Reopen when</th></tr></thead><tbody>{coverage}</tbody>
</table></div></section></main></html>
"""


def main():
    parser = argparse.ArgumentParser(description="Render the offline report from benchstat's exports.")
    parser.add_argument("--check", action="store_true", help="verify the artifacts without rewriting")
    args = parser.parse_args()
    manifest = json.loads((HERE / "manifest.json").read_text())
    for name, filename in (("run.py", "run.py"), ("pi_npm_package_lock", "package-lock.json")):
        if hashlib.sha256((HERE / filename).read_bytes()).hexdigest() != manifest["input_hashes"][name]:
            raise SystemExit(f"Input hash mismatch for {filename}")
    exports = json.loads((HERE / "exports.json").read_text())
    cells = grouped(exports, "cells")
    outcomes = {group: value for group, value in cells.items() if group[2] in OUTCOMES}
    artifacts = {HERE / "report.html": report(cells, outcomes, manifest)}
    for path, content in artifacts.items():
        if args.check:
            if path.read_text() != content:
                raise SystemExit(f"Generated artifact is out of date: {path}")
        else:
            path.write_text(content, encoding="utf-8")


if __name__ == "__main__":
    main()
