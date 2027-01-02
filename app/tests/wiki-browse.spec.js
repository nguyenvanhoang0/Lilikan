// nhóm: wiki-browse
import { expect, test } from "@playwright/test";
import { pageTop, scrollPageTo } from "./support/page-scroll.js";
import {
  applicableGroups,
  filterRows,
} from "../src/lib/features/wiki-browse/browse.ts";

// Danh sách và trang hồ sơ Wiki trên dữ liệu mẫu (phiếu P-B65).

const SAU = "00000000-0000-0000-0000-000000000022";
const WHARF = "00000000-0000-0000-0000-000000000023";
const MERGED = "4575de41-6393-5ae5-b6b8-d988a074c2d1";
const LAMP = "6555a091-c9f6-5541-bbf7-19b165bbb147";

const list = (page) => page.getByRole("list", { name: "Hồ sơ Wiki" });
const rows = (page) => list(page).getByRole("link");
const names = (page) => list(page).locator("[data-profile-name]");
const search = (page) =>
  page.getByRole("textbox", { name: "Tìm theo tên hoặc nội dung" });
const group = (page, name) => page.getByRole("region", { name, exact: true });
const add = (page) => page.getByRole("group", { name: "Thêm nội dung" });
const frame = (page) => page.locator("[data-feature-frame]");

