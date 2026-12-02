// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

const VIEW = 60_000;

async function admissionOf(entry) {
  if (entry === null) return null;
  const admission = new URL((await Bun.file(entry).text()).trim());
  if (
    admission.protocol !== "http:" ||
    admission.hostname !== "127.0.0.1" ||
    !admission.hash.startsWith("#open=")
  )
    throw new Error("the render entry must be the one-use URL of a disposable loopback city");
  return admission;
}

async function pair(page, admission, defer) {
  await navigate(page, admission);
  await until(
    () =>
      page.read(`(() => {
        if (location.origin !== ${JSON.stringify(admission.origin)}) return false;
        const steady = location.hash !== '' && location.hash !== '#/welcome' &&
          !location.hash.startsWith('#open=');
        if (steady && (document.querySelector('#workspace-subject-key') ||
            document.querySelector('main textarea'))) return true;
        const defer = [...document.querySelectorAll('main button')].find(button =>
          ${JSON.stringify(defer)}.includes(button.textContent.trim()) && button.getClientRects().length > 0);
        if (defer) defer.click();
        return false;
      })()`),
    STARTUP,
    "the served client never reached the paired entrance",
  );
}

async function readPass(page, pass, input, target, previous) {
  await until(
    () =>
      page
        .read(
          `location.href === ${JSON.stringify(target.href)} &&
        typeof window.__renderDocument === 'number' &&
        window.__renderDocument !== ${JSON.stringify(previous)} &&
        document.readyState !== 'loading' && innerWidth === ${pass.width}`,
        )
        .catch((error) => {
          if (
            /context (was destroyed|with specified id)|Cannot find (default )?context/.test(
              error.message,
            )
          )
            return false;
          throw error;
        }),
    VIEW,
    `the browser did not open ${input.route} at ${pass.width} CSS pixels`,
  );
  const marker = input.route === "gallery" ? 'main section[aria-label^="kbd ·"]' : "main";
  return page.read(`(async () => {
    await new Promise((resolve, reject) => {
      let settle;
      const check = () => {
        const problem = window.__renderProblems[0];
        if (problem) finish(new Error(problem));
        else if (document.querySelector(${JSON.stringify(marker)}) &&
                 !document.querySelector(${JSON.stringify(input.pending)})) {
          settle ??= setTimeout(() => finish(), ${input.settle});
        } else {
          clearTimeout(settle);
          settle = undefined;
        }
      };
      const observer = new MutationObserver(check);
      const deadline = setTimeout(() => finish(new Error(
        'the view did not become ready within ${VIEW / 1000} real seconds'
      )), ${VIEW});
      function finish(error) {
        observer.disconnect();
        clearTimeout(deadline);
        clearTimeout(settle);
        window.removeEventListener('error', check);
        window.removeEventListener('unhandledrejection', check);
        if (error) reject(error);
        else resolve();
      }
      observer.observe(document.documentElement, { attributes: true, childList: true, subtree: true });
      window.addEventListener('error', check);
      window.addEventListener('unhandledrejection', check);
      check();
    });
    const frame = () => new Promise(resolve => requestAnimationFrame(resolve));
    let awaiting = 'the first browser frame';
    async function atRest() {
      await frame();
      awaiting = 'document fonts';
      await document.fonts.ready;
      for (;;) {
        awaiting = 'browser frames after layout';
        await frame();
        await frame();
        const problem = window.__renderProblems[0];
        if (problem) throw new Error(problem);
        const moving = document.getAnimations().filter(animation =>
          animation.playState === 'running' &&
          Number.isFinite(animation.effect?.getComputedTiming().endTime));
        if (moving.length === 0) return;
        awaiting = moving.length + ' finite animations including ' + moving.slice(0, 4)
          .map(animation => (animation.animationName ?? animation.transitionProperty ?? animation.id) || 'unnamed')
          .join(', ');
        await Promise.allSettled(moving.map(animation => animation.finished));
      }
    }
    let deadline;
    try {
      await Promise.race([atRest(), new Promise((_, reject) => {
        deadline = setTimeout(() => reject(new Error(
          'the view did not finish drawing within ${VIEW / 1000} real seconds while waiting for ' + awaiting
        )), ${VIEW});
      })]);
    } finally {
      clearTimeout(deadline);
    }
    return (function () {${pass.probe}})();
  })()`);
}

async function run(input) {
  const admission = await admissionOf(input.entry);
  if (admission) return renderAt(input, admission.origin, admission);
  return serveBundle(input.bundle, null, (origin) => renderAt(input, origin, null));
}

async function renderAt(input, origin, admission) {
  const target = new URL("/", origin);
  target.hash = "/" + input.route;
  return chromium(input, async (page) => {
    await page.send("Page.addScriptToEvaluateOnNewDocument", {
      source: `window.__renderDocument = performance.timeOrigin;
      window.__renderProblems = [];
      window.addEventListener('error', event => __renderProblems.push(event.message || 'uncaught'));
      window.addEventListener('unhandledrejection', event => __renderProblems.push(event.reason?.stack || String(event.reason)));`,
    });
    if (admission) await pair(page, admission, input.defer);
    const results = [];
    for (const pass of input.passes) {
      await page.send("Emulation.setDeviceMetricsOverride", {
        width: pass.width,
        height: input.height,
        mobile: false,
        deviceScaleFactor: 1,
      });
      const features = [
        { name: "forced-colors", value: pass.forced ? "active" : "none" },
        { name: "prefers-color-scheme", value: pass.theme },
      ];
      if (pass.forced) features.push({ name: "prefers-contrast", value: "more" });
      await page.send("Emulation.setEmulatedMedia", { features });
      let previous = null;
      if (results.length > 0) {
        previous = await page.read("window.__renderDocument");
        await page.send("Page.reload");
      } else if (admission) {
        await page.read(`location.hash = ${JSON.stringify(target.hash)}`);
      } else {
        await navigate(page, target);
      }
      try {
        results.push(await readPass(page, pass, input, target, previous));
      } catch (error) {
        throw new Error(
          `the browser could not measure ${input.route} at ${pass.width}px: ${error.message}`,
        );
      }
    }
    return { results };
  });
}

await receipt(run);
