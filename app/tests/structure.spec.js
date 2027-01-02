// nhóm: structure
import { expect, test } from "@playwright/test";

// Dời, gom Chương và thứ tự kể ở trang Quyển, trang Truyện, trên dữ liệu mẫu (phiếu P-B79).

const BRIDGE = "00000000-0000-0000-0000-000000000013";
const VOLUME_1 = "b7900000-0000-4000-8001-000000000001";

const rows = (page) => page.locator("[data-chapter]");
const row = (page, title) => rows(page).filter({ hasText: title });
const more = (page, title) => row(page, title).locator("[data-more] button");
const label = (page, title) => row(page, title).locator("[data-stage] button");
const number = (page, title) => row(page, title).locator(".number");
const dialog = (page) => page.getByRole("dialog");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const field = (page, name) =>
  dialog(page).getByRole("combobox", { name, exact: true });
const shifted = (page) =>
  dialog(page).getByRole("button", { name: /Chương khác đổi số$/ });
const toast = (page) => page.locator("[data-toast]");
const undo = (page) =>
  toast(page).getByRole("button", { name: "Hoàn tác" }).click();
const gather = (page) => page.getByRole("button", { name: "Gom vào Quyển…" });
const outside = (page) =>
  page.getByRole("region", { name: "Chương ngoài Quyển" });
const volumes = (page) =>
  page.getByRole("list", { name: "Quyển", exact: true });
const item = (page, name) =>
  page.getByRole(
    /^(Dự|Đang|Xong|Đã|Sẵn)/.test(name) ? "menuitemradio" : "menuitem",
    { name, exact: true },
  );

async function open(page, query = "", view = "structure-volume") {
  await page.goto(`/#/p/${view}${query}`);
  await expect(page.locator("[data-feature-frame]")).toBeVisible();
}
const openStory = (page, query) => open(page, query, "structure-story");

async function command(page, title, name) {
  await more(page, title).click();
  await item(page, name).click();
}

async function pick(page, combo, name) {
  await field(page, combo).click();
  await page.getByRole("option", { name }).click();
}

async function setStage(page, title, name) {
  await label(page, title).click();
  await item(page, name).click();
}

// Tạo Quyển 3 chưa đặt tên bằng cách gom hai Chương 32, 33 ngoài Quyển.
async function gatherIntoNewVolume(page) {
  await openStory(page);
  await gather(page).click();
  await pick(page, "Quyển", /Quyển mới/);
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Gom 2 Chương").click();
  await expect(dialog(page)).toHaveCount(0);
}

async function moveBridge(page) {
  await command(page, "Cầu Bến Gió", "Dời…");
  await pick(page, "Vị trí", /^Sau Chương 3 /);
  await inDialog(page, "Tiếp").click();
}

test("moves chapter 12 after chapter 3 of volume 1, writes only at step 2, then undoes", async ({
  page,
}) => {
  await open(page);
  await expect(rows(page)).toHaveCount(25);
  await command(page, "Cầu Bến Gió", "Dời…");
  await expect(dialog(page).getByRole("heading")).toHaveText(
    "Dời Chương 12 · Cầu Bến Gió",
  );
  await expect(field(page, "Quyển")).toBeFocused();
  await expect(field(page, "Quyển")).toContainText("Quyển 1 · Mùa nước nổi");
  await expect(field(page, "Vị trí")).toContainText(
    "Sau Chương 6 · Lá thư thứ nhất",
  );
  await pick(page, "Vị trí", /^Sau Chương 3 /);
  await inDialog(page, "Tiếp").click();

  await expect(dialog(page)).toContainText("Chương 12 → 4");
  await expect(dialog(page)).toContainText(
    "Quyển 1 · Mùa nước nổi, sau Chương 3 · Người lái đò",
  );
  await expect(dialog(page)).toContainText(
    "Giữ · Chương 4–6 đã đăng vẫn theo số của bản đã đăng.",
  );
  await expect(shifted(page)).toHaveText("8 Chương khác đổi số");
  await expect(shifted(page)).toHaveAttribute("aria-expanded", "false");
  await shifted(page).click();
  const list = dialog(page).locator("[data-shifted] li");
  await expect(list).toHaveCount(8);
  for (const [index, from] of [4, 5, 6, 7, 8, 9, 10, 11].entries())
    await expect(list.nth(index).locator(".number")).toHaveText(
      `${from} → ${from + 1}`,
    );
  await expect(number(page, "Cầu Bến Gió")).toHaveText("12");

  // Quay lại giữ lựa chọn.
  await inDialog(page, "Quay lại").click();
  await expect(field(page, "Quyển")).toBeFocused();
  await expect(field(page, "Vị trí")).toContainText(
    "Sau Chương 3 · Người lái đò",
  );
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Dời Chương").click();

  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText(
    "Đã dời «Cầu Bến Gió» tới Quyển 1 · Mùa nước nổi, Chương 4.",
  );
  await expect(rows(page)).toHaveCount(24);
  await expect(page.getByRole("heading", { level: 2 })).toBeFocused();
  await expect(number(page, "Lá thư gấp tư")).toHaveText("12");

  await undo(page);
  await expect(toast(page)).toContainText(
    "Đã hoàn tác. «Cầu Bến Gió» về Chương 12.",
  );
  await expect(number(page, "Cầu Bến Gió")).toHaveText("12");
  await expect(more(page, "Cầu Bến Gió")).toBeFocused();
});

