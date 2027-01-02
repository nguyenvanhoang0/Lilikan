// nhóm: chinh, library
import { expect, test } from "@playwright/test";
import { pageTop } from "./support/page-scroll.js";
import { readFile } from "node:fs/promises";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Vỏ app, Thư viện, trang Truyện và Quyển của phiếu P-B03 trên bộ mẫu P-D01.
// Bất biến (phien-code.md §6), mỗi bất biến một ca:
//   B03-1 vỏ luôn có thanh điều hướng, Thư viện mở được từ đó và quay lại được;
//   B03-2 Kệ hiện Truyện, cỡ trang và sang trang đổi đúng số mục, quay lại giữ trang (P-B10: Kệ chỉ hiện
//         trường lõi trả; bản thảo ở drafts.spec.js);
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
  page.getByRole("region", { name: /^Truyện( · |$)/ }).getByRole("listitem");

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
  await expect(page.getByRole("article")).toContainText("· 0 tiếng");
  await page.goto(`/#/story/${workspace.stories[2].story_id}`);
  await expect(page.getByRole("article")).toContainText("Chưa có số tiếng");

  await page.goto("/");
  await page.getByRole("link", { name: new RegExp(`^${STORY.title}`) }).click();
  const article = page.getByRole("article");
  // Lõi chưa giải bìa thành ảnh: trang Truyện dùng bìa mặc định.
  await expect(article.locator(".cover.placeholder")).toBeVisible();
  await expect(article).toContainText(STORY.genre);
  await expect(article).toContainText("1 Quyển · 2 Chương · 24 tiếng");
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
    page.getByRole("heading", {
      name: "Chưa có gì trong Thư viện. Viết câu đầu tiên đi.",
    }),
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
          document.querySelector("[data-scroll-pane]").scrollWidth <=
          document.querySelector("[data-scroll-pane]").clientWidth,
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
  const scrollBefore = await pageTop(page);
  expect(scrollBefore).toBeGreaterThan(100);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(title);

  await page.getByRole("link", { name: "← Thư viện" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByText("Trang 2 / 3")).toBeVisible();
  await expect(storyCards(page).last().getByRole("link")).toBeFocused();
  // Chiều cao thẻ có phần lẻ nên vị trí cuộn làm tròn lệch nhiều nhất 1 px.
  await expect
    .poll(async () => Math.abs((await pageTop(page)) - scrollBefore))
    .toBeLessThanOrEqual(1);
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
  test(
    `B03-R2 compact navbar at ${width} px is 56 px with 40 px targets`,
    { tag: width === 760 ? [] : "@lap" },
    async ({ page }) => {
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
    },
  );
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
  test(
    `B03-R5 every navbar target is at least 40 × 40 px at ${width} px`,
    { tag: [760, 840].includes(width) ? [] : "@lap" },
    async ({ page }) => {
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
    },
  );
}

// P-B20 (C3 duyệt vòng 1 #116): thẻ Kệ nằm gọn trong ô lưới và hai hàng cách nhau đúng 18 px như `.sh-cards`
// của canvas A0. Ca kề bên: Kệ mẫu mặc định, và một Truyện tên rất dài làm thẻ của nó cao hơn, ở 760 px và
// 1280 px.
for (const width of [760, 1280]) {
  for (const longTitle of [false, true]) {
    test(
      `B20 shelf rows keep an 18 px gap at ${width} px${longTitle ? " with a long title" : ""}`,
      { tag: width === 760 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 800 });
        await page.goto("/");
        if (longTitle) {
          await page
            .getByRole("button", { name: "+ Tạo Truyện", exact: true })
            .click();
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
      },
    );
  }
}

// P-E15: hình trang Truyện và thẻ Kệ theo dòng 11 đến 16 của sổ nợ hình. Số đo lấy từ sổ và bảng «Đã chốt».
const VOLUME = workspace.volumes[0];
const STORY_HASH = `#/story/${STORY.story_id}`;
const PE15_LONG = "Mùa nước nổi tràn qua đồng ".repeat(8).slice(0, 200);
const PE15_THEMES = ["sys", "sang", "nga", "dong_co", "giay_am", "dark"];

