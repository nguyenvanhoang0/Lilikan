// nhóm: app
import { expect, test } from "@playwright/test";
import { borderContrast, SURFACES, THEMES } from "./support/border-contrast.js";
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
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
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
  test.describe(
    colorScheme,
    { tag: colorScheme === "light" ? [] : "@lap" },
    () => {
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
            match: { save_kind: "auto" },
            hold: true,
            code: "db.busy",
          });
        });
        const leave = page
          .getByRole("navigation", { name: "Điều hướng chính" })
          .getByRole("link", { name: "Thư viện" });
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
          "Lilikan vừa mở lại giao diện vì phần hiển thị gặp lỗi. Phần chưa lưu trước đó có thể không còn.",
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
          "Mở thư mục báo lỗi",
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

      test("defaults to waiting for an unresponsive window", async ({
        page,
      }) => {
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
    },
  );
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

const PE14_THEMES = [
  { name: "sys-light", theme: "sys", colorScheme: "light" },
  { name: "sang", theme: "sang", colorScheme: "dark" },
  { name: "giay_am", theme: "giay_am", colorScheme: "light" },
  { name: "nga", theme: "nga", colorScheme: "light" },
  { name: "dong_co", theme: "dong_co", colorScheme: "light" },
  { name: "dark", theme: "dark", colorScheme: "light" },
  { name: "sys-dark", theme: "sys", colorScheme: "dark" },
];

const PE14_TOKENS = {
  "sys-light": {
    textSoft: "#3a4a42",
    warning: "#8f5409",
    warningBg: "#fbf1dc",
  },
  sang: {
    textSoft: "#3a4a42",
    warning: "#8f5409",
    warningBg: "#fbf1dc",
  },
  giay_am: {
    textSoft: "#3d453a",
    warning: "#8f5409",
    warningBg: "#f8edd3",
  },
  nga: {
    textSoft: "#3d4f43",
    warning: "#8f5409",
    warningBg: "#f8edd3",
  },
  dong_co: {
    textSoft: "#3a4a41",
    warning: "#8f5409",
    warningBg: "#f8edd3",
  },
  dark: {
    textSoft: "#bfcbc2",
    warning: "#e8c27a",
    warningBg: "#3a3020",
  },
  "sys-dark": {
    textSoft: "#bfcbc2",
    warning: "#e8c27a",
    warningBg: "#3a3020",
  },
};

async function measureColorPair(page, fgExpr, bgExpr) {
  return page.evaluate(
    ([fg, bg]) => {
      const canvas = document.createElement("canvas");
      const ctx = canvas.getContext("2d");
      const resolve = (value) => {
        const probe = document.createElement("span");
        probe.style.color = value;
        document.body.append(probe);
        const computed = getComputedStyle(probe).color;
        probe.remove();
        ctx.clearRect(0, 0, 1, 1);
        ctx.fillStyle = computed;
        ctx.fillRect(0, 0, 1, 1);
        const [r, g, b, a] = ctx.getImageData(0, 0, 1, 1).data;
        return { computed, rgb: [r, g, b], a };
      };
      const lum = ([r, g, b]) => {
        const [rl, gl, bl] = [r, g, b].map((v) => {
          const c = v / 255;
          return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
        });
        return 0.2126 * rl + 0.7152 * gl + 0.0722 * bl;
      };
      const a = resolve(fg);
      const b = resolve(bg);
      const l1 = lum(a.rgb);
      const l2 = lum(b.rgb);
      return {
        fg: a.computed,
        bg: b.computed,
        ratio: (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05),
      };
    },
    [fgExpr, bgExpr],
  );
}

async function resolveCssColor(page, value) {
  return page.evaluate((input) => {
    const probe = document.createElement("span");
    probe.style.color = input;
    document.body.append(probe);
    const computed = getComputedStyle(probe).color;
    probe.remove();
    return computed;
  }, value);
}

async function applyTheme(page, theme, colorScheme) {
  await page.emulateMedia({ colorScheme, forcedColors: "none" });
  await page.locator("html").evaluate((root, value) => {
    root.dataset.chuDe = value;
  }, theme);
}

