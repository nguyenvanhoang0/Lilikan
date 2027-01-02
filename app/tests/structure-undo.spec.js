import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Ctrl+Z ngoài vùng gõ và «Chương mới» vào đúng Quyển (phiếu P-F74), trên bộ lệnh mẫu.
const SAMPLE_KEY = "lilikan.sample";
const id = (group, number) =>
  `f7400000-0000-4000-800${group}-${String(number).padStart(12, "0")}`;
const STORY = id(0, 1);
const OTHER = id(0, 2);
const CONTEXT = id(5, 1);
const volumeId = (number) => id(1, number);
const chapterId = (number) => id(2, number);
const docId = (number) => id(3, number);

test.describe.configure({ mode: "parallel" });
test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

const written = {
  type: "doc",
  content: [{ type: "paragraph", content: [{ type: "text", text: "Chữ" }] }],
};
const blank = { type: "doc", content: [{ type: "paragraph" }] };

// `chapters`: Quyển chứa của Chương 1, 2, 3… theo thứ tự kể (0 là ngoài Quyển). `archived`: hàng ở Lưu trữ.
async function seed(
  page,
  { volumes = [], chapters = [], archived = [], lastBlank = false },
) {
  const story = (story_id, title, context_id, owned) => ({
    story: {
      story_id,
      title,
      description: null,
      cover_asset_id: null,
      created_utc_ms: 1,
      updated_utc_ms: 1,
    },
    context_id,
    volumes: owned,
    genre: null,
    word_count: null,
  });
  const state = {
    stories: [
      story(
        STORY,
        "Mùa gió chướng",
        CONTEXT,
        volumes.map((title, index) => ({
          volume_id: volumeId(index + 1),
          title,
          cover_asset_id: null,
        })),
      ),
      story(OTHER, "Chợ nổi", id(5, 2), []),
    ],
    chapters: chapters.map((volume, index) => ({
      chapter_id: chapterId(index + 1),
      story_id: STORY,
      volume_id: volume === 0 ? null : volumeId(volume),
      title:
        lastBlank && index === chapters.length - 1 ? "" : `Tên ${index + 1}`,
      kind_id: "main",
      position_no: index + 1,
      chapter_no: index + 1,
      sort_key: String(index + 1).padStart(8, "0"),
      doc_id: docId(index + 1),
    })),
    docs: Object.fromEntries(
      chapters.map((_, index) => {
        const empty = lastBlank && index === chapters.length - 1;
        return [
          docId(index + 1),
          {
            context_id: CONTEXT,
            version_id: "v",
            revision_id: "r",
            content: empty ? blank : written,
            ...(empty ? { blank_history: true } : {}),
          },
        ];
      }),
    ),
    ops: {},
    doc_points: {},
    space_point: null,
    diagnostics: [],
    archive: { rows: archived, restored: {} },
  };
  await page.addInitScript(
    ({ key, value }) => {
      if (!sessionStorage.getItem(key)) sessionStorage.setItem(key, value);
    },
    { key: SAMPLE_KEY, value: JSON.stringify(state) },
  );
}

const stored = (page) =>
  page.evaluate((key) => {
    const state = JSON.parse(sessionStorage.getItem(key));
    return state.chapters
      .filter((item) => item.archived !== true)
      .toSorted((a, b) => a.sort_key.localeCompare(b.sort_key))
      .map((item) => [item.title, item.chapter_no, item.volume_id]);
  }, SAMPLE_KEY);

const STORY_URL = `/#/story/${STORY}`;
const ARCHIVE_URL = "/#/p/archive";
const volumeUrl = (number) => `${STORY_URL}/volume/${volumeId(number)}`;
async function open(page, url) {
  await page.goto(url);
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}
const go = (page, url) =>
  page.evaluate((hash) => (location.hash = hash), url.slice(1));