test("volume 1 shows the moved chapter at its new place", async ({ page }) => {
  await open(page);
  await moveBridge(page);
  await inDialog(page, "Dời Chương").click();
  await expect(toast(page)).toBeVisible();
  await page.evaluate((id) => {
    location.hash = `#/p/structure-volume?id=${id}`;
  }, VOLUME_1);
  await expect(rows(page)).toHaveCount(7);
  await expect(rows(page).nth(3)).toHaveAttribute("data-chapter", BRIDGE);
  await expect(number(page, "Cầu Bến Gió")).toHaveText("4");
});

test("moving out of the volumes ends the story with the next number", async ({
  page,
}) => {
  await open(page);
  await command(page, "Cầu Bến Gió", "Dời…");
  await pick(page, "Quyển", /^Chương ngoài Quyển/);
  await expect(field(page, "Vị trí")).toContainText("Cuối Truyện");
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("Chương 12 → 33");
  await expect(shifted(page)).toHaveText("21 Chương khác đổi số");
  await inDialog(page, "Dời Chương").click();
  await expect(toast(page)).toContainText("tới Chương ngoài Quyển, Chương 33.");
});

test("a move into a new volume keeps its place, and undo drops the volume", async ({
  page,
}) => {
  await open(page);
  await command(page, "Cầu Bến Gió", "Dời…");
  await pick(page, "Quyển", /Quyển mới/);
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("Quyển 3 mới, giữ chỗ kể");
  await expect(dialog(page)).toContainText("Chương 12 → 12");
  await expect(dialog(page)).toContainText("Không Chương nào khác đổi số.");
  await inDialog(page, "Dời Chương").click();
  await undo(page);
  await expect(toast(page)).toContainText("và bỏ Quyển 3 mới.");
  await command(page, "Cầu Bến Gió", "Dời…");
  await field(page, "Quyển").click();
  await expect(page.getByRole("option")).toHaveCount(4);
});

test("the current place cannot be confirmed", async ({ page }) => {
  await open(page);
  await command(page, "Cầu Bến Gió", "Dời…");
  await pick(page, "Quyển", /^Quyển 2/);
  await pick(page, "Vị trí", /^Sau Chương 11 /);
  await expect(dialog(page)).toContainText("Chương đang ở đúng chỗ này.");
  await expect(inDialog(page, "Tiếp")).toBeDisabled();
});

test("double-clicking Next does not write", async ({ page }) => {
  await open(page);
  await command(page, "Cầu Bến Gió", "Dời…");
  await inDialog(page, "Tiếp").dblclick();
  await expect(inDialog(page, "Dời Chương")).toBeVisible();
  await expect(rows(page)).toHaveCount(25);
  await expect(toast(page)).toHaveCount(0);
});

test("up and down preview the order, focus follows the chapter", async ({
  page,
}) => {
  await open(page);
  await command(page, "Cầu Bến Gió", "Lên");
  await expect(dialog(page).getByRole("heading")).toHaveText(
    "Đặt Cầu Bến Gió trước Lá thư gấp tư?",
  );
  await expect(dialog(page)).toContainText("Chương 12 → 11");
  await expect(dialog(page)).toContainText("Chương 11 → 12");
  await expect(number(page, "Cầu Bến Gió")).toHaveText("12");
  await inDialog(page, "Áp thay đổi").click();
  await expect(toast(page)).toContainText(
    "Đã đổi thứ tự: Cầu Bến Gió thành Chương 11.",
  );
  await expect(rows(page).nth(4)).toHaveAttribute("data-chapter", BRIDGE);
  await expect(more(page, "Cầu Bến Gió")).toBeFocused();
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác thứ tự kể.");
  await expect(number(page, "Cầu Bến Gió")).toHaveText("12");
  await command(page, "Cầu Bến Gió", "Xuống");
  await expect(dialog(page).getByRole("heading")).toHaveText(
    "Đặt Cầu Bến Gió sau Con nước ròng?",
  );
});

