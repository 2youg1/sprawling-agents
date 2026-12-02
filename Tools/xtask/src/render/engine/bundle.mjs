// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { readdir } from "node:fs/promises";
import { join as assetPath } from "node:path";

async function bundleFiles(directory, prefix, files) {
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const path = assetPath(directory, entry.name);
    const address = `${prefix}/${encodeURIComponent(entry.name)}`;
    if (entry.isDirectory()) await bundleFiles(path, address, files);
    else if (entry.isFile()) files.set(address, Bun.file(path));
  }
}

async function serveBundle(directory, document, use) {
  const files = new Map();
  await bundleFiles(directory, "", files);
  const index = files.get("/index.html");
  if (!index) throw new Error("the built client has no regular index.html; run `just build-web`");
  const root =
    document === null ? index : new Blob([document], { type: "text/html; charset=utf-8" });
  files.set("/", root);
  files.set("/index.html", root);
  const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch(request) {
      if (request.method !== "GET" && request.method !== "HEAD") {
        return new Response(null, { status: 405, headers: { Allow: "GET, HEAD" } });
      }
      const file = files.get(new URL(request.url).pathname);
      if (!file) return new Response(null, { status: 404 });
      return new Response(request.method === "HEAD" ? null : file, {
        headers: {
          "Content-Type": file.type,
          "Content-Length": file.size,
          "Cache-Control": "no-store",
        },
      });
    },
  });
  try {
    return await use(server.url);
  } finally {
    await server.stop(true);
  }
}