const button = (root, name) => root.getByRole("button", { name, exact: true });
const rows = (page) => page.locator("[data-chapter]");
const row = (page, title) => rows(page).filter({ hasText: title });
const numberOf = (page, title) => row(page, title).locator(".number");
const more = (page, title) => row(page, title).locator("[data-more] button");
const item = (page, name) => page.getByRole("menuitem", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const undoButton = (page) => button(toast(page), "Hoàn tác");
const ctrlZ = (page) => page.keyboard.press("Control+z");
const EMPTY = "Không còn gì để hoàn tác ở đây.";
const PAGE_TITLE = (page) => page.getByRole("heading", { level: 1 });

async function command(page, title, name) {
  await more(page, title).click();
  await item(page, name).click();
}

// «Xuống» một bậc: Chương `title` đổi chỗ với Chương ngay sau.
async function down(page, title) {
  await command(page, title, "Xuống");
  await button(dialog(page), "Áp thay đổi").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText("Đã đổi thứ tự");
}

async function rename(page, from, to) {
  await button(page, `Đổi tên ${from}`).click();
  const field = page.getByRole("textbox", { name: `Đổi tên ${from}` });
  await field.fill(to);
  await field.press("Enter");
  await expect(field).toHaveCount(0);
}

const TWO = { volumes: ["Một", "Hai"], chapters: [1, 1, 1, 2, 2] };

test("1, 6: a move is undone after its message has gone, then nothing is left", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  const before = await stored(page);
  await down(page, "Tên 1");
  await expect(numberOf(page, "Tên 1")).toHaveText("2");
  // Thông báo tự ẩn sau 8 giây; phím vẫn còn tác dụng.
  await expect(toast(page)).toHaveCount(0, { timeout: 12_000 });
  await ctrlZ(page);
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
  await expect(numberOf(page, "Tên 1")).toHaveText("1");
  expect(await stored(page)).toEqual(before);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(EMPTY);
  expect(await stored(page)).toEqual(before);
});

test("1, 3: archive, rename and gather come back one by one, newest first", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1, 0, 0, 0] });
  await open(page, STORY_URL);
  const before = await stored(page);

  await button(page, "Gom vào Quyển…").click();
  for (const name of [/Tên 3/, /Tên 4/])
    await dialog(page).getByRole("checkbox", { name }).uncheck();
  await button(dialog(page), "Tiếp").click();
  await button(dialog(page), "Gom 1 Chương").click();
  await expect(toast(page)).toContainText("Đã gom 1 Chương");
  const gathered = await stored(page);
  await rename(page, "Tên 3", "Bến cũ");
  const renamed = await stored(page);
  await command(page, "Tên 4", "Lưu trữ");
  await expect(toast(page)).toContainText("Đã lưu trữ Chương 4 · Tên 4");
  await expect(row(page, "Tên 4")).toHaveCount(0);

  await ctrlZ(page);
  await expect(toast(page)).toContainText("«Tên 4» trở lại");
  await expect(row(page, "Tên 4")).toHaveCount(1);
  expect(await stored(page)).toEqual(renamed);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(
    "Đã hoàn tác đổi tên. «Bến cũ» về «Tên 3».",
  );
  await expect(row(page, "Tên 3")).toHaveCount(1);
  expect(await stored(page)).toEqual(gathered);
  await ctrlZ(page);
  await expect(toast(page)).toContainText("Đã hoàn tác lượt gom");
  expect(await stored(page)).toEqual(before);
});

test("1: names of the story and the volume come back, also to no name", async ({
  page,
}) => {
  await seed(page, { volumes: [""], chapters: [1] });
  await open(page, volumeUrl(1));
  await rename(page, "Chưa đặt tên", "Nước rong");
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(
    "Đã hoàn tác đổi tên. «Nước rong» về «Chưa đặt tên».",
  );
  await expect(PAGE_TITLE(page)).toHaveText("Chưa đặt tên");
  await go(page, STORY_URL);
  await rename(page, "Mùa gió chướng", "Gió mùa");
  await ctrlZ(page);
  await expect(PAGE_TITLE(page)).toHaveText("Mùa gió chướng");
});

