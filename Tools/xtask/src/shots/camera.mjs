// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

async function shoot(input, origin) {
  const target = new URL(origin);
  target.hash = "/" + input.route;
  if (input.source.kind === "bundle") target.searchParams.set("fold", input.fold);
  return chromium(input, async (page) => {
    await page.send("Emulation.setDeviceMetricsOverride", {
      width: input.width,
      height: input.height,
      mobile: false,
      deviceScaleFactor: 1,
    });
    await page.send("Emulation.setEmulatedMedia", {
      features: [{ name: "prefers-color-scheme", value: input.theme }],
    });
    await page.send("Emulation.setVirtualTimePolicy", { policy: "pause" });
    await navigate(page, target);
    await Promise.all([
      page.event("Emulation.virtualTimeBudgetExpired"),
      page.send("Emulation.setVirtualTimePolicy", {
        policy: "pauseIfNetworkFetchesPending",
        budget: input.budget,
      }),
    ]);
    const reached = await page.read("location.origin");
    if (reached !== target.origin) throw new Error("Chromium left the requested origin");
    if (input.picture === null) {
      return page.read(`document.getElementById(${JSON.stringify(input.sink)})?.textContent ?? ""`);
    }
    const image = await page.send("Page.captureScreenshot", {
      format: "png",
      captureBeyondViewport: false,
    });
    await Bun.write(input.picture, Buffer.from(image.data, "base64"));
    return "";
  });
}

async function run(input) {
  const source = input.source;
  if (source.kind === "origin") return shoot(input, source.origin.replace(/\/+$/, "") + "/");
  return serveBundle(source.directory, source.document, (origin) => shoot(input, origin));
}

await receipt(run);
