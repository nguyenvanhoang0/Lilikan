// nhóm: timeline
import { expect, test } from "@playwright/test";

// Tab Timeline và cột Arc trên dữ liệu mẫu (phiếu P-B70).

const READ_ONLY = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";
const REVERSED = "Chương cuối phải ở sau hoặc trùng Chương đầu.";
const PLANNED_IN_VOLUME = [
  "Đêm trước khi đi",
  "Chờ nước xuống",
  "Gặp ông lái đò",
  "Nước dâng dưới cầu",
  "Lời hẹn ở bến",
  "Đèn tắt bên sông",
];
const UNALLOCATED = ["Tiếng còi ngoài cửa biển", "Chuyện cũ trong quán"];
const ARCS = [
  "Mùa nước nổi",
  "Lá thư của cha",
  "Con nước ròng",
  "Lá thư cha để lại",
  "Chuyện người đi biển",
  "Ngày trở về",
];

const frame = (page) => page.locator('[data-feature-frame="tab"]');
const main = (page) => page.locator("[data-timeline-main]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const group = (page, kind) => page.locator(`[data-group="${kind}"]`);
const chapters = (scope) => scope.locator("[data-chapter]");
const scenes = (scope) => scope.locator("[data-scene]");
const names = (rows) => rows.locator("b");
const scene = (page, name) => scenes(page).filter({ hasText: name });
const sceneMenu = (page, name) => button(page, `Lệnh cho cảnh ${name}`);
const column = (page) => page.locator("[data-arc-column]");
const arcs = (page) => column(page).locator("[data-arc]");
const arc = (page, name) =>
  arcs(page).filter({ has: page.getByText(name, { exact: true }) });
const dialog = (page) => page.getByRole("dialog");
const field = (page, name) =>
  dialog(page).getByRole("textbox", { name, exact: true });
const members = (page) => page.locator("[data-arc-members] li");
const toast = (page) => page.locator("[data-toast]");
const timelineMenu = (page) => button(page, "Thêm lệnh của Timeline");
const mapBar = (page) => page.getByRole("button", { name: /^Bản đồ Chương/ });
const marked = (page) =>
  page.locator("[data-chapter], [data-scene]").filter({
    has: page.locator("[data-arc-mark]"),
  });

async function open(page, query = "") {
  await page.goto(`/#/p/timeline-sample${query ? `?${query}` : ""}`);
  await expect(main(page)).toBeVisible();
}

async function openArcs(page, query = "") {
  await open(page, query);
  await timelineMenu(page).click();
  await page.getByRole("menuitem", { name: "Arc…" }).click();
  await expect(column(page)).toBeVisible();
}

async function choose(page, scope, name, option) {
  await scope.getByRole("combobox", { name, exact: true }).click();
  await page.getByRole("option", { name: option }).first().click();
}

async function arcCommand(page, name, command) {
  await button(page, `Lệnh cho Arc ${name}`).click();
  await page.getByRole("menuitem", { name: command }).click();
  await expect(dialog(page)).toBeVisible();
}

async function createArc(page, name, from, to) {
  await button(column(page), "Arc").click();
  await field(page, "Tên Arc").fill(name);
  if (from) await choose(page, dialog(page), "Từ Chương", from);
  if (to) await choose(page, dialog(page), "Đến Chương", to);
  await button(dialog(page), "Lưu Arc").click();
  await expect(dialog(page)).toBeHidden();
}

// Enter đang ghép chữ: trình duyệt báo `isComposing`, không phải phím gửi hộp.
const composingKey = (locator, key) =>
  locator.evaluate(
    (element, name) =>
      element.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: name,
          keyCode: 229,
          isComposing: true,
          bubbles: true,
          cancelable: true,
        }),
      ),
    key,
  );

