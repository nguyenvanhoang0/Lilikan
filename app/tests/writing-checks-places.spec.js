import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { paperName } from "./support/paper-name.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Cột Kiểm tra khi một từ lặp ở nhiều nơi, và khi chỗ đã bỏ qua dài thêm (phiếu P-G95). Số đầu tên ca là hàng ở Bảng ca.
const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const SAMPLE_KEY = "lilikan.sample";
const PATCH_KEY = "lilikan.sample.patch";
const SUDDEN = "Trời bỗng tối. Đò bỗng nghiêng, nước bỗng dâng.";
// Tiếng không trùng nhau, để hai nơi lặp cách nhau quá khoảng báo.
const words = (from, count) =>
  Array.from({ length: count }, (_, i) => `chữ${from + i}`).join(" ");
// Chữ hoa đầu câu, không thì bộ tính coi là một câu.
const sentences = (from, count) =>
  Array.from(
    { length: count },
    (_, i) => `C${words(from + i * 10, 10).slice(1)}.`,
  ).join(" ");
const THREE = [
  SUDDEN,
  sentences(1000, 12),
  SUDDEN,
  sentences(2000, 12),
  SUDDEN,
];

const checks = (page) => page.locator("[data-writing-checks]");
const section = (page, id) => page.locator(`[data-check-section="${id}"]`);
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const go = (page, title) =>
  checks(page).locator("[data-go]").filter({ hasText: title });
const hits = (page) => page.locator(".check-hit");
const walk = (page) => checks(page).locator("[data-check-walk]");
const toast = (page) => page.locator("[data-toast]");
const ipcOf = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const sent = async (page, command) =>
  (await ipcOf(page).calls())
    .filter((call) => call.command === command)
    .map(({ req }) => req);

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.addInitScript(installSampleHook);
  // Kho mẫu đã sửa giữa ca thì lần tải sau mới dùng, vì app ghi đè lúc rời trang.
  await page.addInitScript(
    ([from, to]) => {
      const patched = sessionStorage.getItem(from);
      if (patched !== null) sessionStorage.setItem(to, patched);
      sessionStorage.removeItem(from);
    },
    [PATCH_KEY, SAMPLE_KEY],
  );
});

async function write(page, lines) {
  await expect(editor(page)).toBeFocused();
  for (const [index, line] of lines.entries()) {
    if (index > 0) await page.keyboard.press("Enter");
    await page.keyboard.insertText(line);
  }
}

async function newChapter(page, title, lines) {
  await button(page, "Chương mới").click();
  await write(page, lines);
  await paperName(page).click();
  await page.keyboard.type(title);
  await page.keyboard.press("Enter");
}

async function showColumn(page) {
  if ((await checks(page).count()) === 0)
    await button(page, "Kiểm tra").click();
  await expect(section(page, "totals")).toBeVisible();
}

async function openChecks(page, lines) {
  await page.goto("/");
  await button(page, "+ Tạo Truyện").click();
  await newChapter(page, "Cầu", lines);
  await showColumn(page);
}

async function dismiss(page, title, scope) {
  await button(checks(page), `Bỏ qua ${title}`).click();
  await button(checks(page), scope).click();
}

// Vùng viết vừa nhận focus thì ProseMirror đặt lại vùng chọn cũ sau 20 ms, nên phải chờ qua lúc đó rồi mới chọn chữ.
async function focusText(page) {
  const focused = await editor(page).evaluate(
    (element) => element === element.ownerDocument.activeElement,
  );
  if (focused) return;
  await editor(page).evaluate((element) => element.focus());
  await page.waitForTimeout(100);
}

// Ghi đè chữ đang tô đầu tiên, như tác giả bôi đen rồi gõ.
async function rewrite(page, text) {
  const left = (await hits(page).count()) - 1;
  await focusText(page);
  await hits(page)
    .first()
    .evaluate((element) =>
      element.ownerDocument.getSelection().selectAllChildren(element),
    );
  await page.keyboard.insertText(text);
  await expect(hits(page)).toHaveCount(left);
}

async function typeAtEndOf(page, index, text) {
  await focusText(page);
  await editor(page)
    .locator("p")
    .nth(index)
    .evaluate((element) => {
      const selection = element.ownerDocument.getSelection();
      selection.selectAllChildren(element);
      selection.collapseToEnd();
    });
  await page.keyboard.insertText(text);
}