// Mở Truyện mẫu với đúng các tên Quyển cho trước; Chương mẫu nằm ở Quyển đầu.
async function openStoryWith(page, titles, search = "") {
  await page.addInitScript(
    ({ volumes }) => {
      globalThis.lilikanSample = {
        faults: Array.from({ length: 4 }, () => ({
          command: "libStoryGet",
          patch: { volumes },
        })),
        held: [],
        calls: [],
      };
    },
    {
      volumes: titles.map((title, index) => ({
        volume_id: index === 0 ? VOLUME.volume_id : `sample-volume-${index}`,
        title,
        cover_asset_id: null,
      })),
    },
  );
  await page.goto(`/${search}${STORY_HASH}`);
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(STORY.title);
}

const styleOf = (locator, names, pseudo) =>
  locator.evaluate(
    (element, { names, pseudo }) => {
      const style = getComputedStyle(element, pseudo);
      return Object.fromEntries(names.map((name) => [name, style[name]]));
    },
    { names, pseudo },
  );
const boxOf = (locator) =>
  locator.evaluate((element) => {
    const { top, bottom, left, right } = element.getBoundingClientRect();
    return { top, bottom, left, right };
  });
const hasSideScroll = (page) =>
  page.evaluate(
    () =>
      document.documentElement.scrollWidth >
      document.documentElement.clientWidth,
  );

async function setTheme(page, theme) {
  // `sang` không theo Windows: thử khi máy tối, vì ở máy sáng nó luôn trùng `sys` (P-B90).
  await page.emulateMedia({ colorScheme: theme === "sang" ? "dark" : "light" });
  await page.evaluate((value) => {
    document.documentElement.dataset.chuDe = value;
  }, theme);
}

// Màu token đổi ra dạng `getComputedStyle` trả, để so với màu của phần tử.
const tokenColor = (page, value) =>
  page.evaluate((color) => {
    const probe = document.createElement("i");
    probe.style.color = color;
    document.body.append(probe);
    const resolved = getComputedStyle(probe).color;
    probe.remove();
    return resolved;
  }, value);

function contrastRatio(front, back, brightness = 1) {
  const luminance = (color) => {
    const [r, g, b] = color
      .match(/[\d.]+/g)
      .slice(0, 3)
      .map((value) => Math.min(255, Number(value) * brightness) / 255)
      .map((value) =>
        value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4,
      );
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  };
  const [light, dark] = [luminance(front), luminance(back)].sort(
    (left, right) => right - left,
  );
  return (light + 0.05) / (dark + 0.05);
}

test("P-E15 row 11: the two Volume commands sit under the Volume name and above its Chapters", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openStoryWith(page, ["Mùa nước nổi", ""]);
  const volume = page.locator(".volume").first();
  const open = volume.locator(".volume-actions a");
  const add = volume.getByRole("button", {
    name: "+ Chương mới ở cuối Quyển 1",
  });

  // Chữ hiện ngắn; tên đọc giữ tên Quyển nên không trùng tên đọc của bìa.
  await expect(open).toHaveText("Mở trang Quyển ›");
  await expect(open).toHaveAccessibleName("Mở trang Mùa nước nổi ›");
  await expect(page.locator(".volume-actions a").nth(1)).toHaveAccessibleName(
    "Mở trang Chưa đặt tên ›",
  );

  const [title, actions, list, openBox, addBox] = await Promise.all(
    [
      volume.locator("summary"),
      volume.locator(".volume-actions"),
      volume.locator(".chapters"),
      open,
      add,
    ].map(boxOf),
  );
  expect(actions.top).toBeGreaterThanOrEqual(title.bottom);
  expect(actions.top - title.bottom).toBeLessThanOrEqual(12);
  expect(list.top).toBeGreaterThanOrEqual(actions.bottom + 4);
  expect(Math.abs(addBox.left - openBox.right - 18)).toBeLessThan(0.5);
  for (const command of [open, add])
    expect(
      await styleOf(command, ["fontSize", "fontWeight", "textDecorationLine"]),
    ).toEqual({
      fontSize: "12.5px",
      fontWeight: "600",
      textDecorationLine: "none",
    });

  // Tab theo thứ tự nhìn: đầu Quyển, hai lệnh, rồi Chương đầu.
  await volume.locator("summary").focus();
  await page.keyboard.press("Tab");
  await expect(open).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(add).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(volume.getByRole("link", { name: "Cầu Bến Gió" })).toBeFocused();

  await volume.locator("summary").click();
  await expect(open).toBeHidden();
  await expect(add).toBeHidden();
});