test("2: in a text field the key stays with the text", async ({ page }) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  await down(page, "Tên 1");
  const moved = await stored(page);
  await button(page, "Đổi tên Tên 3").click();
  const field = page.getByRole("textbox", { name: "Đổi tên Tên 3" });
  await field.press("End");
  await page.keyboard.type(" cũ");
  await ctrlZ(page);
  await expect(field).not.toHaveValue("Tên 3 cũ");
  await expect(toast(page)).not.toContainText("Đã hoàn tác");
  expect(await calls(page, "libChaptersMoveUndo")).toEqual([]);
  await field.press("Escape");
  await expect(field).toHaveCount(0);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
  expect(await stored(page)).not.toEqual(moved);
});

test("2: a radio is not a text field", async ({ page }) => {
  await seed(page, TWO);
  await open(page, STORY_URL);
  await rename(page, "Mùa gió chướng", "Gió mùa");
  await page.getByRole("radio", { name: "Lưới" }).check();
  await expect(page.getByRole("radio", { name: "Lưới" })).toBeFocused();
  await ctrlZ(page);
  await expect(PAGE_TITLE(page)).toHaveText("Mùa gió chướng");
});

test("3b: a label set after a move is undone first, and the move stays", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  await down(page, "Tên 1");
  const moved = await stored(page);
  await button(page, "Trạng thái Chương 3: Dự kiến").click();
  await page.getByRole("menuitemradio", { name: "Đang viết" }).click();
  await expect(toast(page)).toContainText("Đã đổi nhãn Chương 3");
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(
    "Đã hoàn tác. Nhãn Chương 3 về Dự kiến.",
  );
  expect(await stored(page)).toEqual(moved);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
});

test("3c: a new chapter blocks once, then the move before it comes back", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  await down(page, "Tên 1");
  await go(page, volumeUrl(2));
  await expect(rows(page)).toHaveCount(2);
  await button(page, "Chương mới").click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeVisible();
  await go(page, volumeUrl(2));
  await expect(rows(page)).toHaveCount(3);
  const created = await stored(page);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(
    "Tạo Chương 6 không hoàn tác được bằng Ctrl+Z.",
  );
  expect(await stored(page)).toEqual(created);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
  expect((await stored(page))[0][0]).toBe("Tên 1");
});

test("3c: opening a blank chapter that was already there leaves no mark", async ({
  page,
}) => {
  await seed(page, { ...TWO, lastBlank: true });
  await open(page, volumeUrl(1));
  await down(page, "Tên 1");
  await go(page, volumeUrl(2));
  await expect(rows(page)).toHaveCount(2);
  await button(page, "Chương mới").click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeVisible();
  await go(page, volumeUrl(2));
  await expect(rows(page)).toHaveCount(2);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
});

test("3c: a new draft blocks in its own story", async ({ page }) => {
  await seed(page, TWO);
  await open(page, STORY_URL);
  await rename(page, "Mùa gió chướng", "Gió mùa");
  await page.getByRole("button", { name: "+ Bản thảo" }).click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeVisible();
  await go(page, STORY_URL);
  await expect(PAGE_TITLE(page)).toHaveText("Gió mùa");
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(
    "Tạo bản thảo không hoàn tác được bằng Ctrl+Z.",
  );
  await ctrlZ(page);
  await expect(PAGE_TITLE(page)).toHaveText("Mùa gió chướng");
});

test("4, 4d: works from the other page of the story, reads it again and keeps the focus there", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  const before = await stored(page);
  await down(page, "Tên 1");

  await go(page, `/#/story/${OTHER}`);
  await expect(PAGE_TITLE(page)).toHaveText("Chợ nổi");
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(EMPTY);
  expect(await stored(page)).not.toEqual(before);

  await go(page, STORY_URL);
  await expect(PAGE_TITLE(page)).toHaveText("Mùa gió chướng");
  const first = page.locator(".volume").first().locator("ol a, ul a").first();
  await expect(first).toHaveText("Tên 2");
  const focused = button(page, "Quyển mới");
  await focused.focus();
  await ctrlZ(page);
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
  await expect(first).toHaveText("Tên 1");
  await expect(focused).toBeFocused();
  expect(await stored(page)).toEqual(before);
});