test.describe("timeline list", () => {
  test("plans a scene, renames another and marks a new arc", async ({
    page,
  }) => {
    await open(page);
    const second = group(page, "volume").last();
    await expect(second.locator("h2")).toHaveText("Quyển 2");
    await expect(chapters(second)).toHaveCount(8);
    await expect(names(scenes(second))).toHaveText(PLANNED_IN_VOLUME);
    await expect(names(scenes(group(page, "unallocated")))).toHaveText(
      UNALLOCATED,
    );
    // Nhóm Chưa phân bổ ở cuối trang; cảnh nằm sau Chương cuối của Quyển.
    await expect(page.locator("[data-group]").last()).toHaveAttribute(
      "data-group",
      "unallocated",
    );
    await expect(second.locator("li").nth(7)).toContainText("Chương 14");
    await expect(scene(page, "Chờ nước xuống")).toContainText("Dự kiến");

    await button(main(page), "Cảnh dự kiến").click();
    await field(page, "Tên").fill("  Trả lại lá thư ");
    await button(dialog(page), "Thêm cảnh").click();
    await expect(names(scenes(group(page, "unallocated")))).toHaveText([
      ...UNALLOCATED,
      "Trả lại lá thư",
    ]);
    await expect(sceneMenu(page, "Trả lại lá thư")).toBeFocused();

    await sceneMenu(page, "Chờ nước xuống").click();
    await page.getByRole("menuitem", { name: "Sửa cảnh…" }).click();
    await field(page, "Tên").fill("Chờ con nước");
    await button(dialog(page), "Lưu cảnh").click();
    await expect(names(scenes(second)).nth(1)).toHaveText("Chờ con nước");

    await timelineMenu(page).click();
    await page.getByRole("menuitem", { name: "Arc…" }).click();
    await createArc(page, "Chờ con nước lớn", /^Chương 12 /, /^Chương 14 /);
    await expect(toast(page)).toContainText("Đã tạo Arc «Chờ con nước lớn».");
    await expect(names(marked(page))).toHaveText([
      /^Chương 12 /,
      /^Chương 13 /,
      /^Chương 14 /,
    ]);
    await expect(marked(page).first()).toContainText(
      "Thuộc Arc Chờ con nước lớn",
    );
    await expect(arc(page, "Chờ con nước lớn")).toContainText(
      "Chương 12–14 · Quyển 2",
    );
  });

  test("interleaved volumes keep the narrative order", async ({ page }) => {
    await open(page, "case=interleaved");
    await expect(names(chapters(page))).toHaveText([
      "Bên kia mùa nước lớn",
      ...Array.from({ length: 14 }, (_, index) =>
        RegExp(`^Chương ${index + 1} `),
      ),
    ]);
    await expect(names(scenes(page))).toHaveText([
      ...PLANNED_IN_VOLUME,
      ...UNALLOCATED,
    ]);
  });

  test("archives a scene from Shift+F10 and restores it", async ({ page }) => {
    await open(page);
    await sceneMenu(page, "Gặp ông lái đò").focus();
    await page.keyboard.press("Shift+F10");
    await page.getByRole("menuitem", { name: "Xóa cảnh…" }).click();
    await expect(dialog(page)).toContainText("Cảnh vào Lưu trữ");
    await button(dialog(page), "Xóa cảnh").click();
    await expect(scene(page, "Gặp ông lái đò")).toHaveCount(0);
    await expect(sceneMenu(page, "Nước dâng dưới cầu")).toBeFocused();
    await button(toast(page), "Hoàn tác").click();
    await expect(names(scenes(group(page, "volume").last()))).toHaveText(
      PLANNED_IN_VOLUME,
    );
  });

  test("right click opens the same menu", async ({ page }) => {
    await open(page);
    await scene(page, "Lời hẹn ở bến").locator("b").click({ button: "right" });
    await page.getByRole("menuitem", { name: "Sửa cảnh…" }).click();
    await expect(field(page, "Tên")).toHaveValue("Lời hẹn ở bến");
    await expect(field(page, "Tóm tắt")).toHaveValue(
      "Hạnh mở bức thư trước khi trời sáng.",
    );
  });

  test("the map jumps to a chapter and moves focus there", async ({ page }) => {
    await open(page, "state=many");
    await expect(page.locator("[data-chapter-map]")).toHaveCount(0);
    await expect(mapBar(page)).toContainText("500 Chương");
    await mapBar(page).click();
    await page.getByRole("button", { name: /^Chương 400 / }).click();
    const row = chapters(page).filter({ hasText: "Chương 400 " });
    await expect(row).toBeFocused();
    await expect(row).toBeInViewport();
  });

  test("the map pans both ways without picking a chapter", async ({ page }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    await open(page, "state=many");
    await mapBar(page).click();
    const map = page.locator("[data-chapter-map]");
    const box = await map.boundingBox();
    await page.mouse.move(box.x + 300, box.y + 150);
    await page.mouse.down();
    await page.mouse.move(box.x + 200, box.y + 90, { steps: 4 });
    await page.mouse.up();
    expect(await map.evaluate((el) => [el.scrollLeft, el.scrollTop])).toEqual([
      100, 60,
    ]);
    await expect(page.locator("[data-chapter]:focus")).toHaveCount(0);
    // Ngay sau khi kéo, phím Enter và bấm chuột vẫn tới Chương.
    await map.getByRole("button", { name: /^Chương 99 / }).press("Enter");
    await expect(page.locator("[data-chapter]:focus")).toContainText(
      "Chương 99 ",
    );
    await map.getByRole("button", { name: /^Chương 100 / }).click();
    await expect(page.locator("[data-chapter]:focus")).toHaveCount(1);
  });
});

