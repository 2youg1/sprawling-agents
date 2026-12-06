# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
# Copyright (c) 2026 2youg1 and the sprawling contributors

from datetime import date
import json
import sys
import urllib.request

MAX_DOCUMENT = 4 * 1024 * 1024
BUN_RELEASES = "https://api.github.com/repos/oven-sh/bun/releases"
RUST_CHANNELS = "https://static.rust-lang.org/dist/channel-rust-"


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "Mei toolchain doctor"})
    with urllib.request.urlopen(request, timeout=3) as response:
        content = response.read(MAX_DOCUMENT + 1)
    if len(content) > MAX_DOCUMENT:
        raise ValueError("release document exceeds the metadata budget")
    return content


def bun_release(suffix):
    document = json.loads(fetch(BUN_RELEASES + suffix))
    if document["prerelease"] or document["draft"]:
        raise ValueError("the Bun release is not stable")
    tag = document["tag_name"]
    if not tag.startswith("bun-v"):
        raise ValueError("the Bun release has no version tag")
    return tag.removeprefix("bun-v"), date.fromisoformat(document["published_at"][:10])


def rust_release(channel):
    import tomllib

    document = tomllib.loads(fetch(RUST_CHANNELS + channel + ".toml").decode())
    version = document["pkg"]["rust"]["version"].split()[0]
    return version, date.fromisoformat(document["date"])


def latest_and_lag(tool, installed):
    if tool == "bun":
        previous = bun_release("/tags/bun-v" + installed)
        latest = bun_release("/latest")
    else:
        previous = rust_release(installed)
        latest = rust_release("stable")
    if previous[0] != installed:
        raise ValueError("the release record is for a different version")
    return {"version": latest[0], "lag_days": (latest[1] - previous[1]).days}


if __name__ == "__main__":
    print(json.dumps(latest_and_lag(sys.argv[1], sys.argv[2])))