test("4b: opening another vault with the same stories starts an empty list", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  await down(page, "Tên 1");
  await go(page, "/#/settings/data");
  await button(page, "Phục hồi toàn Thư viện…").click();
  await button(dialog(page), "Tiếp").click();
  await dialog(page)
    .getByRole("textbox", { name: "Tên thư mục kho mới" })
    .fill("Kho cũ");
  await button(dialog(page), "Phục hồi").click();
  await button(dialog(page), "Mở kho mới").click();
  await expect(page.getByRole("region", { name: "Kho bản sao" })).toBeVisible();
  await go(page, volumeUrl(1));
  await expect(rows(page)).toHaveCount(3);
  const shown = await stored(page);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(EMPTY);
  expect(await stored(page)).toEqual(shown);
});

test("4c: three chapters gathered, one of them moved: both turns come back exactly", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1, 0, 0, 0] });
  await open(page, STORY_URL);
  const before = await stored(page);
  await button(page, "Gom vào Quyển…").click();
  for (const name of [/Tên 2/, /Tên 3/, /Tên 4/])
    await dialog(page).getByRole("checkbox", { name }).check();
  await button(dialog(page), "Tiếp").click();
  await button(dialog(page), "Gom 3 Chương").click();
  await expect(toast(page)).toContainText("Đã gom 3 Chương");
  const gathered = await stored(page);
  await go(page, volumeUrl(1));
  await down(page, "Tên 2");
  // Hai lần bấm liền nhau: lần sau chờ lần trước xong.
  await ctrlZ(page);
  await ctrlZ(page);
  await expect(toast(page)).toContainText("Đã hoàn tác lượt gom");
  expect(await stored(page)).toEqual(before);
  expect(await calls(page, "libChaptersMoveUndo")).toHaveLength(2);
  expect(gathered).not.toEqual(before);
});

const archivedChapter = {
  number: 3,
  object_id: id(2, 9),
  item_kind: "chapter",
  title: "Cầu Bến Gió",
  scope_id: STORY,
  story_id: STORY,
  story_title: "Mùa gió chướng",
  archived_utc_ms: Date.UTC(2026, 11, 20),
  root_id: id(2, 9),
  volume: null,
  attached: null,
};
const archivedRows = (page) =>
  page.getByRole("list", { name: "Mục trong Lưu trữ" }).getByRole("listitem");
const restoreButton = (page) =>
  archivedRows(page).getByRole("button", { name: /^Khôi phục / });

test("4e: a restore in the Library is undone there, naming the story", async ({
  page,
}) => {
  await seed(page, { ...TWO, archived: [archivedChapter] });
  await page.goto(ARCHIVE_URL);
  await restoreButton(page).click();
  await expect(toast(page)).toContainText("Đã khôi phục");
  await expect(archivedRows(page)).toHaveCount(0);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(
    /Đã hoàn tác\. «.*Cầu Bến Gió» của Mùa gió chướng trở lại Lưu trữ\./,
  );
  await expect(archivedRows(page)).toHaveCount(1);
});

test("4e: the same restore is undone from the story's page, which reads again", async ({
  page,
}) => {
  await seed(page, { ...TWO, archived: [archivedChapter] });
  await page.goto(ARCHIVE_URL);
  await restoreButton(page).click();
  await expect(toast(page)).toContainText("Đã khôi phục");
  await go(page, `/#/story/${OTHER}`);
  await expect(PAGE_TITLE(page)).toHaveText("Chợ nổi");
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(EMPTY);
  await go(page, STORY_URL);
  await expect(PAGE_TITLE(page)).toHaveText("Mùa gió chướng");
  const reads = (await calls(page, "libStoryGet")).length;
  await ctrlZ(page);
  await expect(toast(page)).toContainText("trở lại Lưu trữ");
  await expect
    .poll(async () => (await calls(page, "libStoryGet")).length)
    .toBeGreaterThan(reads);
  expect(await calls(page, "vaultArchive")).toHaveLength(1);
});