test("P-E15 row 11: a failed new Chapter reports under the commands and keeps focus", async ({
  page,
}) => {
  await openStoryWith(page, ["Mùa nước nổi"]);
  await page.evaluate(() =>
    globalThis.lilikanSample.faults.push({
      command: "libChapterCreate",
      code: "db.busy",
    }),
  );
  const volume = page.locator(".volume");
  const add = volume.getByRole("button", {
    name: "+ Chương mới ở cuối Quyển 1",
  });
  await add.focus();
  await page.keyboard.press("Enter");
  const failure = volume.getByRole("status");
  await expect(failure).toBeVisible();
  await expect(add).toBeFocused();
  const [actions, error, list] = await Promise.all(
    [
      volume.locator(".volume-actions"),
      failure,
      volume.locator(".chapters"),
    ].map(boxOf),
  );
  expect(error.top).toBeGreaterThanOrEqual(actions.bottom);
  expect(list.top).toBeGreaterThanOrEqual(error.bottom);
});

test("P-E15 row 11: a read-only vault dims only the new Chapter command", async ({
  page,
}) => {
  await openStoryWith(page, ["Mùa nước nổi"], "?vault=read-only");
  await expect(
    page.getByRole("button", { name: "+ Chương mới ở cuối Quyển 1" }),
  ).toBeDisabled();
  await page.locator(".volume-actions a").click();
  await expect(page).toHaveURL(new RegExp(`${VOLUME.volume_id}$`));
});

test("P-E15 row 12: Volume names and Chapter counts use their own sizes and the Grid shows the whole name at 1440 px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openStoryWith(page, ["Mùa nước nổi", "Bến cũ", "Đò ngang"]);
  const font = ["fontSize", "fontWeight"];
  const summary = page.locator(".volume summary").first();
  expect(await styleOf(page.locator(".story"), ["fontSize"])).toEqual({
    fontSize: "14px",
  });
  expect(await styleOf(summary.locator(".volume-title"), font)).toEqual({
    fontSize: "15px",
    fontWeight: "600",
  });
  expect(await styleOf(summary.locator(".muted"), ["fontSize"])).toEqual({
    fontSize: "12px",
  });

  await page.getByRole("radio", { name: "Lưới" }).check();
  const name = page.locator(".volume-info b").first();
  await expect(name).toHaveText("Quyển 1 · Mùa nước nổi");
  expect(await styleOf(name, font)).toEqual({
    fontSize: "12.5px",
    fontWeight: "600",
  });
  // Phông rộng nhất và hẹp nhất trên máy chạy thử; máy không có thì trình duyệt dùng phông dự phòng.
  for (const family of ["", "DejaVu Sans", "Carlito"]) {
    const cut = await name.evaluate((element, font) => {
      const root = document.documentElement.style;
      if (font) root.setProperty("--font-ui", `"${font}", sans-serif`);
      else root.removeProperty("--font-ui");
      return element.scrollWidth - element.clientWidth;
    }, family);
    expect(cut, family || "--font-ui").toBeLessThanOrEqual(0);
  }
});