test.describe("arcs", () => {
  test("arcs follow their first member and keep that order in a volume", async ({
    page,
  }) => {
    await openArcs(page);
    await expect(names(arcs(page))).toHaveText(ARCS);
    await expect(arc(page, "Lá thư của cha")).toContainText("2 Chương");
    await expect(arc(page, "Lá thư cha để lại")).toContainText("3 cảnh");
    await choose(page, column(page), "Phạm vi xem", "Quyển 2");
    await expect(names(arcs(page))).toHaveText(ARCS.slice(1, 4));
  });

  test("a crossing arc shows whole, then only its part of the volume", async ({
    page,
  }) => {
    await openArcs(page);
    await createArc(page, "Qua mùa", /^Chương 5 /, /^Chương 8 /);
    await expect(arc(page, "Qua mùa")).toContainText(
      "Chương 5–8 · Qua 2 Quyển",
    );
    await expect(marked(page)).toHaveCount(4);
    await choose(page, column(page), "Phạm vi xem", "Quyển 2");
    await expect(arc(page, "Qua mùa")).toContainText("Chương 7–8 · Quyển 2");
    await expect(names(marked(page))).toHaveText([/^Chương 7 /, /^Chương 8 /]);
  });

  test("archiving an arc keeps chapters and scenes; undo brings it back", async ({
    page,
  }) => {
    await openArcs(page);
    await button(arc(page, "Lá thư của cha"), /^Lá thư của cha/).click();
    await expect(marked(page)).toHaveCount(2);
    await arcCommand(page, "Lá thư của cha", "Xóa Arc…");
    await expect(dialog(page)).toContainText(
      "Arc vào Lưu trữ. Chương và cảnh giữ nguyên.",
    );
    await expect(dialog(page)).toContainText("Thuộc Arc: 2 Chương");
    await button(dialog(page), "Xóa Arc").click();
    await expect(arcs(page)).toHaveCount(5);
    await expect(marked(page)).toHaveCount(0);
    await expect(chapters(page)).toHaveCount(15);
    await expect(scenes(page)).toHaveCount(8);
    await button(toast(page), "Hoàn tác").click();
    await expect(names(arcs(page))).toHaveText(ARCS);
    await expect(names(marked(page))).toHaveText([
      /^Chương 12 /,
      /^Chương 14 /,
    ]);
  });

  test("renaming keeps scattered members; removing drops only one", async ({
    page,
  }) => {
    await openArcs(page);
    await arcCommand(page, "Lá thư của cha", "Sửa Arc…");
    await expect(members(page)).toHaveCount(2);
    await field(page, "Tên Arc").fill("Lá thư gửi con");
    await button(dialog(page), "Lưu Arc").click();
    await expect(names(marked(page))).toHaveText([
      /^Chương 12 /,
      /^Chương 14 /,
    ]);

    await arcCommand(page, "Lá thư cha để lại", "Sửa Arc…");
    await expect(members(page)).toHaveText([
      /Đêm trước khi đi/,
      /Gặp ông lái đò/,
      /Lời hẹn ở bến/,
    ]);
    await button(dialog(page), "Gỡ Cảnh · Gặp ông lái đò").click();
    await expect(button(dialog(page), "Gỡ Cảnh · Lời hẹn ở bến")).toBeFocused();
    await button(dialog(page), "Lưu Arc").click();
    await expect(names(marked(page))).toHaveText([
      "Đêm trước khi đi",
      "Lời hẹn ở bến",
    ]);
  });

  test("an empty arc made inside a volume scope stays in view", async ({
    page,
  }) => {
    await openArcs(page);
    await choose(page, column(page), "Phạm vi xem", "Quyển 2");
    await createArc(page, "Chưa rõ đường về");
    await expect(arcs(page)).toHaveCount(7);
    await expect(arc(page, "Chưa rõ đường về")).toBeInViewport();
    await expect(arc(page, "Chưa rõ đường về")).toContainText(
      "Chưa có thành viên",
    );
  });

  test("a reversed range is reported in place and not saved", async ({
    page,
  }) => {
    await openArcs(page);
    await button(column(page), "Arc").click();
    await field(page, "Tên Arc").fill("Ngược");
    const from = dialog(page).getByRole("combobox", { name: "Từ Chương" });
    const to = dialog(page).getByRole("combobox", { name: "Đến Chương" });
    await choose(page, dialog(page), "Từ Chương", /^Chương 12 /);
    await expect(to).toContainText("Chương 12");
    await choose(page, dialog(page), "Đến Chương", /^Chương 11 /);
    await expect(dialog(page).getByRole("alert")).toHaveText(REVERSED);
    await field(page, "Tên Arc").press("Enter");
    await expect(button(dialog(page), "Lưu Arc")).toBeDisabled();
    await expect(from).toContainText("Chương 12");
    await expect(to).toContainText("Chương 11");
    await expect(arcs(page)).toHaveCount(6);
  });

  test("search ignores marks and says when nothing matches", async ({
    page,
  }) => {
    await openArcs(page);
    const search = column(page).getByRole("searchbox", { name: "Tìm Arc" });
    await search.fill("nuoc");
    await expect(names(arcs(page))).toHaveText([
      "Mùa nước nổi",
      "Con nước ròng",
    ]);
    await search.fill("không có");
    await expect(column(page).getByRole("status")).toContainText(
      "Không có Arc nào khớp.",
    );
  });

  test("a saved arc stays in view while a search is typed", async ({
    page,
  }) => {
    await openArcs(page);
    const search = column(page).getByRole("searchbox", { name: "Tìm Arc" });
    await search.fill("nuoc");
    await arcCommand(page, "Con nước ròng", "Sửa Arc…");
    await field(page, "Tên Arc").fill("Nước ròng");
    await button(dialog(page), "Lưu Arc").click();
    // Tên mới còn khớp thì giữ chữ đang tìm.
    await expect(names(arcs(page))).toHaveText(["Mùa nước nổi", "Nước ròng"]);
    await expect(search).toHaveValue("nuoc");
    await expect(button(column(page), "Lệnh cho Arc Nước ròng")).toBeFocused();

    await arcCommand(page, "Nước ròng", "Sửa Arc…");
    await field(page, "Tên Arc").fill("Bờ xa");
    await button(dialog(page), "Lưu Arc").click();
    await expect(search).toHaveValue("");
    await expect(arcs(page)).toHaveCount(6);
    await expect(arc(page, "Bờ xa")).toBeInViewport();
    await expect(button(column(page), "Lệnh cho Arc Bờ xa")).toBeFocused();

    await search.fill("nuoc");
    await createArc(page, "Ngày gió đổi");
    await expect(search).toHaveValue("");
    await expect(arc(page, "Ngày gió đổi").locator(":focus")).toHaveCount(1);
  });

  test("renaming away from both the search and the volume keeps the arc", async ({
    page,
  }) => {
    await openArcs(page);
    await choose(page, column(page), "Phạm vi xem", "Quyển 2");
    const search = column(page).getByRole("searchbox", { name: "Tìm Arc" });
    await search.fill("nuoc");
    await arcCommand(page, "Con nước ròng", "Sửa Arc…");
    await field(page, "Tên Arc").fill("Bờ xa");
    while (
      (await dialog(page).getByRole("button", { name: /^Gỡ / }).count()) > 0
    )
      await dialog(page).getByRole("button", { name: /^Gỡ / }).first().click();
    await button(dialog(page), "Lưu Arc").click();
    await expect(arcs(page)).toHaveCount(6);
    await expect(arc(page, "Bờ xa")).toBeInViewport();
    await expect(button(column(page), "Lệnh cho Arc Bờ xa")).toBeFocused();
  });
});