test("P-E14 styles reloaded banner button and body text identically in Studio and Library", async ({
  page,
  context,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await mockIncident(page);
  await page.goto("/");
  await createChapter(page);
  await page.evaluate(() => history.replaceState(null, "", "/"));
  await setIncident(page, 1, "clean");
  const studioBanner = banner(page, restored);
  await expect(studioBanner).toBeVisible();

  const readBanner = async (locator) =>
    locator.evaluate((el) => {
      const p = el.querySelector("p");
      const strong = el.querySelector("p strong");
      const details = el.querySelector("button.details");
      const symbol = el.querySelector(".symbol");
      const bannerStyle = getComputedStyle(el);
      const pStyle = getComputedStyle(p);
      const strongStyle = getComputedStyle(strong);
      const detailsStyle = getComputedStyle(details);
      const symbolStyle = getComputedStyle(symbol);
      return {
        bannerBg: bannerStyle.backgroundColor,
        bannerBorderWidth: bannerStyle.borderTopWidth,
        bannerBorderColor: bannerStyle.borderTopColor,
        symbolBg: symbolStyle.backgroundColor,
        symbolColor: symbolStyle.color,
        pColor: pStyle.color,
        strongColor: strongStyle.color,
        detailsBorderWidth: detailsStyle.borderTopWidth,
        detailsBorderStyle: detailsStyle.borderTopStyle,
        detailsBorderColor: detailsStyle.borderTopColor,
        detailsFontWeight: detailsStyle.fontWeight,
        detailsPaddingInline: detailsStyle.paddingInlineStart,
        detailsFontSize: detailsStyle.fontSize,
      };
    });

  await applyTheme(page, "sang", "light");
  const studio = await readBanner(studioBanner);
  const expectedLine = await resolveCssColor(page, "var(--color-control-line)");
  const expectedSoft = await resolveCssColor(page, "#3a4a42");
  const expectedText = await resolveCssColor(page, "var(--color-text)");

  expect(studio.detailsBorderWidth).toBe("1px");
  expect(studio.detailsBorderStyle).toBe("solid");
  expect(studio.detailsBorderColor).toBe(expectedLine);
  expect(studio.detailsFontWeight).toBe("600");
  expect(studio.pColor).toBe(expectedSoft);
  expect(studio.strongColor).toBe(expectedText);

  const libraryPage = await context.newPage();
  await libraryPage.setViewportSize({ width: 1440, height: 900 });
  await mockIncident(libraryPage);
  await libraryPage.goto("/");
  await expect(
    libraryPage.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  await setIncident(libraryPage, 1, "clean");
  const libraryBanner = banner(libraryPage, restored);
  await expect(libraryBanner).toBeVisible();
  await applyTheme(libraryPage, "sang", "light");
  expect(await readBanner(libraryBanner)).toEqual(studio);
  await libraryPage.close();

  await page.emulateMedia({ forcedColors: "active", colorScheme: "light" });
  const forcedDetails = await studioBanner
    .locator("button.details")
    .evaluate((el) => ({
      width: getComputedStyle(el).borderTopWidth,
      style: getComputedStyle(el).borderTopStyle,
    }));
  expect(forcedDetails).toEqual({ width: "1px", style: "solid" });
});

test("P-E14 styles warning banner across all six themes and forced colors", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await mockIncident(page);
  await page.goto("/");
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  await setIncident(page, 0, "forced_close");
  const warning = banner(page, forced);
  await expect(warning).toBeVisible();

  for (const { name, theme, colorScheme } of PE14_THEMES) {
    await applyTheme(page, theme, colorScheme);
    const expected = PE14_TOKENS[name];
    const [expectedBg, expectedWarn, expectedSoft, expectedBorder] =
      await Promise.all([
        resolveCssColor(page, expected.warningBg),
        resolveCssColor(page, expected.warning),
        resolveCssColor(page, expected.textSoft),
        resolveCssColor(
          page,
          `color-mix(in srgb, ${expected.warning} 30%, transparent)`,
        ),
      ]);
    const actual = await warning.evaluate((el) => {
      const symbol = el.querySelector(".symbol");
      const p = el.querySelector("p");
      const strong = el.querySelector("p strong");
      return {
        bg: getComputedStyle(el).backgroundColor,
        borderColor: getComputedStyle(el).borderTopColor,
        symbolBg: getComputedStyle(symbol).backgroundColor,
        symbolColor: getComputedStyle(symbol).color,
        pColor: getComputedStyle(p).color,
        strongColor: getComputedStyle(strong).color,
      };
    });
    expect(actual.bg, `${name} warning bg`).toBe(expectedBg);
    expect(actual.borderColor, `${name} warning border`).toBe(expectedBorder);
    expect(actual.symbolBg, `${name} warning symbol bg`).toBe(expectedWarn);
    expect(actual.pColor, `${name} warning body text`).toBe(expectedSoft);

    const symbolContrast = await measureColorPair(
      page,
      actual.symbolColor,
      actual.symbolBg,
    );
    expect(
      symbolContrast.ratio,
      `${name} symbol contrast`,
    ).toBeGreaterThanOrEqual(4.5);
    const bodyContrast = await measureColorPair(page, actual.pColor, actual.bg);
    expect(bodyContrast.ratio, `${name} body contrast`).toBeGreaterThanOrEqual(
      4.5,
    );
    const strongContrast = await measureColorPair(
      page,
      actual.strongColor,
      actual.bg,
    );
    expect(
      strongContrast.ratio,
      `${name} title contrast`,
    ).toBeGreaterThanOrEqual(4.5);
  }

  await page.emulateMedia({ forcedColors: "active", colorScheme: "light" });
  const forcedBorders = await warning.evaluate((el) => {
    const symbol = el.querySelector(".symbol");
    return {
      bannerWidth: getComputedStyle(el).borderTopWidth,
      bannerStyle: getComputedStyle(el).borderTopStyle,
      symbolWidth: getComputedStyle(symbol).borderTopWidth,
      symbolStyle: getComputedStyle(symbol).borderTopStyle,
    };
  });
  expect(forcedBorders).toEqual({
    bannerWidth: "1px",
    bannerStyle: "solid",
    symbolWidth: "1px",
    symbolStyle: "solid",
  });
});

for (const [kind, query, secondaryLabel, hasLogs] of [
  ["crash", "/?incident=crash&count=2", "Mở lại một lần nữa", true],
  ["unresponsive", "/?incident=unresponsive", "Mở lại giao diện", false],
]) {
  test(`P-E14 styles IncidentWindow (${kind}) and wraps cleanly at 360×240`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await captureIncidentActions(page);
    await page.goto(query);
    await applyTheme(page, "sang", "light");
    const secondary = page.getByRole("button", { name: secondaryLabel });
    await expect(secondary).toBeVisible();

    const expectedLine = await resolveCssColor(
      page,
      "var(--color-control-line)",
    );
    const expectedSoft = await resolveCssColor(page, "#3a4a42");
    const expectedText = await resolveCssColor(page, "var(--color-text)");
    const expectedMuted = await resolveCssColor(
      page,
      "var(--color-text-muted)",
    );

    const measured = await page.evaluate((label) => {
      const buttons = Array.from(document.querySelectorAll("footer button"));
      const sec = buttons.find((node) => node.textContent.trim() === label);
      const logs = document.querySelector("footer .logs");
      const body = document.querySelector("#incident-body");
      const title = document.querySelector("#incident-title");
      const detail = document.querySelector("#incident-detail");
      const secStyle = getComputedStyle(sec);
      const logsStyle = logs ? getComputedStyle(logs) : null;
      return {
        secBorderWidth: secStyle.borderTopWidth,
        secBorderStyle: secStyle.borderTopStyle,
        secBorderColor: secStyle.borderTopColor,
        secFontWeight: secStyle.fontWeight,
        secFontSize: secStyle.fontSize,
        secPaddingInline: secStyle.paddingInlineStart,
        logsFontWeight: logsStyle?.fontWeight ?? null,
        logsDecoration: logsStyle?.textDecorationLine ?? null,
        bodyColor: getComputedStyle(body).color,
        titleColor: getComputedStyle(title).color,
        detailColor: getComputedStyle(detail).color,
      };
    }, secondaryLabel);

    expect(measured.secBorderWidth).toBe("1px");
    expect(measured.secBorderStyle).toBe("solid");
    expect(measured.secBorderColor).toBe(expectedLine);
    expect(measured.secFontWeight).toBe("600");
    expect(measured.secFontSize).toBe("12.5px");
    expect(measured.bodyColor).toBe(expectedSoft);
    expect(measured.titleColor).toBe(expectedText);
    expect(measured.detailColor).toBe(expectedMuted);
    if (hasLogs) {
      expect(measured.logsFontWeight).toBe("600");
      expect(measured.logsDecoration).toContain("underline");
    }

    await page.setViewportSize({ width: 360, height: 240 });
    expect(
      await page.evaluate(() => document.documentElement.scrollWidth),
    ).toBeLessThanOrEqual(360);
    for (const button of await page.locator("footer button").all()) {
      const box = await button.boundingBox();
      expect(box).not.toBeNull();
      expect(box.x).toBeGreaterThanOrEqual(0);
      expect(box.x + box.width).toBeLessThanOrEqual(360);
    }

    // Trang cao hơn 240 px: đi bằng Tab như tác giả, nút nhận tiêu điểm phải cuộn hẳn vào khung nhìn.
    await page.evaluate(() => {
      document.activeElement?.blur();
      globalThis.scrollTo(0, 0);
    });
    await page.locator(".frame .close").focus();
    for (const button of await page.locator("footer button").all()) {
      await page.keyboard.press("Tab");
      await expect(button).toBeFocused();
      const box = await button.boundingBox();
      expect(box).not.toBeNull();
      expect(box.y).toBeGreaterThanOrEqual(0);
      expect(box.y + box.height).toBeLessThanOrEqual(240);
    }
  });
}

