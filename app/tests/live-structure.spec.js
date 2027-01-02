import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { pageTop } from "./support/page-scroll.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Tạo Quyển, dời Chương và thứ tự kể ở trang Truyện, trang Quyển thật (phiếu P-E02), trên bộ lệnh mẫu.
const SAMPLE_KEY = "lilikan.sample";
const STORY = "e0200000-0000-4000-8000-000000000001";
const CONTEXT = "e0200000-0000-4000-8000-000000000002";
const volumeId = (number) =>
  `e0200000-0000-4000-8001-${String(number).padStart(12, "0")}`;
const chapterId = (number) =>
  `e0200000-0000-4000-8002-${String(number).padStart(12, "0")}`;
const docId = (number) =>
  `e0200000-0000-4000-8003-${String(number).padStart(12, "0")}`;

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

// `volumes`: tên từng Quyển. `chapters`: Quyển chứa (0 là ngoài Quyển) của Chương 1, 2, 3… theo thứ tự kể.
async function seed(page, { volumes = [], chapters = [], drafts = [] }) {
  await page.goto("/");
  await expect(
    page.getByRole("button", { name: "+ Tạo Truyện", exact: true }),
  ).toBeVisible();
  await page.evaluate(
    ({ key, story, volumes, chapters, docs }) => {
      const state = { stories: [], chapters, docs, ops: {} };
      state.stories.push({
        story: {
          story_id: story.id,
          title: "Mùa gió chướng",
          description: null,
          cover_asset_id: null,
          created_utc_ms: 1,
          updated_utc_ms: 1,
        },
        context_id: story.context,
        volumes,
        genre: null,
        word_count: null,
      });
      state.doc_points = {};
      state.space_point = null;
      state.diagnostics = [];
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    {
      key: SAMPLE_KEY,
      story: { id: STORY, context: CONTEXT },
      volumes: volumes.map((title, index) => ({
        volume_id: volumeId(index + 1),
        title,
        cover_asset_id: null,
      })),
      chapters: chapters.map((volume, index) => ({
        chapter_id: chapterId(index + 1),
        story_id: STORY,
        volume_id: volume === 0 ? null : volumeId(volume),
        title: `Tên ${index + 1}`,
        // Mã loại mà bộ lệnh mẫu đặt cho Chương mới.
        kind_id: "main",
        position_no: index + 1,
        chapter_no: index + 1,
        sort_key: String(index + 1).padStart(8, "0"),
        doc_id: docId(index + 1),
      })),
      docs: Object.fromEntries([
        ...chapters.map((_, index) => [docId(index + 1), blankDoc()]),
        ...drafts.map((volume, index) => [
          `draft-${index}`,
          { ...blankDoc(), title: "Nháp", draft: { volume_id: volume } },
        ]),
      ]),
    },
  );
}

const blankDoc = () => ({
  context_id: CONTEXT,
  version_id: "v",
  revision_id: "r",
  content: { type: "doc", content: [{ type: "paragraph" }] },
});

const stored = (page) =>
  page.evaluate((key) => {
    const state = JSON.parse(sessionStorage.getItem(key));
    const chapters = state.chapters.toSorted((a, b) =>
      a.sort_key.localeCompare(b.sort_key),
    );
    return {
      volumes: state.stories[0].volumes,
      // Mỗi Chương: tên, số, Quyển chứa.
      chapters: chapters.map((item) => [
        item.title,
        item.chapter_no,
        item.volume_id,
      ]),
      ids: chapters.map((item) => item.chapter_id),
    };
  }, SAMPLE_KEY);

const STORY_URL = `/#/story/${STORY}`;
const volumeUrl = (number) => `${STORY_URL}/volume/${volumeId(number)}`;
async function open(page, url, search = "") {
  await page.goto("about:blank");
  await page.goto(url.replace("/#", `/${search}#`));
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}

const rows = (page) => page.locator("[data-chapter]");
const row = (page, title) => rows(page).filter({ hasText: title });
const more = (page, title) => row(page, title).locator("[data-more] button");
const numberOf = (page, title) => row(page, title).locator(".number");
const item = (page, name) => page.getByRole("menuitem", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const field = (page, name) =>
  dialog(page).getByRole("combobox", { name, exact: true });
const toast = (page) => page.locator("[data-toast]");
const undo = (page) =>
  toast(page).getByRole("button", { name: "Hoàn tác" }).click();
const newVolume = (page) =>
  page.getByRole("button", { name: "Quyển mới", exact: true });
const nameField = (page) => page.getByRole("textbox", { name: /^Đổi tên / });

async function command(page, title, name) {
  await more(page, title).click();
  await item(page, name).click();
}

async function pick(page, combo, name) {
  await field(page, combo).click();
  await page.getByRole("option", { name }).click();
}

// Mở hộp Dời của một Chương, chọn nơi đến rồi sang bước xem trước.
async function preview(page, title, volume, place) {
  await command(page, title, "Dời…");
  await pick(page, "Quyển", volume);
  if (place) await pick(page, "Vị trí", place);
  await inDialog(page, "Tiếp").click();
}

async function submit(page) {
  await inDialog(page, "Dời Chương").click();
}

async function drag(page, title, onto, after) {
  const from = await row(page, title).boundingBox();
  const to = await row(page, onto).boundingBox();
  const x = from.x + from.width / 2;
  await page.mouse.move(x, from.y + 4);
  await page.mouse.down();
  await page.mouse.move(x, from.y + 12, { steps: 3 });
  await page.mouse.move(x, to.y + (after ? to.height - 3 : 3), { steps: 5 });
  await page.mouse.up();
}

// Số trên màn khớp số lõi trả khi đọc lại, cho mọi Chương đang hiện.
async function expectNumbers(page) {
  const { chapters } = await stored(page);
  for (const shown of await rows(page).all()) {
    const title = await shown.getByRole("link").innerText();
    const number = chapters.find(([name]) => name === title)[1];
    await expect(shown.locator(".number")).toHaveText(String(number));
  }
}

test("a new volume, a chapter moved into it, a new chapter there and a new order all survive reloads", async ({
  page,
}) => {
  await seed(page, { chapters: [0, 0, 0] });
  await open(page, STORY_URL);
  await newVolume(page).click();
  await expect(nameField(page)).toBeFocused();
  await expect(toast(page)).toContainText("Đã tạo Quyển mới.");
  await page.keyboard.type("Mùa nước nổi");
  await page.keyboard.press("Enter");
  await expect(page.getByText("Quyển 1 · Mùa nước nổi")).toBeVisible();
  const [created] = await calls(page, "libVolumeCreate");
  expect(created).toEqual({ op_id: expect.any(String), story_id: STORY });

  await page.reload();
  await expect(page.getByText("Quyển 1 · Mùa nước nổi")).toBeVisible();
  await preview(page, "Tên 3", /^Quyển 1/);
  await expect(dialog(page)).toContainText("Chương 3 → 3");
  await expect(dialog(page)).toContainText("Không Chương nào khác đổi số.");
  await expect(dialog(page)).not.toContainText("Giữ ·");
  await expect(dialog(page)).not.toContainText("Cần xem ·");
  expect(await calls(page, "libChapterMove")).toEqual([]);
  await submit(page);
  await expect(toast(page)).toContainText(
    "Đã dời «Tên 3» tới Quyển 1 · Mùa nước nổi, Chương 3.",
  );
  await expect(
    toast(page).getByRole("button", { name: "Hoàn tác" }),
  ).toBeVisible();
  // Chương đã rời khối ngoài Quyển: focus về tiêu đề khối.
  await expect(
    page.getByRole("heading", { name: "Chương ngoài Quyển" }),
  ).toBeFocused();
  expect(await calls(page, "libChapterMove")).toEqual([
    {
      op_id: expect.any(String),
      story_id: STORY,
      context_id: CONTEXT,
      chapter_id: chapterId(3),
      volume_id: created.op_id,
      before_chapter_id: null,
    },
  ]);

  await page.reload();
  await expect(rows(page)).toHaveCount(2);
  await page.getByRole("link", { name: /^Mở trang Mùa nước nổi/ }).click();
  await expect(rows(page)).toHaveCount(1);
  await page.getByRole("button", { name: "Chương mới", exact: true }).click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeVisible();
  const [chapter] = await calls(page, "libChapterCreate");
  expect(chapter).toEqual({
    op_id: expect.any(String),
    story_id: STORY,
    context_id: CONTEXT,
    volume_id: created.op_id,
  });

  await page.goBack();
  await expect(rows(page)).toHaveCount(2);
  await drag(page, "Chương chưa đặt tên", "Tên 3", false);
  await expect(dialog(page).getByRole("heading")).toHaveText(
    "Đặt chưa đặt tên trước Tên 3?",
  );
  await inDialog(page, "Áp thay đổi").click();
  await expect(toast(page)).toContainText("Đã đổi thứ tự");
  await page.reload();
  await expect(rows(page)).toHaveCount(2);
  await expect(rows(page).first()).toContainText("Chương chưa đặt tên");
  await expect(rows(page).first().locator(".number")).toHaveText("3");
  await expect(numberOf(page, "Tên 3")).toHaveText("4");
});

// Chương 1–3 ở Quyển 1, 4 ngoài Quyển, 5–7 ở Quyển 2; Quyển 3 có tên nhưng trống.
const MIXED = {
  volumes: ["Một", "Hai", "Ba"],
  chapters: [1, 1, 1, 0, 2, 2, 2],
};
for (const [name, from, title, volume, place, order] of [
  [
    "first to the end of its story",
    1,
    "Tên 1",
    "Chương ngoài Quyển",
    null,
    [2, 3, 4, 5, 6, 7, 1],
  ],
  [
    "first into the middle of a later volume",
    1,
    "Tên 1",
    /^Quyển 2/,
    /^Sau Chương 5 /,
    [2, 3, 4, 5, 1, 6, 7],
  ],
  [
    "middle to the head of a later volume",
    1,
    "Tên 2",
    /^Quyển 2/,
    /^Đầu Quyển 2/,
    [1, 3, 4, 2, 5, 6, 7],
  ],
  [
    "last to the end of an earlier volume",
    2,
    "Tên 7",
    /^Quyển 1/,
    null,
    [1, 2, 3, 7, 4, 5, 6],
  ],
  [
    "last to the head of an earlier volume",
    2,
    "Tên 7",
    /^Quyển 1/,
    /^Đầu Quyển 1/,
    [7, 1, 2, 3, 4, 5, 6],
  ],
  [
    "middle into an empty volume",
    2,
    "Tên 6",
    /^Quyển 3/,
    null,
    [1, 2, 3, 4, 5, 7, 6],
  ],
  [
    "middle into an empty volume, keeping its place",
    2,
    "Tên 6",
    /^Quyển 3/,
    /^Giữ chỗ kể/,
    [1, 2, 3, 4, 5, 6, 7],
  ],
  [
    "out of its volume from outside",
    0,
    "Tên 4",
    /^Quyển 2/,
    /^Sau Chương 7 /,
    [1, 2, 3, 5, 6, 7, 4],
  ],
])
  test(`move ${name}: shown numbers are the stored ones, undo restores the whole story`, async ({
    page,
  }) => {
    await seed(page, MIXED);
    await open(page, from === 0 ? STORY_URL : volumeUrl(from));
    const before = await stored(page);
    await preview(page, title, volume, place);
    const text = await dialog(page).innerText();
    const [, target] = /Chương \d+ →\s*(\d+)/.exec(text);
    await submit(page);
    await expect(dialog(page)).toHaveCount(0);
    const after = await stored(page);
    expect(after.ids).toEqual(order.map(chapterId));
    expect(after.chapters.find(([name]) => name === title)[1]).toBe(
      Number(target),
    );
    await expectNumbers(page);
    await undo(page);
    await expect(toast(page)).toContainText("Đã hoàn tác.");
    expect(await stored(page)).toEqual(before);
    await expectNumbers(page);
    await expect(more(page, title)).toBeFocused();
  });

test("up, down and dragging change the order and undo it", async ({ page }) => {
  await seed(page, MIXED);
  await open(page, volumeUrl(1));
  await more(page, "Tên 1").click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Mở",
    "Dời…",
    "Lên",
    "Xuống",
    "Lưu trữ",
  ]);
  await expect(item(page, "Lên")).toHaveAttribute("aria-disabled", "true");
  await item(page, "Xuống").click();
  await expect(dialog(page)).not.toContainText("Giữ ·");
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 1")).toHaveText("2");
  await expect(more(page, "Tên 1")).toBeFocused();
  await undo(page);
  await expect(numberOf(page, "Tên 1")).toHaveText("1");
  await drag(page, "Tên 1", "Tên 3", true);
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 1")).toHaveText("3");
  await expectNumbers(page);

  await open(page, STORY_URL);
  await more(page, "Tên 4").click();
  // Khối ngoài Quyển đi theo thứ tự kể của cả Truyện từ phiếu P-F06.
  await expect(page.getByRole("menuitem")).toHaveText([
    "Mở",
    "Dời…",
    "Lên",
    "Xuống",
    "Lưu trữ",
  ]);
  await page.keyboard.press("Escape");
  // Nhãn có ở trang Truyện từ phiếu P-E11.
  await expect(page.getByRole("button", { name: /^Trạng thái/ })).toHaveCount(
    1,
  );
  await expect(page.getByText("—", { exact: true })).toHaveCount(0);
});

