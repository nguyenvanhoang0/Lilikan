// nhóm: app
// Nghiệm thu P-G42: phần khởi động trong `index.html` tự mở lại trang khi tệp giao diện hỏng.
import { spawn } from "node:child_process";
import { mkdtemp, readFile, readdir, rm } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";

const APP = fileURLToPath(new URL("..", import.meta.url));
const PARAMETERS = new URL(
  "../../docs/phat-trien/sqlite/tham_so_mac_dinh.toml",
  import.meta.url,
);
const DELAYS_MS = [500, 1000, 2000, 4000, 8000];
const ROUTE = "/#/p/demo-library";

const panel = (page) =>
  page.getByRole("heading", { name: "Chưa mở được giao diện" });
const notice = (page) => page.getByText("Đang mở lại giao diện…");
const reload = (page) => page.getByRole("button", { name: "Tải lại" });
const quit = (page) => page.getByRole("button", { name: "Thoát Lilikan" });
const ready = (page) => page.locator("#app > *").first();
// Hỏi trúng lúc trang đang tải lại thì chưa có câu trả lời (`""`), để `expect.poll` hỏi tiếp.
const saved = (page) =>
  page
    .evaluate(() => sessionStorage.getItem("lilikan.startup"))
    .catch(() => "");

/** Chặn `vi.json` và vài tệp `.svelte` tới khi `broken.on` tắt; đếm số lượt tải trang. */
async function breakFiles(page, broken) {
  await page.route(/\/(vi\.json|App\.svelte|Button\.svelte)(\?|$)/, (route) =>
    broken.on ? route.abort("connectionfailed") : route.continue(),
  );
  broken.loads = 0;
  page.on("request", (request) => {
    if (request.isNavigationRequest()) broken.loads += 1;
  });
}

/** Đồng hồ giả đứng yên, chỉ đi khi ca gọi `runFor`, để đo đúng từng mili giây. */
async function freezeClock(page) {
  const start = Date.now();
  await page.clock.install({ time: start });
  await page.clock.pauseAt(start + 1000);
}

/** Chạy hết các lượt chờ bằng đồng hồ giả, trả về số lần tải trang. */
async function exhaust(page, broken) {
  for (const [index, delay] of DELAYS_MS.entries()) {
    await expect.poll(() => broken.loads).toBe(index + 1);
    await expect
      .poll(async () => JSON.parse((await saved(page)) || null)?.attempts)
      .toBe(index + 1);
    await page.clock.runFor(delay - 1);
    expect(broken.loads).toBe(index + 1);
    await expect(panel(page)).toBeHidden();
    await page.clock.runFor(1);
  }
  await expect(panel(page)).toBeVisible();
}

/** Giả cửa sổ Tauri vừa đủ để xem màn báo gọi gì. */
async function mockWindow(page, label) {
  await page.addInitScript((name) => {
    window.startupCalls = [];
    window.__TAURI_INTERNALS__ = {
      metadata: { currentWindow: { label: name } },
      invoke: async (command, args) => {
        window.startupCalls.push({ command, args });
        return null;
      },
    };
  }, label);
}

test("ca 1: vài tệp hỏng rồi mạng ổn lại thì app tự lên, đúng địa chỉ cũ", async ({
  page,
}) => {
  const broken = { on: false };
  await breakFiles(page, broken);
  await page.goto(ROUTE);
  await expect(ready(page)).toBeVisible();
  const address = page.url();

  broken.on = true;
  await page.reload();
  setTimeout(() => (broken.on = false), 1000);
  await expect(ready(page)).toBeVisible({ timeout: 20_000 });
  await expect(notice(page)).toBeHidden();
  expect(page.url()).toBe(address);
  // Ca 6: dựng xong thì xóa bộ đếm, và màn báo không còn nằm lẫn trong trang của app.
  expect(await saved(page)).toBeNull();
  await expect(page.locator("#startup")).toHaveCount(0);
});

test("ca 2, 3, 6: tệp hỏng mãi thì thử lại năm lần rồi báo; «Tải lại» bắt đầu lại từ đầu", async ({
  page,
}) => {
  const broken = { on: true };
  await freezeClock(page);
  await breakFiles(page, broken);
  await page.goto(ROUTE);
  await exhaust(page, broken);
  expect(broken.loads).toBe(6);
  await expect(
    page.getByText("Phần đã lưu vẫn an toàn trong kho."),
  ).toBeVisible();
  await expect(quit(page)).toBeVisible();
  await expect(reload(page)).toBeFocused();
  await page.clock.runFor(60_000);
  expect(broken.loads).toBe(6);

  // Vẫn hỏng: bộ đếm về 0 nên lại có đủ năm lượt.
  broken.loads = 0;
  await reload(page).press("Enter");
  await exhaust(page, broken);
  expect(broken.loads).toBe(6);

  broken.on = false;
  await page.clock.resume();
  await reload(page).click();
  await expect(ready(page)).toBeVisible({ timeout: 20_000 });
  await expect(panel(page)).toBeHidden();
  expect(await saved(page)).toBeNull();
  expect(page.url()).toContain(ROUTE);
});