test.describe("canvas details", () => {
  const color = (locator, property) =>
    locator.evaluate(
      (element, name) =>
        globalThis.getComputedStyle(element).getPropertyValue(name),
      property,
    );

  test("deleting asks with Cancel focused and a red confirm button", async ({
    page,
  }) => {
    await openArcs(page);
    const asks = [
      [sceneMenu(page, "Chờ nước xuống"), "Xóa cảnh…", "Xóa cảnh"],
      [sceneMenu(page, "Gặp ông lái đò"), "Xóa cảnh…", "Xóa cảnh"],
      [button(page, "Lệnh cho Arc Con nước ròng"), "Xóa Arc…", "Xóa Arc"],
    ];
    for (const [opener, command, confirm] of asks) {
      await opener.click();
      await expect(page.getByRole("separator")).toHaveCount(1);
      const item = page.getByRole("menuitem", { name: command });
      const red = await color(item, "color");
      await item.click();
      await expect(button(dialog(page), "Hủy")).toBeFocused();
      const go = button(dialog(page), confirm);
      expect(await color(go, "color")).toBe(red);
      expect(await color(go, "border-top-color")).toBe(red);
      await page.keyboard.press("Enter");
      await expect(dialog(page)).toBeHidden();
      await expect(opener).toBeFocused();
    }
    await expect(scenes(page)).toHaveCount(8);
    await expect(arcs(page)).toHaveCount(6);
  });

  test("more buttons carry no border, also when read only", async ({
    page,
  }) => {
    for (const query of ["", "state=read_only"]) {
      await openArcs(page, query);
      for (const opener of [
        timelineMenu(page),
        sceneMenu(page, "Chờ nước xuống"),
        button(page, "Lệnh cho Arc Con nước ròng"),
        button(column(page), "Đóng Arc"),
      ]) {
        expect(await color(opener, "border-top-width")).toBe("0px");
      }
    }
  });

  test("the range fields share one full width", async ({ page }) => {
    await openArcs(page);
    await button(column(page), "Arc").click();
    const box = (name) =>
      dialog(page).getByRole("combobox", { name, exact: true }).boundingBox();
    const name = await field(page, "Tên Arc").boundingBox();
    const before = [await box("Từ Chương"), await box("Đến Chương")];
    await choose(page, dialog(page), "Từ Chương", /^Chương 12 /);
    const after = [await box("Từ Chương"), await box("Đến Chương")];
    for (const { x, width } of [...before, ...after]) {
      expect(width).toBe(before[0].width);
      expect(x + width).toBeCloseTo(name.x + name.width, 0);
    }
  });

  test("the title is 28 px and the open chapter says so", async ({ page }) => {
    await open(page);
    const title = main(page).getByRole("heading", { level: 1 });
    expect(await color(title, "font-size")).toBe("28px");
    await expect(chapters(page).filter({ hasText: "đang viết" })).toHaveText(
      /^Chương 12 /,
    );
  });
});