// Danh sách Chương như thể nơi khác vừa dời Chương `id` xuống cuối.
async function movedElsewhere(page, id) {
  return page.evaluate(
    ({ key, id }) => {
      const { chapters } = JSON.parse(sessionStorage.getItem(key));
      const moved = chapters.find((entry) => entry.chapter_id === id);
      return [...chapters.filter((entry) => entry !== moved), moved].map(
        ({ story_id: _, ...entry }, index) => ({
          ...entry,
          position_no: index + 1,
          chapter_no: index + 1,
        }),
      );
    },
    { key: SAMPLE_KEY, id },
  );
}
const patchNextList = async (page, chapters) => {
  const seen = (await calls(page, "libChapterList")).length;
  await page.evaluate((fault) => globalThis.lilikanSample.faults.push(fault), {
    command: "libChapterList",
    callNumber: seen + 1,
    patch: { chapters },
  });
};

test("a chapter moved elsewhere while the box is open: nothing is written until reviewed again", async ({
  page,
}) => {
  await seed(page, MIXED);
  await open(page, volumeUrl(1));
  await preview(page, "Tên 3", /^Quyển 2/);
  await patchNextList(page, await movedElsewhere(page, chapterId(1)));
  await submit(page);
  await expect(dialog(page).getByRole("alert")).toContainText(
    "Vị trí kể đã đổi từ lúc mở hộp này.",
  );
  await expect(inDialog(page, "Dời Chương")).toBeDisabled();
  expect(await calls(page, "libChapterMove")).toEqual([]);
  await inDialog(page, "Xem trước lại").click();
  await expect(dialog(page).getByRole("alert")).toHaveCount(0);
  await expect(dialog(page)).toContainText("Chương 2 → 6");
});

test("undoing a move whose chapter has moved on writes nothing and says so", async ({
  page,
}) => {
  await seed(page, MIXED);
  await open(page, volumeUrl(1));
  await preview(page, "Tên 1", /^Quyển 2/);
  await submit(page);
  await expect(toast(page)).toContainText("Đã dời «Tên 1»");
  await patchNextList(page, await movedElsewhere(page, chapterId(2)));
  await undo(page);
  await expect(toast(page)).toHaveText(
    "Vị trí kể đã đổi, không hoàn tác được.",
  );
  expect(await calls(page, "libChapterMove")).toHaveLength(1);
});