test("ca 4: quá 1 giây từ lần hỏng đầu tiên thì có chữ, mốc giữ qua lần tải lại", async ({
  page,
}) => {
  const broken = { on: true };
  await freezeClock(page);
  await breakFiles(page, broken);
  await page.goto(ROUTE);
  await expect.poll(() => saved(page)).toContain('"attempts":1');
  await page.clock.runFor(499);
  await expect(notice(page)).toBeHidden();
  await page.clock.runFor(1);
  await expect.poll(() => saved(page)).toContain('"attempts":2');
  await expect(notice(page)).toBeHidden();
  // Lượt chờ thứ hai dài 1 giây, nhưng chữ hiện ở giây thứ nhất tính từ lần hỏng đầu.
  await page.clock.runFor(600);
  await expect(notice(page)).toBeVisible();
  expect(broken.loads).toBe(2);
});

test("ca 5: mã chạy lỗi trước khi dựng xong thì báo ngay, không thử lại", async ({
  page,
}) => {
  let loads = 0;
  page.on("request", (request) => {
    if (request.isNavigationRequest()) loads += 1;
  });
  await page.route(/\/App\.svelte(\?|$)/, (route) =>
    route.fulfill({
      contentType: "text/javascript",
      body: 'throw new Error("broken module"); export default null;',
    }),
  );
  await page.goto(ROUTE);
  await expect(panel(page)).toBeVisible();
  await page.waitForTimeout(700);
  expect(loads).toBe(1);
  expect(await saved(page)).toBeNull();
});

test("ca 7: không dùng được sessionStorage thì báo ngay", async ({ page }) => {
  const broken = { on: true };
  await page.addInitScript(() => {
    Object.defineProperty(window, "sessionStorage", {
      get() {
        throw new DOMException("Denied", "SecurityError");
      },
    });
  });
  await breakFiles(page, broken);
  await page.goto(ROUTE);
  await expect(panel(page)).toBeVisible();
  await page.waitForTimeout(700);
  expect(broken.loads).toBe(1);
});

test("ca 8, 14: màn báo gửi yêu cầu đóng cửa sổ và ghi một mẫu không có chữ", async ({
  page,
}) => {
  await mockWindow(page, "main");
  await page.route(/\/App\.svelte(\?|$)/, (route) =>
    route.fulfill({
      contentType: "text/javascript",
      body: 'throw new Error("Chương 12"); export default null;',
    }),
  );
  await page.goto(ROUTE);
  await expect(panel(page)).toBeVisible();
  await expect(page.locator("[data-tauri-drag-region]")).toBeVisible();
  await quit(page).click();
  const calls = await page.evaluate(() => window.startupCalls);
  expect(calls).toEqual([
    {
      command: "cfg_diag_mark",
      args: {
        req: {
          op_id: expect.stringMatching(/^[0-9a-f-]{36}$/),
          observation: { kind: "startup_failed" },
        },
      },
    },
    { command: "plugin:window|close", args: { label: "main" } },
  ]);
});

for (const kind of ["crash", "unresponsive"]) {
  test(`cửa sổ Sự cố ${kind}: «Thoát Lilikan» ở màn báo gửi quit`, async ({
    page,
  }) => {
    await mockWindow(page, `incident-${kind}-1`);
    const actions = [];
    await page.route("**/__lilikan_incident_action__/*", (route) => {
      actions.push(new URL(route.request().url()).pathname.split("/").at(-1));
      return route.fulfill({ status: 204 });
    });
    await page.route(/\/App\.svelte(\?|$)/, (route) =>
      route.fulfill({
        contentType: "text/javascript",
        body: "throw new Error(); export default null;",
      }),
    );
    await page.goto(`/index.html?incident=${kind}&count=2`);
    await expect(panel(page)).toBeVisible();
    await quit(page).click();
    await expect.poll(() => actions).toEqual(["quit"]);
  });
}

