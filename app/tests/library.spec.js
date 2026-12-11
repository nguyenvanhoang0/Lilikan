import { expect, test } from "@playwright/test";
import { readFile } from "node:fs/promises";

// Vỏ app, Thư viện, trang Truyện và Quyển của phiếu P-B03 trên bộ mẫu P-D01.
// Bất biến (phien-code.md §6), mỗi bất biến một ca:
//   B03-1 vỏ luôn có thanh điều hướng, Thư viện mở được từ đó và quay lại được;
//   B03-2 Kệ hiện Truyện, cỡ trang và sang trang đổi đúng số mục, quay lại giữ trang (P-B10: Kệ chỉ hiện
//         trường lõi trả, nên chưa có Bản thảo độc lập, B05-Q6);
//   B03-3 trang Truyện và Quyển hiện đủ số liệu, phân biệt chưa có số liệu với số 0, và có trạng thái rỗng,
//         lỗi, cửa sổ hẹp.
const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const messages = JSON.parse(
  await readFile(new URL("../src/lib/i18n/vi.json", import.meta.url), "utf8"),
);
const STORY = workspace.stories[0];
const STORY_COUNT = workspace.stories.length;

function trackWarnings(page) {
  const warnings = [];
  page.on("console", (message) => {
    if (message.type() === "warning") warnings.push(message.text());
  });
  return warnings;
}

const nav = (page) =>
  page.getByRole("navigation", { name: "Điều hướng chính" });
const storyCards = (page) =>
  page.getByRole("region", { name: /^Truyện · / }).getByRole("listitem");