test.describe("«+ Quyển mới…» in the move box", () => {
  const toNew = (page) => preview(page, "Tên 2", /^\+ Quyển mới/);

  test("creates the volume and moves in one go; undo removes both", async ({
    page,
  }) => {
    await seed(page, MIXED);
    await open(page, volumeUrl(1));
    const before = await stored(page);
    await toNew(page);
    await submit(page);
    await expect(toast(page)).toContainText(
      "Đã dời «Tên 2» tới Quyển 4 mới, Chương 2.",
    );
    const [create] = await calls(page, "libVolumeCreate");
    const [move] = await calls(page, "libChapterMove");
    expect(move.volume_id).toBe(create.op_id);
    expect(move.op_id).not.toBe(create.op_id);
    await undo(page);
    await expect(toast(page)).toContainText("và bỏ Quyển 4 mới");
    expect(await stored(page)).toEqual(before);
  });

  test("a refused move leaves no empty volume behind", async ({ page }) => {
    await seed(page, MIXED);
    await open(page, volumeUrl(1));
    const before = await stored(page);
    await toNew(page);
    await ipc(page).fail("libChapterMove", 1, "conflict.state");
    await submit(page);
    await expect(dialog(page)).toContainText(
      "Chưa làm được việc này ở trạng thái hiện tại.",
    );
    await expect(dialog(page)).not.toContainText("Quyển trống vừa tạo");
    expect(await stored(page)).toEqual(before);
    // Bấm lại được ngay trong hộp, với Quyển và `op_id` mới.
    await submit(page);
    await expect(dialog(page)).toHaveCount(0);
    const created = await calls(page, "libVolumeCreate");
    expect(created).toHaveLength(2);
    expect(created[0].op_id).not.toBe(created[1].op_id);
    expect((await stored(page)).volumes).toHaveLength(4);
  });

  test("says the empty volume remains when removing it fails too", async ({
    page,
  }) => {
    await seed(page, MIXED);
    await open(page, volumeUrl(1));
    await toNew(page);
    await ipc(page).fail("libChapterMove", 1, "conflict.state");
    await ipc(page).fail("libVolumeDelete", 1, "db.busy");
    await submit(page);
    await expect(dialog(page)).toContainText(
      "Quyển trống vừa tạo cho lượt này vẫn còn trong Truyện.",
    );
    await submit(page);
    await expect(dialog(page)).toHaveCount(0);
    expect(await calls(page, "libVolumeCreate")).toHaveLength(1);
    expect((await stored(page)).volumes).toHaveLength(4);
  });

  for (const landed of [true, false])
    test(`a timeout when the core ${landed ? "has" : "has not"} moved keeps the volume; pressing again reuses both ids`, async ({
      page,
    }) => {
      await seed(page, MIXED);
      await open(page, volumeUrl(1));
      const before = await stored(page);
      await toNew(page);
      await ipc(page).fail("libChapterMove", 1, "op.timeout", {
        after: landed,
      });
      await submit(page);
      await expect(inDialog(page, "Dời Chương")).toHaveAttribute(
        "aria-busy",
        "false",
      );
      await expect(dialog(page)).toBeVisible();
      expect(await calls(page, "libVolumeDelete")).toEqual([]);
      const middle = await stored(page);
      expect(middle.volumes).toHaveLength(4);
      expect(middle.chapters[1][2] === middle.volumes[3].volume_id).toBe(
        landed,
      );
      await submit(page);
      await expect(dialog(page)).toHaveCount(0);
      const moves = await calls(page, "libChapterMove");
      expect(moves).toHaveLength(2);
      expect(moves[1]).toEqual(moves[0]);
      expect(await calls(page, "libVolumeCreate")).toHaveLength(1);
      const after = await stored(page);
      expect(after.volumes).toHaveLength(4);
      expect(after.chapters[1][2]).toBe(after.volumes[3].volume_id);
      await undo(page);
      await expect(toast(page)).toContainText("và bỏ Quyển 4 mới");
      expect(await stored(page)).toEqual(before);
    });

  test("P-F77 row 8c3: a silent core frees the move dialog, and pressing again is the same move", async ({
    page,
  }) => {
    await page.clock.install();
    await seed(page, MIXED);
    await open(page, volumeUrl(1));
    await toNew(page);
    await ipc(page).hold("libChapterMove", 1);
    await submit(page);
    await expect.poll(() => calls(page, "libChapterMove")).toHaveLength(1);
    await page.clock.fastForward(PARAMS.luu.cho_ket_qua_toi_da);
    await expect(inDialog(page, "Dời Chương")).toHaveAttribute(
      "aria-busy",
      "false",
    );
    await expect(dialog(page)).toContainText("mất quá nhiều thời gian");
    await expect(inDialog(page, "Hủy")).toBeEnabled();
    await submit(page);
    await expect(dialog(page)).toHaveCount(0);
    const moves = await calls(page, "libChapterMove");
    expect(moves).toHaveLength(2);
    expect(moves[1]).toEqual(moves[0]);
    expect(await calls(page, "libVolumeCreate")).toHaveLength(1);
  });

  test("a timed-out volume is not created twice", async ({ page }) => {
    await seed(page, MIXED);
    await open(page, volumeUrl(1));
    await toNew(page);
    await ipc(page).fail("libVolumeCreate", 1, "op.timeout", { after: true });
    await submit(page);
    await expect(inDialog(page, "Dời Chương")).toHaveAttribute(
      "aria-busy",
      "false",
    );
    expect(await calls(page, "libChapterMove")).toEqual([]);
    await submit(page);
    await expect(dialog(page)).toHaveCount(0);
    const created = await calls(page, "libVolumeCreate");
    expect(created[1]).toEqual(created[0]);
    expect((await stored(page)).volumes).toHaveLength(4);
  });

  // Hồi quy xanh trên mã cũ: Hủy trước khi tạo, đọc lỗi và lượt dời đã ghi.
  const message = "Quyển vừa tạo vẫn còn trong Truyện, chưa có Chương nào.";
  for (const mode of ["before", "after", "unreadable", "reused"])
    test(`E08 B1 cancel a create timeout: ${mode}`, async ({ page }) => {
      const reused = mode === "reused";
      await seed(
        page,
        reused ? { ...MIXED, volumes: ["Một", "Hai", ""] } : MIXED,
      );
      await open(page, volumeUrl(1));
      // Hộp thấy bản thảo trong Quyển 3, nhưng khi tạo thì lõi thấy trống và dùng lại.
      if (reused)
        await page.evaluate(
          (fault) => globalThis.lilikanSample.faults.push(fault),
          {
            command: "libDraftList",
            match: { volume_id: volumeId(3) },
            patch: { total: 1 },
          },
        );
      await toNew(page);
      await ipc(page).fail("libVolumeCreate", 1, "op.timeout", {
        after: mode !== "before",
      });
      await submit(page);
      await expect(inDialog(page, "Dời Chương")).toHaveAttribute(
        "aria-busy",
        "false",
      );
      const next = (await calls(page, "libStoryGet")).length + 1;
      if (mode === "unreadable")
        await ipc(page).fail("libStoryGet", next, "db.busy");
      await inDialog(page, "Hủy").click();
      await expect(dialog(page)).toHaveCount(0);
      await expect
        .poll(async () =>
          (await ipc(page).calls()).some(
            (c) =>
              c.command === "libStoryGet" && c.callNumber === next && c.done,
          ),
        )
        .toBe(true);
      const creates = await calls(page, "libVolumeCreate");
      expect(creates).toHaveLength(1);
      expect(await calls(page, "libVolumeDelete")).toHaveLength(0);
      expect(await calls(page, "libChapterMove")).toHaveLength(0);
      const state = await stored(page);
      expect(state.volumes).toHaveLength(mode === "before" || reused ? 3 : 4);
      if (mode !== "after") {
        await expect(toast(page).filter({ hasText: message })).toHaveCount(0);
        return;
      }
      const id = creates[0].op_id;
      expect(state.volumes[3].volume_id).toBe(id);
      expect(state.chapters.some((row) => row[2] === id)).toBe(false);
      await expect(toast(page)).toContainText(message);
      await toast(page).getByRole("button", { name: "Mở Quyển" }).click();
      await expect(page).toHaveURL(`${STORY_URL}/volume/${id}`);
    });

  for (const action of ["undo", "open"])
    test(`E08 B2 change destination after timeout: ${action}`, async ({
      page,
    }) => {
      await seed(page, MIXED);
      await open(page, volumeUrl(1));
      const before = await stored(page);
      await toNew(page);
      await ipc(page).fail("libChapterMove", 1, "op.timeout");
      await submit(page);
      await inDialog(page, "Quay lại").click();
      await pick(page, "Quyển", /^Quyển 2/);
      await inDialog(page, "Tiếp").click();
      await submit(page);
      await expect(dialog(page)).toHaveCount(0);
      const state = await stored(page);
      expect(state.chapters[6]).toEqual(["Tên 2", 7, volumeId(2)]);
      expect(state.volumes).toHaveLength(4);
      await expect(toast(page)).toContainText(message);
      const view = toast(page).getByRole("button", { name: "Mở Quyển" });
      await expect(view).toBeVisible();
      await expect(
        toast(page).getByRole("button", { name: "Hoàn tác" }),
      ).toBeVisible();
      if (action === "undo") {
        await undo(page);
        await expect(toast(page)).toContainText("Đã hoàn tác.");
        expect(await stored(page)).toEqual({
          ...before,
          volumes: state.volumes,
        });
      } else {
        await view.click();
        await expect(page).toHaveURL(
          `${STORY_URL}/volume/${state.volumes[3].volume_id}`,
        );
      }
    });

  for (const reason of ["timeout", "cleanup", "read", "cancel"])
    test(`E08 cancel after ${reason}`, async ({ page }) => {
      await seed(page, MIXED);
      await open(page, volumeUrl(1));
      await toNew(page);
      if (reason !== "cancel") {
        await ipc(page).fail(
          "libChapterMove",
          1,
          reason === "cleanup" ? "conflict.state" : "op.timeout",
        );
        if (reason === "cleanup")
          await ipc(page).fail("libVolumeDelete", 1, "db.busy");
        await submit(page);
        await expect(inDialog(page, "Hủy")).toBeEnabled();
      }
      const count = (await calls(page, "libStoryGet")).length;
      if (reason === "read")
        await ipc(page).fail("libStoryGet", count + 1, "db.busy");
      await inDialog(page, "Hủy").click();
      await expect(dialog(page)).toHaveCount(0);
      if (reason === "read")
        await expect
          .poll(async () => (await calls(page, "libStoryGet")).length)
          .toBeGreaterThan(count);
      if (reason === "read" || reason === "cancel") {
        await expect(toast(page).filter({ hasText: message })).toHaveCount(0);
        return;
      }
      await expect(toast(page)).toContainText(message);
      const id = (await stored(page)).volumes.at(-1).volume_id;
      expect(await calls(page, "libVolumeDelete")).toHaveLength(
        reason === "cleanup" ? 1 : 0,
      );
      await toast(page).getByRole("button", { name: "Mở Quyển" }).click();
      await expect(page).toHaveURL(`${STORY_URL}/volume/${id}`);
    });

  test("cancelling after a timeout shows what the core has", async ({
    page,
  }) => {
    await seed(page, MIXED);
    await open(page, volumeUrl(1));
    await toNew(page);
    await ipc(page).fail("libChapterMove", 1, "op.timeout", { after: true });
    await submit(page);
    await inDialog(page, "Hủy").click();
    await expect(rows(page)).toHaveCount(2);
    await expect(toast(page).filter({ hasText: message })).toHaveCount(0);
    await expect(row(page, "Tên 2")).toHaveCount(0);
  });

  // P-A96, duyệt vòng 1: lượt trước đã tạo Quyển 4, nơi khác đổi thứ tự rồi xem trước lại.
  for (const lost of ["libChapterMove", "libVolumeCreate"])
    test(`P-A96 reviewing again after ${lost} timed out names the volume already created`, async ({
      page,
    }) => {
      await seed(page, MIXED);
      await open(page, volumeUrl(1));
      await toNew(page);
      await expect(dialog(page)).toContainText("Quyển 4 mới, giữ chỗ kể");
      await ipc(page).fail(lost, 1, "op.timeout", {
        after: lost === "libVolumeCreate",
      });
      await submit(page);
      await expect(inDialog(page, "Dời Chương")).toHaveAttribute(
        "aria-busy",
        "false",
      );
      const made = (await stored(page)).volumes[3].volume_id;
      const elsewhere = await movedElsewhere(page, chapterId(1));
      await patchNextList(page, elsewhere);
      await submit(page);
      await inDialog(page, "Xem trước lại").click();
      await expect(dialog(page)).toContainText(
        "Quyển 4 · chưa đặt tên, giữ chỗ kể",
      );
      await patchNextList(page, elsewhere);
      await submit(page);
      await expect(toast(page)).toContainText(
        "Đã dời «Tên 2» tới Quyển 4 · chưa đặt tên, Chương 1.",
      );
      const { volumes, chapters } = await stored(page);
      expect(volumes).toHaveLength(4);
      expect(chapters.find(([name]) => name === "Tên 2")[2]).toBe(made);
    });

  // P-A96 phần 2: hộp không tự đoán Quyển trống; lõi quyết mở lại hay tạo.
  for (const [name, held, volume] of [
    ["ca 8: reopens the empty volume", [], "Quyển 2 · chưa đặt tên"],
    [
      "ca 6: leaves an untitled volume that modules use",
      [volumeId(2)],
      "Quyển 3 mới",
    ],
  ])
    test(`P-A96 «+ Quyển mới…» is always offered, ${name}`, async ({
      page,
    }) => {
      await seed(page, { volumes: ["Một", ""], chapters: [1, 1] });
      await page.evaluate(
        ([key, volumes]) => {
          const state = JSON.parse(sessionStorage.getItem(key));
          state.module_volumes = volumes;
          sessionStorage.setItem(key, JSON.stringify(state));
        },
        [SAMPLE_KEY, held],
      );
      await open(page, volumeUrl(1));
      const before = await stored(page);
      await toNew(page);
      await submit(page);
      await expect(toast(page)).toContainText(
        `Đã dời «Tên 2» tới ${volume}, Chương 2.`,
      );
      const after = await stored(page);
      const reused = held.length === 0;
      expect(after.volumes).toHaveLength(reused ? 2 : 3);
      expect(after.chapters[1][2]).toBe(after.volumes.at(-1).volume_id);
      expect(after.volumes[1].volume_id).toBe(volumeId(2));
      // Quyển có sẵn không phải của lượt này, nên Hoàn tác không xóa nó.
      await undo(page);
      await expect(toast(page)).toContainText("Đã hoàn tác.");
      expect(await stored(page)).toEqual(before);
    });
});