// Nút riêng của dải và cửa sổ Sự cố không dùng `Button`, nên đo riêng để hai loại không lệch nhau (phiếu P-E55).
async function expectVisibleBorder(page, button) {
  for (const { theme, colorScheme } of THEMES) {
    await applyTheme(page, theme, colorScheme);
    const measured = await borderContrast(button, SURFACES);
    for (const [surface, ratio] of Object.entries(measured)) {
      expect(
        ratio,
        `${theme}/${colorScheme} on ${surface}`,
      ).toBeGreaterThanOrEqual(3);
    }
  }
}

test("P-E55 keeps the banner details border at 3:1 in every theme", async ({
  page,
}) => {
  await mockIncident(page);
  await page.goto("/");
  await setIncident(page, 1, "clean");
  const details = banner(page, restored).locator("button.details");
  await expect(details).toBeVisible();
  await expectVisibleBorder(page, details);
});

for (const [kind, query] of [
  ["crash", "/?incident=crash&count=2"],
  ["unresponsive", "/?incident=unresponsive"],
]) {
  test(`P-E55 keeps the ${kind} window secondary border at 3:1 in every theme`, async ({
    page,
  }) => {
    await captureIncidentActions(page);
    await page.goto(query);
    const secondary = page.locator("footer .secondary");
    await expect(secondary).toBeVisible();
    await expectVisibleBorder(page, secondary);
  });
}