const paragraphOf = (page) =>
  hits(page)
    .first()
    .evaluate((element) =>
      [...element.closest("[contenteditable]").querySelectorAll("p")].indexOf(
        element.closest("p"),
      ),
    );

test("2b finishing one place says how many are left, and one press goes to the next", async ({
  page,
}) => {
  await openChecks(page, THREE);
  const row = go(page, "“bỗng” × 3");
  await expect(section(page, "repeat").locator("li")).toHaveCount(1);
  await expect(row).toContainText("đoạn 1 · còn 2 nơi khác trong Chương");
  await page.clock.install();

  for (const [place, left] of [
    [0, 2],
    [2, 1],
  ]) {
    await row.click();
    await expect(walk(page)).toContainText("1 / 3");
    expect(await paragraphOf(page)).toBe(place);
    await rewrite(page, "ấy");
    await page.clock.runFor(1000);
    // Chưa xong nơi này thì dòng vẫn nói về nó, dù bộ tính đã sang nơi kế.
    await expect(row).toContainText(`đoạn ${place + 1} · còn ${left} nơi`);
    await expect(walk(page)).toContainText("còn 2 chỗ");
    await rewrite(page, "ấy");
    await rewrite(page, "ấy");
    const done = `Xong chỗ này · còn ${left} nơi`;
    await expect(walk(page)).toContainText(done);
    await page.clock.runFor(1000);
    await expect(walk(page)).toContainText(done);
    await expect(checks(page)).not.toContainText("Đã sửa hết");
  }

  await row.click();
  expect(await paragraphOf(page)).toBe(4);
  for (let turn = 0; turn < 3; turn += 1) await rewrite(page, "ấy");
  await expect(walk(page)).toContainText("Đã sửa hết");
  await page.clock.runFor(1000);
  await expect(walk(page)).toContainText("Đã sửa hết");
  await expect(walk(page)).not.toContainText("nơi");
  await page.clock.runFor(8000);
  await expect(walk(page)).toHaveCount(0);
  await expect(section(page, "repeat").locator("li")).toHaveCount(0);
});

test("2b the finished place gives way to the next one by itself", async ({
  page,
}) => {
  await openChecks(page, THREE);
  await page.clock.install();
  const row = go(page, "“bỗng” × 3");
  await row.click();
  for (let turn = 0; turn < 3; turn += 1) await rewrite(page, "ấy");
  await expect(walk(page)).toContainText("Xong chỗ này · còn 2 nơi");
  await page.clock.runFor(9000);
  await expect(walk(page)).toHaveCount(0);
  await expect(hits(page)).toHaveCount(0);
  await expect(row).toContainText("đoạn 3 · còn 1 nơi khác trong Chương");
});

test("2c dismissing one place says where, what is left, and the row moves on", async ({
  page,
}) => {
  await openChecks(page, THREE);
  const row = go(page, "“bỗng” × 3");
  await dismiss(page, "“bỗng” × 3", "Chỗ này");
  await expect(toast(page)).toContainText(
    "Bỏ qua “bỗng” × 3 ở đoạn 1 · còn 2 nơi · báo lại ở cuối mục Kiểm tra",
  );
  await expect(row).toContainText("đoạn 3 · còn 1 nơi khác trong Chương");
  await dismiss(page, "“bỗng” × 3", "Chỗ này");
  await expect(row).toContainText("đoạn 5");
  await expect(row).not.toContainText("nơi khác");
  await dismiss(page, "“bỗng” × 3", "Chỗ này");
  // Nơi cuối cùng thì nói như thường.
  await expect(toast(page).last()).toContainText("“bỗng” × 3 · chỗ này ·");
  await expect(section(page, "repeat")).toContainText(
    "Không còn chỗ nào ngoài 3 chỗ đã bỏ qua.",
  );
});