test.describe("P-A96 new chapter at the end of a volume", () => {
  test("ca 1: goes before the next volume and says which chapters changed number", async ({
    page,
  }) => {
    await seed(page, { volumes: ["Một", "Hai"], chapters: [1, 1, 2, 2] });
    await open(page, volumeUrl(1));
    await page.getByRole("button", { name: "Chương mới", exact: true }).click();
    await expect(
      page.getByRole("textbox", { name: "Vùng viết" }),
    ).toBeVisible();
    await expect(toast(page)).toHaveText(
      "Đã tạo Chương 3. 2 Chương sau đổi số.",
    );
    const { chapters } = await stored(page);
    expect(chapters).toEqual([
      ["Tên 1", 1, volumeId(1)],
      ["Tên 2", 2, volumeId(1)],
      ["", 3, volumeId(1)],
      ["Tên 3", 4, volumeId(2)],
      ["Tên 4", 5, volumeId(2)],
    ]);
  });

  test("ca 2, 4, 5: stays quiet when no other chapter changes number", async ({
    page,
  }) => {
    await seed(page, { volumes: ["Một", "Hai"], chapters: [1, 2] });
    await open(page, volumeUrl(2));
    const add = page.getByRole("button", { name: "Chương mới", exact: true });
    const writer = page.getByRole("textbox", { name: "Vùng viết" });
    await add.click();
    await expect(writer).toBeVisible();
    await expect(toast(page)).toHaveCount(0);
    expect((await stored(page)).chapters.at(-1)).toEqual(["", 3, volumeId(2)]);

    // Chương cuối Quyển 2 còn trống: mở lại, dù ngoài Quyển đã có Chương sau nó.
    await open(page, STORY_URL);
    await add.click();
    await expect(writer).toBeVisible();
    await expect(toast(page)).toHaveCount(0);
    const before = await stored(page);
    expect(before.chapters.at(-1)).toEqual(["", 4, null]);
    await open(page, volumeUrl(2));
    await add.click();
    await expect(writer).toBeVisible();
    await expect(toast(page)).toHaveCount(0);
    expect(await stored(page)).toEqual(before);
  });
});

