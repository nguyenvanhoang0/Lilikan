// nhóm: shell
import { expect, test } from "@playwright/test";
import { createServer } from "vite";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { copyAppWithProbe } from "./support/app-copy.js";

// Đăng ký màn theo mô-đun (phiếu P-B62): danh mục `#/p`, khung xem, đường quay lại, dải nhóm Thư viện, Toast.

const heading = (page) => page.getByRole("heading", { level: 1 });
const groups = (page) =>
  page.getByRole("tablist", { name: "Mục khác trong Thư viện" });
const situation = (page) => page.getByRole("combobox", { name: /^Tình huống/ });
const box = async (locator) => {
  const result = await locator.boundingBox();
  expect(result).not.toBeNull();
  return result;
};

test.describe("a new feature folder", () => {
  let copy;
  let server;
  let origin;

  test.beforeAll(async ({ browser }) => {
    copy = await copyAppWithProbe();
    server = await createServer({
      root: copy.root,
      configFile: `${copy.root}/vite.config.ts`,
      logLevel: "error",
      server: { port: 0, strictPort: false, hmr: false, watch: null },
    });
    await server.listen();
    origin = `http://127.0.0.1:${server.httpServer.address().port}`;
    // Máy chủ mới dịch mọi mô-đun ở lần tải đầu, máy CI chậm mất hơn hạn của một phép kiểm. Tải trước một lần ở đây
    // để ca thử chỉ đo màn, không đo lúc khởi động.
    const warmup = await browser.newPage();
    await warmup.goto(`${origin}/#/p`);
    await heading(warmup).waitFor();
    await warmup.close();
  });
  test.afterAll(async () => {
    await server?.close();
    await copy?.remove();
  });

  test("shows up in #/p and opens without touching another file", async ({
    page,
  }) => {
    await page.goto(`${origin}/#/p`);
    await expect(heading(page)).toHaveText("Danh mục màn");
    await page.getByRole("link", { name: /^Màn dò/ }).click();
    await expect(page).toHaveURL(/#\/p\/probe$/);
    await expect(page.locator("[data-probe]")).toBeVisible();
    await page.getByRole("button", { name: "Về nơi mở màn dò" }).click();
    await expect(page).toHaveURL(/#\/p$/);
  });

  test("a page view uses the full width, a tab view sits under a tab strip", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1600, height: 900 });
    await page.goto(`${origin}/#/p/probe?note=x`);
    await expect(page.locator("[data-probe]")).toHaveText("x");
    const main = await box(page.getByRole("main"));
    const view = await box(page.locator("[data-feature-frame]"));
    expect(main.x + main.width).toBe(1600);
    expect(view.width).toBe(main.width);

    await page.goto(`${origin}/#/p/probe-tab`);
    const strip = await box(page.locator("[data-feature-tabs]"));
    const tab = await box(page.locator("[data-feature-frame]"));
    expect(strip.width).toBe(main.width);
    expect(tab.y).toBe(strip.y + strip.height);
  });

  test("a real library view adds the strip under the shelf", async ({
    page,
  }) => {
    await page.goto(`${origin}/#/library`);
    await expect(groups(page).getByRole("tab")).toHaveText([
      "Bản thảo 1",
      "Nhóm dò",
      "Nhóm dò khác",
      "Wiki 9",
      "Ý tưởng 0",
      "Timeline 1",
      "Lưu trữ 0",
    ]);
    await groups(page)
      .getByRole("tab", { name: "Nhóm dò", exact: true })
      .click();
    await expect(page.getByRole("tabpanel")).toContainText("Về nơi mở màn dò");
    const pager = await box(page.getByRole("navigation", { name: /trang/i }));
    const strip = await box(groups(page));
    expect(strip.y).toBeGreaterThanOrEqual(pager.y + pager.height);

    // Màn nằm trong tab không có nơi đã mở: `onback` giữ nguyên tab đang chọn, `params` rỗng (TL, vòng 1). Địa chỉ
    // nhớ tab nhưng không thêm mục lịch sử (phiếu P-F97).
    const other = groups(page).getByRole("tab", { name: "Nhóm dò khác" });
    await other.click();
    const steps = await page.evaluate(() => history.length);
    await page.getByRole("button", { name: "Về nơi mở màn dò" }).click();
    await expect(other).toHaveAttribute("aria-selected", "true");
    await expect(page).toHaveURL(/#\/library\?tab=probe-other$/);
    expect(await page.evaluate(() => history.length)).toBe(steps);
    await expect(page.locator("[data-probe]")).toHaveText("probe");
  });

  test("three views opened in a ring lead back to the opener", async ({
    page,
  }) => {
    await page.goto(`${origin}/#/search`);
    for (const id of ["probe", "probe-first", "probe-second", "probe"]) {
      await page.evaluate((next) => {
        location.hash = `#/p/${next}`;
      }, id);
      await expect(page).toHaveURL(new RegExp(`#/p/${id}$`));
      await expect(page.locator("[data-feature-frame]")).toHaveAttribute(
        "data-feature-frame",
        "page",
      );
    }
    await page.getByRole("button", { name: "Về nơi mở màn dò" }).click();
    await expect(page).toHaveURL(/#\/search$/);
  });

  test("the renderer reload keeps a registered view in the Tauri window", async ({
    page,
  }) => {
    const sampleRequests = [];
    page.on("request", (request) => {
      if (
        /register\.sample|\/shell\/demo\/.*\.svelte|ProbeToast/.test(
          request.url(),
        )
      )
        sampleRequests.push(request.url());
    });
    // Chỉ lần mở lại sau sự cố mới đọc điểm Viết tiếp khi địa chỉ đã chỉ định trang (App.svelte, continueStartup).
    await page.addInitScript(() => {
      window.isTauri = true;
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
      let sample;
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "main" } },
        transformCallback: () => 0,
        invoke: async (name, args) => {
          if (name.startsWith("plugin:")) return null;
          if (name === "cfg_incident_get")
            return {
              reloaded: sessionStorage.getItem("reopen") ? 1 : 0,
              previous_outcome: "clean",
            };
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
    await page.goto(`${origin}/#/library`);
    await page
      .getByRole("button", { name: "+ Tạo Truyện", exact: true })
      .click();
    await page.getByRole("button", { name: "Chương mới" }).click();
    await expect(
      page.getByRole("textbox", { name: "Vùng viết" }),
    ).toBeFocused();
    await page.keyboard.type("Bến sông");
    await page.getByRole("link", { name: "Thư viện", exact: true }).click();
    await expect(heading(page)).toHaveText("Thư viện");
    await page.evaluate(() => {
      sessionStorage.setItem("reopen", "1");
      history.replaceState(null, "", "#/p/probe-first");
    });
    await page.reload();
    await expect(page.locator("[data-probe]")).toBeVisible();
    await expect(page).toHaveURL(/#\/p\/probe-first$/);
    await page.getByRole("button", { name: "Về nơi mở màn dò" }).click();
    await expect(page).toHaveURL(/#\/library$/);

    await page.goto(`${origin}/#/p/probe`);
    await expect(heading(page)).toHaveText("Không có trang này");
    // Không chỉ thiếu tuyến: cửa sổ Tauri không tải và không chạy tệp mẫu nào.
    await page.waitForLoadState("networkidle");
    expect(sampleRequests).toEqual([]);
  });

  test("Toast runs undo once and dismisses once", async ({ page }) => {
    await page.clock.install();
    await page.goto(`${origin}/#/p/probe-tab`);
    await page.getByRole("button", { name: "Hoàn tác" }).dblclick();
    await expect(page.locator("[data-undone]")).toHaveText("1");
    await expect(page.locator("[data-dismissed]")).toHaveText("1");
    await page.clock.runFor(PARAMS.cua_so.thong_bao_tu_an * 2);
    await expect(page.locator("[data-dismissed]")).toHaveText("1");

    await page.reload();
    await expect(page.locator("[data-dismissed]")).toHaveText("0");
    await page.clock.runFor(PARAMS.cua_so.thong_bao_tu_an * 2);
    await expect(page.locator("[data-dismissed]")).toHaveText("1");
    await expect(page.locator("[data-undone]")).toHaveText("0");
  });
});

test("the state picker drives the open view", async ({ page }) => {
  await page.goto("/#/p/demo-library?state=read_only");
  const notice = page.getByRole("status").filter({ hasText: "chỉ đọc" });
  await expect(notice).toHaveText(
    "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
  );
  await expect(situation(page)).toContainText("Kho chỉ đọc");

  await situation(page).click();
  await page.getByRole("option", { name: "Kho đang bận" }).click();
  await expect(page).toHaveURL(/\?state=busy$/);
  await expect(page.getByText("Kho đang bận. Thử lại sau")).toBeVisible();
  await expect(page.getByRole("button", { name: "Thử lại" })).toBeVisible();

  await page.goto("/#/p/demo-library?state=locked");
  await expect(page.getByRole("button", { name: "Mở lại" })).toBeVisible();

  await page.goto("/#/p/demo-library?state=xyz");
  await expect(situation(page)).toContainText("Bình thường");
  await expect(groups(page)).toBeVisible();
  await expect(notice).toHaveCount(0);
});

test("unknown addresses under #/p show the missing page", async ({ page }) => {
  for (const hash of ["#/p/%", "#/p/khong-co"]) {
    await page.goto(`/${hash}`);
    await page.reload();
    await expect(heading(page)).toHaveText("Không có trang này");
  }
});

test("sample views stay out of the Library", async ({ page }) => {
  await page.goto("/#/library");
  await expect(heading(page)).toHaveText("Thư viện");
  await expect(page.getByRole("region", { name: /^Truyện/ })).toBeVisible();
  // Chỉ có tab của app thật (P-B59, P-B47, P-B46, P-E01, P-E20).
  await expect(groups(page).getByRole("tab")).toHaveText([
    "Bản thảo 1",
    "Wiki 9",
    "Ý tưởng 0",
    "Timeline 1",
    "Lưu trữ 0",
  ]);
});

test("the group strip follows B1 and works from the keyboard", async ({
  page,
}) => {
  await page.goto("/#/p/demo-library");
  const tabs = groups(page).getByRole("tab");
  await expect(tabs).toHaveCount(2);
  const [first, second] = [await box(tabs.nth(0)), await box(tabs.nth(1))];
  // B1 `.sh-tab`, `.sh-tabs`: tab cao 44 px, cách nhau 2 px.
  expect(first.height).toBe(44);
  expect(second.y).toBe(first.y);
  expect(second.x - first.x - first.width).toBeCloseTo(2, 1);
  const panel = page.getByRole("tabpanel");
  const before = await panel.textContent();
  await tabs.nth(0).focus();
  await page.keyboard.press("ArrowRight");
  await expect(tabs.nth(1)).toBeFocused();
  await expect(tabs.nth(1)).toHaveAttribute("aria-selected", "true");
  await expect(panel).not.toHaveText(before);

  await page.setViewportSize({ width: 360, height: 700 });
  expect(
    await page.evaluate(
      () =>
        document.querySelector("[data-scroll-pane]").scrollWidth <=
        document.querySelector("[data-scroll-pane]").clientWidth,
    ),
  ).toBe(true);
});

test("a tool view sits in a 320 px column on the right edge", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto("/#/p/demo-tool");
  const column = await box(page.locator("[data-feature-frame]"));
  expect(column.width).toBe(320);
  expect(column.x + column.width).toBe(1280);
});

test("back returns to the page that opened the view", async ({ page }) => {
  const back = page.getByRole("button", { name: "Quay lại" });
  await page.goto("/#/library");
  await page
    .getByRole("region", { name: /^Truyện/ })
    .getByRole("link")
    .first()
    .click();
  await expect(page).toHaveURL(/#\/story\//);
  const story = page.url();
  const open = (hash) =>
    page.evaluate((next) => {
      location.hash = next;
    }, hash);

  await open("#/p/demo-library");
  await back.click();
  await expect(page).toHaveURL(story);

  await open("#/p/demo-library");
  await expect(back).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(story);

  // Màn này mở màn kia rồi quay lại: nơi mở màn đầu không bị màn thứ hai ghi đè.
  await open("#/p/demo-library");
  await open("#/p/demo-tool");
  await expect(page.locator("[data-feature-frame]")).toHaveAttribute(
    "data-feature-frame",
    "tool",
  );
  await back.click();
  await expect(page).toHaveURL(/demo-library$/);
  await back.click();
  await expect(page).toHaveURL(story);

  // Lùi của trình duyệt về một màn cũng giữ nơi mở của nó, và đổi tình huống không thêm bước lùi.
  await open("#/p/demo-library");
  await situation(page).click();
  await page.getByRole("option", { name: "Đang tải" }).click();
  await open("#/library");
  await expect(heading(page)).toHaveText("Thư viện");
  await page.goBack();
  await expect(page).toHaveURL(/state=loading$/);
  await back.click();
  await expect(page).toHaveURL(story);

  // Ghé Cài đặt rồi trở lại màn: vẫn về nơi đã mở màn.
  await open("#/p/demo-library");
  await page.getByRole("link", { name: "Cài đặt" }).click();
  await page.getByRole("button", { name: "Trở lại trang trước" }).click();
  await expect(page).toHaveURL(/demo-library$/);
  await back.click();
  await expect(page).toHaveURL(story);
});

test("back does not loop through Search or a ring of views", async ({
  page,
}) => {
  const back = page.getByRole("button", { name: "Quay lại" });
  const open = (hash) =>
    page.evaluate((next) => {
      location.hash = next;
    }, hash);
  const frame = page.locator("[data-feature-frame]");
  await page.goto("/#/library");
  await page
    .getByRole("region", { name: /^Truyện/ })
    .getByRole("link")
    .first()
    .click();
  await expect(page).toHaveURL(/#\/story\//);
  const story = page.url();

  // Truyện → màn → Tìm kiếm → màn → Truyện.
  await open("#/p/demo-library");
  await expect(frame).toBeVisible();
  await page.getByRole("link", { name: "Tìm kiếm" }).click();
  await expect(frame).toHaveCount(0);
  // Thanh điều hướng có mục cùng tên, đang mờ; chỉ lấy nút của trang Tìm kiếm.
  const leaveSearch = page
    .getByRole("main")
    .locator("[data-search-header]")
    .getByRole("button", { name: /^← / });
  await leaveSearch.click();
  await expect(frame).toBeVisible();
  await back.click();
  await expect(page).toHaveURL(story);

  // Truyện → Tìm kiếm → màn → Tìm kiếm → Truyện.
  await page.getByRole("link", { name: "Tìm kiếm" }).click();
  await expect(leaveSearch).toBeVisible();
  await open("#/p/demo-tool");
  await back.click();
  await expect(page).toHaveURL(/#\/search$/);
  await leaveSearch.click();
  await expect(page).toHaveURL(story);

  // Vòng màn A → B → A: chỉ còn một bước về Truyện.
  await open("#/p/demo-library");
  await expect(frame).toHaveAttribute("data-feature-frame", "library");
  await open("#/p/demo-tool");
  await expect(frame).toHaveAttribute("data-feature-frame", "tool");
  await open("#/p/demo-library");
  await expect(frame).toHaveAttribute("data-feature-frame", "library");
  await back.click();
  await expect(page).toHaveURL(story);
});

test("Search and Settings keep their return page across the views they opened", async ({
  page,
}) => {
  const main = page.getByRole("main");
  const rail = page.getByRole("navigation", { name: "Điều hướng chính" });
  const leaveSearch = main
    .locator("[data-search-header]")
    .getByRole("button", { name: /^← / });
  const leaveSettings = main.getByRole("button", { name: /^Trở lại / });
  const frame = page.locator("[data-feature-frame]");
  const openView = async (id, place) => {
    await page.evaluate((next) => {
      location.hash = `#/p/${next}`;
    }, id);
    await expect(frame).toHaveAttribute("data-feature-frame", place);
  };
  await page.goto("/#/library");
  await page
    .getByRole("region", { name: /^Truyện/ })
    .getByRole("link")
    .first()
    .click();
  await expect(page).toHaveURL(/#\/story\//);
  const story = page.url();

  await test.step("Story, Search, A, B, Search, back", async () => {
    await rail.getByRole("link", { name: "Tìm kiếm" }).click();
    await expect(leaveSearch).toBeVisible();
    await openView("demo-library", "library");
    await openView("demo-tool", "tool");
    await rail.getByRole("link", { name: "Tìm kiếm" }).click();
    await leaveSearch.click();
    await expect.soft(page).toHaveURL(story);
  });

  await page.goto(story);
  await test.step("Story, Settings, A, Settings, back", async () => {
    await rail.getByRole("link", { name: "Cài đặt" }).click();
    await expect(leaveSettings).toBeVisible();
    await openView("demo-library", "library");
    await rail.getByRole("link", { name: "Cài đặt" }).click();
    await leaveSettings.click();
    await expect.soft(page).toHaveURL(story);
  });
});

test("Search and Settings opened from Studio still return to the document", async ({
  page,
}) => {
  const main = page.getByRole("main");
  const rail = page.getByRole("navigation", { name: "Điều hướng chính" });
  await page.goto("/#/library");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeFocused();
  const doc = page.url();
  expect(doc).toMatch(/#\/studio\//);
  for (const name of ["Tìm kiếm", "Cài đặt"]) {
    await rail.getByRole("link", { name }).click();
    await main.getByRole("button", { name: /^(← |Trở lại )/ }).click();
    await expect(page).toHaveURL(doc);
    await expect(
      page.getByRole("textbox", { name: "Vùng viết" }),
    ).toBeVisible();
  }
});

test("an address opened before the samples finish loading still arrives", async ({
  page,
}) => {
  let release;
  const held = new Promise((resolve) => (release = resolve));
  await page.route(/register\.sample/, async (route) => {
    await held;
    await route.continue();
  });
  await page.goto("/#/library");
  await expect(heading(page)).toHaveText("Thư viện");
  await page.evaluate(() => {
    location.hash = "#/p/demo-tool";
  });
  await expect(heading(page)).toHaveText("Thư viện");
  release();
  await expect(page.locator("[data-feature-frame]")).toBeVisible();
  await page.getByRole("button", { name: "Quay lại" }).click();
  await expect(heading(page)).toHaveText("Thư viện");
});

test("reloading a view keeps the page that opened it", async ({ page }) => {
  const back = page.getByRole("button", { name: "Quay lại" });
  await page.goto("/#/library");
  await page
    .getByRole("region", { name: /^Truyện/ })
    .getByRole("link")
    .first()
    .click();
  await expect(page).toHaveURL(/#\/story\//);
  const story = page.url();
  await page.evaluate(() => {
    location.hash = "#/p/demo-tool";
  });
  await expect(back).toBeVisible();
  await page.reload();
  await back.click();
  await expect(page).toHaveURL(story);
});

test("a direct address wins over the resume point", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeFocused();
  await page.keyboard.type("Bến sông");
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(heading(page)).toHaveText("Thư viện");
  await page.goto("about:blank");
  await page.goto("/");
  // Có điểm Viết tiếp thật: địa chỉ trống mở thẳng Soạn thảo.
  await expect(page).toHaveURL(/#\/studio\//);

  await page.goto("about:blank");
  await page.goto("/#/p/demo-library");
  await expect(page.locator("[data-feature-frame]")).toBeVisible();
  await page.getByRole("button", { name: "Quay lại" }).click();
  await expect(page).toHaveURL(/#\/library$/);
});

test("closing a focused toast returns focus to the control that raised it", async ({
  page,
}) => {
  await page.goto("/#/p/demo-tool");
  const archive = page.getByRole("button", { name: "Thử thông báo lưu trữ" });
  for (const name of ["Hoàn tác", "Xem trong Lưu trữ"]) {
    await archive.focus();
    await page.keyboard.press("Enter");
    await page.getByRole("button", { name }).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("button", { name })).toHaveCount(0);
    await expect(archive).toBeFocused();
  }
});

test("a new toast replaces the old one and restarts the timer", async ({
  page,
}) => {
  await page.clock.install();
  await page.goto("/#/p/demo-tool");
  const life = PARAMS.cua_so.thong_bao_tu_an;
  const toast = page.locator("[data-toast]");
  const archive = page.getByRole("button", { name: "Thử thông báo lưu trữ" });
  await archive.click();
  await expect(toast).toHaveCount(1);
  await expect(toast).toHaveAttribute("role", "status");
  await expect(archive).toBeFocused();

  await page.clock.runFor(life - 1000);
  await page.getByRole("button", { name: "Thử thông báo ngắn" }).click();
  await expect(toast).toHaveCount(1);
  await expect(toast).toContainText("Đã lưu");
  await page.clock.runFor(life - 1000);
  await expect(toast).toHaveCount(1);
  await page.clock.runFor(1000);
  await expect(toast).toHaveCount(0);

  // Hoàn tác tự báo kết quả bằng thông báo mới; thông báo cũ không được đóng nhầm thông báo mới.
  await archive.click();
  await toast.getByRole("button", { name: "Hoàn tác" }).dblclick();
  await expect(toast).toHaveText("Đã hoàn tác 1 lần.");

  await archive.click();
  const view = page.viewportSize();
  const rect = await box(toast);
  // A20 `.toast`: cách đáy 46 px, giữa cửa sổ, rộng nhất 640 px.
  expect(rect.y + rect.height).toBeCloseTo(view.height - 46, 0);
  expect(rect.x + rect.width / 2).toBeCloseTo(view.width / 2, 0);
  expect(rect.width).toBeLessThanOrEqual(640);
  await toast.getByRole("button", { name: "Xem trong Lưu trữ" }).click();
  await expect(toast).toHaveCount(0);
});

test("the view button takes its own label and falls back to the archive one", async ({
  page,
}) => {
  await page.goto("/#/p/demo-tool");
  await expect(page.locator("[data-feature-frame]")).toBeVisible();
  const toast = page.locator("[data-toast]");
  for (const [viewLabel, shown] of [
    ["Xem ý vừa ghi", "Xem ý vừa ghi"],
    [undefined, "Xem trong Lưu trữ"],
  ]) {
    await page.evaluate(async (label) => {
      const { showToast } = await import("/src/lib/shell/toast.ts");
      showToast({ message: "Đã lưu", viewLabel: label, onview() {} });
    }, viewLabel);
    await expect(toast.getByRole("button")).toHaveText([shown]);
    await toast.getByRole("button").click();
    await expect(toast).toHaveCount(0);
  }
});

test("a toast reports its end once, after the work of its buttons", async ({
  page,
}) => {
  await page.clock.install();
  await page.goto("/#/p/demo-tool");
  const life = PARAMS.cua_so.thong_bao_tu_an;
  const toast = page.locator("[data-toast]");
  // Vite trả đúng mô-đun mà app đang dùng để vẽ thông báo.
  const show = (name) =>
    page.evaluate(async (label) => {
      const { showToast } = await import("/src/lib/shell/toast.ts");
      const log = (globalThis.toastLog ??= []);
      globalThis.lastToast = showToast({
        message: label,
        onundo: () => log.push(`${label} undo`),
        onview: () => log.push(`${label} view`),
        onclose: () => log.push(`${label} close`),
      });
    }, name);
  const log = () => page.evaluate(() => globalThis.toastLog);

  await show("a");
  await toast.getByRole("button", { name: "Hoàn tác" }).click();
  await expect.poll(log).toEqual(["a undo", "a close"]);
  await show("b");
  await toast.getByRole("button", { name: "Xem trong Lưu trữ" }).click();
  await expect.poll(log).toEqual(["a undo", "a close", "b view", "b close"]);

  await page.evaluate(() => (globalThis.toastLog.length = 0));
  await show("c");
  await show("d");
  await expect(toast).toContainText("d");
  expect(await log()).toEqual(["c close"]);
  await page.clock.runFor(life * 2);
  await expect(toast).toHaveCount(0);
  expect(await log()).toEqual(["c close", "d close"]);

  await show("e");
  await page.evaluate(async () => {
    const { dismissToast } = await import("/src/lib/shell/toast.ts");
    dismissToast(globalThis.lastToast);
    dismissToast(globalThis.lastToast);
  });
  await expect(toast).toHaveCount(0);
  await page.clock.runFor(life * 2);
  expect(await log()).toEqual(["c close", "d close", "e close"]);
});