test.describe("standalone timelines", () => {
  test("a standalone timeline has no chapter parts", async ({ page }) => {
    await open(page, "timeline=sample-tl-song-nuoc");
    await expect(
      page.getByRole("heading", { name: "Lịch sử vùng sông nước", level: 1 }),
    ).toBeVisible();
    await expect(page.locator("[data-timeline-place]")).toHaveText("Độc lập");
    await expect(scenes(page)).toHaveCount(9);
    await expect(page.locator("[data-group]")).toHaveCount(1);
    await expect(mapBar(page)).toHaveCount(0);
    await timelineMenu(page).click();
    await expect(page.getByRole("menuitem")).toHaveText(["Arc…"]);
    await page.getByRole("menuitem").click();
    await expect(column(page)).toContainText(
      "Arc dùng chung cho các Timeline độc lập",
    );
    await expect(column(page)).toContainText(
      "Chọn một Arc để xem các cảnh thuộc chặng.",
    );
    await expect(column(page).getByRole("combobox")).toHaveCount(0);
    await button(column(page), "Arc").click();
    await expect(dialog(page).getByRole("combobox")).toHaveCount(0);
  });

  test("an unknown timeline is reported", async ({ page }) => {
    await open(page, "timeline=missing");
    await expect(main(page)).toHaveText(
      /^\s*Không tìm thấy Timeline này\.\s*$/,
    );
    await expect(frame(page).getByRole("button")).toHaveCount(0);
  });
});

