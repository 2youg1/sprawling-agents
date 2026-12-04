# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

import argparse
import json
from pathlib import Path


def write_history(source, output):
    metadata = source.read_text(encoding="utf-8")
    catalog = json.loads(metadata)
    if not isinstance(catalog, dict) or not isinstance(catalog.get("packages"), list):
        raise TypeError("expected the output of cargo metadata --format-version 1")

    def emit(**record):
        print(
            json.dumps(record, separators=(",", ":"), ensure_ascii=False), file=output
        )

    emit(
        role="user",
        content="Inspect the complete workspace Cargo metadata in order before answering the follow-up.",
    )
    start = 0
    index = 0
    while start < len(metadata):
        width = 12000
        piece = metadata[start : start + width]
        while len(piece.encode()) + 2 > 16384:
            width //= 2
            piece = metadata[start : start + width]
        code = (
            "from pathlib import Path\nmetadata = Path('metadata.json').read_text(encoding='utf-8')\n"
            if index == 0
            else ""
        )
        code += f"print(metadata[{start}:{start + width}])"
        identifier = f"cargo-{index}"
        emit(
            role="assistant",
            content=[
                {
                    "type": "tool_use",
                    "id": identifier,
                    "name": "python",
                    "input": {"code": code},
                }
            ],
            stop_reason="tool_use",
        )
        emit(
            role="user",
            content=[
                {
                    "type": "tool_result",
                    "tool_use_id": identifier,
                    "content": piece + "\n",
                }
            ],
        )
        start += width
        index += 1
    emit(
        role="assistant",
        content=[{"type": "text", "text": "Inspected."}],
        stop_reason="end_turn",
    )


def main():
    parser = argparse.ArgumentParser(
        description="Build a completed Mei resume fixture from a workspace's real Cargo metadata."
    )
    parser.add_argument("metadata", type=Path)
    parser.add_argument("jsonl", type=Path)
    args = parser.parse_args()
    with args.jsonl.open("w", encoding="utf-8", newline="\n") as output:
        write_history(args.metadata, output)


if __name__ == "__main__":
    main()
