import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const restored = "Lilikan vừa mở lại giao diện";
const forced = "Lần trước Lilikan đóng khi giao diện không phản hồi.";
const banner = (page, text) =>
  page.locator(".incident-banner", { hasText: text });

async function mockIncident(page) {
  await page.addInitScript(() => {
    window.isTauri = true;
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
    window.lilikanSample = { faults: [], held: [], calls: [] };
    if (sessionStorage.getItem("hold-resume")) {
      window.lilikanSample.faults.push({
        command: "edResumeGet",
        callNumber: 1,
        hold: true,
      });
    }
    let sample;
    window.__TAURI_INTERNALS__ = {
      metadata: { currentWindow: { label: "main" } },
      transformCallback: () => 0,
      invoke: async (name, args) => {
        if (
          name === "plugin:event|emit" &&
          args.event === "lilikan://incident-open-logs"
        ) {
          window.incidentLogsOpened = true;
        }
        if (name.startsWith("plugin:")) return null;
        if (name === "cfg_incident_get") {
          return JSON.parse(
            sessionStorage.getItem("incident") ??
              '{"reloaded":0,"previous_outcome":"clean"}',
          );
        }
        sample ??= import("/src/lib/bridge/sample-commands.ts").then(
          ({ sampleCommands }) =>
            sampleCommands(sessionStorage, {
              empty: true,
              failLibraryWith: null,
            }),
        );
        const command = name.replace(/_([a-z])/g, (_, letter) =>
          letter.toUpperCase(),
        );
        return (await sample)[command](args.req);
      },
    };
  });
}