test("up is dimmed on the first row and down on the last one", async ({
  page,
}) => {
  await open(page);
  for (const [title, first, last] of [
    ["Phố huyện", true, false],
    ["Gió trở mùa", false, false],
    ["Gió chướng về", false, true],
  ]) {
    await more(page, title).click();
    for (const [name, dimmed] of [
      ["Lên", first],
      ["Xuống", last],
    ]) {
      if (dimmed)
        await expect(item(page, name)).toHaveAttribute("aria-disabled", "true");
      else
        await expect(item(page, name)).not.toHaveAttribute(
          "aria-disabled",
          "true",
        );
    }
    await page.keyboard.press("Escape");
    await expect(more(page, title)).toBeFocused();
  }
});

test("right click and Shift+F10 open the commands of that row", async ({
  page,
}) => {
  await open(page);
  await row(page, "Phố huyện")
    .getByText("Phố huyện")
    .click({ button: "right" });
  await expect(
    page.getByRole("menu", { name: "Lệnh của Chương 7 · Phố huyện" }),
  ).toBeVisible();
  await expect(item(page, "Lên")).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");
  await expect(more(page, "Phố huyện")).toBeFocused();
  await label(page, "Cầu Bến Gió").focus();
  await page.keyboard.press("Shift+F10");
  await expect(
    page.getByRole("menu", { name: "Lệnh của Chương 12 · Cầu Bến Gió" }),
  ).toBeVisible();
  await item(page, "Dời…").click();
  await expect(dialog(page).getByRole("heading")).toHaveText(
    "Dời Chương 12 · Cầu Bến Gió",
  );
  await page.keyboard.press("Escape");
  await expect(label(page, "Cầu Bến Gió")).toBeFocused();
});

test.describe("dragging", () => {
  async function drag(
    page,
    from,
    to,
    { below = true, outside: away = false } = {},
  ) {
    const start = await row(page, from).locator(".name").boundingBox();
    const end = await row(page, to).boundingBox();
    await page.mouse.move(start.x + 20, start.y + 10);
    await page.mouse.down();
    await page.mouse.move(start.x + 20, start.y + 30, { steps: 3 });
    await page.mouse.move(
      away ? 2 : end.x + 60,
      end.y + end.height * (below ? 0.8 : 0.2),
      { steps: 5 },
    );
  }

  test("shows where it lands and drops into the preview", async ({ page }) => {
    await open(page);
    await drag(page, "Cầu Bến Gió", "Gió trở mùa");
    await expect(page.locator("[data-insertion]")).toHaveText(
      "Sau Chương 8 · Gió trở mùa",
    );
    await page.mouse.up();
    await expect(page.locator("[data-insertion]")).toHaveCount(0);
    await expect(dialog(page).getByRole("heading")).toHaveText(
      "Đặt Cầu Bến Gió sau Gió trở mùa?",
    );
    await expect(dialog(page)).toContainText("Chương 12 → 9");
    await expect(number(page, "Cầu Bến Gió")).toHaveText("12");
    await inDialog(page, "Áp thay đổi").click();
    await expect(number(page, "Cầu Bến Gió")).toHaveText("9");
    await expect(more(page, "Cầu Bến Gió")).toBeFocused();
  });

  test("before the first row", async ({ page }) => {
    await open(page);
    await drag(page, "Về lại bến", "Phố huyện", { below: false });
    await expect(page.locator("[data-insertion]")).toHaveText(
      "Trước Chương 7 · Phố huyện",
    );
    await page.mouse.up();
    await expect(dialog(page).getByRole("heading")).toHaveText(
      "Đặt Về lại bến trước Phố huyện?",
    );
  });

  test("outside the list, on its own place or after Escape nothing changes", async ({
    page,
  }) => {
    await open(page);
    await drag(page, "Cầu Bến Gió", "Gió trở mùa", { outside: true });
    await expect(page.locator("[data-insertion]")).toHaveCount(0);
    await page.mouse.up();
    await drag(page, "Cầu Bến Gió", "Lá thư gấp tư");
    await expect(page.locator("[data-insertion]")).toHaveCount(0);
    await page.mouse.up();
    await drag(page, "Cầu Bến Gió", "Gió trở mùa");
    await page.keyboard.press("Escape");
    await expect(page.locator("[data-insertion]")).toHaveCount(0);
    await page.mouse.up();
    await expect(dialog(page)).toHaveCount(0);
    await expect(number(page, "Cầu Bến Gió")).toHaveText("12");
  });

  test("is off in a read-only vault", async ({ page }) => {
    await open(page, "?state=read_only");
    await drag(page, "Cầu Bến Gió", "Gió trở mùa");
    await expect(page.locator("[data-insertion]")).toHaveCount(0);
    await page.mouse.up();
    await expect(dialog(page)).toHaveCount(0);
  });
});

