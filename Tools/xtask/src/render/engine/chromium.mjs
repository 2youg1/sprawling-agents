// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

import { mkdir } from "node:fs/promises";
import { join } from "node:path";

const POLL = 100;
const STARTUP = 25_000;

function clean(message) {
  return String(message).replace(/#open=[A-Za-z0-9_-]+/g, "#open=<redacted>");
}

async function until(read, budget, problem) {
  const deadline = performance.now() + budget;
  while (performance.now() < deadline) {
    const result = await read();
    if (result) return result;
    await Bun.sleep(POLL);
  }
  throw new Error(problem);
}

function connect(endpoint) {
  const address = new URL(endpoint);
  if (address.protocol !== "ws:" || address.hostname !== "127.0.0.1")
    throw new Error("Chromium did not advertise a loopback DevTools endpoint");
  const socket = new WebSocket(address);
  const outstanding = new Map();
  const events = new Map();
  let serial = 0;
  const opened = new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve, { once: true });
    socket.addEventListener("error", () => reject(new Error("cannot connect to Chromium")), {
      once: true,
    });
  });
  socket.addEventListener("message", (event) => {
    const frame = JSON.parse(event.data);
    if (frame.method) {
      const listener = events.get(frame.method);
      events.delete(frame.method);
      listener?.resolve(frame.params);
      return;
    }
    const reply = outstanding.get(frame.id);
    if (!reply) return;
    outstanding.delete(frame.id);
    if (frame.error) reply.reject(new Error(frame.error.message));
    else reply.resolve(frame.result);
  });
  socket.addEventListener("close", () => {
    for (const reply of outstanding.values())
      reply.reject(new Error("Chromium closed its DevTools connection"));
    outstanding.clear();
    for (const listener of events.values())
      listener.reject(new Error("Chromium closed its DevTools connection"));
    events.clear();
  });
  function send(method, params = {}) {
    return new Promise((resolve, reject) => {
      const id = ++serial;
      outstanding.set(id, { resolve, reject });
      socket.send(JSON.stringify({ id, method, params }));
    });
  }
  async function read(expression) {
    const frame = await send("Runtime.evaluate", {
      expression,
      awaitPromise: true,
      returnByValue: true,
    });
    if (frame.exceptionDetails)
      throw new Error(frame.exceptionDetails.exception?.description ?? frame.exceptionDetails.text);
    return frame.result.value;
  }
  function event(method) {
    return new Promise((resolve, reject) => events.set(method, { resolve, reject }));
  }
  return { opened, send, read, event, close: () => socket.close() };
}

async function navigate(page, target) {
  const reached = await page.send("Page.navigate", { url: target.href });
  if (reached.errorText) throw new Error(reached.errorText);
}

async function chromium(input, use) {
  const environment = { ...process.env };
  for (const [kind, key] of [
    ["config", "XDG_CONFIG_HOME"],
    ["data", "XDG_DATA_HOME"],
    ["cache", "XDG_CACHE_HOME"],
    ["runtime", "XDG_RUNTIME_DIR"],
  ]) {
    const dir = join(input.profile, kind);
    await mkdir(dir, { mode: 0o700 });
    environment[key] = dir;
  }
  const profile = join(input.profile, "browser");
  const browser = Bun.spawn(
    [
      input.browser,
      "--headless=new",
      "--no-sandbox",
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-background-networking",
      "--disable-component-update",
      "--disable-dev-shm-usage",
      "--disable-gpu",
      "--disable-crash-reporter",
      "--disable-sync",
      "--hide-scrollbars",
      "--use-mock-keychain",
      "--remote-debugging-address=127.0.0.1",
      "--remote-debugging-port=0",
      "--user-data-dir=" + profile,
      "about:blank",
    ],
    { stdout: input.diagnostics, stderr: input.diagnostics, env: environment },
  );
  let page;
  try {
    const port = await until(
      async () => {
        if (browser.exitCode !== null) throw new Error("Chromium exited before exposing a page");
        const sent = await Bun.file(join(profile, "DevToolsActivePort"))
          .text()
          .catch(() => "");
        return Number(sent.split("\n")[0]);
      },
      STARTUP,
      "Chromium did not expose a DevTools port",
    );
    const site = await until(
      async () => {
        const sites = await (
          await fetch(`http://127.0.0.1:${port}/json/list`, {
            signal: AbortSignal.timeout(STARTUP),
          })
        ).json();
        return sites.find((target) => target.type === "page");
      },
      STARTUP,
      "Chromium did not expose a page",
    );
    page = connect(site.webSocketDebuggerUrl);
    await page.opened;
    await page.send("Page.enable");
    return await use(page);
  } finally {
    page?.close();
    if (browser.exitCode === null) browser.kill();
    await browser.exited;
  }
}

async function receipt(run) {
  const input = await Bun.file(process.argv.at(-1)).json();
  let outcome;
  try {
    outcome = { result: await run(input) };
  } catch (error) {
    outcome = { error: clean(error?.message ?? error) };
  }
  const written = JSON.stringify(outcome);
  if (input.diagnostics === "inherit") {
    await Bun.write(join(input.profile, "browser-receipt.json"), written);
  } else {
    console.log(written);
  }
}