async function choose(page, dropdown, option) {
  await page
    .getByRole("combobox", { name: new RegExp(`^${dropdown}`) })
    .click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

async function openList(page, query = "") {
  await page.goto(`/#/p/wiki-sample${query}`);
  await expect(frame(page)).toBeVisible();
}

async function openProfile(page, id, extra = "") {
  await page.goto(`/#/p/wiki-profile-sample?id=${id}${extra}`);
  await expect(frame(page)).toBeVisible();
}

test("finds a merged name, opens the kept profile and comes back to the same list", async ({
  page,
}) => {
  await openList(page);
  await expect(names(page)).toHaveText([
    "Bến Gió",
    "Cha Hạnh",
    "Châu Hải Đông",
    "Đèn bão",
    "Gió chướng",
    "Hạnh",
    "Làng Hạ",
    "Mẹ Hạnh",
    "Ông Sáu",
  ]);
  await choose(page, "Loại", "Nhân vật");
  await expect(names(page)).toHaveText([
    "Cha Hạnh",
    "Hạnh",
    "Mẹ Hạnh",
    "Ông Sáu",
  ]);
  await search(page).fill("sau");
  await expect(names(page)).toHaveText(["Ông Sáu"]);
  await expect(rows(page)).toContainText("Sáu lái đò (đã gộp)");
  await expect(rows(page)).toContainText("Mùa gió chướng");
  await search(page).fill("Sáu");
  await expect(names(page)).toHaveText(["Ông Sáu"]);
  await expect(rows(page)).toContainText("Sáu lái đò (đã gộp)");

  await rows(page).click();
  await expect(
    page.getByRole("heading", { level: 1, name: "Ông Sáu" }),
  ).toBeVisible();
  await expect(group(page, "Tổng quan")).toContainText(
    "Người giữ chuyến đò cuối ngày.",
  );
  await expect(group(page, "Tính cách và động cơ")).toBeVisible();
  await expect(group(page, "Nguồn và ghi chú")).toBeVisible();
  // Nhóm trống nằm trong dòng thêm; Ai biết gì tắt và Quan hệ không có lệnh sửa ở màn này.
  await expect(page.getByRole("region")).toHaveCount(3);
  await expect(add(page).getByRole("button")).toHaveText([
    "+ Tình trạng",
    "+ Chỉ số và năng lực",
    "+ Hành trình và dấu vết",
  ]);

  await page.getByRole("button", { name: "Quay lại" }).click();
  await expect(page).toHaveURL(/#\/p\/wiki-sample$/);
  await expect(search(page)).toHaveValue("Sáu");
  await expect(names(page)).toHaveText(["Ông Sáu"]);
  await expect(page.getByRole("combobox", { name: /^Loại/ })).toContainText(
    "Nhân vật",
  );
  await expect(rows(page)).toBeFocused();
});

test("matches an alias without its accents", async ({ page }) => {
  await openList(page);
  await search(page).fill("gio mua");
  await expect(names(page)).toHaveText(["Gió chướng"]);
  await expect(rows(page)).toContainText("gió mùa ngoài cửa biển");
  await search(page).fill("LAI DO");
  await expect(names(page)).toHaveText(["Ông Sáu"]);
  await expect(rows(page)).toContainText("ông lái đò, Sáu lái đò (đã gộp)");
});

test("a merged address points to the kept profile", async ({ page }) => {
  await openProfile(page, MERGED);
  await expect(page.getByText("Đã gộp vào Ông Sáu")).toBeVisible();
  await page.getByRole("link", { name: "Mở Ông Sáu" }).click();
  await expect(page).toHaveURL(new RegExp(`id=${SAU}$`));
  await expect(
    page.getByRole("heading", { level: 1, name: "Ông Sáu" }),
  ).toBeVisible();
});

test("an unknown or missing address says so and leads back", async ({
  page,
}) => {
  for (const query of ["?id=unknown", ""]) {
    await page.goto(`/#/p/wiki-profile-sample${query}`);
    await expect(page.getByText("Không tìm thấy hồ sơ này.")).toBeVisible();
    await expect(page.getByRole("button", { name: "Quay lại" })).toBeVisible();
  }
});

test("filters by source and by an author-made type", async ({ page }) => {
  await openList(page);
  await choose(page, "Nguồn", "Riêng");
  await expect(names(page)).toHaveText([
    "Bến Gió",
    "Cha Hạnh",
    "Châu Hải Đông",
    "Hạnh",
    "Làng Hạ",
    "Mẹ Hạnh",
    "Ông Sáu",
  ]);
  await choose(page, "Nguồn", "Dùng chung");
  await expect(names(page)).toHaveText(["Đèn bão", "Gió chướng"]);
  await choose(page, "Nguồn", "Mọi nguồn");
  await choose(page, "Loại", "Hiện tượng thiên nhiên");
  await expect(names(page)).toHaveText(["Gió chướng"]);
  // Hồ sơ hai loại vẫn khớp với loại dựng sẵn của nó.
  await choose(page, "Loại", "Thuật ngữ");
  await expect(names(page)).toHaveText(["Gió chướng"]);
});

test("a hidden type leaves the type filter", async ({ page }) => {
  await openList(page);
  await page.getByRole("combobox", { name: /^Loại/ }).click();
  await expect(page.getByRole("option")).toHaveText([
    "Mọi loại",
    "Nhân vật",
    "Sinh vật",
    "Vật phẩm",
    "Địa điểm",
    "Tổ chức",
    "Thuật ngữ",
    "Hệ thống, quy tắc",
    "Hiện tượng thiên nhiên",
  ]);
  const { typeOptions } =
    await import("../src/lib/features/wiki-browse/browse.ts");
  expect(
    typeOptions([
      { type_code: "item", name: "Vật phẩm", hidden: true },
      { type_code: "place", name: "Địa điểm", hidden: false },
    ]).map(({ type_code }) => type_code),
  ).toEqual(["place"]);
});

test("a place shows its geography inside the status group", async ({
  page,
}) => {
  await openProfile(page, WHARF);
  await expect(
    group(page, "Tình trạng").getByRole("heading", {
      name: "Vị trí và địa lý",
    }),
  ).toBeVisible();
  // Địa điểm không có mục lưu nào của hai nhóm này nên không được mời thêm.
  await expect(add(page)).not.toContainText("Tính cách và động cơ");
  await expect(add(page)).not.toContainText("Chỉ số và năng lực");
});

test("groups follow the section catalog", () => {
  const sections = [
    { section_code: "overview", name: "Tổng quan", applies_to: ["*"] },
    { section_code: "status", name: "Tình trạng", applies_to: ["place"] },
    { section_code: "habitat", name: "Tập tính", applies_to: ["creature"] },
  ];
  const codes = (types) =>
    applicableGroups(sections, types).map((entry) => [
      entry.code,
      entry.sections.map(({ section_code }) => section_code),
    ]);
  expect(codes(["term"])).toEqual([["overview", ["overview"]]]);
  expect(codes(["term", "creature"])).toEqual([
    ["overview", ["overview"]],
    ["status", ["habitat"]],
  ]);
});

test("a blank query matches everything without listing other names", () => {
  const row = {
    id: "1",
    title: "Ông Sáu",
    types: ["character"],
    summary: "",
    updated_utc_ms: 0,
    source: { kind: "shared" },
    other_names: [{ text: "ông lái đò", merged: false }],
    tags: [],
  };
  const filter = { query: "  ", type: "", source: "", tag: "" };
  expect(filterRows([row], filter)).toEqual([{ row, matched: [] }]);
});

test("a quote stays on one line until opened", async ({ page }) => {
  await openProfile(page, SAU);
  const toggle = page.getByRole("button", { name: /Xem trích dẫn · Bến Gió/ });
  const quote = page.locator("blockquote");
  await expect(quote).toHaveCount(0);
  const closed = await toggle.boundingBox();
  await toggle.click();
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  // Mở ra chỉ xoay mũi tên, nút giữ nguyên cỡ.
  expect(await toggle.boundingBox()).toEqual(closed);
  await expect(quote).toContainText("Hồ sơ Bến Gió");
  await toggle.click();
  await expect(quote).toHaveCount(0);
});

test("300 profiles page through and keep a Telex composition whole", async ({
  page,
}) => {
  await openList(page, "?state=many");
  const pager = page.getByRole("navigation", { name: "Trang hồ sơ" });
  await expect(pager).toContainText("1–24 trong 300 hồ sơ");
  await pager.getByRole("button", { name: "13" }).click();
  await expect(rows(page)).toHaveCount(12);

  await search(page).focus();
  const client = await page.context().newCDPSession(page);
  for (const text of ["s", "sa", "sá", "sáu"]) {
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
    await expect(search(page)).toHaveValue(text);
    // Đang ghép thì danh sách đứng yên.
    await expect(rows(page)).toHaveCount(12);
  }
  await search(page).dispatchEvent("keydown", {
    key: "Enter",
    isComposing: true,
    bubbles: true,
  });
  await expect(page).toHaveURL(/#\/p\/wiki-sample\?state=many$/);
  await client.send("Input.insertText", { text: "Sáu" });
  await expect(search(page)).toHaveValue("Sáu");
  await expect(names(page)).toHaveText(["Ông Sáu"]);
});

test("coming back keeps the page and the opened row in place", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openList(page, "?state=many");
  await page
    .getByRole("navigation", { name: "Trang hồ sơ" })
    .getByRole("button", { name: "2", exact: true })
    .click();
  const row = rows(page).nth(20);
  const name = await names(page).nth(20).textContent();
  await row.scrollIntoViewIfNeeded();
  const before = await row.boundingBox();
  await row.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(name);
  await expect(page.getByRole("heading", { level: 1 })).toBeInViewport();
  // Đổi bề rộng lúc đang ở hồ sơ: hàng vẫn về đúng khoảng cách với đỉnh khung nhìn.
  await page.setViewportSize({ width: 1100, height: 900 });
  await page.getByRole("button", { name: "Quay lại" }).click();
  await expect(rows(page).nth(20)).toBeFocused();
  await expect(names(page).nth(20)).toHaveText(name);
  const after = await rows(page).nth(20).boundingBox();
  expect(Math.abs(after.y - before.y)).toBeLessThanOrEqual(1);
});

test("each situation shows its own sentence", async ({ page }) => {
  const cases = [
    ["first", "Chưa có hồ sơ nào."],
    ["loading", "Đang đọc hồ sơ…"],
    ["off", "Wiki đang tắt."],
    ["no_match", "Không có hồ sơ khớp."],
  ];
  for (const [state, sentence] of cases) {
    await openList(page, `?state=${state}`);
    await expect(frame(page).getByText(sentence)).toBeVisible();
    await expect(rows(page)).toHaveCount(0);
  }
  await expect(
    page.getByRole("button", { name: "+ Tạo hồ sơ" }).last(),
  ).toBeEnabled();
  await openList(page, "?state=busy");
  await expect(frame(page).getByRole("status").first()).toContainText("bận");
  await expect(rows(page)).toHaveCount(9);
  for (const [state, sentence] of cases.slice(1, 3)) {
    await openProfile(page, SAU, `&state=${state}`);
    await expect(frame(page).getByText(sentence)).toBeVisible();
    await expect(page.getByRole("region")).toHaveCount(0);
  }
});

test("a query without a match offers to create a profile", async ({ page }) => {
  await openList(page);
  await search(page).fill("zzz");
  await expect(page.getByText("Không có hồ sơ khớp.")).toBeVisible();
  await expect(search(page)).toHaveValue("zzz");
});

test("read only dims every write command and still opens profiles", async ({
  page,
}) => {
  await openList(page, "?state=read_only");
  await expect(frame(page)).toContainText("chỉ đọc");
  await expect(
    page.getByRole("button", { name: "+ Tạo hồ sơ" }),
  ).toBeDisabled();
  await rows(page).filter({ hasText: "Đèn bão" }).click();
  await expect(
    page.getByRole("heading", { level: 1, name: "Đèn bão" }),
  ).toBeVisible();
  await expect(frame(page)).toContainText("chỉ đọc");
  for (const button of await add(page).getByRole("button").all())
    await expect(button).toBeDisabled();
  await page.getByRole("button", { name: "Lệnh của hồ sơ" }).click();
  const items = page.getByRole("menuitem");
  await expect(items).toHaveText([
    "Sửa",
    "Đổi tên…",
    "Gộp với hồ sơ khác…",
    "Lưu trữ…",
  ]);
  for (const item of await items.all()) await expect(item).toBeDisabled();
});

test("Escape gives focus back to the button that opened the menu", async ({
  page,
}) => {
  await openProfile(page, LAMP);
  const more = page.getByRole("button", { name: "Lệnh của hồ sơ" });
  await more.click();
  await expect(page.getByRole("menuitem").first()).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(more).toBeFocused();
  await openList(page);
  for (const name of [/^Loại/, /^Nguồn/]) {
    const dropdown = page.getByRole("combobox", { name });
    await dropdown.click();
    await expect(page.getByRole("listbox")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dropdown).toBeFocused();
  }
});

test("the title bar sticks while a profile scrolls", async ({ page }) => {
  await page.setViewportSize({ width: 1100, height: 360 });
  await openProfile(page, SAU);
  const heading = page.getByRole("heading", { level: 1 });
  await scrollPageTo(page, 100_000);
  await expect.poll(() => pageTop(page)).toBeGreaterThan(100);
  await expect(heading).toBeInViewport({ ratio: 1 });
});

test("profile density and target sizes stay within budget", async ({
  page,
}) => {
  const measure = () =>
    frame(page).evaluate((root) => {
      const controls = [
        ...root.querySelectorAll("a, button, input, [role=combobox]"),
      ].filter((node) => node.checkVisibility());
      return {
        controls: controls.length,
        characters: root.innerText.length,
        small: controls
          .filter((node) => {
            const { width, height } = node.getBoundingClientRect();
            return width < 24 || height < 24;
          })
          .map((node) => node.outerHTML),
        overflow:
          document.querySelector("[data-scroll-pane]").scrollWidth -
          document.querySelector("[data-scroll-pane]").clientWidth,
      };
    });
  await page.setViewportSize({ width: 1440, height: 900 });
  for (const id of [SAU, WHARF, LAMP]) {
    await openProfile(page, id);
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    const size = await measure();
    expect(size.controls).toBeLessThanOrEqual(70);
    expect(size.characters).toBeLessThanOrEqual(2000);
    expect(size.small).toEqual([]);
  }
  await page.setViewportSize({ width: 1100, height: 900 });
  await openProfile(page, SAU);
  expect((await measure()).overflow).toBe(0);
  await openList(page, "?state=many");
  await expect(rows(page)).toHaveCount(24);
  const listSize = await measure();
  expect(listSize.overflow).toBe(0);
  expect(listSize.small).toEqual([]);
});