test("P-E15 row 13: the arrow tells an open Volume from a closed one and hover fills the row", async ({
  page,
}) => {
  await openStoryWith(page, ["Mùa nước nổi"]);
  const summary = page.locator(".volume summary");
  const arrow = async () =>
    (await styleOf(summary, ["content"], "::before")).content;
  expect(await arrow()).toContain("▾");
  // Mũi tên chỉ để nhìn: trạng thái gập đã có trong `<details>`.
  await expect(summary).toMatchAriaSnapshot(
    `- text: Quyển 1 · Mùa nước nổi 1 Chương`,
  );
  const text = summary.locator(".volume-title");
  const opened = await boxOf(text);
  await summary.click();
  expect(await arrow()).toContain("▸");
  expect((await boxOf(text)).left).toBe(opened.left);

  // Vào sửa tên: chữ đứng nguyên chỗ dù mũi tên ẩn theo `<summary>`.
  await summary.focus();
  await page.keyboard.press("F2");
  const prefix = page.locator(".volume-rename.editing > span").first();
  await expect(prefix).toHaveText("Quyển 1 ·");
  expect(Math.abs((await boxOf(prefix)).left - opened.left)).toBeLessThan(0.5);
  await page.keyboard.press("Escape");
  await expect(summary).toBeFocused();

  // Bút nằm trên dòng: rê lên bút thì nền dòng vẫn còn.
  await summary.hover();
  await page.getByRole("button", { name: "Đổi tên Mùa nước nổi" }).hover();
  await expect(summary).toHaveCSS(
    "background-color",
    await tokenColor(page, "var(--color-bg-side)"),
  );

  for (const theme of PE15_THEMES) {
    await setTheme(page, theme);
    await page.mouse.move(0, 0);
    await expect(summary).toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
    await summary.hover();
    const side = await tokenColor(page, "var(--color-bg-side)");
    await expect(summary).toHaveCSS("background-color", side);
    const { color } = await styleOf(summary, ["color"], "::before");
    const { color: count } = await styleOf(summary.locator(".muted"), [
      "color",
    ]);
    expect(contrastRatio(color, side), theme).toBeGreaterThanOrEqual(4.5);
    expect(contrastRatio(count, side), theme).toBeGreaterThanOrEqual(4.5);
  }
});

test("P-E15 row 14: Volume covers cast a theme shadow and brighten on hover without losing contrast", async ({
  page,
}) => {
  await openStoryWith(page, ["Mùa nước nổi"]);
  for (const [view, selector, offset] of [
    ["Danh sách", ".volume-thumb", "0px 3px 8px 0px"],
    ["Lưới", ".volume-cover", "0px 8px 20px 0px"],
  ]) {
    await page.getByRole("radio", { name: view }).check();
    const cover = page.locator(selector).first();
    for (const theme of PE15_THEMES) {
      await setTheme(page, theme);
      const shadow = (alpha) =>
        tokenColor(page, `rgb(var(--shadow-rgb) / ${alpha})`);
      await page.mouse.move(0, 0);
      await expect(cover).toHaveCSS(
        "box-shadow",
        `${await shadow(0.18)} ${offset}`,
      );
      await expect(cover).toHaveCSS("filter", "none");
      await cover.hover();
      await expect(cover).toHaveCSS(
        "box-shadow",
        `${await shadow(0.26)} 0px 6px 14px 0px`,
      );
      await expect(cover).toHaveCSS("filter", "brightness(1.06)");
      const colors = await cover.evaluate((element) => ({
        back: getComputedStyle(element).backgroundColor,
        front: [element, ...element.querySelectorAll("small, b, em")].map(
          (node) => getComputedStyle(node).color,
        ),
      }));
      for (const front of colors.front)
        expect(
          contrastRatio(front, colors.back, 1.06),
          `${theme} ${view}`,
        ).toBeGreaterThanOrEqual(4.5);
    }
  }
  await page.emulateMedia({ forcedColors: "active" });
  await page.mouse.move(0, 0);
  await expect(page.locator(".volume-cover").first()).toHaveCSS(
    "box-shadow",
    "none",
  );
});

test("P-E15 row 16: the view choice border uses the control line", async ({
  page,
}) => {
  await openStoryWith(page, ["Mùa nước nổi"]);
  const choice = page.locator(".segmented");
  for (const theme of PE15_THEMES) {
    await setTheme(page, theme);
    const line = await tokenColor(page, "var(--color-control-line)");
    await expect(choice).toHaveCSS("border-top-color", line);
  }
});

test("P-E15 row 15: the hovered shelf card uses the control line and a soft shadow", async ({
  page,
}) => {
  await page.goto("/");
  const card = page.locator(".card").first();
  await expect(card).toBeVisible();
  for (const theme of PE15_THEMES) {
    await setTheme(page, theme);
    await page.mouse.move(0, 0);
    await expect(card).toHaveCSS("box-shadow", "none");
    await card.hover();
    const line = await tokenColor(page, "var(--color-control-line)");
    const shadow = await tokenColor(page, "rgb(var(--shadow-rgb) / 0.1)");
    await expect(card).toHaveCSS("border-top-color", line);
    await expect(card).toHaveCSS("box-shadow", `${shadow} 0px 8px 20px 0px`);
  }
});