test.describe("«Quyển mới» on the story page", () => {
  test("pressed twice quickly makes one volume; pressed later reopens the empty one", async ({
    page,
  }) => {
    await seed(page, { chapters: [0] });
    await open(page, STORY_URL);
    await ipc(page).hold("libVolumeCreate", 1);
    await newVolume(page).dblclick();
    await ipc(page).release("libVolumeCreate", 1);
    await expect(nameField(page)).toBeFocused();
    expect(await calls(page, "libVolumeCreate")).toHaveLength(1);
    await page.keyboard.press("Escape");
    await page.locator("summary").click();
    await expect(page.locator("details")).not.toHaveAttribute("open");
    await newVolume(page).click();
    await expect(toast(page)).toHaveText(
      "Truyện đã có một Quyển trống nên không tạo thêm.",
    );
    await expect(nameField(page)).toBeFocused();
    await expect(page.locator("details")).toHaveAttribute("open");
    expect((await stored(page)).volumes).toHaveLength(1);
  });

  test("resends the same id after a timeout", async ({ page }) => {
    await seed(page, {});
    await open(page, STORY_URL);
    await ipc(page).fail("libVolumeCreate", 1, "op.timeout", { after: true });
    await newVolume(page).click();
    await expect(newVolume(page)).toHaveAttribute("aria-busy", "false");
    await newVolume(page).click();
    await expect(nameField(page)).toBeFocused();
    const created = await calls(page, "libVolumeCreate");
    expect(created[1]).toEqual(created[0]);
    expect((await stored(page)).volumes).toHaveLength(1);
  });

  test("undo removes the volume, but not once it has a chapter or a draft", async ({
    page,
  }) => {
    await seed(page, { chapters: [0] });
    await open(page, STORY_URL);
    await newVolume(page).click();
    await expect(nameField(page)).toBeFocused();
    await undo(page);
    await expect(toast(page)).toHaveText("Đã bỏ Quyển vừa tạo.");
    await expect(page.getByText("Truyện chưa có Quyển nào.")).toBeVisible();

    for (const content of ["chapter", "draft"]) {
      await seed(page, { chapters: [0] });
      await open(page, STORY_URL);
      await newVolume(page).click();
      await expect(nameField(page)).toBeFocused();
      const { volumes } = await stored(page);
      if (content === "chapter") {
        const list = await movedElsewhere(page, chapterId(1));
        list[0].volume_id = volumes[0].volume_id;
        await patchNextList(page, list);
      } else {
        await page.evaluate(
          (fault) => globalThis.lilikanSample.faults.push(fault),
          {
            command: "libDraftList",
            match: { volume_id: volumes[0].volume_id },
            patch: { total: 1 },
          },
        );
      }
      await undo(page);
      await expect(toast(page)).toHaveText(
        "Quyển đã có nội dung, không hoàn tác được.",
      );
      expect(await calls(page, "libVolumeDelete")).toEqual([]);
      expect((await stored(page)).volumes).toHaveLength(1);
    }
  });

  test("in the grid the new card opens its name field, then shows the saved name", async ({
    page,
  }) => {
    await seed(page, { volumes: ["Một"], chapters: [1] });
    await open(page, STORY_URL);
    await page.getByText("Lưới", { exact: true }).click();
    await newVolume(page).click();
    await expect(nameField(page)).toBeFocused();
    await page.keyboard.type("Hai");
    await page.keyboard.press("Enter");
    await expect(nameField(page)).toHaveCount(0);
    await expect(page.locator(".volume-info b").last()).toHaveText(
      "Quyển 2 · Hai",
    );
  });
});

test("the link, the pencil, F2 and selecting text in the name field never drag", async ({
  page,
}) => {
  await seed(page, MIXED);
  await open(page, volumeUrl(1));
  const link = (title) => page.getByRole("link", { name: title, exact: true });
  await link("Tên 1").focus();
  await page.keyboard.press("F2");
  await expect(nameField(page)).toBeFocused();
  const box = await nameField(page).boundingBox();
  const low = await row(page, "Tên 3").boundingBox();
  await page.mouse.move(box.x + 60, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + 1, low.y + low.height / 2, { steps: 6 });
  await expect(page.locator("[data-insertion]")).toHaveCount(0);
  await page.mouse.up();
  await expect(dialog(page)).toHaveCount(0);
  expect(
    await nameField(page).evaluate(
      (node) => node.selectionEnd - node.selectionStart,
    ),
  ).toBeGreaterThan(0);
  // Chuột phải trong ô tên không mở menu của dòng.
  await nameField(page).click({ button: "right" });
  await expect(page.getByRole("menu")).toHaveCount(0);
  await nameField(page).fill("Đêm lũ");
  await page.keyboard.press("Enter");
  await expect(link("Đêm lũ")).toBeFocused();
  await row(page, "Tên 2").hover();
  await page.getByRole("button", { name: "Đổi tên Tên 2" }).click();
  await nameField(page).fill("Sang sông");
  await page.keyboard.press("Enter");
  await link("Sang sông").click();
  await expect(page).toHaveURL(new RegExp(`#/studio/${CONTEXT}/${docId(2)}$`));
  await page.goBack();
  await command(page, "Đêm lũ", "Mở");
  await expect(page).toHaveURL(new RegExp(`#/studio/${CONTEXT}/${docId(1)}$`));
});

test("leaving while the box closes keeps the undo, and undoing refreshes the page now shown", async ({
  page,
}) => {
  await seed(page, MIXED);
  await open(page, volumeUrl(1));
  const before = await stored(page);
  await preview(page, "Tên 1", "Chương ngoài Quyển");
  await ipc(page).hold("libChapterMove", 1);
  await submit(page);
  await expect.poll(() => ipc(page).held()).toHaveLength(1);
  // Đang ghi thì hộp không đóng được bằng Esc.
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toBeVisible();
  await page.evaluate((hash) => {
    location.hash = hash;
  }, `/story/${STORY}`);
  await expect(rows(page)).toHaveCount(1);
  await ipc(page).release("libChapterMove", 1);
  await expect(toast(page)).toContainText("Đã dời «Tên 1»");
  await expect(rows(page)).toHaveCount(2);
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  await expect(rows(page)).toHaveCount(1);
  expect(await stored(page)).toEqual(before);
});