async function createChapter(page) {
  await page.getByRole("button", { name: "Truyện mới" }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Bản thảo đã lưu");
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
}

async function setIncident(page, reloaded, previous_outcome, hold = false) {
  await page.evaluate(
    ({ data, hold }) => {
      sessionStorage.setItem("incident", JSON.stringify(data));
      if (hold) sessionStorage.setItem("hold-resume", "1");
    },
    { data: { reloaded, previous_outcome }, hold },
  );
  await page.reload();
}

async function captureIncidentActions(page) {
  const actions = [];
  await page.route("**/__lilikan_incident_action__/*", (route) => {
    actions.push(new URL(route.request().url()).pathname.split("/").at(-1));
    return route.fulfill({ status: 204 });
  });
  return actions;
}

async function above(bannerLocator, next) {
  const box = await bannerLocator.boundingBox();
  const nextBox = await next.boundingBox();
  expect(box).not.toBeNull();
  expect(nextBox).not.toBeNull();
  expect(box.y + box.height).toBeLessThanOrEqual(nextBox.y);
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(520);
}

async function markContrast(mark) {
  return mark.evaluate((element) => {
    const spines = element.querySelector("svg path.spines");
    if (!spines) throw new Error("Missing logo spines path");
    const styles = getComputedStyle(element);
    const spineStyles = getComputedStyle(spines);
    const canvas = document.createElement("canvas");
    const pixels = canvas.getContext("2d");
    function luminance(color) {
      pixels.fillStyle = color;
      pixels.fillRect(0, 0, 1, 1);
      const channels = Array.from(pixels.getImageData(0, 0, 1, 1).data).slice(
        0,
        3,
      );
      const [red, green, blue] = channels.map((value) => {
        const channel = value / 255;
        return channel <= 0.04045
          ? channel / 12.92
          : ((channel + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
    }
    const background = luminance(styles.backgroundColor);
    const foreground = luminance(spineStyles.fill);
    return (
      (Math.max(background, foreground) + 0.05) /
      (Math.min(background, foreground) + 0.05)
    );
  });
}

for (const colorScheme of ["light", "dark"]) {
  test.describe(colorScheme, () => {
    test.use({ colorScheme, viewport: { width: 520, height: 570 } });

    // Nghiệm thu P-B21 hình 2a: giữ đúng lệnh Viết tiếp trong lúc trang vừa tải lại.
    test("shows the reopening screen while reading the resume point", async ({
      page,
    }) => {
      await mockIncident(page);
      await page.goto("/");
      await createChapter(page);
      await page.evaluate(() => history.replaceState(null, "", "/"));
      await setIncident(page, 1, "clean", true);
      const ipc = sampleIpc(page.evaluate.bind(page));
      await expect
        .poll(() => ipc.held())
        .toEqual([{ command: "edResumeGet", callNumber: 1 }]);
      await expect(
        page.getByText("Đang mở lại chỗ bạn đang viết…"),
      ).toBeVisible();
      await expect(banner(page, restored)).toHaveCount(0);
      expect(
        await markContrast(page.locator(".opening .mark")),
      ).toBeGreaterThanOrEqual(4.5);
      await ipc.release("edResumeGet", 1);
      await expect(editor(page)).toContainText("Bản thảo đã lưu");
    });

    // Nghiệm thu P-B21 hình 2b: dải trên vùng viết không chặn chữ và trả focus.
    test("keeps a nonblocking recovery notice until dismissed", async ({
      page,
    }) => {
      await mockIncident(page);
      await page.goto("/");
      await createChapter(page);
      await page.evaluate(() => history.replaceState(null, "", "/"));
      await setIncident(page, 1, "clean");
      await expect(editor(page)).toContainText("Bản thảo đã lưu");
      const notice = banner(page, restored);
      await expect(notice).toBeVisible();
      await above(notice, editor(page));
      await expect(notice).toContainText("theo lần lưu gần nhất");
      await notice.getByRole("button", { name: "Xem chi tiết" }).click();
      await expect
        .poll(() => page.evaluate(() => window.incidentLogsOpened))
        .toBe(true);
      await page.clock.install();
      await page.clock.fastForward(60_000);
      await expect(notice).toBeVisible();
      await editor(page).press("End");
      await page.keyboard.type(" tiếp");
      await expect(editor(page)).toContainText("tiếp");
      await notice.getByRole("button", { name: "Đã hiểu" }).click();
      await expect(notice).toHaveCount(0);
      await expect(editor(page)).toBeFocused();
    });

    test("puts the forced-close notice at the top of the library only once", async ({
      page,
    }) => {
      await mockIncident(page);
      await page.goto("/");
      const heading = page.getByRole("heading", {
        name: "Thư viện",
        exact: true,
      });
      await expect(heading).toBeVisible();
      await expect(page.locator(".incident-banner")).toHaveCount(0);
      await setIncident(page, 0, "forced_close");
      const notice = banner(page, forced);
      await expect(notice).toBeVisible();
      await above(notice, heading);
      await notice.getByRole("button", { name: "Đã hiểu" }).click();
      await expect(notice).toHaveCount(0);
      await page.reload();
      await expect(heading).toBeVisible();
      await expect(notice).toHaveCount(0);
    });

    test("keeps 2d at the startup chapter until navigation succeeds", async ({
      page,
    }) => {
      await mockIncident(page);
      await page.goto("/");
      await createChapter(page);
      await page.evaluate(() => history.replaceState(null, "", "/"));
      await setIncident(page, 0, "forced_close");
      const notice = banner(page, forced);
      await expect(editor(page)).toContainText("Bản thảo đã lưu");
      await expect(notice).toBeVisible();
      await above(notice, editor(page));

      await editor(page).press("End");
      await page.keyboard.type(" thêm chữ");
      await page.evaluate(() => {
        window.lilikanSample.faults.push({
          command: "edDocSave",
          match: { save_kind: "session_end" },
          hold: true,
          code: "db.busy",
        });
      });
      const leave = page.getByRole("link", { name: "← Thư viện" });
      await leave.click();
      const ipc = sampleIpc(page.evaluate.bind(page));
      await expect
        .poll(() => ipc.held())
        .toEqual([{ command: "edDocSave", callNumber: 1 }]);
      await expect(notice).toBeVisible();
      await ipc.release("edDocSave", 1);
      await expect(page.getByText("Kho đang bận")).toBeVisible();
      await expect(editor(page)).toHaveAttribute("contenteditable", "true");
      await expect(notice).toBeVisible();

      await leave.click();
      const library = page.getByRole("heading", {
        name: "Thư viện",
        exact: true,
      });
      await expect(library).toBeVisible();
      const noticeAtLibrary = await notice.count();
      await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
      await expect(
        page.getByRole("link", { name: "Chương chưa đặt tên" }),
      ).toBeVisible();
      await page
        .getByRole("navigation", { name: "Điều hướng chính" })
        .getByRole("link", { name: "Thư viện" })
        .click();
      await expect(library).toBeVisible();
      await expect(notice).toHaveCount(0);
      expect(noticeAtLibrary).toBe(0);
    });

    test("uses recovery copy without save information when the resume point is absent", async ({
      page,
    }) => {
      await mockIncident(page);
      await page.goto("/");
      await expect(
        page.getByRole("heading", { name: "Thư viện", exact: true }),
      ).toBeVisible();
      await setIncident(page, 1, "clean");
      await expect(banner(page, restored).getByRole("status")).toHaveText(
        "Lilikan vừa mở lại giao diện vì phần hiển thị gặp lỗi.",
      );
    });

    test("fits crash actions and applies accessible keyboard defaults", async ({
      page,
    }) => {
      await page.setViewportSize({ width: 520, height: 240 });
      const actions = await captureIncidentActions(page);
      await page.goto("/?incident=crash&count=2");
      const dialog = page.getByRole("dialog", {
        name: "Giao diện Lilikan gặp lỗi lặp lại",
      });
      await expect(dialog).toHaveAccessibleDescription(
        /Phần đã lưu vẫn an toàn/,
      );
      const buttons = [
        "Mở thư mục nhật ký",
        "Mở lại một lần nữa",
        "Thoát Lilikan",
      ];
      for (const name of buttons) {
        const button = dialog.getByRole("button", { name });
        await expect(button).toBeVisible();
        const box = await button.boundingBox();
        expect(box.x).toBeGreaterThanOrEqual(0);
        expect(box.x + box.width).toBeLessThanOrEqual(520);
        expect(box.y + box.height).toBeLessThanOrEqual(240);
      }
      await expect(
        dialog.getByRole("button", { name: "Thoát Lilikan" }),
      ).toBeFocused();
      await page.keyboard.press("Enter");
      await expect.poll(() => actions).toEqual(["quit"]);
      await page.keyboard.press("Escape");
      await expect.poll(() => actions).toEqual(["quit", "close"]);
    });

    test("defaults to waiting for an unresponsive window", async ({ page }) => {
      await page.setViewportSize({ width: 520, height: 240 });
      const actions = await captureIncidentActions(page);
      await page.goto("/?incident=unresponsive");
      await expect(
        page.getByRole("dialog", {
          name: "Lilikan đang mở nhưng không phản hồi",
        }),
      ).toHaveAccessibleDescription(/lần lưu gần nhất/);
      const wait = page.getByRole("button", { name: "Đợi thêm" });
      await expect(wait).toBeFocused();
      await page.keyboard.press("Enter");
      await expect.poll(() => actions).toEqual(["wait"]);
      await page.getByRole("button", { name: "Mở lại giao diện" }).click();
      await expect.poll(() => actions).toEqual(["wait", "reload"]);
    });
  });
}

// Nghiệm thu P-B92: màn mở lại đạt tương phản ≥ 4,5 : 1 ở cả sáu chủ đề theo màu fill của gáy sách.
test("renders the reopening logo with >= 4.5 contrast across all six themes", async ({
  page,
}) => {
  await mockIncident(page);
  await page.goto("/");
  await createChapter(page);
  await page.evaluate(() => history.replaceState(null, "", "/"));
  await setIncident(page, 1, "clean", true);
  const ipc = sampleIpc(page.evaluate.bind(page));
  await expect
    .poll(() => ipc.held())
    .toEqual([{ command: "edResumeGet", callNumber: 1 }]);

  const mark = page.locator(".opening .mark");
  const svg = mark.locator("svg");
  await expect(svg).toHaveAttribute("viewBox", "0 0 64 64");
  const markBox = await mark.boundingBox();
  const svgBox = await svg.boundingBox();
  expect([markBox.width, markBox.height]).toEqual([56, 56]);
  expect([svgBox.width, svgBox.height]).toEqual([40, 40]);

  for (const theme of ["sys", "sang", "giay_am", "nga", "dong_co", "dark"]) {
    await page.emulateMedia({
      colorScheme: theme === "sang" ? "dark" : "light",
      forcedColors: "none",
    });
    await page.locator("html").evaluate((root, value) => {
      root.dataset.chuDe = value;
    }, theme);
    expect(await markContrast(mark), theme).toBeGreaterThanOrEqual(4.5);
    await expect(svg.locator("path.dots"), theme).toHaveCSS(
      "fill",
      "rgb(224, 174, 138)",
    );
  }

  await page.emulateMedia({ forcedColors: "active", colorScheme: "light" });
  const forced = await svg.evaluate((node) => ({
    spines: getComputedStyle(node.querySelector("path.spines")).fill,
    dots: getComputedStyle(node.querySelector("path.dots")).fill,
  }));
  expect(forced.dots).toBe(forced.spines);

  await ipc.release("edResumeGet", 1);
  await expect(editor(page)).toContainText("Bản thảo đã lưu");
});

test("renders the 16px logo tile in the incident window", async ({ page }) => {
  await page.setViewportSize({ width: 520, height: 240 });
  await captureIncidentActions(page);
  await page.goto("/?incident=crash&count=2");
  const mark = page.locator(".incident-window .frame .mark");
  const svg = mark.locator("svg");
  await expect(svg).toHaveAttribute("viewBox", "0 0 16 16");
  const markBox = await mark.boundingBox();
  const svgBox = await svg.boundingBox();
  expect([markBox.width, markBox.height]).toEqual([22, 22]);
  expect([svgBox.width, svgBox.height]).toEqual([16, 16]);
  await expect(mark).toHaveCSS("border-radius", "7px");
  await expect(svg.locator("path.dots")).toHaveCSS(
    "fill",
    "rgb(224, 174, 138)",
  );

  await page.emulateMedia({ forcedColors: "active", colorScheme: "light" });
  const forced = await svg.evaluate((node) => ({
    spines: getComputedStyle(node.querySelector("path.spines")).fill,
    dots: getComputedStyle(node.querySelector("path.dots")).fill,
  }));
  expect(forced.dots).toBe(forced.spines);
});