test.describe("situations", () => {
  test("a story without chapters still takes a planned scene and an arc", async ({
    page,
  }) => {
    await open(page, "state=first");
    await expect(main(page)).toContainText("Timeline này chưa có cảnh.");
    await expect(main(page)).toContainText(
      "Thêm cảnh dự kiến, hoặc bôi đoạn văn rồi chọn Tạo cảnh từ vùng chọn.",
    );
    await button(main(page), "Cảnh dự kiến").last().click();
    await field(page, "Tên").fill("Mở đầu");
    await field(page, "Tên").press("Enter");
    await expect(names(scenes(page))).toHaveText(["Mở đầu"]);
    await expect(sceneMenu(page, "Mở đầu")).toBeFocused();
    await timelineMenu(page).click();
    await page.getByRole("menuitem", { name: "Arc…" }).click();
    await expect(column(page)).toContainText("Chưa có Arc nào.");
    await createArc(page, "Chặng đầu");
    await expect(names(arcs(page))).toHaveText(["Chặng đầu"]);
  });

  test("loading keeps the toolbar and shows waiting rows", async ({ page }) => {
    await open(page, "state=loading");
    await expect(main(page).locator('[aria-busy="true"]')).toBeVisible();
    await expect(scenes(page)).toHaveCount(0);
    await expect(button(main(page), "Cảnh dự kiến")).toBeDisabled();
    await expect(timelineMenu(page)).toBeVisible();
  });

  test("off hides every command", async ({ page }) => {
    await open(page, "state=off");
    await expect(main(page)).toContainText("Timeline đang tắt ở Truyện này.");
    await expect(main(page)).toContainText(
      "Lệnh của Timeline đã ẩn. Bật lại trong Công cụ và kiểm tra.",
    );
    await expect(frame(page).getByRole("button")).toHaveCount(0);
  });

  test("read only blocks every write but still opens and reads", async ({
    page,
  }) => {
    await openArcs(page, "state=read_only");
    await expect(main(page).getByRole("status")).toHaveText(READ_ONLY);
    await expect(button(main(page), "Cảnh dự kiến")).toBeDisabled();
    await expect(button(column(page), "Arc")).toBeDisabled();
    await button(arc(page, "Mùa nước nổi"), /^Mùa nước nổi/).click();
    await expect(marked(page)).toHaveCount(3);

    const commands = page.getByRole("button", { name: /^Lệnh cho / });
    await expect(commands).toHaveCount(14);
    for (const command of await commands.all()) {
      await expect(command).toBeDisabled();
    }
    // Chuột phải và Shift+F10 không lách qua nút mờ.
    const row = scene(page, "Lời hẹn ở bến");
    await row.locator("b").click({ button: "right" });
    await row.focus();
    await page.keyboard.press("Shift+F10");
    await expect(page.getByRole("menu")).toHaveCount(0);
    await mapBar(page).click();
    await expect(page.locator("[data-chapter-map]")).toBeVisible();
  });
});