test.describe("labels", () => {
  test("a chapter without a saved revision only takes the first two", async ({
    page,
  }) => {
    await open(page, "?pub=off");
    await label(page, "Con nước ròng").click();
    for (const name of ["Dự kiến", "Đang viết"])
      await expect(item(page, name)).not.toHaveAttribute(
        "aria-disabled",
        "true",
      );
    for (const name of ["Xong nháp", "Đã biên tập", "Sẵn sàng đăng", "Đã đăng"])
      await expect(item(page, name)).toHaveAttribute("aria-disabled", "true");
    await expect(page.getByRole("menu")).toContainText(
      "Chưa có bản đã lưu để gắn nhãn",
    );
    await item(page, "Đang viết").click();
    await expect(label(page, "Con nước ròng")).toHaveText(/Đang viết/);
    await expect(label(page, "Con nước ròng")).toBeFocused();
    await expect(toast(page)).toContainText(
      "Đã đổi nhãn Chương 13 thành Đang viết.",
    );
    await undo(page);
    await expect(label(page, "Con nước ròng")).toHaveText(/Dự kiến/);
    await expect(toast(page)).toContainText(
      "Đã hoàn tác. Nhãn Chương 13 về Dự kiến.",
    );
    await expect(label(page, "Con nước ròng")).toBeFocused();
  });

  test("publishing labels are dimmed with a reason while publishing is on", async ({
    page,
  }) => {
    await open(page);
    await label(page, "Cầu Bến Gió").click();
    for (const name of ["Sẵn sàng đăng", "Đã đăng"])
      await expect(item(page, name)).toHaveAttribute("aria-disabled", "true");
    await expect(item(page, "Đã biên tập")).not.toHaveAttribute(
      "aria-disabled",
      "true",
    );
    await expect(page.getByRole("menu")).toContainText(
      "Đăng và tiến độ ở tab Tiến độ",
    );
    await page.keyboard.press("Escape");
    await expect(label(page, "Cầu Bến Gió")).toBeFocused();
  });

  test("publishing labels apply at once while publishing is off", async ({
    page,
  }) => {
    await open(page, "?pub=off");
    await label(page, "Cầu Bến Gió").click();
    await expect(page.getByRole("menu")).not.toContainText("tab Tiến độ");
    await item(page, "Sẵn sàng đăng").click();
    await expect(label(page, "Cầu Bến Gió")).toHaveText(/Sẵn sàng đăng/);
    await setStage(page, "Cầu Bến Gió", "Đã đăng");
    await expect(label(page, "Cầu Bến Gió")).toHaveText(/Đã đăng/);
    await undo(page);
    await expect(label(page, "Cầu Bến Gió")).toHaveText(/Sẵn sàng đăng/);
  });

  // Bản mẫu lưu mỗi ngày một bản: bản 5 là 05/10, bản 7 là 07/10.
  const OLD_MARK =
    /Xong nháp ở bản lưu \S+ 05\/10\/2026, bản mới nhất là bản lưu \S+ 07\/10\/2026/;
  test("undoing draft done from the 7th save confirms the 5th again", async ({
    page,
  }) => {
    await open(page);
    const target = row(page, "Người viết thư");
    await expect(target).toContainText(OLD_MARK);
    await setStage(page, "Người viết thư", "Xong nháp");
    await expect(toast(page)).toContainText(
      /^Đã đổi nhãn Chương 9 thành Xong nháp ở bản lưu \S+ 07\/10\/2026\./,
    );
    await expect(target).not.toContainText("05/10/2026");
    await undo(page);
    await expect(target).toContainText(OLD_MARK);
    await expect(toast(page)).toContainText(
      /về Xong nháp ở bản lưu \S+ 05\/10\/2026\./,
    );
    const commands = await page.evaluate(async () => {
      const { sampleStore } =
        await import("/src/lib/features/structure/sample.ts");
      const store = sampleStore("normal", null);
      const chapter = store.structure.chapters.find(
        (entry) => entry.title === "Người viết thư",
      );
      return store.stageCommands.map((entry) => [
        entry.kind,
        entry.stage_code,
        chapter.revisions.find(
          (saved) => saved.revision_id === entry.revision_id,
        )?.saved_utc_ms,
      ]);
    });
    expect(commands).toEqual([
      ["confirm", "draft_done", Date.UTC(2026, 9, 7, 5)],
      ["confirm", "draft_done", Date.UTC(2026, 9, 5, 5)],
    ]);
  });
});