test("1b what was dismissed in another Chapter is not counted in a clean one", async ({
  page,
}) => {
  await openChecks(page, [SUDDEN]);
  await dismiss(page, "“bỗng” × 3", "Cả Truyện");
  await expect(section(page, "repeat")).toContainText(
    "Không còn chỗ nào ngoài 1 chỗ đã bỏ qua.",
  );
  await page.getByRole("link", { name: /^(← |Về )/ }).click();
  await newChapter(page, "Bến", ["Gió lên."]);
  await showColumn(page);
  await expect(section(page, "totals")).toContainText("Tiếng 2");
  // Lượt bỏ qua vẫn có hiệu lực ở đây, chỉ là không che chỗ nào.
  await expect(button(checks(page), "Đã bỏ qua · 1")).toBeVisible();
  await expect(section(page, "repeat")).toContainText(
    "Không có từ nào lặp từ 3 lần trong 100 tiếng.",
  );
});

// Đoạn nhiều câu ngắn, nên chỉ đoạn là dài.
const openLong = (page) => openChecks(page, [sentences(1000, 21)]);

test("4 a dismissed paragraph is told again after growing by another limit, and quiet once more when dismissed again", async ({
  page,
}) => {
  await openLong(page);
  const length = section(page, "length");
  await button(length, "Bỏ qua Đoạn 210 tiếng ở đoạn 1").click();
  await expect(length).toContainText(
    "Không còn chỗ nào ngoài 1 chỗ đã bỏ qua.",
  );
  await typeAtEndOf(page, 0, " Gió lên.");
  await expect(section(page, "totals")).toContainText("Tiếng 212");
  await expect(length.locator("li")).toHaveCount(0);

  await typeAtEndOf(page, 0, ` ${sentences(3000, 60)}`);
  await button(length, "Bỏ qua Đoạn 812 tiếng ở đoạn 1").click();
  await expect(length.locator("li")).toHaveCount(0);
  // Hai lượt của một đoạn là một chỗ.
  await expect(length).toContainText(
    "Không còn chỗ nào ngoài 1 chỗ đã bỏ qua.",
  );
  const keys = (await sent(page, "edCheckDismissalAdd")).map(({ key }) => key);
  expect(keys).toEqual([
    expect.stringMatching(/^paragraph:[^|]+\|n=210$/),
    expect.stringMatching(/^paragraph:[^|]+\|n=812$/),
  ]);

  await button(checks(page), "Đã bỏ qua · 1").click();
  await button(checks(page), "Báo lại Đoạn 812 tiếng").click();
  await expect(go(page, "Đoạn 812 tiếng")).toBeFocused();
  await expect(checks(page).locator("[data-check-dismissed]")).toHaveCount(0);
  await expect
    .poll(async () => (await sent(page, "edCheckDismissalRemove")).length)
    .toBe(2);
});

test("4 a refused dismissal of a long paragraph is told under its row", async ({
  page,
}) => {
  await openLong(page);
  await ipcOf(page).fail("edCheckDismissalAdd", 1, "db.busy");
  await button(checks(page), "Bỏ qua Đoạn 210 tiếng ở đoạn 1").click();
  const row = checks(page)
    .locator("[data-check-row]")
    .filter({ hasText: "Đoạn 210 tiếng" });
  await expect(row.locator("[data-check-failure]")).toContainText(
    "Chưa bỏ qua được Đoạn 210 tiếng.",
  );
  await expect(page.locator("[data-check-failure]")).toHaveCount(1);
});

const profile = (id, title, scope_id, shared) => ({
  id,
  scope_id,
  title,
  shared,
  other_names: [],
  tags: [],
  archived: false,
  aliases: [],
  type_codes: [],
  summary: null,
  updated_utc_ms: 0,
  redirected_from: null,
  types: [],
  sections: [],
  suggestions: [],
});

// Đặt hồ sơ vào kho mẫu rồi mở lại app ở đúng bài đang viết.
async function reopenWith(page, saved, profiles) {
  await expect
    .poll(() =>
      page.evaluate(
        ([key, part]) => (sessionStorage.getItem(key) ?? "").includes(part),
        [SAMPLE_KEY, saved],
      ),
    )
    .toBe(true);
  await page.evaluate(
    ([from, to, list]) => {
      const state = JSON.parse(sessionStorage.getItem(from));
      const story = state.stories[0]?.story.story_id;
      state.wiki = list.map((item) => ({
        ...item,
        scope_id: item.scope_id ?? story,
      }));
      sessionStorage.setItem(to, JSON.stringify(state));
    },
    [SAMPLE_KEY, PATCH_KEY, profiles],
  );
  await page.reload();
  await expect(editor(page)).toBeVisible();
  await showColumn(page);
}