test.describe("keyboard and geometry", () => {
  test("Escape returns focus to the opener", async ({ page }) => {
    await openArcs(page);
    const menu = sceneMenu(page, "Chờ nước xuống");
    await menu.click();
    await page.keyboard.press("Escape");
    await expect(menu).toBeFocused();
    await menu.click();
    await page.getByRole("menuitem", { name: "Sửa cảnh…" }).click();
    await expect(dialog(page).locator(":focus")).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toBeHidden();
    await expect(menu).toBeFocused();

    await button(column(page), "Arc").click();
    await page.keyboard.press("Escape");
    await expect(button(column(page), "Arc")).toBeFocused();
    await button(column(page), "Đóng Arc").click();
    await expect(timelineMenu(page)).toBeFocused();
  });

  test("Enter while composing does not submit", async ({ page }) => {
    await open(page);
    await button(main(page), "Cảnh dự kiến").click();
    await field(page, "Tên").fill("Trả lại");
    // Phím bị chặn trước khi trình duyệt tự gửi hộp.
    expect(await composingKey(field(page, "Tên"), "Enter")).toBe(false);
    await composingKey(field(page, "Tên"), "Escape");
    await expect(dialog(page)).toBeVisible();
    await expect(scenes(page)).toHaveCount(8);
    await field(page, "Tên").press("Enter");
    await expect(scenes(page)).toHaveCount(9);
  });

  for (const width of [1440, 1100]) {
    test(
      `measures at ${width} px`,
      { tag: width === 1100 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await open(page);
        const controls = frame(page).locator(
          "button, input, a, textarea, [role='combobox']",
        );
        // 20 của bản thiết kế, thêm ô «Tìm cảnh» và «Thêm cảnh» ở cuối hai nhóm (phiếu P-F82).
        expect(await controls.count()).toBeLessThanOrEqual(23);
        await expect(page.locator("[data-chapter-map]")).toHaveCount(0);
        await mapBar(page).click();
        await timelineMenu(page).click();
        await page.getByRole("menuitem", { name: "Arc…" }).click();
        expect((await column(page).boundingBox()).width).toBe(300);
        const small = await controls.evaluateAll((elements) =>
          elements
            .map((element) => element.getBoundingClientRect())
            .filter(({ width: w, height: h }) => w < 24 || h < 24)
            .map(({ width: w, height: h }) => `${w}×${h}`),
        );
        expect(small).toEqual([]);
        const overflow = await page.evaluate(
          () =>
            document.querySelector("[data-scroll-pane]").scrollWidth -
            document.querySelector("[data-scroll-pane]").clientWidth,
        );
        expect(overflow).toBeLessThanOrEqual(0);
      },
    );
  }
});