test.describe("gathering", () => {
  test("puts all three outside chapters into a new volume, undo drops it", async ({
    page,
  }) => {
    await openStory(page);
    await gather(page).click();
    await expect(field(page, "Quyển")).toBeFocused();
    await expect(dialog(page).getByRole("checkbox")).toHaveCount(3);
    await dialog(page)
      .getByRole("checkbox", { name: "Ngoại truyện 1 · Đêm hội đèn" })
      .check();
    await pick(page, "Quyển", /Quyển mới/);
    await inDialog(page, "Tiếp").click();
    await expect(dialog(page)).toContainText("Quyển 3 mới, giữ chỗ kể");
    await expect(dialog(page)).toContainText("Chương 32 → 32");
    await inDialog(page, "Gom 3 Chương").click();
    await expect(toast(page)).toContainText("Đã gom 3 Chương vào Quyển 3 mới.");
    await expect(volumes(page).getByRole("listitem")).toHaveCount(3);
    await expect(volumes(page)).toContainText("Chương 32–33, Ngoại truyện 1");
    await expect(outside(page)).toContainText("Không còn Chương ngoài Quyển.");
    await expect(gather(page)).toBeDisabled();
    await expect(page.getByRole("heading", { level: 2 })).toBeFocused();
    await undo(page);
    await expect(toast(page)).toContainText(
      "Đã hoàn tác lượt gom và bỏ Quyển 3 mới.",
    );
    await expect(volumes(page).getByRole("listitem")).toHaveCount(2);
    await expect(outside(page).getByRole("listitem")).toHaveCount(3);
    await expect(gather(page)).toBeFocused();
  });

  test("into volume 1 makes 7 and 8 and shifts volume 2 to 9–33; into volume 2 shifts nothing", async ({
    page,
  }) => {
    await openStory(page);
    await gather(page).click();
    await expect(field(page, "Quyển")).toContainText("Quyển 2 · Gió chướng");
    await inDialog(page, "Tiếp").click();
    await expect(dialog(page)).toContainText("Không Chương nào khác đổi số.");
    await inDialog(page, "Quay lại").click();
    await pick(page, "Quyển", /^Quyển 1/);
    await inDialog(page, "Tiếp").click();
    await expect(dialog(page)).toContainText("Chương 32 → 7");
    await expect(dialog(page)).toContainText("Chương 33 → 8");
    await expect(shifted(page)).toHaveText("25 Chương khác đổi số");
    await inDialog(page, "Gom 2 Chương").click();
    await expect(volumes(page).getByRole("listitem").nth(1)).toContainText(
      "Chương 9–33",
    );
    await expect(gather(page)).toBeFocused();
  });

  test("needs at least one chapter", async ({ page }) => {
    await openStory(page);
    await gather(page).click();
    for (const box of await dialog(page).getByRole("checkbox").all())
      await box.uncheck();
    await expect(inDialog(page, "Tiếp")).toBeDisabled();
  });
});

test("a volume without a title says so in lists, choices and its own heading", async ({
  page,
}) => {
  await gatherIntoNewVolume(page);
  const link = page.getByRole("link", {
    name: "Quyển 3 · chưa đặt tên",
    exact: true,
  });
  await link.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Chưa đặt tên",
  );
  await expect(page.getByText("Quyển 3 · Mùa gió chướng")).toBeVisible();
  await command(page, "Bên kia bến", "Dời…");
  await field(page, "Quyển").click();
  await expect(
    page.getByRole("option", { name: "Quyển 3 · chưa đặt tên" }),
  ).toBeVisible();
});

test("a rejected write frees the button and keeps the box open", async ({
  page,
}) => {
  // Kho mẫu không từ chối lần nào, nên cho lượt ghi đầu hỏng ở tệp gửi tới trình duyệt.
  await page.route("**/structure/sample.ts*", async (route) => {
    const response = await route.fetch();
    const body = await response.text();
    const start = "move(request) {";
    expect(body).toContain(start);
    await route.fulfill({
      response,
      body: body.replace(
        start,
        `${start}
    if (!globalThis.moveFailed) {
      globalThis.moveFailed = true;
      return Promise.reject(new Error("write failed"));
    }`,
      ),
    });
  });
  await open(page);
  await moveBridge(page);
  const failure = page.waitForEvent("pageerror");
  await inDialog(page, "Dời Chương").click();
  expect((await failure).message).toContain("write failed");
  await expect(dialog(page)).toBeVisible();
  await expect(inDialog(page, "Dời Chương")).toHaveAttribute(
    "aria-busy",
    "false",
  );
  await expect(rows(page)).toHaveCount(25);
  await inDialog(page, "Dời Chương").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(rows(page)).toHaveCount(24);
});

