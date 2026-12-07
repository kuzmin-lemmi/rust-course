// Рендер инфографики курса: HTML -> PNG.
//
// Использование:
//   node scripts/render_infographics.mjs            # все иллюстрации
//   node scripts/render_infographics.mjs 06         # только начинающиеся с "06"
//
// Требования: Node 22+ (встроенные fetch и WebSocket), Chrome или Edge,
// vendored-шрифты в assets/fonts (см. docs/SOURCES.md).
//
// Ширина холста фиксирована (1800px), высоту скрипт меряет в браузере,
// поэтому PNG никогда не обрезается и не получает пустого поля снизу.

import { spawn } from "node:child_process";
import { readdir, writeFile, mkdtemp, rm } from "node:fs/promises";
import { existsSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const DIR = path.join(ROOT, "assets", "infographics", "stage-1");
const WIDTH = 1800;
const PORT = 9333;

const BROWSERS = [
  "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
  "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
  "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
];

const browserPath = BROWSERS.find((p) => existsSync(p));
if (!browserPath) throw new Error("Не найден Chrome или Edge для рендера.");

const filter = process.argv[2] ?? "";
const files = (await readdir(DIR))
  .filter((f) => f.endsWith(".html"))
  .filter((f) => f.startsWith(filter))
  .sort();

if (files.length === 0) throw new Error(`Нет файлов для рендера в ${DIR}`);

const profile = await mkdtemp(path.join(tmpdir(), "rust-course-render-"));
const chrome = spawn(
  browserPath,
  [
    "--headless=new",
    "--disable-gpu",
    "--hide-scrollbars",
    "--force-device-scale-factor=1",
    `--remote-debugging-port=${PORT}`,
    `--user-data-dir=${profile}`,
    `--window-size=${WIDTH},1200`,
    "about:blank",
  ],
  { stdio: "ignore" },
);

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function waitForDevTools() {
  for (let i = 0; i < 100; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${PORT}/json/version`);
      if (res.ok) return;
    } catch {
      /* браузер ещё поднимается */
    }
    await sleep(200);
  }
  throw new Error("DevTools не ответил.");
}

function connect(wsUrl) {
  const ws = new WebSocket(wsUrl);
  let id = 0;
  const pending = new Map();
  const events = new Map();

  ws.addEventListener("message", (ev) => {
    const msg = JSON.parse(ev.data);
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      msg.error ? reject(new Error(msg.error.message)) : resolve(msg.result);
    } else if (msg.method && events.has(msg.method)) {
      events.get(msg.method)(msg.params);
    }
  });

  const ready = new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve);
    ws.addEventListener("error", reject);
  });

  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const msgId = ++id;
      pending.set(msgId, { resolve, reject });
      ws.send(JSON.stringify({ id: msgId, method, params }));
    });

  const once = (method) =>
    new Promise((resolve) => {
      events.set(method, (params) => {
        events.delete(method);
        resolve(params);
      });
    });

  return { ready, send, once, close: () => ws.close() };
}

async function render(file) {
  const url = pathToFileURL(path.join(DIR, file)).href;
  const target = await (
    await fetch(`http://127.0.0.1:${PORT}/json/new?${encodeURIComponent(url)}`, { method: "PUT" })
  ).json();

  const page = connect(target.webSocketDebuggerUrl);
  await page.ready;
  await page.send("Page.enable");

  const loaded = page.once("Page.loadEventFired");
  await page.send("Page.navigate", { url });
  await loaded;

  const measured = await page.send("Runtime.evaluate", {
    expression: `(async () => {
      await document.fonts.ready;
      const canvas = document.querySelector(".canvas");
      if (!canvas) throw new Error("нет .canvas");
      return Math.ceil(canvas.getBoundingClientRect().height);
    })()`,
    awaitPromise: true,
    returnByValue: true,
  });
  const height = measured.result.value;

  await page.send("Emulation.setDeviceMetricsOverride", {
    width: WIDTH,
    height,
    deviceScaleFactor: 1,
    mobile: false,
  });

  const shot = await page.send("Page.captureScreenshot", {
    format: "png",
    captureBeyondViewport: true,
    clip: { x: 0, y: 0, width: WIDTH, height, scale: 1 },
  });

  const out = path.join(DIR, file.replace(/\.html$/, ".png"));
  await writeFile(out, Buffer.from(shot.data, "base64"));
  page.close();
  return { out, height };
}

try {
  await waitForDevTools();
  for (const file of files) {
    const { out, height } = await render(file);
    console.log(`OK ${path.basename(out)}  ${WIDTH}x${height}`);
  }
} finally {
  chrome.kill();
  await sleep(300);
  await rm(profile, { recursive: true, force: true }).catch(() => {});
}