test("4f: a loose draft of the Library goes back, and turns made in a story are out of reach there", async ({
  page,
}) => {
  const draft = {
    ...archivedChapter,
    number: null,
    object_id: id(3, 9),
    root_id: id(3, 9),
    item_kind: "doc",
    title: "Nháp rời",
    scope_id: "library-1",
    story_id: null,
    story_title: null,
  };
  await seed(page, { ...TWO, archived: [draft] });
  await open(page, volumeUrl(1));
  await down(page, "Tên 1");
  const moved = await stored(page);
  await go(page, ARCHIVE_URL);
  await restoreButton(page).click();
  await expect(toast(page)).toContainText("Đã khôi phục");
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(
    "Đã hoàn tác. «Nháp rời» trở lại Lưu trữ.",
  );
  await expect(archivedRows(page)).toHaveCount(1);
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(EMPTY);
  expect(await stored(page)).toEqual(moved);
});

test("5: a name changed again elsewhere is left alone, with the reason", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  await rename(page, "Tên 1", "Bến cũ");
  await page.evaluate((fault) => lilikanSample.faults.push(fault), {
    command: "libChapterList",
    callNumber: (await calls(page, "libChapterList")).length + 1,
    patch: {
      chapters: (await stored(page)).map(([title, chapter_no], index) => ({
        chapter_id: chapterId(index + 1),
        volume_id: volumeId(index < 3 ? 1 : 2),
        title: index === 0 ? "Tên khác" : title,
        kind_id: "main",
        position_no: chapter_no,
        chapter_no,
        sort_key: String(index),
        doc_id: docId(index + 1),
      })),
    },
  });
  const sent = (await calls(page, "libChapterUpdate")).length;
  await ctrlZ(page);
  await expect(toast(page)).toHaveText(
    "Tên đã đổi tiếp hoặc mục không còn ở đây, không hoàn tác được.",
  );
  expect(await calls(page, "libChapterUpdate")).toHaveLength(sent);
});

test("5: a turn whose answer was lost stays next, and is sent again with the same id", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  const before = await stored(page);
  await down(page, "Tên 1");
  await ipc(page).fail("libChaptersMoveUndo", 1, "op.timeout", { after: true });
  await ctrlZ(page);
  await expect(toast(page)).toContainText("Chưa hoàn tác được.");
  await ctrlZ(page);
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
  const [first, second] = await calls(page, "libChaptersMoveUndo");
  expect(second).toEqual(first);
  expect(await stored(page)).toEqual(before);
});

test("7: an open box, an open menu, a word being composed and a held key do not undo", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  await rename(page, "Tên 3", "Bến cũ");
  await down(page, "Tên 1");
  const moved = await stored(page);

  await more(page, "Tên 2").click();
  await expect(item(page, "Dời…")).toBeVisible();
  await ctrlZ(page);
  await item(page, "Dời…").click();
  await expect(dialog(page)).toBeVisible();
  await ctrlZ(page);
  await button(dialog(page), "Hủy").click();
  await expect(dialog(page)).toHaveCount(0);
  await page.evaluate(() => {
    for (const extra of [
      { isComposing: true },
      { keyCode: 229 },
      { repeat: true },
    ])
      document.body.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "z",
          code: "KeyZ",
          ctrlKey: true,
          bubbles: true,
          cancelable: true,
          ...extra,
        }),
      );
  });
  expect(await stored(page)).toEqual(moved);
  expect(await calls(page, "libChaptersMoveUndo")).toEqual([]);

  // Giữ phím: một lần nhấn kèm nhiều lượt lặp chỉ hoàn tác một lượt.
  await page.keyboard.down("Control");
  await page.keyboard.down("z");
  await page.keyboard.down("z");
  await page.keyboard.down("z");
  await page.keyboard.up("z");
  await page.keyboard.up("Control");
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
  await expect(row(page, "Bến cũ")).toHaveCount(1);
});