test("the read-only label keeps its size and its full name", async ({
  page,
}) => {
  const look = (page) =>
    label(page, "Cầu Bến Gió").evaluate((node) => {
      const { width, height } = node.getBoundingClientRect();
      return {
        width,
        height,
        name: node.getAttribute("aria-label"),
        title: node.title,
        font: getComputedStyle(node).font,
      };
    });
  // Tên đủ là nhãn nổi khi rê chuột, kể cả khi nút không bấm được.
  const shownName = async () => {
    await page.mouse.move(0, 0);
    await expect(page.locator("[data-icon-tip]")).toHaveCount(0);
    const { x, y, width, height } = await label(
      page,
      "Cầu Bến Gió",
    ).boundingBox();
    await page.mouse.move(x + width / 2, y + height / 2);
    return page.locator("[data-icon-tip]").textContent({ timeout: 2000 });
  };
  await open(page);
  const editable = await look(page);
  expect(editable.name).toMatch(/^Trạng thái Chương 12: /);
  expect((await shownName()).trim()).toBe(editable.name);
  await open(page, "?state=read_only");
  await expect(label(page, "Cầu Bến Gió")).toBeDisabled();
  expect(await look(page)).toEqual(editable);
  expect((await shownName()).trim()).toBe(editable.name);
});

test("row buttons, volume icons and chapter picks follow A21", async ({
  page,
}) => {
  await open(page);
  // `.chr2 .mb`: 30 × 30 px, không viền.
  await expect(more(page, "Cầu Bến Gió")).toHaveCSS("border-top-width", "0px");
  const button = await more(page, "Cầu Bến Gió").boundingBox();
  expect([button.width, button.height]).toEqual([30, 30]);

  await openStory(page);
  // `.qrow .bdg`: ô biểu tượng 30 × 30 px đầu mỗi dòng Quyển.
  const icons = volumes(page).locator("[data-volume-icon]");
  await expect(icons).toHaveCount(2);
  const icon = await icons.first().boundingBox();
  expect([icon.width, icon.height]).toEqual([30, 30]);

  // `.chks.col .chk`: mỗi Chương một hàng cao 34 px, có viền, rộng hết hộp; bấm chỗ trống của hàng cũng đổi.
  await gather(page).click();
  const picks = dialog(page).getByRole("group", { name: "Chương để gom" });
  const boxes = picks.locator("label");
  await expect(boxes).toHaveCount(3);
  const group = await picks.boundingBox();
  for (const entry of await boxes.all()) {
    await expect(entry).toHaveCSS("border-top-width", "1px");
    const box = await entry.boundingBox();
    expect(box.height).toBe(34);
    expect(box.width).toBe(group.width);
  }
  const side = boxes.filter({ hasText: "Đêm hội đèn" });
  await side.click({ position: { x: group.width - 12, y: 17 } });
  await expect(side.getByRole("checkbox")).toBeChecked();
});

test("the order preview keeps one line for what stays", async ({ page }) => {
  await open(page);
  const kept = dialog(page).getByText(/^Giữ · /);
  await command(page, "Cầu Bến Gió", "Lên");
  await expect(kept).toHaveText(
    "Giữ · thời gian thế giới của cảnh và số bản đã đăng.",
  );
  await page.keyboard.press("Escape");
  await open(page, `?id=${VOLUME_1}`);
  await command(page, "Người lái đò", "Lên");
  await expect(kept).toHaveText(
    "Giữ · thời gian thế giới của cảnh; Chương 2–3 đã đăng vẫn theo số của bản đã đăng.",
  );
});

test.describe("the story changed while a box is open", () => {
  for (const [name, start, primary] of [
    [
      "move",
      async (page) => {
        await open(page, "?case=moved");
        await moveBridge(page);
      },
      "Dời Chương",
    ],
    [
      "order",
      async (page) => {
        await open(page, "?case=moved");
        await command(page, "Cầu Bến Gió", "Lên");
      },
      "Áp thay đổi",
    ],
    [
      "gather",
      async (page) => {
        await openStory(page, "?case=moved");
        await gather(page).click();
        await inDialog(page, "Tiếp").click();
      },
      "Gom 2 Chương",
    ],
  ]) {
    test(`${name} waits for another look`, async ({ page }) => {
      await start(page);
      await expect(dialog(page).getByRole("alert")).toContainText(
        "Vị trí kể đã đổi từ lúc mở hộp này.",
      );
      await expect(inDialog(page, primary)).toBeDisabled();
      await inDialog(page, "Xem trước lại").click();
      await expect(dialog(page).getByRole("alert")).toHaveCount(0);
      await expect(
        dialog(page).getByRole("group", { name: "Xem trước" }),
      ).toBeFocused();
      if (name === "move") {
        await shifted(page).click();
        await expect(
          dialog(page).locator("[data-shifted] li").first(),
        ).toContainText("Hội ghe chài");
      }
      await inDialog(page, primary).click();
      await expect(dialog(page)).toHaveCount(0);
      await expect(toast(page)).toBeVisible();
    });
  }
});

