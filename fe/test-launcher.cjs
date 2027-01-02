// SPDX-License-Identifier: MIT
// Run with Node, Playwright and Chromium. All requests are fulfilled from the checkout.
const { chromium } = require("playwright");
const assert = require("node:assert/strict");
const path = require("node:path");
const { execFileSync } = require("node:child_process");

async function test(browser) {
  const page = await browser.newPage({ reducedMotion: "reduce" });
  page.setDefaultTimeout(4000);
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", msg => { if (msg.type() === "error") errors.push(msg.text().slice(0, 100)); });
  const base = "https://appassets.androidplatform.net/home/";
  const tour = execFileSync(process.execPath, [path.join(__dirname, "preview.mjs")], {maxBuffer: 8 * 1024 * 1024});
  await page.route("**/*", route => {
    const url = route.request().url();
    if (url === base + "tour") return route.fulfill({ contentType:"text/html", body:tour });
    if (url.startsWith(base)) return route.fulfill({ path:path.join(__dirname, "android/assets/home", url.slice(base.length)) });
    errors.push("Unexpected request");
    return route.abort();
  });
  const click = selector => page.click(selector);
  const key = name => page.keyboard.press(name);
  const text = selector => page.locator(selector).textContent();
  async function checkWallpapers(offline) {
    await click("nav [data-open=settings]");
    await page.evaluate(() => Promise.all(Array.from(document.images, image => image.decode())));
    assert.equal(await page.getAttribute("html", "data-wall"), "light");
    const sources = new Set();
    for (const name of ["light", "dark", "bridge"]) {
      await click("#wallpaper [value=" + name + "]");
      const source = await page.evaluate(async () => {
        const url = getComputedStyle(document.querySelector(".wall")).backgroundImage;
        const selected = getComputedStyle(document.querySelector("#wallpaper :checked")).backgroundImage;
        if (url !== selected) throw Error("Wallpaper and thumbnail differ");
        const img = new Image();
        img.src = url.slice(5, -2);
        await img.decode();
        if (img.naturalWidth !== 2560) throw Error("Wrong wallpaper size");
        return img.src;
      });
      assert(source.startsWith(offline ? "data:image/webp;" : base + "assets/golden-gate"));
      sources.add(source);
    }
    assert.equal(sources.size, 3);
    await click("#close");
    await click("#oneUI");
    assert(await page.evaluate(() => getComputedStyle(document.querySelector(".wall")).backgroundImage
      !== getComputedStyle(document.querySelector("#wallpaper :checked")).backgroundImage));
    await click("#macOS");
  }

  await page.goto(base + "index.html");
  await click("#openSystem");
  assert(await page.isDisabled("#advance"));
  // Supply an isolated stand-in for the Android message port and record every request.
  await page.evaluate(() => {
    const pair = new MessageChannel();
    window.requests = [];
    window.update = data => pair.port1.postMessage(JSON.stringify(data));
    pair.port1.onmessage = e => window.requests.push(e.data);
    window.postMessage("FE19", location.origin, [pair.port2]);
  });
  await page.waitForFunction(() => window.requests.includes("ready"));
  const state = { eligible:false, busy:false, step:"SETUP", system:"Android", status:"Testing" };
  const publish = change => page.evaluate(s => window.update(s), { ...state, ...change });
  await publish({});
  await page.waitForSelector("text=Device unavailable");
  assert(await page.isDisabled("#advance"));
  await publish({eligible:true, busy:true});
  await page.waitForSelector("progress");
  assert(await page.isDisabled("#advance"));
  await publish({eligible:true, step:"CHECK"});
  await page.waitForSelector("text=Run full preflight");
  await click("#advance");
  await click("#setup [data-open=report]");
  await page.waitForFunction(() => window.requests.includes("report"));
  assert.deepEqual(await page.evaluate(() => window.requests), ["ready", "advance:CHECK", "report"]);
  await page.evaluate(() => window.update({report:"<img src=x>"}));
  await page.waitForSelector("#output:not(:empty)");
  assert.equal(await text("#output"), "<img src=x>");
  assert.equal(await page.locator("#output img").count(), 0);
  await click("#back");
  assert(await page.isVisible("#setup"));
  await key("Escape");
  assert(await page.isHidden("dialog"));
  await page.mouse.move(800, 280);
  await page.mouse.down();
  await page.mouse.move(410, 285);
  await page.mouse.up();
  assert.equal(await text("h1"), "One UI");
  await key("ArrowLeft");
  assert.equal(await text("h1"), "macOS");

  await checkWallpapers(false);
  await page.evaluate(() => localStorage.removeItem("wallpaper"));
  await page.goto(base + "tour");
  await page.evaluate(() => document.fonts.ready);
  for (const [width, height] of [[1180,760], [800,1280], [360,740], [320,568], [720,360]]) {
    await page.setViewportSize({width, height});
    for (const system of ["#oneUI", "#macOS"]) {
      await click(system);
      const fits = await page.evaluate(() => {
        const rect = selector => document.querySelector(selector).getBoundingClientRect();
        return rect("header").bottom <= rect(".hero").top && rect(".hero").bottom < rect("nav").top
          && rect(".hero").right <= innerWidth && rect("nav button:last-child").right <= innerWidth
          && rect("nav").bottom <= innerHeight;
      });
      assert(fits, system + " layout overflow at " + width + " × " + height);
    }
    await click("#openSystem");
    await page.waitForSelector("#advance:enabled");
    assert(await page.evaluate(() => document.querySelector("dialog").scrollWidth <= document.querySelector("dialog").clientWidth));
    await click("#close");
  }
  await click("#openSystem");
  for (const label of ["Graphics", "Prepare", "Checks", "Switch"]) {
    await page.waitForSelector("li[aria-current]:text-is('" + label + "')");
    await click("#advance");
  }
  await page.waitForSelector("text=Tour complete", {state:"visible"});
  await click("#close");
  await checkWallpapers(true);
  await click("nav [data-open=settings]");
  await click("#solid");
  await page.reload();
  await page.waitForSelector("html.solid[data-wall=bridge]");
  assert.deepEqual(errors, []);
  console.log("Launcher checks passed for the Android assets and offline tour at five sizes.");
}

(async () => {
  const browser = await chromium.launch({executablePath:process.env.CHROMIUM || undefined});
  try { await test(browser); } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