test("the button takes its turn out of the list, and names the key", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  await rename(page, "Tên 3", "Bến cũ");
  await down(page, "Tên 1");
  await expect(undoButton(page)).toHaveAttribute(
    "aria-description",
    "Hoàn tác (Ctrl+Z)",
  );
  await undoButton(page).hover();
  await expect(page.locator("[data-icon-tip]")).toHaveText("Hoàn tác (Ctrl+Z)");
  await undoButton(page).click();
  await expect(toast(page)).toHaveText("Đã hoàn tác thứ tự kể.");
  await ctrlZ(page);
  await expect(toast(page)).toContainText("Đã hoàn tác đổi tên.");
});

test("a key pressed while a rename is still being written undoes that rename", async ({
  page,
}) => {
  await seed(page, TWO);
  await open(page, volumeUrl(1));
  await down(page, "Tên 1");
  const moved = await stored(page);
  await ipc(page).hold("libChapterUpdate", 1);
  await button(page, "Đổi tên Tên 3").click();
  const field = page.getByRole("textbox", { name: "Đổi tên Tên 3" });
  await field.fill("Bến cũ");
  await field.press("Enter");
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  await page.evaluate(() => document.activeElement.blur());
  await ctrlZ(page);
  await ipc(page).release("libChapterUpdate", 1);
  await expect(toast(page)).toContainText("Đã hoàn tác đổi tên.");
  expect(await stored(page)).toEqual(moved);
});

test("the shortcut list says what the key does outside text", async ({
  page,
}) => {
  await page.goto("/#/settings/keys");
  await expect(page.locator('[data-command="undo"]')).toContainText(
    "Ngoài vùng gõ: hoàn tác lượt dời, lưu trữ, đổi tên vừa làm",
  );
  await expect(page.locator('[data-command="undo"] kbd')).toHaveText("Ctrl+Z");
});