test.describe("situations", () => {
  test("no volume yet", async ({ page }) => {
    const text = "Truyện này chưa có Quyển. Có thể đặt Chương ngoài Quyển.";
    await open(page, "?state=first");
    await expect(page.getByText(text)).toBeVisible();
    await openStory(page, "?state=first");
    await expect(page.getByText(text)).toBeVisible();
    await gather(page).click();
    await expect(field(page, "Quyển")).toContainText("+ Quyển mới…");
    await inDialog(page, "Tiếp").click();
    await inDialog(page, "Gom 2 Chương").click();
    await expect(volumes(page)).toContainText("Quyển 1");
  });

  test("a read-only vault dims every write and still opens chapters", async ({
    page,
  }) => {
    const text = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";
    await open(page, "?state=read_only");
    await expect(page.getByText(text)).toBeVisible();
    for (const button of await page.locator("[data-stage] button").all())
      await expect(button).toBeDisabled();
    await more(page, "Cầu Bến Gió").click();
    for (const name of ["Dời…", "Lên", "Xuống"])
      await expect(item(page, name)).toHaveAttribute("aria-disabled", "true");
    for (const name of ["Mở", "Mở ở khung Phụ"])
      await expect(item(page, name)).not.toHaveAttribute(
        "aria-disabled",
        "true",
      );
    await openStory(page, "?state=read_only");
    await expect(page.getByText(text)).toBeVisible();
    await expect(gather(page)).toBeDisabled();
    await page.getByRole("link", { name: "Quyển 1 · Mùa nước nổi" }).click();
    await expect(rows(page)).toHaveCount(6);
    await expect(page.getByText(text)).toBeVisible();
  });

  test("many: 24 volumes, 500 chapters, a filter, a list that scrolls inside the box", async ({
    page,
  }) => {
    await openStory(page, "?state=many");
    await expect(page.getByText("24 Quyển · 500 Chương")).toBeVisible();
    await expect(volumes(page).getByRole("listitem")).toHaveCount(24);
    await open(page, "?state=many");
    await command(page, "Cầu Bến Gió", "Dời…");
    await field(page, "Quyển").click();
    await expect(page.getByRole("option")).toHaveCount(26);
    await page.getByRole("combobox", { name: /Lọc/ }).fill("phan 24");
    await expect(page.getByRole("option")).toHaveCount(1);
    await page.keyboard.press("Enter");
    await inDialog(page, "Tiếp").click();
    await shifted(page).click();
    const list = dialog(page).locator("[data-shifted]");
    expect(
      await list.evaluate((node) => node.scrollHeight > node.clientHeight),
    ).toBe(true);
    await expect(inDialog(page, "Dời Chương")).toBeInViewport({ ratio: 1 });
    await expect(inDialog(page, "Hủy")).toBeInViewport({ ratio: 1 });
  });

  for (const view of ["structure-volume", "structure-story"])
    test(`no match in ${view}; Enter while composing keeps the box`, async ({
      page,
    }) => {
      await open(page, "?state=no_match", view);
      if (view === "structure-volume")
        await command(page, "Cầu Bến Gió", "Dời…");
      else await gather(page).click();
      const before = await field(page, "Quyển").innerText();
      await field(page, "Quyển").click();
      const filter = page.getByRole("combobox", { name: /Lọc/ });
      await expect(filter).toBeFocused();
      const session = await page.context().newCDPSession(page);
      await session.send("Input.imeSetComposition", {
        text: "phần 5",
        selectionStart: 6,
        selectionEnd: 6,
      });
      for (const key of ["Enter", "Escape", "ArrowDown"])
        await filter.dispatchEvent("keydown", {
          key,
          keyCode: 229,
          isComposing: true,
          bubbles: true,
          cancelable: true,
        });
      await expect(dialog(page)).toBeVisible();
      await expect(filter).toBeVisible();
      await expect(inDialog(page, "Tiếp")).toBeVisible();
      await session.send("Input.insertText", { text: "phần 5" });
      await filter.fill("không có Quyển này");
      await expect(page.getByText("Không có lựa chọn khớp")).toBeVisible();
      await page.keyboard.press("Escape");
      await expect(field(page, "Quyển")).toBeFocused();
      expect(await field(page, "Quyển").innerText()).toBe(before);
      await page.keyboard.press("Escape");
      await expect(dialog(page)).toHaveCount(0);
    });
});