for (const width of [1440, 840, 360]) {
  test(
    `P-E15 long names, 200 Chapters and empty Volumes stay inside the page at ${width} px`,
    { tag: width === 360 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await openStoryWith(
        page,
        [PE15_LONG, "", "Đ".repeat(200)],
        "?chapters=200",
      );
      const volumes = page.locator(".volume");
      await expect(volumes).toHaveCount(3);
      await expect(volumes.first().getByRole("listitem")).toHaveCount(200);
      await expect(volumes.nth(1)).toContainText("Quyển chưa có Chương nào.");
      expect(await hasSideScroll(page)).toBe(false);
      // Lệnh, tên và mũi tên của mọi Quyển nằm trong khung của Quyển đó.
      const spills = await volumes.evaluateAll(
        (nodes) =>
          nodes.flatMap((node) => {
            const frame = node.getBoundingClientRect();
            return [
              ...node.querySelectorAll(
                "summary, .volume-title, .volume-actions > *",
              ),
            ].filter((child) => {
              const rect = child.getBoundingClientRect();
              return rect.left < frame.left || rect.right > frame.right;
            });
          }).length,
      );
      expect(spills).toBe(0);
      await page.getByRole("radio", { name: "Lưới" }).check();
      await expect(page.locator(".volume-card")).toHaveCount(3);
      expect(await hasSideScroll(page)).toBe(false);
    },
  );
}

// Phiếu P-E73: Kệ tìm và sắp được, thẻ đủ thông tin, đầu trang theo B1.
const ipcOf = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const control = (page, name) => page.getByRole("button", { name, exact: true });
const search = (page) => page.getByRole("textbox", { name: "Tìm Truyện" });
const sorting = (page) => page.getByRole("combobox", { name: "Sắp xếp" });
const shelfRegion = (page) =>
  page.getByRole("region", { name: /^Truyện( · |$)/ });
const groupTabs = (page) =>
  page.getByRole("tablist", { name: "Mục khác trong Thư viện" });
const shelfReads = async (page) =>
  (await ipcOf(page).calls()).filter(
    ({ command }) => command === "libShelfList",
  );
const noSidewaysScroll = (page) =>
  page.evaluate(() => {
    const { scrollWidth, clientWidth } = document.documentElement;
    return scrollWidth <= clientWidth;
  });