// Nghiệm thu P-F28 hàng 3: trang tự tải lại thì ở đúng chỗ, dải chung ở đầu vùng trang.
const LOST = "Phần chưa lưu trước đó có thể không còn.";

async function openStory(page) {
  await mockIncident(page);
  await page.goto("/");
  await createChapter(page);
  await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
  await expect(page).toHaveURL(/#\/story\//);
  return new URL(page.url()).hash;
}

for (const width of [1100, 1440]) {
  test(
    `P-F28 row 3: every page keeps its place after a reload at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      const story = await openStory(page);
      for (const hash of [
        "#/library",
        story,
        "#/search",
        "#/settings",
        "#/settings/data",
        "#/library?tab=wiki",
        "#/p/timeline",
        "#/library?tab=archive",
      ]) {
        // Mục lịch sử của trang đã mở mang đường quay lại; thiếu nó thì là vừa tới tab, và trang cuộn tới dải tab.
        await page.evaluate(
          (to) => history.replaceState({ trail: [] }, "", to),
          hash,
        );
        await setIncident(page, 1, "clean");
        const notice = banner(page, restored);
        await expect(notice, hash).toHaveCount(1);
        await expect(notice, hash).toBeVisible();
        await expect(notice, hash).toContainText(LOST);
        const { hash: kept } = new URL(page.url());
        expect(hash.startsWith("#/library") ? kept : kept.split("?")[0]).toBe(
          hash,
        );
        await expect(editor(page), hash).toHaveCount(0);
        const scroller = page.locator("[data-scroll-pane]");
        const [box, content, pane] = await Promise.all(
          [notice, page.getByRole("main").first(), scroller].map((locator) =>
            locator.boundingBox(),
          ),
        );
        expect(box.y, hash).toBeGreaterThanOrEqual(pane.y);
        expect(box.y + box.height, hash).toBeLessThanOrEqual(content.y);
        expect(box.x + box.width, hash).toBeLessThanOrEqual(
          pane.x + pane.width,
        );
        expect(
          await scroller.evaluate((el) => el.scrollWidth - el.clientWidth),
          hash,
        ).toBe(0);
      }
      const notice = banner(page, restored);
      await notice.getByRole("button", { name: "Đã hiểu" }).click();
      await expect(notice).toHaveCount(0);
    },
  );
}

test("P-F28 row 3: a blank address and the editor still follow the resume point", async ({
  page,
}) => {
  await openStory(page);
  await page.evaluate(() => history.replaceState(null, "", "/"));
  await setIncident(page, 1, "clean");
  for (const reload of [false, true]) {
    if (reload) await page.reload();
    await expect(editor(page)).toContainText("Bản thảo đã lưu");
    await expect(banner(page, restored)).toHaveCount(1);
    await expect(banner(page, restored)).not.toContainText(LOST);
  }
});

// Nghiệm thu P-F28 hàng 5: app chưa tạo được gói chẩn đoán nên không bảo gửi.
test("P-F28 row 5: the crash window does not ask for a diagnostics package", async ({
  page,
}) => {
  await page.goto("/?incident=crash&count=2");
  await expect(page.getByRole("dialog")).toContainText("hãy cài lại WebView2.");
  await expect(page.getByRole("dialog")).not.toContainText("chẩn đoán");
});

// Nghiệm thu P-F28 hàng 7: chủ đề đi theo địa chỉ, mã lạ thì như trước.
for (const [query, theme] of [
  ["&theme=giay_am", "giay_am"],
  ["&theme=dark", "dark"],
  ["&theme=la_mat", "sys"],
  ["", "sys"],
]) {
  test(`P-F28 row 7: the incident window shows ${theme} for "${query}"`, async ({
    page,
  }) => {
    await page.goto(`/?incident=crash&count=2${query}`);
    await expect(page.getByRole("dialog")).toBeVisible();
    await expect(page.locator("html")).toHaveAttribute("data-chu-de", theme);
  });
}

// Nền adapter tô trước khi trang tải (`BACKGROUNDS` ở `window_recovery/theme.rs`), ghi cố định vì tệp trong `app/`
// không đọc mã Rust. Đổi `--color-bg` thì sửa cả hai nơi.
test("P-F28 row 7: the theme backgrounds match what the adapter paints first", async ({
  page,
}) => {
  const painted = {
    sang: "#f3f5f2",
    nga: "#faf8f0",
    dong_co: "#eef2e8",
    giay_am: "#f4efe3",
    dark: "#19231f",
  };
  for (const [theme, color] of Object.entries(painted)) {
    await page.goto(`/?incident=crash&count=2&theme=${theme}`);
    await expect(page.locator("html")).toHaveAttribute("data-chu-de", theme);
    expect(
      await page.evaluate(() =>
        getComputedStyle(document.documentElement)
          .getPropertyValue("--color-bg")
          .trim(),
      ),
      theme,
    ).toBe(color);
  }
});

// Nghiệm thu P-F28 hàng 8: nắm được mọi chỗ trên dải, trừ nút Đóng.
test("P-F28 row 8: the incident frame is a drag region without its button", async ({
  page,
}) => {
  await page.goto("/?incident=crash&count=2");
  const frame = page.locator(".incident-window .frame");
  await expect(frame).toHaveAttribute("data-tauri-drag-region", "deep");
  await expect(frame.getByRole("button", { name: "Đóng" })).not.toHaveAttribute(
    "data-tauri-drag-region",
  );
});

// Duyệt vòng 1 của P-F28.
test("P-F28 row 3: dismissing the notice by keyboard hands the focus to the page", async ({
  page,
}) => {
  await openStory(page);
  await page.evaluate(() => history.replaceState(null, "", "#/settings"));
  await setIncident(page, 1, "clean");
  const notice = banner(page, restored);
  await notice.getByRole("button", { name: "Đã hiểu" }).focus();
  await page.keyboard.press("Enter");
  await expect(notice).toHaveCount(0);
  await expect(page.locator("[data-scroll-pane]")).toBeFocused();
});

test("P-F28 row 3: a page that stays put does not wait for the resume point", async ({
  page,
}) => {
  await openStory(page);
  await page.evaluate(() => history.replaceState(null, "", "#/library"));
  await setIncident(page, 1, "clean", true);
  await expect(
    page.getByRole("heading", { name: "Thư viện", exact: true }),
  ).toBeVisible();
  await expect(banner(page, restored)).toBeVisible();
});

// Phiếu P-F42, hàng 5c: trang rộng hết cửa sổ thì dải cũng vậy.
for (const [name, hash, narrow] of [
  ["Search", "#/search", false],
  ["Settings", "#/settings", false],
  ["the Library", "#/", true],
]) {
  test(`the notice after a reload ${narrow ? "keeps" : "drops"} the reading width on ${name}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await mockIncident(page);
    await page.goto(`/${hash}`);
    await setIncident(page, 1, "clean");
    const notice = banner(page, restored);
    await expect(notice).toBeVisible();
    const pane = await page.locator("[data-scroll-pane]").boundingBox();
    const box = await notice.boundingBox();
    const left = box.x - pane.x;
    const right = pane.x + pane.width - box.x - box.width;
    if (narrow) expect(right).toBeGreaterThan(100);
    // Lề hai bên bằng nhau; thanh cuộn được phép chiếm chỗ ở mép phải.
    else expect(Math.abs(right - left)).toBeLessThanOrEqual(20);
  });
}