test("everything dragging does also works from the keyboard", async ({
  page,
}) => {
  await open(page);
  await more(page, "Cầu Bến Gió").focus();
  await page.keyboard.press("Enter");
  await expect(item(page, "Mở")).toBeFocused();
  await page.keyboard.press("d");
  await expect(item(page, "Dời…")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(field(page, "Quyển")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("option")).toHaveCount(4);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(field(page, "Quyển")).toContainText("Quyển 2");
  await page.keyboard.press("Tab");
  await expect(field(page, "Vị trí")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("combobox", { name: /Lọc/ })).toBeFocused();
  await page.keyboard.type("dau quyen");
  await page.keyboard.press("Enter");
  await expect(field(page, "Vị trí")).toContainText("Đầu Quyển 2");
  await inDialog(page, "Tiếp").focus();
  await page.keyboard.press("Enter");
  // Focus ở vùng xem trước: Enter nữa không ghi.
  await expect(
    dialog(page).getByRole("group", { name: "Xem trước" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toContainText("Chương 12 → 7");
  await inDialog(page, "Dời Chương").focus();
  await page.keyboard.press("Enter");
  await expect(rows(page).first()).toHaveAttribute("data-chapter", BRIDGE);
  await expect(more(page, "Cầu Bến Gió")).toBeFocused();
});

test("Escape closes each box and returns to the button that opened it", async ({
  page,
}) => {
  await open(page);
  for (const name of ["Dời…", "Lên", "Xuống"]) {
    await command(page, "Cầu Bến Gió", name);
    await expect(dialog(page)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toHaveCount(0);
    await expect(more(page, "Cầu Bến Gió")).toBeFocused();
  }
  await openStory(page);
  await gather(page).click();
  await expect(field(page, "Quyển")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(gather(page)).toBeFocused();
});

for (const width of [1440, 1100]) {
  test(
    `fits at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: width === 1440 ? 900 : 700 });
      const overflow = () =>
        page.evaluate(
          () =>
            document.querySelector("[data-scroll-pane]").scrollWidth -
            document.querySelector("[data-scroll-pane]").clientWidth,
        );
      const smallTargets = (root) =>
        root.evaluate((node) =>
          [...node.querySelectorAll("button, a[href], input, [role=combobox]")]
            .filter((entry) => entry.getClientRects().length > 0)
            .map((entry) => {
              const target = entry.closest("label") ?? entry;
              const box = target.getBoundingClientRect();
              return [target.textContent.trim(), box.width, box.height];
            })
            .filter(([, w, h]) => w < 24 || h < 24),
        );
      const frame = page.locator("[data-feature-frame]");
      const checkBox = async (primary) => {
        const box = await dialog(page).boundingBox();
        expect(box.width).toBe(560);
        const button = await inDialog(page, primary).boundingBox();
        expect(button.y + button.height).toBeLessThanOrEqual(
          box.y + box.height,
        );
        await expect(inDialog(page, primary)).toBeInViewport({ ratio: 1 });
        await expect(inDialog(page, "Hủy")).toBeInViewport({ ratio: 1 });
        expect(await smallTargets(dialog(page))).toEqual([]);
        expect(await overflow()).toBe(0);
      };

      await open(page);
      expect(await overflow()).toBe(0);
      expect(await smallTargets(frame)).toEqual([]);
      await command(page, "Cầu Bến Gió", "Dời…");
      await checkBox("Tiếp");
      await pick(page, "Vị trí", /^Đầu Quyển 1/);
      await inDialog(page, "Tiếp").click();
      await shifted(page).click();
      await checkBox("Dời Chương");
      await page.keyboard.press("Escape");
      await command(page, "Cầu Bến Gió", "Lên");
      await checkBox("Áp thay đổi");

      await openStory(page);
      expect(await overflow()).toBe(0);
      expect(await smallTargets(frame)).toEqual([]);
      await gather(page).click();
      await checkBox("Tiếp");
      await pick(page, "Quyển", /^Quyển 1/);
      await inDialog(page, "Tiếp").click();
      await shifted(page).click();
      await checkBox("Gom 2 Chương");
    },
  );
}