test.describe("P-E73", () => {
  test.beforeEach(({ page }) => page.addInitScript(installSampleHook));

  test("typing part of a name without marks finds the story, and the filter survives leaving", async ({
    page,
  }) => {
    await page.goto("/");
    await search(page).focus();
    await page.keyboard.type("gio chuong");
    await expect(storyCards(page)).toHaveCount(1);
    await expect(search(page)).toBeFocused();
    const link = storyCards(page).getByRole("link");
    await expect(link).toHaveAccessibleName("Mùa gió chướng");
    await link.click();
    await page.getByRole("link", { name: "← Thư viện" }).click();
    await expect(search(page)).toHaveValue("gio chuong");
    await expect(storyCards(page)).toHaveCount(1);

    await search(page).fill("không có tên này");
    await expect(
      page.getByText("Không có Truyện nào khớp «không có tên này»."),
    ).toBeVisible();
    await control(page, "Xóa chữ đang tìm").click();
    await expect(storyCards(page)).toHaveCount(24);
    await expect(search(page)).toBeFocused();
  });

  test("letters still being composed do not start a search", async ({
    page,
  }) => {
    await page.goto("/");
    await search(page).focus();
    const before = (await shelfReads(page)).length;
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Input.imeSetComposition", {
      text: "gio",
      selectionStart: 3,
      selectionEnd: 3,
    });
    await page.waitForTimeout(400);
    expect((await shelfReads(page)).length).toBe(before);
    await cdp.send("Input.insertText", { text: "gió chướng" });
    await expect(storyCards(page)).toHaveCount(1);
    expect((await shelfReads(page)).at(-1).req.title_filter).toBe("gió chướng");
  });

  test("sorting asks the core and goes back to the first page", async ({
    page,
  }) => {
    await page.goto("/");
    await control(page, "Trang sau").click();
    await expect(page.getByText("Trang 2 / 2")).toBeVisible();
    await sorting(page).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("option")).toHaveText([
      "Thứ tự mặc định",
      "Sửa gần nhất",
      "Tên A–Z",
      "Tạo gần nhất",
    ]);
    await page.getByRole("option", { name: "Sửa gần nhất" }).click();
    await expect(page.getByText("Trang 1 / 2")).toBeVisible();
    expect((await shelfReads(page)).at(-1).req).toMatchObject({
      offset: 0,
      sort: "edited_utc_ms",
    });
  });

  test("a card shows its size and last edit, and a long name stays on two lines", async ({
    page,
  }) => {
    const story = (id, title, rest) => ({
      story_id: `00000000-0000-0000-0000-0000000001${id}`,
      title,
      description: null,
      cover_asset_id: null,
      created_utc_ms: 0,
      updated_utc_ms: 0,
      ...rest,
    });
    const now = Date.now();
    const long = "Một cái tên rất dài ".repeat(20).trim();
    await page.addInitScript(
      (replace) =>
        globalThis.lilikanSample.faults.push({
          command: "libShelfList",
          replace,
        }),
      {
        stories: [
          story("01", "Mùa gió chướng", {
            volume_count: 2,
            chapter_count: 16,
            last_edited: {
              utc_ms: now,
              chapter: { chapter_no: 12, title: "Cầu Bến Gió" },
            },
          }),
          story("02", long, {
            volume_count: 0,
            chapter_count: 3,
            last_edited: { utc_ms: now - 3 * 86_400_000, chapter: null },
          }),
        ],
        total_stories: 2,
        library_id: "00000000-0000-0000-0000-000000000001",
        library_context_id: "00000000-0000-0000-0000-000000000002",
      },
    );
    await page.setViewportSize({ width: 1100, height: 720 });
    await page.goto("/");
    const [first, second] = [
      storyCards(page).nth(0).getByRole("link"),
      storyCards(page).nth(1).getByRole("link"),
    ];
    await expect(first).toHaveAccessibleDescription(
      "2 Quyển · 16 Chương Sửa hôm nay · Chương 12",
    );
    await expect(second).toHaveAccessibleDescription(
      "Chưa chia Quyển · 3 Chương Sửa 3 ngày trước",
    );
    await expect(second.getByTitle(long)).toBeVisible();
    const heights = await second.getByTitle(long).evaluate((node) => ({
      height: node.getBoundingClientRect().height,
      line: parseFloat(getComputedStyle(node).lineHeight),
    }));
    expect(heights.height).toBeLessThanOrEqual(heights.line * 2 + 1);
    // Kệ ít Truyện thì chưa cần ô tìm.
    await expect(search(page)).toHaveCount(0);
    expect(await noSidewaysScroll(page)).toBe(true);
  });

  test("a held page keeps its label until the cards change, then focus stays usable", async ({
    page,
  }) => {
    await page.goto("/");
    await expect(storyCards(page)).toHaveCount(24);
    const ipc = ipcOf(page);
    const reads = (await shelfReads(page)).length;
    await ipc.hold("libShelfList", reads + 1);
    await control(page, "Trang sau").focus();
    await page.keyboard.press("Enter");
    await expect(shelfRegion(page)).toHaveAttribute("aria-busy", "true");
    await expect(page.getByText("Trang 1 / 2")).toBeVisible();
    await expect(storyCards(page)).toHaveCount(24);
    await ipc.release("libShelfList", reads + 1);
    await expect(page.getByText("Trang 2 / 2")).toBeVisible();
    await expect(shelfRegion(page)).toHaveAttribute("aria-busy", "false");
    await expect(storyCards(page)).toHaveCount(1);
    await expect(control(page, "Trang sau")).toBeDisabled();
    await expect(control(page, "Trang trước")).toBeFocused();

    await ipc.fail("libShelfList", reads + 2, "db.busy");
    await page.keyboard.press("Enter");
    await expect(control(page, "Thử lại")).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByText("Trang 1 / 2")).toBeVisible();
    await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  });

  test("a late answer for an older page is dropped", async ({ page }) => {
    await page.goto("/");
    await expect(storyCards(page)).toHaveCount(24);
    const ipc = ipcOf(page);
    const reads = (await shelfReads(page)).length;
    await ipc.hold("libShelfList", reads + 1);
    await control(page, "Trang sau").click();
    await search(page).fill("gio chuong");
    await expect(storyCards(page)).toHaveCount(1);
    await ipc.release("libShelfList", reads + 1);
    await page.waitForTimeout(100);
    await expect(storyCards(page).getByRole("link")).toHaveAccessibleName(
      "Mùa gió chướng",
    );
    await expect(page.getByText("Trang 1 / 1")).toBeVisible();
  });

  test("the first read shows waiting cards under the title and toolbar", async ({
    page,
  }) => {
    await page.addInitScript(() =>
      globalThis.lilikanSample.faults.push({
        command: "libShelfList",
        hold: true,
      }),
    );
    await page.goto("/");
    const region = page.getByRole("region", { name: "Truyện", exact: true });
    await expect(region).toHaveAttribute("aria-busy", "true");
    await expect(sorting(page)).toBeVisible();
    await expect(region.locator("ul[aria-hidden] > li")).toHaveCount(5);
  });

  test("the header follows B1 and the shelf uses the whole middle", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/");
    // Chưa có chỗ viết tiếp: «Tạo nháp» là nút chính.
    await expect(control(page, "+ Tạo nháp")).toHaveClass(/primary/);
    await control(page, "+ Tạo nháp").click();
    const editor = page.getByRole("textbox", { name: "Vùng viết" });
    await expect(editor).toBeFocused();
    await page.keyboard.type("Nước lên chậm.");
    await expect(page.locator("[data-status-save]")).toContainText(
      "Đã lưu trên máy",
    );
    await nav(page).getByRole("link", { name: "Thư viện" }).click();

    await expect(control(page, "Viết tiếp")).toHaveClass(/primary/);
    await expect(control(page, "+ Tạo nháp")).not.toHaveClass(/primary/);
    const order = [
      control(page, "Viết tiếp"),
      control(page, "+ Tạo nháp"),
      control(page, "Lệnh của Thư viện"),
    ];
    await order[0].focus();
    const title = await page.getByRole("heading", { level: 1 }).boundingBox();
    let left = title.x;
    for (const [index, item] of order.entries()) {
      if (index > 0) await page.keyboard.press("Tab");
      await expect(item).toBeFocused();
      const box = await item.boundingBox();
      expect(box.x).toBeGreaterThan(left);
      expect(box.y).toBeLessThan(title.y + title.height + 40);
      left = box.x;
    }
    const shelf = await shelfRegion(page).boundingBox();
    expect(shelf.width).toBeGreaterThan(1180);

    // «+ Tạo Truyện» ở đầu khu Truyện, cùng hàng với tiêu đề khu.
    await expect(
      shelfRegion(page).getByRole("button", { name: "+ Tạo Truyện" }),
    ).toBeVisible();

    await order[2].click();
    await expect(page.getByRole("menuitem")).toHaveText([
      "Sao lưu, phục hồi…",
      "Nhập gói…",
      "Bộ công cụ cho Truyện mới",
    ]);
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(/#\/settings/);
  });

  test("a read-only vault says so once and locks every write", async ({
    page,
  }) => {
    await page.goto("/?vault=read-only");
    const sentence = messages["loi.vault.read_only"];
    await expect(page.getByText(sentence)).toHaveCount(1);
    await expect(page.getByText(messages["library.draft.locked"])).toHaveCount(
      0,
    );
    await expect(control(page, "+ Tạo nháp")).toBeDisabled();
    await expect(control(page, "+ Tạo Truyện")).toBeDisabled();
  });

  test("the group strip stays reachable at the end of a long Wiki tab", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 600 });
    await page.goto("/");
    const strip = groupTabs(page);
    await strip.getByRole("tab", { name: "Wiki 9" }).click();
    await expect(
      page.getByRole("tabpanel").getByRole("link").first(),
    ).toBeVisible();
    await page
      .locator(".scroll-pane")
      .evaluate((pane) => pane.scrollTo(0, pane.scrollHeight));
    await expect(strip).toBeInViewport({ ratio: 1 });
    const last = strip.getByRole("tab").last();
    await expect(last).toHaveText("Lưu trữ 0");
    await last.click();
    await expect(last).toHaveAttribute("aria-selected", "true");
    expect(await noSidewaysScroll(page)).toBe(true);
  });

  test("items reached by keyboard show their whole focus ring below the strip", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 600 });
    await page.goto("/");
    const strip = groupTabs(page);
    await strip.getByRole("tab", { name: "Wiki 9" }).click();
    const panel = page.getByRole("tabpanel");
    await panel.getByRole("link").last().focus();
    const create = panel.getByRole("button", { name: "+ Tạo hồ sơ" });
    // Đi ngược từ cuối trang, nên mỗi mục hiện ra từ phía dưới dải tab.
    for (let step = 0; step < 20; step += 1) {
      await page.keyboard.press("Shift+Tab");
      if (await create.evaluate((node) => node === document.activeElement))
        break;
    }
    await expect(create).toBeFocused();
    // Chờ trang cuộn xong rồi mới đo.
    await page.evaluate(
      () =>
        new Promise((done) =>
          requestAnimationFrame(() => requestAnimationFrame(done)),
        ),
    );
    const hidden = await create.evaluate((node) => {
      const bar = document
        .querySelector('[role="tablist"]')
        .getBoundingClientRect();
      const { outlineWidth, outlineOffset } = getComputedStyle(node);
      const ring = parseFloat(outlineWidth) + parseFloat(outlineOffset);
      return bar.bottom - (node.getBoundingClientRect().top - ring);
    });
    // Vị trí cuộn làm tròn theo điểm ảnh nên còn lệch dưới 1 px.
    expect(hidden).toBeLessThan(1);
  });

  test("an idea keeps the vault from looking empty, and an unread count does too", async ({
    page,
  }) => {
    const empty = page.getByRole("heading", { name: /^Chưa có gì trong/ });
    await page.goto("/?sample=empty");
    await expect(empty).toBeVisible();
    await page.addInitScript(() =>
      globalThis.lilikanSample.faults.push({
        command: "wikiProfileList",
        code: "db.busy",
      }),
    );
    await page.reload();
    await expect(page.getByText("Chưa có Truyện nào.")).toBeVisible();
    await expect(empty).toHaveCount(0);
    await expect(control(page, "+ Tạo Truyện")).toBeVisible();
    // Đọc lỗi thì tab không có số.
    await expect(groupTabs(page).getByRole("tab").nth(1)).toHaveText("Wiki");
  });

  test("a vault with only archived items leads to the archive", async ({
    page,
  }) => {
    await page.addInitScript(() =>
      globalThis.lilikanSample.faults.push({
        command: "vaultArchiveList",
        replace: {
          items: [],
          counts: [{ item_kind: "story", count: 2 }],
          next: null,
        },
      }),
    );
    await page.goto("/?sample=empty");
    await expect(page.getByText("Chưa có Truyện nào.")).toBeVisible();
    await control(page, "Xem Lưu trữ").click();
    const tab = groupTabs(page).getByRole("tab", { name: "Lưu trữ 2" });
    await expect(tab).toBeFocused();
    await expect(tab).toHaveAttribute("aria-selected", "true");
  });

  test("a locked vault offers to open the same vault again", async ({
    page,
  }) => {
    await page.goto("/");
    await expect(storyCards(page)).toHaveCount(24);
    const ipc = ipcOf(page);
    const reads = (await shelfReads(page)).length;
    await ipc.fail("libShelfList", reads + 1, "vault.locked");
    await control(page, "Trang sau").click();
    await page
      .getByRole("dialog")
      .getByRole("button", { name: "Đóng" })
      .last()
      .click();
    await expect(control(page, "Thử lại")).toHaveCount(0);
    await control(page, "Mở lại kho").click();
    await expect(storyCards(page).first()).toBeVisible();
    const opened = (await ipc.calls()).filter(
      ({ command }) => command === "vaultOpen",
    );
    expect(opened.length).toBe(2);
  });
});