test.describe("phần 2: «Chương mới» on the story page", () => {
  const head = (page) => page.locator(".head .actions").first();
  const writer = (page) => page.getByRole("textbox", { name: "Vùng viết" });

  for (const [name, state, label, message, at] of [
    [
      "1: the volume of the last chapter",
      { volumes: ["Một", "Hai"], chapters: [1, 1, 1, 2, 2] },
      "Chương mới · Quyển 2",
      "Đã tạo Chương 6 cuối Quyển 2.",
      [5, 2],
    ],
    [
      "1b: not the empty volumes prepared after it",
      { volumes: ["Một", "Hai", "Ba"], chapters: [1, 1] },
      "Chương mới · Quyển 1",
      "Đã tạo Chương 3 cuối Quyển 1.",
      [2, 1],
    ],
    [
      "1: also when that volume comes earlier in the list",
      { volumes: ["Một", "Hai"], chapters: [2, 1, 0, 1] },
      "Chương mới · Quyển 1",
      "Đã tạo Chương 5 cuối Quyển 1.",
      [4, 1],
    ],
    [
      "1c: the first volume of a story without chapters",
      { volumes: ["Một", "Hai"], chapters: [] },
      "Chương mới · Quyển 1",
      "Đã tạo Chương 1 cuối Quyển 1.",
      [0, 1],
    ],
    [
      "1e: outside when the story goes on outside",
      { volumes: ["Một"], chapters: [1, 1, 0, 0] },
      "Chương mới · ngoài Quyển",
      "Đã tạo Chương 5 ngoài Quyển.",
      [4, 0],
    ],
  ])
    test(name, async ({ page }) => {
      await seed(page, state);
      await open(page, STORY_URL);
      const before = await stored(page);
      await button(head(page), label).click();
      await expect(writer(page)).toBeVisible();
      await expect(toast(page)).toHaveText(message);
      const [index, volume] = at;
      const after = await stored(page);
      expect(after[index]).toEqual([
        "",
        index + 1,
        volume === 0 ? null : volumeId(volume),
      ]);
      expect(after.filter((_, place) => place !== index)).toEqual(before);
    });

  test("1d: a blank chapter already there is opened, not created", async ({
    page,
  }) => {
    await seed(page, { ...TWO, lastBlank: true });
    await open(page, STORY_URL);
    await button(head(page), "Chương mới · Quyển 2").click();
    await expect(writer(page)).toBeVisible();
    await expect(toast(page)).toHaveText("Đã mở Chương 5 còn trống.");
    expect(await stored(page)).toHaveLength(5);
  });

  test("2: without volumes the button and its silence stay as they were", async ({
    page,
  }) => {
    await seed(page, { chapters: [0, 0] });
    await open(page, STORY_URL);
    await expect(button(page, "+ Chương ngoài Quyển")).toHaveCount(0);
    await button(head(page), "Chương mới").click();
    await expect(writer(page)).toBeVisible();
    await expect(toast(page)).toHaveCount(0);
    expect((await stored(page)).at(-1)).toEqual(["", 3, null]);
  });

  test("4, 5: «+ Chương ngoài Quyển» writes outside; an error shows at the pressed button", async ({
    page,
  }) => {
    await seed(page, TWO);
    await open(page, STORY_URL);
    const outside = page.locator("section[aria-labelledby=story-outside]");
    await ipc(page).fail("libChapterCreate", 1, "db.busy");
    await button(outside, "+ Chương ngoài Quyển").click();
    const busy = "Kho đang bận. Thử lại sau giây lát.";
    await expect(outside).toContainText(busy);
    await expect(page.locator(".story > .head")).not.toContainText(busy);
    await button(outside, "+ Chương ngoài Quyển").click();
    await expect(writer(page)).toBeVisible();
    await expect(toast(page)).toHaveText("Đã tạo Chương 6 ngoài Quyển.");
    const [first, second] = await calls(page, "libChapterCreate");
    expect(second).toEqual(first);
    expect((await stored(page)).at(-1)).toEqual(["", 6, null]);
  });

  test("5: a read-only vault greys both buttons", async ({ page }) => {
    await seed(page, TWO);
    await open(page, STORY_URL.replace("/#", "/?vault=read-only#"));
    await expect(button(head(page), "Chương mới · Quyển 2")).toBeDisabled();
    await expect(button(page, "+ Chương ngoài Quyển")).toBeDisabled();
  });

  test("6, 7: the boxes name no command that is missing, and scenes only when there are some", async ({
    page,
  }) => {
    await seed(page, TWO);
    await open(page, volumeUrl(1));
    await command(page, "Tên 1", "Dời…");
    await expect(dialog(page)).toContainText(
      "Chương chỉ dời trong Truyện này.",
    );
    await expect(dialog(page)).not.toContainText("Sao chép");
    await button(dialog(page), "Hủy").click();

    await command(page, "Tên 1", "Xuống");
    await expect(dialog(page)).toContainText("Chương 1 →");
    await expect(dialog(page)).not.toContainText("neo");
    await expect(dialog(page)).not.toContainText("Cảnh đi theo Chương.");
    await button(dialog(page), "Hủy").click();

    await page.evaluate((fault) => lilikanSample.faults.push(fault), {
      command: "tlChapterScenesGet",
      patch: { enabled: true, scenes: [{}] },
    });
    await command(page, "Tên 1", "Xuống");
    await expect(dialog(page)).toContainText("Cảnh đi theo Chương.");
  });

  for (const width of [1100, 1440])
    test(`the longer buttons fit at ${width} px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await seed(page, TWO);
      await open(page, STORY_URL);
      const actions = head(page);
      const box = await button(actions, "Chương mới · Quyển 2").boundingBox();
      const area = await actions.boundingBox();
      expect(box.x + box.width).toBeLessThanOrEqual(area.x + area.width + 1);
      const scroll = await page.evaluate(() => {
        const pane = document.querySelector("[data-scroll-pane]");
        return pane.scrollWidth - pane.clientWidth;
      });
      expect(scroll).toBeLessThanOrEqual(0);
    });
});
