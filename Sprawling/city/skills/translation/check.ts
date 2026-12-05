// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { join } from "node:path";

const [workspace, ...segments] = Bun.argv.slice(2);

if (
  !workspace ||
  !segments.length ||
  segments.some((segment) => !/^seg-[^/\\:]+$/.test(segment)) ||
  new Set(segments).size !== segments.length
) {
  console.error("Usage: bun check.ts <workspace> <seg-ID>... (distinct IDs such as seg-001)");
  process.exit(2);
}

let present = 0;
for (const segment of segments) {
  const path = join(workspace, "translated", `${segment}-zh.txt`);
  try {
    const text = await Bun.file(path).text();
    if (!text.trim()) {
      console.error(`${path}: empty translation. Write the segment before claiming it.`);
      continue;
    }

    present += 1;
    for (const [index, line] of text.split(/\r\n|\n|\r/).entries()) {
      if (/\bTODO\b|待翻/.test(line)) {
        console.warn(
          `${path}:${index + 1}: possible untranslated placeholder. Check against the source.`,
        );
      }
    }
  } catch (error) {
    console.error(`${path}: expected a readable segment file. ${String(error)}`);
  }
}

console.log(`Readable, nonempty translations: ${present}/${segments.length}`);
process.exitCode = present === segments.length ? 0 : 1;