test("B03-1 shell has a navbar that opens the Library and comes back", async ({
  page,
}) => {
  const warnings = trackWarnings(page);
  await page.goto("/");

  const library = nav(page).getByRole("link", { name: "Thư viện" });
  await expect(library).toHaveAttribute("aria-current", "page");
  await expect(
    nav(page).getByRole("button", { name: "Trở lại vùng viết" }),
  ).toHaveAttribute("aria-disabled", "true");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");

  await page.getByRole("link", { name: new RegExp(`^${STORY.title}`) }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(STORY.title);
  await expect(library).toHaveAttribute("aria-current", "page");

  await library.click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.goBack();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(STORY.title);
  expect(warnings).toEqual([]);
});

test("B03-2 shelf lists stories and pages by the chosen size", async ({
  page,
}) => {
  await page.goto("/");
  await expect(
    page.getByRole("heading", { name: `Truyện · ${STORY_COUNT}` }),
  ).toBeVisible();
  // Lõi chưa trả Bản thảo độc lập trên Kệ: giao diện hẹp không bịa danh sách đó (B05-Q6).
  await expect(
    page.getByRole("heading", { name: /^Bản thảo độc lập/ }),
  ).toHaveCount(0);

  const size = page.getByRole("combobox", { name: "Mỗi trang" });
  await size.click();
  await page.getByRole("option", { name: "12 mục" }).click();
  await expect(storyCards(page)).toHaveCount(12);
  await expect(page.getByText("Trang 1 / 3")).toBeVisible();

  const next = page.getByRole("button", { name: "Trang sau" });
  await next.click();
  await expect(page.getByText("Trang 2 / 3")).toBeVisible();
  await expect(storyCards(page)).toHaveCount(12);
  await next.click();
  await expect(storyCards(page)).toHaveCount(STORY_COUNT - 24);
  await expect(next).toBeDisabled();

  // Quay lại từ Truyện khôi phục trang và cỡ trang (16 §2 Quay lại cấp trang).
  await storyCards(page).first().getByRole("link").click();
  await page.goBack();
  await expect(page.getByText("Trang 3 / 3")).toBeVisible();
  await expect(size).toContainText("12 mục");
});

// Bất biến vỏ 1 (Tổng hợp quyết định XII, quyết định 06/12 và 07/12 trên #58): bộ chọn cỡ trang luôn
// đúng tập {12, 24, 48}, mặc định 24 từ `lib.page_size` qua adapter; chọn 12 rồi 48 rồi quay lại 24.
test("B03-R4 page size choices are always 12, 24 and 48 with 24 by default", async ({
  page,
}) => {
  await page.goto("/");
  const size = page.getByRole("combobox", { name: "Mỗi trang" });
  const choices = async () => {
    await size.click();
    const listbox = page.locator(
      `#${await size.getAttribute("aria-controls")}`,
    );
    const names = await listbox.getByRole("option").allInnerTexts();
    return names.map((name) => name.trim());
  };
  const pick = (name) => page.getByRole("option", { name }).click();
  const ALL = ["12 mục", "24 mục", "48 mục"];

  await expect(size).toContainText("24 mục");
  await expect(storyCards(page)).toHaveCount(24);
  expect(await choices()).toEqual(ALL);
  await pick("12 mục");
  await expect(storyCards(page)).toHaveCount(12);
  expect(await choices()).toEqual(ALL);
  await pick("48 mục");
  await expect(storyCards(page)).toHaveCount(STORY_COUNT);
  expect(await choices()).toEqual(ALL);
  await pick("24 mục");
  await expect(storyCards(page)).toHaveCount(24);
  await expect(size).toContainText("24 mục");
});

test("B03-3 story and volume pages show sample data and open volumes", async ({
  page,
}) => {
  // D01-1: 0 là số liệu, null là chưa có số liệu. Số chữ có ở trang Truyện (`lib_story_get`), không ở Kệ.
  await page.goto(`/#/story/${workspace.stories[1].story_id}`);
  await expect(page.getByRole("article")).toContainText("· 0 chữ");
  await page.goto(`/#/story/${workspace.stories[2].story_id}`);
  await expect(page.getByRole("article")).toContainText("Chưa có số chữ");

  await page.goto("/");
  await page.getByRole("link", { name: new RegExp(`^${STORY.title}`) }).click();
  const article = page.getByRole("article");
  // Lõi chưa giải bìa thành ảnh: trang Truyện dùng bìa mặc định.
  await expect(article.locator(".cover.placeholder")).toBeVisible();
  await expect(article).toContainText(STORY.genre);
  await expect(article).toContainText("1 Quyển · 2 Chương · 24 chữ");
  await expect(article).toContainText("Bên kia mùa nước lớn");
  // Quyển mở sẵn: Chương trong Quyển thấy được không cần bấm.
  await expect(article.locator("details[open]")).toHaveCount(1);
  await expect(article.getByText("Cầu Bến Gió")).toBeVisible();

  await page.getByRole("link", { name: "Mở trang Quyển 2 ›" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Quyển 2");
  await expect(page.getByRole("article")).toContainText("Chương 1");
  await expect(page.getByRole("article")).toContainText("Cầu Bến Gió");
  await page.getByRole("link", { name: `← ${STORY.title}` }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(STORY.title);
});

test("B03-3 unknown story shows the default notfound message", async ({
  page,
}) => {
  await page.goto("/#/story/00000000-0000-0000-0000-00000000ffff");
  await expect(page.getByRole("status").last()).toContainText(
    messages["loi.notfound.object"],
  );
});

test("B03-3 empty and error samples show their states", async ({ page }) => {
  await page.goto("/?sample=empty");
  await expect(
    page.getByRole("heading", { name: "Chưa có gì trong Thư viện." }),
  ).toBeVisible();

  await page.goto("/?sample=error");
  await expect(page.getByText(messages["loi.db.busy"])).toBeVisible();
  await expect(page.getByRole("button", { name: "Thử lại" })).toBeVisible();
});

test("B03-3 narrow window keeps the navbar and has no horizontal scroll", async ({
  page,
}) => {
  await page.setViewportSize({ width: 760, height: 600 });
  for (const path of ["/", `/#/story/${STORY.story_id}`]) {
    await page.goto(path);
    await expect(nav(page)).toBeVisible();
    await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
    expect(
      await page.evaluate(
        () =>
          document.documentElement.scrollWidth <=
          document.documentElement.clientWidth,
      ),
    ).toBe(true);
  }
});

// B03-R1: quay lại Kệ bằng bàn phím khôi phục trang, mục vừa mở (focus) và vị trí cuộn (16 §2, §3 P01).
test("B03-R1 returning to the shelf restores focus and scroll position", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 600 });
  await page.goto("/");
  await page.getByRole("combobox", { name: "Mỗi trang" }).click();
  await page.getByRole("option", { name: "12 mục" }).click();
  await page.getByRole("button", { name: "Trang sau" }).click();
  await expect(page.getByText("Trang 2 / 3")).toBeVisible();

  const last = storyCards(page).last().getByRole("link");
  const title = (await last.innerText()).split("\n")[0];
  await last.focus();
  const scrollBefore = await page.evaluate(() => window.scrollY);
  expect(scrollBefore).toBeGreaterThan(100);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);

  await page.getByRole("link", { name: "← Thư viện" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByText("Trang 2 / 3")).toBeVisible();
  await expect(storyCards(page).last().getByRole("link")).toBeFocused();
  await expect
    .poll(() => page.evaluate(() => window.scrollY))
    .toBe(scrollBefore);
});

// B03-R2: hai ngưỡng bề rộng của vỏ — dưới 1.024 px kiểu Phẳng (quyết định P-B02 05/12),
// dưới 840 px điều hướng dọc chuyển Gọn chỉ biểu tượng, giữ tên truy cập (L3 §1). Kiểm hai phía mỗi ngưỡng.
for (const [width, kieu, compact] of [
  [1024, "paper", false],
  [1023, "flat", false],
  [840, "flat", false],
  [839, "flat", true],
  [760, "flat", true],
]) {
  test(`B03-R2 layout at ${width} px is ${kieu}, navbar ${compact ? "compact" : "labelled"}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 600 });
    await page.goto("/");
    await page.setViewportSize({ width, height: 600 });
    await expect(page.locator("html")).toHaveAttribute("data-kieu", kieu);
    const library = nav(page).getByRole("link", { name: "Thư viện" });
    await expect(library).toBeVisible();
    const label = library.locator("[data-nav-label]");
    if (compact) await expect(label).toBeHidden();
    else await expect(label).toBeVisible();
    // Gọn dùng nút 40 px (L3 §2); thanh hẹp hơn bản có nhãn.
    const railWidth = await nav(page).evaluate(
      (node) => node.getBoundingClientRect().width,
    );
    if (compact) expect(railWidth).toBeLessThan(72);
    else expect(railWidth).toBeGreaterThan(72);
  });
}

test("B03-R2 widening the window restores the chosen layout style", async ({
  page,
}) => {
  await page.setViewportSize({ width: 760, height: 600 });
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-kieu", "flat");
  await page.setViewportSize({ width: 1280, height: 600 });
  await expect(page.locator("html")).toHaveAttribute("data-kieu", "paper");
});

// B03-R3: lỗi `hien=dialog` ráp Dialog P-B07 tại nơi dùng (B06-Q2); mức khác giữ ErrorState.
for (const path of [
  "/?sample=error&code=vault.not_found",
  "/?sample=error&code=vault.not_found#/story/x",
  "/?sample=error&code=vault.not_found#/story/x/volume/y",
]) {
  test(`B03-R3 dialog-level error opens a dialog at ${path}`, async ({
    page,
  }) => {
    await page.goto(path);
    const dialog = page.getByRole("dialog");
    await expect(dialog).toBeVisible();
    await expect(dialog).toContainText(messages["loi.vault.not_found"]);
    await expect(page.locator("[data-presentation]")).toHaveCount(0);
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    // Đóng hộp thoại thì lỗi vẫn còn thấy được trên trang.
    await expect(page.getByText(messages["loi.vault.not_found"])).toBeVisible();
  });
}

test("B03-R3 toast-level error stays an ErrorState with retry", async ({
  page,
}) => {
  await page.goto("/?sample=error&code=db.busy");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(page.locator("[data-presentation]")).toHaveAttribute(
    "data-presentation",
    "toast",
  );
  await expect(page.getByRole("button", { name: "Thử lại" })).toBeVisible();
});

// Nên sửa vòng 1: hash không giải mã được mở trang "không có trang này", không làm trắng trang.
test("malformed route falls back to the not-found page", async ({ page }) => {
  await page.goto("/#/story/%");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    messages["shell.not_found.title"],
  );
});

// B03-R1 vòng 2: đổi bề rộng khi đang ở Truyện; quay lại Kệ thì thẻ vừa mở có focus và nằm trong
// vùng nhìn thấy của bố cục mới (16 §2 Quay lại cấp trang).
test("B03-R1 returning after a resize keeps the focused card in view", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 600 });
  await page.goto("/");
  // Cỡ mặc định 24 mục: thẻ cuối nằm xa dưới khung nhìn.
  await expect(storyCards(page)).toHaveCount(24);

  await storyCards(page).last().getByRole("link").focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("article")).toBeVisible();
  await page.setViewportSize({ width: 760, height: 600 });
  await page.getByRole("link", { name: "← Thư viện" }).focus();
  await page.keyboard.press("Enter");

  const card = storyCards(page).last().getByRole("link");
  await expect(card).toBeFocused();
  await expect
    .poll(() =>
      card.evaluate((node) => {
        const rect = node.getBoundingClientRect();
        return rect.top >= 0 && rect.bottom <= window.innerHeight;
      }),
    )
    .toBe(true);
});

// B03-R2 vòng 2: thanh Gọn 56 px, vùng bấm 40 × 40 px (L3 §2, A1 quyết định 18); bấm trong vùng
// 40 px (cách mép trái thanh 44 px) vẫn trúng mục.
for (const width of [839, 760]) {
  test(`B03-R2 compact navbar at ${width} px is 56 px with 40 px targets`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 600 });
    await page.goto(`/#/story/${STORY.story_id}`);
    await expect(page.getByRole("article")).toBeVisible();
    const rail = await nav(page).boundingBox();
    expect(rail.width).toBe(56);
    for (const item of await nav(page).locator(".item").all()) {
      const box = await item.boundingBox();
      expect([box.width, box.height]).toEqual([40, 40]);
    }
    const library = await nav(page)
      .getByRole("link", { name: "Thư viện" })
      .boundingBox();
    await page.mouse.click(rail.x + 44, library.y + library.height / 2);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText(
      "Thư viện",
    );
  });
}