test("3 a name written with either tone placement matches its profile", async ({
  page,
}) => {
  await openChecks(page, ["Hoà cười. Rồi Hoà đi, gặp Hòa ở bến."]);
  await reopenWith(page, "gặp Hòa", [profile("hoa", "Hòa", null, false)]);
  await expect(section(page, "wiki").locator("li b")).toHaveText([
    "Hòa · 3 chỗ khớp tên",
  ]);
  await go(page, "Hòa · 3 chỗ").click();
  await expect(hits(page)).toHaveText(["Hoà", "Hoà", "Hòa"]);
});

test("5 a draft outside any Story reads the shared profiles, without Gắn", async ({
  page,
}) => {
  await page.goto("/?sample=empty");
  await button(page, "Tạo nháp").click();
  await write(page, [
    "Quyên đẩy cửa. Quyên thắp đèn. Quyên ngồi xuống.",
    ...THREE,
    "Gặp Quyên ở cuối bài.",
  ]);
  await reopenWith(page, "cuối bài", [
    profile("quyen", "Quyên", workspace.library_id, true),
    profile("lan", "Đèn", "another-story", false),
  ]);
  const wiki = section(page, "wiki");
  await expect(wiki.locator("li b")).toHaveText(["Quyên · 4 chỗ khớp tên"]);
  await expect(wiki.getByRole("button", { name: /^Gắn/ })).toHaveCount(0);
  await expect(section(page, "repeat").locator("li b")).toHaveText([
    "“bỗng” × 3",
  ]);
  await expect(go(page, "“bỗng” × 3")).toContainText(
    "còn 2 nơi khác trong bản thảo",
  );
  await button(wiki, "Mở hồ sơ Quyên").click();
  await expect(page).toHaveURL(/wiki-profile\?id=quyen/);
});

test("5 failing to read the shared profiles is told inside Từ khóa Wiki", async ({
  page,
}) => {
  await page.goto("/?sample=empty");
  await button(page, "Tạo nháp").click();
  await write(page, [SUDDEN]);
  // Thư viện đã đọc hồ sơ vài lần trước khi cột mở.
  const before = (await sent(page, "wikiProfileList")).length;
  await ipcOf(page).fail("wikiProfileList", before + 1, "db.busy");
  await showColumn(page);
  const wiki = section(page, "wiki");
  await expect(wiki).toContainText("Chưa đọc được tên trong Wiki.");
  await expect(go(page, "“bỗng” × 3")).toBeVisible();
  await button(wiki, "Thử lại").click();
  await expect(wiki).toContainText("Chưa thấy tên nào khớp hồ sơ Wiki.");
});

for (const width of [1100, 1440])
  test(`2 the longer row stays inside the column at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await openChecks(page, THREE);
    await go(page, "“bỗng” × 3").click();
    for (let turn = 0; turn < 3; turn += 1) await rewrite(page, "ấy");
    await expect(walk(page)).toContainText("Xong chỗ này");
    const size = await checks(page).evaluate((element) => ({
      overflow: element.scrollWidth - element.clientWidth,
      small: [...element.querySelectorAll("button")].filter((target) => {
        const { width, height } = target.getBoundingClientRect();
        return width < 24 || height < 24;
      }).length,
    }));
    expect(size).toEqual({ overflow: 0, small: 0 });
  });

test("P-C50 row 25: fixing one run of sentences with the same start counts the runs left", async ({
  page,
}) => {
  const run = "Anh đi. Anh về. Anh ngủ.";
  await openChecks(page, [`${run} Trời tối. ${run} Gió lên. ${run}`]);
  const rows = section(page, "length").locator("li");
  await expect(rows).toHaveCount(3);
  await page.clock.install();
  await rows.first().getByRole("button").first().click();
  await expect(walk(page)).toContainText("1 / 3");
  await rewrite(page, "Cô");
  await rewrite(page, "Họ");
  await rewrite(page, "Em");
  await expect(walk(page)).toContainText("Xong chỗ này · còn 2 nơi");
  await page.clock.runFor(1000);
  await expect(walk(page)).toContainText("Xong chỗ này · còn 2 nơi");
});