test("a failed undo can be pressed again with the same id", async ({
  page,
}) => {
  await seed(page, MIXED);
  await open(page, volumeUrl(1));
  const before = await stored(page);
  await preview(page, "Tên 1", /^Quyển 2/);
  await submit(page);
  await ipc(page).fail("libChapterMove", 2, "op.timeout");
  await undo(page);
  await expect(toast(page)).toContainText("Chưa hoàn tác được.");
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác.");
  const moves = await calls(page, "libChapterMove");
  expect(moves[2]).toEqual(moves[1]);
  expect(await stored(page)).toEqual(before);
});

test("a read-only vault greys every way to change the structure", async ({
  page,
}) => {
  await seed(page, MIXED);
  await open(page, STORY_URL, "?vault=read-only");
  await expect(newVolume(page)).toBeDisabled();
  for (const button of await page
    .getByRole("button", { name: /Chương mới|Chương cuối/ })
    .all())
    await expect(button).toBeDisabled();
  await open(page, volumeUrl(1), "?vault=read-only");
  await expect(
    page.getByRole("button", { name: "Chương mới", exact: true }),
  ).toBeDisabled();
  await drag(page, "Tên 1", "Tên 3", true);
  await expect(dialog(page)).toHaveCount(0);
  await more(page, "Tên 2").click();
  for (const name of ["Dời…", "Lên", "Xuống"])
    await expect(item(page, name)).toHaveAttribute("aria-disabled", "true");
  await item(page, "Mở").click();
  await expect(page).toHaveURL(/#\/studio\//);
});

test("chapters of a kind numbered on its own can be moved; without its rule they cannot", async ({
  page,
}) => {
  await seed(page, MIXED);
  await page.evaluate((key) => {
    const state = JSON.parse(sessionStorage.getItem(key));
    Object.assign(state.chapters[1], { kind_id: "side", chapter_no: 1 });
    state.chapters[2].doc_id = null;
    sessionStorage.setItem(key, JSON.stringify(state));
  }, SAMPLE_KEY);
  await open(page, volumeUrl(1));
  await more(page, "Tên 3").click();
  await expect(item(page, "Mở")).toHaveAttribute("aria-disabled", "true");
  await expect(item(page, "Dời…")).not.toHaveAttribute("aria-disabled", "true");

  // Đọc nhãn lỗi thì không biết cách đánh số của loại (phiếu P-E11).
  await page.addInitScript(() =>
    globalThis.lilikanSample.faults.push({
      command: "libChapterStagesGet",
      code: "db.busy",
    }),
  );
  await page.reload();
  await more(page, "Tên 3").click();
  for (const name of ["Mở", "Dời…", "Lên", "Xuống"])
    await expect(item(page, name)).toHaveAttribute("aria-disabled", "true");
});

test("moving keeps the scroll position and focuses the chapter where it now is", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: Array(60).fill(1) });
  await open(page, volumeUrl(1));
  await more(page, "Tên 40").scrollIntoViewIfNeeded();
  await command(page, "Tên 40", "Lên");
  const top = () => pageTop(page);
  const before = await top();
  expect(before).toBeGreaterThan(0);
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 40")).toHaveText("39");
  await expect(more(page, "Tên 40")).toBeFocused();
  expect(Math.abs((await top()) - before)).toBeLessThan(60);
});

// Chương ngoài Quyển trong thứ tự kể của Truyện (phiếu P-F06). Quyển 1 có Chương 1 đến 6, Quyển 2 có Chương 7 và 8.
const TWO = [1, 1, 1, 1, 1, 1, 2, 2];
const FLAT = { chapters: Array(20).fill(0) };
const between = (page) => page.locator("[data-between]");
const groupLines = (page) => page.locator("[data-group]");

test("P-F06 1: a story without volumes reorders by dragging, Up, Down and the box", async ({
  page,
}) => {
  await seed(page, FLAT);
  await open(page, STORY_URL);
  await expect(groupLines(page)).toHaveCount(0);
  const before = await stored(page);
  // Hai dòng cùng nằm trong khung nhìn thì chuột mới tới được.
  await more(page, "Tên 6").evaluate((node) =>
    node.scrollIntoView({ block: "center" }),
  );
  await drag(page, "Tên 9", "Tên 3", true);
  await expect(dialog(page)).toContainText("Chương ngoài Quyển");
  await expect(dialog(page)).toContainText("Chương 9 → 4");
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 9")).toHaveText("4");
  await expect(more(page, "Tên 9")).toBeFocused();
  await expectNumbers(page);
  await undo(page);
  await expect(numberOf(page, "Tên 9")).toHaveText("9");
  expect(await stored(page)).toEqual(before);

  await command(page, "Tên 9", "Lên");
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 9")).toHaveText("8");
  await command(page, "Tên 9", "Xuống");
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 9")).toHaveText("9");
  expect(await stored(page)).toEqual(before);

  // Chưa có Quyển nào: hộp chọn sẵn «Chương ngoài Quyển».
  await command(page, "Tên 9", "Dời…");
  await expect(field(page, "Quyển")).toContainText("Chương ngoài Quyển");
  await pick(page, "Vị trí", /^Sau Chương 3 · Tên 3$/);
  await inDialog(page, "Tiếp").click();
  await submit(page);
  await expect(numberOf(page, "Tên 9")).toHaveText("4");
  expect((await stored(page)).volumes).toEqual([]);
  await expectNumbers(page);
});

test("P-F06 2: the box places a chapter next to any chapter and keeps it outside the volumes", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một", "Hai"], chapters: [...TWO, 0] });
  await open(page, STORY_URL);
  const before = await stored(page);
  await command(page, "Tên 9", "Dời…");
  // Truyện có Quyển thì vẫn chọn sẵn một Quyển như trước.
  await expect(field(page, "Quyển")).toContainText("Quyển 1");
  await pick(page, "Quyển", /^Chương ngoài Quyển/);
  await expect(field(page, "Vị trí")).toContainText("Cuối Truyện");
  await expect(inDialog(page, "Tiếp")).toBeDisabled();
  await field(page, "Vị trí").click();
  await expect(page.getByRole("option")).toHaveText([
    "Đầu Truyện",
    ...TWO.map(
      (volume, index) =>
        `Sau Chương ${index + 1} · Tên ${index + 1} (Quyển ${volume})`,
    ),
    "Cuối Truyện",
  ]);
  await page.getByRole("option", { name: /^Sau Chương 5 / }).click();
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("Chương 9 → 6");
  await submit(page);
  await expect(numberOf(page, "Tên 9")).toHaveText("6");
  const after = await stored(page);
  expect(after.ids).toEqual([1, 2, 3, 4, 5, 9, 6, 7, 8].map(chapterId));
  expect(after.chapters[5]).toEqual(["Tên 9", 6, null]);
  await undo(page);
  await expect(numberOf(page, "Tên 9")).toHaveText("9");
  expect(await stored(page)).toEqual(before);

  await preview(page, "Tên 9", /^Chương ngoài Quyển/, "Đầu Truyện");
  await submit(page);
  await expect(numberOf(page, "Tên 9")).toHaveText("1");
  await expect(groupLines(page)).toHaveText(["Đầu Truyện"]);
  expect((await stored(page)).chapters[0]).toEqual(["Tên 9", 1, null]);
});

// Chương 4 ngoài Quyển nằm giữa Quyển 1; Chương 1 và 8 ngoài Quyển đứng trước và sau cả Quyển.
const INTERLEAVED = {
  volumes: ["Một"],
  chapters: [0, 1, 1, 0, 1, 1, 1, 0],
};