// Nên sửa vòng 2: hộp thoại lỗi mở tự động khi phần tử nguồn đã rời trang; đóng thì focus về
// đích trên trang lỗi hiện tại, không rơi về BODY.
test("dialog error falls back to a page focus target when its opener is gone", async ({
  page,
}) => {
  await page.goto(
    `/?sample=error&code=vault.not_found#/story/${STORY.story_id}/volume/v`,
  );
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await page.getByRole("link", { name: "← Truyện" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toBeHidden();
  await expect(page.getByRole("link", { name: "← Thư viện" })).toBeFocused();
});

// Bất biến vỏ 2 (Tổng hợp quyết định XII, L3 §2): mọi mục điều hướng có vùng bấm ít nhất 40 × 40 px ở
// mọi cỡ thanh. Đo từng mục ở hai phía ngưỡng 840 px và ở cửa sổ rộng, rồi bấm ở mép vùng 40 px quanh
// tâm mục Thư viện.
for (const width of [760, 839, 840, 1280]) {
  test(`B03-R5 every navbar target is at least 40 × 40 px at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 600 });
    await page.goto(`/#/story/${STORY.story_id}`);
    await expect(page.getByRole("article")).toBeVisible();
    const items = nav(page).locator("a, button");
    expect(await items.count()).toBe(4);
    for (const item of await items.all()) {
      const box = await item.evaluate((node) => {
        const rect = node.getBoundingClientRect();
        return { width: rect.width, height: rect.height };
      });
      expect(box.width).toBeGreaterThanOrEqual(40);
      expect(box.height).toBeGreaterThanOrEqual(40);
    }
    // Bấm ở trung điểm mép dưới và mép trái của vùng 40 px quanh tâm (góc vùng bấm có bo tròn).
    for (const [dx, dy] of [
      [0, 19],
      [-19, 0],
    ]) {
      await page.goto(`/#/story/${STORY.story_id}`);
      await expect(page.getByRole("article")).toBeVisible();
      const center = await nav(page)
        .getByRole("link", { name: "Thư viện" })
        .evaluate((node) => {
          const rect = node.getBoundingClientRect();
          return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 };
        });
      await page.mouse.click(center.x + dx, center.y + dy);
      await expect(page.getByRole("heading", { level: 1 })).toHaveText(
        "Thư viện",
      );
    }
  });
}