test("cửa sổ Sự cố: tệp nạp trễ hỏng cũng được thử lại", async ({ page }) => {
  const broken = { on: true, loads: 0 };
  await page.route(/\/IncidentWindow\.svelte(\?|$)/, (route) =>
    broken.on ? route.abort("connectionfailed") : route.continue(),
  );
  await page.goto("/index.html?incident=crash&count=2");
  await expect.poll(() => saved(page)).toContain('"attempts":');
  broken.on = false;
  await expect(page.getByRole("dialog")).toBeVisible({ timeout: 20_000 });
  expect(await saved(page)).toBeNull();
});

for (const colorScheme of ["light", "dark"]) {
  test(
    `màn báo vừa cửa sổ hẹp, theo màu hệ thống: ${colorScheme}`,
    { tag: colorScheme === "light" ? [] : "@lap" },
    async ({ page }) => {
      await page.emulateMedia({ colorScheme });
      await page.setViewportSize({ width: 520, height: 240 });
      await page.route(/\/App\.svelte(\?|$)/, (route) =>
        route.fulfill({
          contentType: "text/javascript",
          body: "throw new Error(); export default null;",
        }),
      );
      await page.goto(ROUTE);
      await expect(panel(page)).toBeVisible();
      for (const button of [reload(page), quit(page)]) {
        const box = await button.boundingBox();
        expect(box.x).toBeGreaterThanOrEqual(0);
        expect(box.x + box.width).toBeLessThanOrEqual(520);
        expect(box.y + box.height).toBeLessThanOrEqual(240);
      }
      const background = await page
        .locator("#startup")
        .evaluate((node) => getComputedStyle(node).backgroundColor);
      expect(background).toBe(
        colorScheme === "dark" ? "rgb(25, 35, 31)" : "rgb(243, 245, 242)",
      );
    },
  );
}

test("số lượt và nhịp chờ ở index.html khớp danh mục tham số", async () => {
  const html = await readFile(join(APP, "index.html"), "utf8");
  const delays = JSON.parse(/DELAYS_MS = (\[[^\]]+\])/.exec(html)[1]);
  expect(delays).toEqual(DELAYS_MS);
  const parameters = await readFile(PARAMETERS, "utf8");
  const limit = /^tu_nap_lai_khi_khoi_dong = \{ gia_tri = (\d+),/m.exec(
    parameters,
  );
  expect(delays).toHaveLength(Number(limit[1]));
});

test("ca 5b: bản dựng thật thiếu tệp mã chính thì tự thử rồi ra màn báo", async ({
  page,
}) => {
  test.setTimeout(180_000);
  const directory = await mkdtemp(join(tmpdir(), "lilikan-startup-"));
  let server;
  try {
    await new Promise((resolve, reject) => {
      const build = spawn(
        process.execPath,
        [
          join(APP, "node_modules/vite/bin/vite.js"),
          "build",
          "--outDir",
          directory,
          "--logLevel",
          "error",
        ],
        { cwd: APP, stdio: "inherit" },
      );
      build.on("error", reject);
      build.on("exit", (code) =>
        code === 0 ? resolve() : reject(new Error(`vite build: ${code}`)),
      );
    });
    const html = await readFile(join(directory, "index.html"), "utf8");
    const entry = /<script type="module"[^>]* src="([^"]+)"/.exec(html)[1];
    const files = new Set(
      (await readdir(directory, { recursive: true })).map(
        (name) => `/${name.replaceAll("\\", "/")}`,
      ),
    );
    const types = {
      ".html": "text/html",
      ".js": "text/javascript",
      ".css": "text/css",
    };
    const broken = { on: true, loads: 0 };
    server = createServer(async (request, response) => {
      const path = new URL(request.url, "http://localhost").pathname;
      const name = path === "/" ? "/index.html" : path;
      if (!files.has(name) || (broken.on && name === entry)) {
        response.writeHead(404).end();
        return;
      }
      response.writeHead(200, {
        "content-type": types[extname(name)] ?? "application/octet-stream",
      });
      response.end(await readFile(join(directory, name)));
    });
    await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
    const origin = `http://127.0.0.1:${server.address().port}`;
    page.on("request", (request) => {
      if (request.isNavigationRequest()) broken.loads += 1;
    });
    await freezeClock(page);
    await page.goto(`${origin}/`);
    await exhaust(page, broken);
    expect(broken.loads).toBe(6);

    broken.on = false;
    await page.clock.resume();
    await reload(page).click();
    await expect(ready(page)).toBeVisible();
    expect(await saved(page)).toBeNull();
  } finally {
    server?.closeAllConnections();
    server?.close();
    await rm(directory, { recursive: true, force: true });
  }
});