test("P-F06 3: a volume shows the outside chapter in its midst, dimmed, uncounted and openable", async ({
  page,
}) => {
  await seed(page, INTERLEAVED);
  await open(page, volumeUrl(1));
  await expect(rows(page)).toHaveCount(5);
  await expect(between(page)).toHaveCount(1);
  await expect(between(page)).toContainText("Tên 4");
  await expect(between(page)).toContainText("Ngoài Quyển");
  await expect(page.locator("[data-chapter], [data-between]")).toContainText([
    "Tên 2",
    "Tên 3",
    "Tên 4",
    "Tên 5",
    "Tên 6",
    "Tên 7",
  ]);
  // Đoạn số của Quyển không gồm số của Chương ngoài Quyển.
  await expect(page.getByText("Chương 2–3, 5–7 trong Truyện")).toBeVisible();

  // Thả dưới dòng mờ là sau nó, thả trên dòng mờ là trước nó.
  const drop = async (title, below) => {
    await between(page).evaluate((node) =>
      node.scrollIntoView({ block: "center" }),
    );
    const line = await between(page).boundingBox();
    const y = below ? line.y + line.height - 3 : line.y + 3;
    const from = await row(page, title).boundingBox();
    const x = from.x + from.width / 2;
    await page.mouse.move(x, from.y + 4);
    await page.mouse.down();
    await page.mouse.move(x, from.y - 8, { steps: 3 });
    await page.mouse.move(x, y, { steps: 5 });
    await page.mouse.up();
    await inDialog(page, "Áp thay đổi").click();
    await expect(dialog(page)).toHaveCount(0);
  };
  await drop("Tên 7", true);
  expect((await stored(page)).ids).toEqual(
    [1, 2, 3, 4, 7, 5, 6, 8].map(chapterId),
  );
  await undo(page);
  await expect(numberOf(page, "Tên 7")).toHaveText("7");
  await drop("Tên 7", false);
  const after = await stored(page);
  expect(after.ids).toEqual([1, 2, 3, 7, 4, 5, 6, 8].map(chapterId));
  expect(after.chapters[3]).toEqual(["Tên 7", 4, volumeId(1)]);
  await undo(page);
  await expect(numberOf(page, "Tên 7")).toHaveText("7");
  // Lên đi qua đúng một dòng đang hiện, kể cả dòng mờ.
  await command(page, "Tên 5", "Lên");
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 5")).toHaveText("4");

  await between(page).getByRole("button", { name: "Tên 4" }).click();
  await expect(page).toHaveURL(new RegExp(`#/studio/.*${docId(4)}`));
});

test("P-F06 4: groups say where they stand; Up and Down follow the whole story", async ({
  page,
}) => {
  await seed(page, INTERLEAVED);
  await open(page, STORY_URL);
  await expect(groupLines(page)).toHaveText([
    "Đầu Truyện",
    "Sau Chương 3 · Tên 3 (Quyển 1)",
    "Sau Chương 7 · Tên 7 (Quyển 1)",
  ]);
  for (const [title, off, on, reason] of [
    ["Tên 1", "Lên", "Xuống", "Đang đứng đầu Truyện"],
    ["Tên 8", "Xuống", "Lên", "Đang đứng cuối Truyện"],
  ]) {
    await more(page, title).click();
    await expect(item(page, off)).toHaveAttribute("aria-disabled", "true");
    await expect(item(page, off)).toContainText(reason);
    await expect(item(page, on)).not.toHaveAttribute("aria-disabled", "true");
    await page.keyboard.press("Escape");
  }
  await command(page, "Tên 4", "Lên");
  await expect(dialog(page)).toContainText("Đặt Tên 4 trước Tên 3?");
  await expect(dialog(page)).toContainText("Chương 4 → 3");
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 4")).toHaveText("3");
  await expect(groupLines(page).nth(1)).toHaveText(
    "Sau Chương 2 · Tên 2 (Quyển 1)",
  );
  const after = await stored(page);
  expect(after.ids).toEqual([1, 2, 4, 3, 5, 6, 7, 8].map(chapterId));
  expect(after.chapters[2]).toEqual(["Tên 4", 3, null]);
});

test("P-F06 4: between two groups a drop lands under the row or under the group line it points at", async ({
  page,
}) => {
  await seed(page, INTERLEAVED);
  await open(page, STORY_URL);
  // Dưới «Tên 1»: ngay sau nó, dù «Tên 4» đang là dòng kề dưới.
  await drag(page, "Tên 4", "Tên 1", true);
  await expect(dialog(page)).toContainText("Đặt Tên 4 sau Tên 1?");
  await inDialog(page, "Hủy").click();
  // Trên dòng đầu của nhóm: ngay trước dòng đó.
  await drag(page, "Tên 1", "Tên 4", false);
  await expect(dialog(page)).toContainText("Đặt Tên 1 trước Tên 4?");
  await inDialog(page, "Áp thay đổi").click();
  await expect(numberOf(page, "Tên 1")).toHaveText("3");
  expect((await stored(page)).ids).toEqual(
    [2, 3, 1, 4, 5, 6, 7, 8].map(chapterId),
  );
});

test("P-F06 5: the place a chapter already has is refused under every name", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1, 1, 0] });
  await open(page, STORY_URL);
  await command(page, "Tên 3", "Dời…");
  await pick(page, "Quyển", /^Chương ngoài Quyển/);
  for (const place of ["Cuối Truyện", /^Sau Chương 2 /]) {
    await pick(page, "Vị trí", place);
    await expect(dialog(page)).toContainText("Chương đang ở đúng chỗ này.");
    await expect(inDialog(page, "Tiếp")).toBeDisabled();
  }
  await inDialog(page, "Hủy").click();
  await drag(page, "Tên 3", "Tên 3", true);
  await expect(dialog(page)).toHaveCount(0);
  expect(await calls(page, "libChapterMove")).toEqual([]);
});

test("P-F06 6: 300 chapters outside keep the focus after every way to move", async ({
  page,
}) => {
  await seed(page, { chapters: Array(300).fill(0) });
  await open(page, STORY_URL);
  const target = page.locator(`[data-chapter="${chapterId(200)}"]`);
  const button = target.locator("[data-more] button");
  const number = target.locator(".number");
  for (const [name, expected] of [
    ["Lên", "199"],
    ["Xuống", "200"],
  ]) {
    await button.click();
    await item(page, name).click();
    await inDialog(page, "Áp thay đổi").click();
    await expect(number).toHaveText(expected);
    await expect(button).toBeFocused();
    await expect(target).toBeInViewport();
  }
  await drag(page, "Tên 200", "Tên 197", true);
  await inDialog(page, "Áp thay đổi").click();
  await expect(number).toHaveText("198");
  await expect(button).toBeFocused();
  await expect(rows(page)).toHaveCount(300);
});

test("P-F06 7: a list changed elsewhere writes nothing and keeps the box and its choice", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [1, 1, 1, 0, 0] });
  await open(page, STORY_URL);
  await preview(page, "Tên 5", /^Chương ngoài Quyển/, /^Sau Chương 2 /);
  await patchNextList(page, await movedElsewhere(page, chapterId(1)));
  await submit(page);
  await expect(dialog(page).getByRole("alert")).toContainText(
    "Vị trí kể đã đổi từ lúc mở hộp này.",
  );
  expect(await calls(page, "libChapterMove")).toEqual([]);
  await inDialog(page, "Xem trước lại").click();
  await expect(dialog(page)).toContainText("sau Chương 1 · Tên 2 (Quyển 1)");
  await expect(dialog(page)).toContainText("Chương 4 → 2");
});