// P-B20 (C3 duyệt vòng 1 #116): thẻ Kệ nằm gọn trong ô lưới và hai hàng cách nhau đúng 18 px như `.sh-cards`
// của canvas A0. Ca kề bên: Kệ mẫu mặc định, và một Truyện tên rất dài làm thẻ của nó cao hơn, ở 760 px và
// 1280 px.
for (const width of [760, 1280]) {
  for (const longTitle of [false, true]) {
    test(`B20 shelf rows keep an 18 px gap at ${width} px${longTitle ? " with a long title" : ""}`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: 800 });
      await page.goto("/");
      if (longTitle) {
        await page.getByRole("button", { name: "Truyện mới" }).click();
        await expect(page.getByRole("heading", { level: 1 })).toHaveText(
          "Truyện chưa đặt tên",
        );
        await page.evaluate(() => {
          const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
          state.stories[0].story.title =
            "Mùa gió chướng thổi qua những cánh đồng phía nam con sông lớn nơi làng chài cũ còn giữ nghề đan lưới";
          sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
        });
        await page.goto("/");
        await page.reload();
      }
      await expect(storyCards(page).first()).toBeVisible();
      const cells = await storyCards(page).evaluateAll((nodes) =>
        nodes.map((node) => {
          const cell = node.getBoundingClientRect();
          const card = node.querySelector(".card").getBoundingClientRect();
          return {
            top: cell.top,
            bottom: cell.bottom,
            cardTop: card.top,
            cardBottom: card.bottom,
          };
        }),
      );
      for (const cell of cells) {
        expect(cell.cardTop).toBeGreaterThanOrEqual(cell.top - 0.5);
        expect(cell.cardBottom).toBeLessThanOrEqual(cell.bottom + 0.5);
      }
      const rows = [...new Set(cells.map((cell) => Math.round(cell.top)))];
      expect(rows.length).toBeGreaterThan(1);
      for (let row = 1; row < rows.length; row += 1) {
        const above = cells.filter(
          (cell) => Math.round(cell.top) === rows[row - 1],
        );
        const below = cells.filter(
          (cell) => Math.round(cell.top) === rows[row],
        );
        const gap =
          Math.min(...below.map((cell) => cell.cardTop)) -
          Math.max(...above.map((cell) => cell.cardBottom));
        expect(Math.abs(gap - 18)).toBeLessThan(0.5);
      }
    });
  }
}