test("P-F06 8: the keyboard alone reorders; a read-only vault says why it cannot", async ({
  page,
}) => {
  await seed(page, FLAT);
  await open(page, STORY_URL);
  await more(page, "Tên 4").focus();
  await page.keyboard.press("Enter");
  await expect(item(page, "Mở")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(item(page, "Lên")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog(page)).toBeVisible();
  await inDialog(page, "Áp thay đổi").focus();
  await page.keyboard.press("Enter");
  await expect(numberOf(page, "Tên 4")).toHaveText("3");
  await expect(more(page, "Tên 4")).toBeFocused();

  await open(page, STORY_URL, "?vault=read-only");
  await drag(page, "Tên 5", "Tên 8", true);
  await expect(dialog(page)).toHaveCount(0);
  await more(page, "Tên 5").click();
  for (const name of ["Dời…", "Lên", "Xuống"]) {
    await expect(item(page, name)).toHaveAttribute("aria-disabled", "true");
    await expect(item(page, name)).toContainText("Kho chỉ đọc");
  }
});

for (const width of [1100, 1440])
  test(`P-F06: group lines and the dimmed row fit at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    await seed(page, INTERLEAVED);
    const long = "Bến cũ và những người ở lại sau mùa nước nổi ".repeat(6);
    await page.evaluate(
      ({ key, long }) => {
        const state = JSON.parse(sessionStorage.getItem(key));
        for (const index of [2, 3]) state.chapters[index].title = long;
        sessionStorage.setItem(key, JSON.stringify(state));
      },
      { key: SAMPLE_KEY, long },
    );
    const inside = async (locator) => {
      const list = await locator.locator("xpath=..").boundingBox();
      for (const part of [locator, ...(await locator.locator("> *").all())]) {
        const box = await part.boundingBox();
        expect(box.x).toBeGreaterThanOrEqual(list.x);
        expect(box.x + box.width).toBeLessThanOrEqual(list.x + list.width);
        expect(
          await part.evaluate((node) => node.scrollWidth - node.clientWidth),
        ).toBeLessThanOrEqual(0);
      }
    };
    await open(page, volumeUrl(1));
    await inside(between(page));
    // Tên ở dòng mờ thẳng cột với tên ở dòng thường.
    const name = await between(page).getByRole("button").boundingBox();
    const other = await row(page, "Tên 5").locator(".name").boundingBox();
    expect(Math.abs(name.x - other.x)).toBeLessThanOrEqual(1);
    await open(page, STORY_URL);
    await expect(groupLines(page)).toHaveCount(3);
    await inside(groupLines(page).nth(1));
  });

test("P-F06: the place list of a 3,000-chapter story opens within 300 ms", async ({
  page,
}, testInfo) => {
  test.slow();
  await seed(page, {
    volumes: ["Một"],
    chapters: [...Array(2990).fill(1), ...Array(10).fill(0)],
  });
  await open(page, STORY_URL);
  await command(page, "Tên 2995", "Dời…");
  await pick(page, "Quyển", /^Chương ngoài Quyển/);
  const spent = [];
  for (let run = 0; run < 3; run += 1) {
    // Từ lúc bấm tới khi khung hình có danh sách đã vẽ xong.
    spent.push(
      await field(page, "Vị trí").evaluate(async (button) => {
        const started = performance.now();
        button.click();
        while (!document.querySelector("[role=option]"))
          await new Promise(requestAnimationFrame);
        await new Promise((done) =>
          requestAnimationFrame(() => setTimeout(done)),
        );
        return performance.now() - started;
      }),
    );
    await expect(page.getByRole("option", { selected: true })).toBeInViewport();
    await page.keyboard.press("Escape");
  }
  testInfo.annotations.push({
    type: "ms",
    description: spent.map(Math.round).join(", "),
  });
  console.log("P-F06 open ms", spent.map(Math.round).join(", "));
  expect(Math.min(...spent)).toBeLessThan(300);
});

test("an unknown volume shows the error state with a way back", async ({
  page,
}) => {
  await seed(page, MIXED);
  await page.goto(volumeUrl(9));
  await expect(page.getByRole("link", { name: "← Truyện" })).toBeVisible();
  await expect(rows(page)).toHaveCount(0);
});

for (const width of [1280, 840])
  test(`rows, menu and the new buttons fit at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 700 });
    await seed(page, { ...MIXED, chapters: [...MIXED.chapters, 1] });
    for (const url of [STORY_URL, volumeUrl(1)]) {
      await open(page, url);
      await expect(rows(page).first()).toBeVisible();
      expect(
        await page.evaluate(
          () =>
            document.querySelector("[data-scroll-pane]").scrollWidth -
            document.querySelector("[data-scroll-pane]").clientWidth,
        ),
      ).toBe(0);
      for (const shown of await rows(page).all()) {
        const outer = await shown.boundingBox();
        const button = await shown.locator("[data-more] button").boundingBox();
        expect(outer.height).toBeGreaterThanOrEqual(44);
        expect(button.width).toBeGreaterThanOrEqual(24);
        expect(button.x + button.width).toBeLessThanOrEqual(
          outer.x + outer.width,
        );
      }
    }
  });

// Nghiệm thu P-G74 ca 1, 6: viết Quyển 3 trước; Chương đầu của Quyển 1 kể trước, số xem trước và thông báo đúng.
test("P-G74: the first chapter of an empty volume takes its place in the volume order", async ({
  page,
}) => {
  const volumes = ["Một", "Hai", "Ba"];
  const chapters = [3, 3, 3];
  await seed(page, { volumes, chapters });
  await open(page, volumeUrl(1));
  await page.getByRole("button", { name: "Chương mới", exact: true }).click();
  await expect(page.getByRole("textbox", { name: "Vùng viết" })).toBeVisible();
  await expect(toast(page)).toContainText(
    "Đã tạo Chương 1. 3 Chương sau đổi số.",
  );
  expect((await stored(page)).chapters).toEqual([
    ["", 1, volumeId(1)],
    ["Tên 1", 2, volumeId(3)],
    ["Tên 2", 3, volumeId(3)],
    ["Tên 3", 4, volumeId(3)],
  ]);

  await seed(page, { volumes, chapters, drafts: [volumeId(2)] });
  await open(page, volumeUrl(2));
  await page.getByRole("button", { name: "Tạo Chương từ bản thảo…" }).click();
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("3 Chương khác đổi số (1–3 → 2–4).");
  await inDialog(page, "Tạo Chương").click();
  await expect(toast(page)).toContainText("Đã tạo Chương 1 từ «Nháp».");
  expect((await stored(page)).chapters[0]).toEqual(["Nháp", 1, volumeId(2)]);
});

// Nghiệm thu P-G74 ca 7.
test("P-G74: moving into an empty volume follows the volume order unless told to keep the place", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một", "Hai", "Ba"], chapters: [2, 3, 0] });
  await open(page, STORY_URL);
  const before = await stored(page);
  await command(page, "Tên 3", "Dời…");
  await pick(page, "Quyển", /^Quyển 1/);
  await expect(field(page, "Vị trí")).toContainText("Theo thứ tự Quyển");
  await field(page, "Vị trí").click();
  await expect(page.getByRole("option")).toHaveText([
    "Theo thứ tự Quyển",
    "Giữ chỗ kể, chỉ đổi Quyển",
  ]);
  await page.keyboard.press("Escape");
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("Chương 3 → 1");
  await expect(dialog(page)).toContainText("theo thứ tự Quyển");
  await submit(page);
  await expect(toast(page)).toContainText("Chương 1.");
  const [moved] = await calls(page, "libChapterMove");
  expect(moved).toMatchObject({
    chapter_id: chapterId(3),
    volume_id: volumeId(1),
    before_chapter_id: chapterId(1),
  });
  await expectNumbers(page);
  await undo(page);
  await expect.poll(() => stored(page)).toEqual(before);

  await preview(page, "Tên 3", /^Quyển 1/, "Giữ chỗ kể, chỉ đổi Quyển");
  await expect(dialog(page)).toContainText("Chương 3 → 3");
  await submit(page);
  await expect
    .poll(async () => (await stored(page)).chapters.at(-1))
    .toEqual(["Tên 3", 3, volumeId(1)]);
});
