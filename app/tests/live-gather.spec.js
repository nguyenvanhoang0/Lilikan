import { expect, test } from "@playwright/test";
import { pageWidth } from "./support/page-scroll.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Gom Chương vào Quyển và nhãn Chương ở trang Truyện, trang Quyển thật (phiếu P-E11), trên bộ lệnh mẫu.
const SAMPLE_KEY = "lilikan.sample";
const uuid = (group, number) =>
  `e1100000-0000-4000-8${String(group).padStart(3, "0")}-${String(number).padStart(12, "0")}`;
const STORY = uuid(0, 1);
const CONTEXT = uuid(0, 2);
const volumeId = (number) => uuid(1, number);
const chapterId = (number) => uuid(2, number);
const docId = (number) => uuid(3, number);
const DAY = 86_400_000;
const saved = (day) => Date.UTC(2026, 9, 1, 5) + (day - 1) * DAY;

test.use({ timezoneId: "Asia/Ho_Chi_Minh" });
test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

const text = (value) => ({
  type: "doc",
  content: [{ type: "paragraph", content: [{ type: "text", text: value }] }],
});
const blank = { type: "doc", content: [{ type: "paragraph" }] };

// Mỗi Chương: Quyển chứa (0 là ngoài Quyển), loại, ngày lưu bản mới nhất (0 là chưa viết).
// `marks`: [Chương, nhãn, revision, ngày lưu của bản đó, giờ xác nhận].
async function seed(page, { volumes = [], chapters, marks = [] }) {
  await page.goto("/");
  await expect(
    page.getByRole("button", { name: "+ Tạo Truyện", exact: true }),
  ).toBeVisible();
  const counts = {};
  const rows = chapters.map(([volume, kind = "main", day = 1], index) => ({
    chapter_id: chapterId(index + 1),
    story_id: STORY,
    volume_id: volume === 0 ? null : volumeId(volume),
    title: `Tên ${index + 1}`,
    kind_id: kind,
    position_no: index + 1,
    chapter_no:
      kind === "note" ? null : (counts[kind] = (counts[kind] ?? 0) + 1),
    sort_key: String(index + 1).padStart(8, "0"),
    doc_id: docId(index + 1),
    day,
  }));
  const state = {
    stories: [
      {
        story: {
          story_id: STORY,
          title: "Mùa gió chướng",
          description: null,
          cover_asset_id: null,
          created_utc_ms: 1,
          updated_utc_ms: 1,
        },
        context_id: CONTEXT,
        volumes: volumes.map((title, index) => ({
          volume_id: volumeId(index + 1),
          title,
          cover_asset_id: null,
        })),
        genre: null,
        word_count: null,
      },
    ],
    chapters: rows.map(({ day: _, ...item }) => item),
    docs: Object.fromEntries(
      rows.map(({ doc_id, day }) => [
        doc_id,
        {
          context_id: CONTEXT,
          version_id: "v",
          revision_id: `new-${doc_id}`,
          content: day === 0 ? blank : text("Gió chướng về."),
          ...(day === 0 ? {} : { updated_utc_ms: saved(day) }),
        },
      ]),
    ),
    marks: marks.map(([chapter, stage_code, revision, day, at], index) => ({
      progress_id: uuid(4, index + 1),
      chapter_id: chapterId(chapter),
      stage_code,
      doc_id: revision === null ? null : docId(chapter),
      revision_id: revision === "new" ? `new-${docId(chapter)}` : revision,
      confirmed_utc_ms: at,
      revoked_utc_ms: null,
      revision_saved_utc_ms: day === null ? null : saved(day),
    })),
    ops: {},
    doc_points: {},
    space_point: null,
    diagnostics: [],
  };
  await page.evaluate(
    ([key, value]) => sessionStorage.setItem(key, value),
    [SAMPLE_KEY, JSON.stringify(state)],
  );
}

const stored = (page) =>
  page.evaluate((key) => {
    const state = JSON.parse(sessionStorage.getItem(key));
    const chapters = state.chapters.toSorted((a, b) =>
      a.sort_key.localeCompare(b.sort_key),
    );
    return {
      volumes: state.stories[0].volumes,
      chapters: chapters.map((item) => [
        item.title,
        item.chapter_no,
        item.volume_id,
      ]),
      marks: (state.marks ?? []).filter((mark) => mark.revoked_utc_ms === null),
    };
  }, SAMPLE_KEY);

const STORY_URL = `/#/story/${STORY}`;
const volumeUrl = (number) => `${STORY_URL}/volume/${volumeId(number)}`;
async function open(page, url, search = "") {
  await page.goto("about:blank");
  await page.goto(url.replace("/#", `/${search}#`));
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
}

const row = (page, title) =>
  page.locator("[data-chapter]").filter({
    has: page.getByRole("link", { name: title, exact: true }),
  });
const dialog = (page) => page.getByRole("dialog");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: typeof name === "string" });
const toast = (page) => page.locator("[data-toast]");
const undo = (page) =>
  toast(page).getByRole("button", { name: "Hoàn tác" }).click();
const gatherButton = (page) =>
  page.getByRole("button", { name: "Gom vào Quyển…" });
const label = (page, title) => row(page, title).locator("[data-stage] button");
const choice = (page, name) => page.getByRole("menuitemradio", { name });

async function preview(page, volume, unpicked = []) {
  await gatherButton(page).click();
  const boxes = dialog(page).getByRole("checkbox");
  for (const box of await boxes.all()) await box.check();
  for (const title of unpicked)
    await dialog(page).getByRole("checkbox", { name: title }).uncheck();
  if (volume) {
    await dialog(page).getByRole("combobox").click();
    await page.getByRole("option", { name: volume }).click();
  }
  await inDialog(page, "Tiếp").click();
}
const submit = (page) => inDialog(page, /^Gom \d+ Chương$/).click();
async function setStage(page, title, stage) {
  await label(page, title).click();
  await choice(page, stage).click();
}

test("three chapters go into a new volume in one write, undo brings them back, a label survives a restart", async ({
  page,
}) => {
  await seed(page, { chapters: [[0], [0], [0]] });
  await open(page, STORY_URL);
  const before = await stored(page);
  await preview(page, "+ Quyển mới…");
  await expect(dialog(page)).not.toContainText("Cần xem ·");
  const [list] = await page.evaluate(
    (key) => [JSON.parse(sessionStorage.getItem(key)).chapters],
    SAMPLE_KEY,
  );
  await submit(page);
  await expect(toast(page)).toContainText("Đã gom 3 Chương vào Quyển 1 mới.");
  expect(await calls(page, "libChaptersMove")).toEqual([
    {
      op_id: expect.any(String),
      story_id: STORY,
      context_id: CONTEXT,
      stamp: JSON.stringify(
        list.map((item) => [item.chapter_id, item.volume_id, item.sort_key]),
      ),
      volume: { kind: "new" },
      moves: [
        { chapter_id: chapterId(3), before_chapter_id: null },
        { chapter_id: chapterId(2), before_chapter_id: chapterId(3) },
        { chapter_id: chapterId(1), before_chapter_id: chapterId(2) },
      ],
    },
  ]);
  expect(await calls(page, "libVolumeCreate")).toEqual([]);
  await expect(gatherButton(page)).toHaveCount(0);
  await expect(
    page.getByRole("heading", { name: "Chương ngoài Quyển" }),
  ).toBeFocused();
  const after = await stored(page);
  expect(after.volumes).toHaveLength(1);
  expect(after.chapters.map(([, , volume]) => volume)).toEqual(
    Array(3).fill(after.volumes[0].volume_id),
  );

  await undo(page);
  await expect(toast(page)).toContainText(
    "Đã hoàn tác lượt gom và bỏ Quyển 1 mới.",
  );
  await expect(gatherButton(page)).toBeFocused();
  expect(await stored(page)).toEqual(before);
  await page.reload();
  await expect(page.locator("[data-chapter]")).toHaveCount(3);

  await setStage(page, "Tên 3", "Xong nháp");
  await expect(label(page, "Tên 3")).toHaveText("Xong nháp");
  await expect(toast(page)).toContainText(
    "Đã đổi nhãn Chương 3 thành Xong nháp ở bản lưu 12:00 01/10/2026.",
  );
  await expect(label(page, "Tên 3")).toBeFocused();
  const [confirmed] = await calls(page, "libProgressConfirm");
  expect(confirmed).toEqual({
    op_id: expect.any(String),
    context_id: CONTEXT,
    chapter_id: chapterId(3),
    language_tag: "vi",
    stage_code: "draft_done",
    doc_id: docId(3),
    revision_id: `new-${docId(3)}`,
  });
  await page.reload();
  await expect(label(page, "Tên 3")).toHaveText("Xong nháp");
});

// Dãy chính, dãy riêng và loại không đánh số xen nhau; Chương 2 đã đăng, ở Quyển đứng giữa nhóm và Quyển 1.
const KINDS = {
  volumes: ["Một", "Hai", "Ba"],
  chapters: [[0], [3], [0, "side"], [1, "side"], [0, "note"], [0], [1]],
  marks: [[2, "published", "new", 1, 5]],
};
for (const [name, volume, kept] of [
  ["a volume with chapters", /^Quyển 1/, true],
  ["an empty volume", /^Quyển 2/, false],
  ["a new volume", "+ Quyển mới…", false],
])
  test(`gathering every kind into ${name}: previewed numbers are the stored ones`, async ({
    page,
  }) => {
    await seed(page, KINDS);
    await open(page, STORY_URL);
    await preview(page, volume);
    // Chỉ nói «Giữ» khi có Chương đã đăng đổi số.
    if (kept)
      await expect(dialog(page)).toContainText("Giữ · Chương 2 đã đăng");
    else await expect(dialog(page)).not.toContainText("Giữ ·");
    const shown = await dialog(page).locator(".diff li").allInnerTexts();
    await submit(page);
    await expect(toast(page)).toContainText("Đã gom 4 Chương");
    const { chapters } = await stored(page);
    expect(shown).toHaveLength(4);
    for (const line of shown) {
      const [title] = /Tên \d/.exec(line);
      const number = chapters.find(([entry]) => entry === title)[1];
      expect(
        line.trim().endsWith(number === null ? "Ghi chú" : String(number)),
      ).toBe(true);
    }
  });

// P-A96 phần 2: Quyển nhận nhóm đứng theo chỗ kể của nhóm, và lõi quyết mở lại hay tạo Quyển.
test("P-A96 ca 1: a volume gathered later but told first is Quyển 1", async ({
  page,
}) => {
  await seed(page, { volumes: ["Sau"], chapters: [[0], [0], [1], [1]] });
  await open(page, STORY_URL);
  const before = await stored(page);
  await preview(page, "+ Quyển mới…");
  await expect(dialog(page)).toContainText("Quyển 1 mới");
  await submit(page);
  await expect(toast(page)).toContainText("Đã gom 2 Chương vào Quyển 1 mới.");
  const after = await stored(page);
  expect(after.volumes.map((item) => item.title)).toEqual(["", "Sau"]);
  expect(after.chapters.map(([title, number]) => [title, number])).toEqual(
    before.chapters.map(([title, number]) => [title, number]),
  );
  await undo(page);
  await expect(toast(page)).toContainText("và bỏ Quyển 1 mới.");
  expect(await stored(page)).toEqual(before);
});

for (const [name, held] of [
  ["ca 8: reopens the empty volume and moves it into place", false],
  ["ca 6: leaves an untitled volume that modules use", true],
])
  test(`P-A96 gathering into a new volume, ${name}`, async ({ page }) => {
    await seed(page, { volumes: ["Sau", ""], chapters: [[0], [0], [1]] });
    if (held)
      await page.evaluate(
        ([key, id]) => {
          const state = JSON.parse(sessionStorage.getItem(key));
          state.module_volumes = [id];
          sessionStorage.setItem(key, JSON.stringify(state));
        },
        [SAMPLE_KEY, volumeId(2)],
      );
    await open(page, STORY_URL);
    const before = await stored(page);
    await preview(page, "+ Quyển mới…");
    await submit(page);
    await expect(toast(page)).toContainText(
      `Đã gom 2 Chương vào ${held ? "Quyển 1 mới" : "Quyển 1 · chưa đặt tên"}.`,
    );
    const [{ volume }] = await calls(page, "libChaptersMove");
    expect(volume).toEqual({ kind: "new" });
    const after = await stored(page);
    const order = after.volumes.map((item) => item.volume_id);
    const target = after.chapters[0][2];
    expect(order).toEqual(
      held ? [target, volumeId(1), volumeId(2)] : [volumeId(2), volumeId(1)],
    );
    expect(target === volumeId(2)).toBe(!held);
    await undo(page);
    await expect(toast(page)).toContainText("Đã hoàn tác lượt gom");
    expect(await stored(page)).toEqual(before);
  });

test("P-A96 picking the empty volume itself keeps its place", async ({
  page,
}) => {
  await seed(page, { volumes: ["Sau", ""], chapters: [[0], [0], [1]] });
  await open(page, STORY_URL);
  await preview(page, /^Quyển 2/);
  await submit(page);
  await expect(toast(page)).toContainText("Đã gom 2 Chương");
  expect((await stored(page)).volumes.map((item) => item.volume_id)).toEqual([
    volumeId(1),
    volumeId(2),
  ]);
});

// P-K51: Chương được gom vào đầu hay cuối Quyển theo phía nó đang kể, xen giữa thì đứng yên.
const numberLines = async (page) => {
  const more = inDialog(page, /Chương khác đổi số$/);
  if (await more.count()) await more.click();
  return dialog(page).locator(".diff li").allInnerTexts();
};
for (const [name, volumes, places, volume, place, order, changed] of [
  [
    "ca 1: eight chapters before chapter 9 of volume 1",
    ["Một"],
    [0, 0, 0, 0, 0, 0, 0, 0, 1],
    null,
    "Quyển 1 · Một, không đổi thứ tự",
    [1, 2, 3, 4, 5, 6, 7, 8, 9],
    0,
  ],
  [
    "ca 2: chapters after the volume go last",
    ["Một", "Hai"],
    [1, 1, 2, 0, 0],
    /^Quyển 1/,
    "Cuối Quyển 1 · Một",
    [1, 2, 4, 5, 3],
    3,
  ],
  [
    "ca 3, 4: both sides and one in between",
    ["Một", "Hai"],
    [0, 2, 1, 0, 1, 2, 0],
    /^Quyển 1/,
    "Quyển 1 · Một, theo thứ tự kể",
    [2, 1, 3, 4, 5, 7, 6],
    4,
  ],
  [
    "ca 5: volume 1 in between",
    ["Một", "Hai"],
    [0, 0, 1, 2],
    /^Quyển 2/,
    "Quyển 2 · Hai, đầu Quyển",
    [3, 1, 2, 4],
    3,
  ],
])
  test(`P-K51 ${name}: previewed, stored and undone`, async ({ page }) => {
    await seed(page, { volumes, chapters: places.map((item) => [item]) });
    await open(page, STORY_URL);
    const before = await stored(page);
    await preview(page, volume);
    await expect(
      dialog(page).locator(".place b").getByText(place, { exact: true }),
    ).toBeVisible();
    const lines = await numberLines(page);
    await submit(page);
    await expect(toast(page)).toContainText("Đã gom");
    const after = await stored(page);
    expect(after.chapters.map(([title]) => title)).toEqual(
      order.map((number) => `Tên ${number}`),
    );
    const moves = order.flatMap((old, index) =>
      old === index + 1 ? [] : [[old, index + 1]],
    );
    expect(moves).toHaveLength(changed);
    const shown = lines.flatMap((line) => {
      const [title, from, to] = line.match(/\d+/g).map(Number);
      expect(title).toBe(from);
      return from === to ? [] : [[from, to]];
    });
    expect(shown.sort(([a], [b]) => a - b)).toEqual(
      moves.sort(([a], [b]) => a - b),
    );
    await undo(page);
    await expect(toast(page)).toContainText("Đã hoàn tác lượt gom");
    expect(await stored(page)).toEqual(before);
  });

test("P-K51 ca 6, 6b, 6c: the preselected volume follows the picks until the author chooses", async ({
  page,
}) => {
  await seed(page, {
    volumes: ["Một", "Hai", "Ba"],
    chapters: [[0], [0], [1], [1], [1], [1], [2], [3], [0], [0], [0]],
  });
  await open(page, STORY_URL);
  await gatherButton(page).click();
  const volume = dialog(page).getByRole("combobox");
  const box = (number) =>
    dialog(page).getByRole("checkbox", { name: `Tên ${number}`, exact: false });
  // Vào Quyển 1 thì 5 Chương đổi số, vào Quyển 3 thì 7.
  await expect(volume).toContainText("Quyển 1 · Một");
  await box(1).first().uncheck();
  await box(2).uncheck();
  await expect(volume).toContainText("Quyển 3 · Ba");
  await box(2).check();
  await box(9).uncheck();
  await box(10).uncheck();
  await box(11).uncheck();
  await expect(volume).toContainText("Quyển 1 · Một");

  await volume.focus();
  await page.keyboard.press("Enter");
  await page.getByRole("option", { name: /^Quyển 2/ }).click();
  await expect(volume).toContainText("Quyển 2 · Hai");
  await box(2).uncheck();
  await box(11).check();
  await expect(volume).toContainText("Quyển 2 · Hai");
});

for (const [name, volumes, places, place] of [
  [
    "ca 6d: ca 1 with an empty volume 2",
    ["Một", "Hai"],
    [0, 0, 0, 0, 0, 0, 0, 0, 1],
    "Quyển 1 · Một, không đổi thứ tự",
  ],
  [
    "ca 6e: ca 6b with an empty volume 4",
    ["Một", "Hai", "Ba", "Bốn"],
    [0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 3, 0, 0, 0, 0, 0],
    "Quyển 1 · Một, theo thứ tự kể",
  ],
])
  test(`P-K51 ${name}: volume 1 is preselected`, async ({ page }) => {
    await seed(page, { volumes, chapters: places.map((item) => [item]) });
    await open(page, STORY_URL);
    await preview(page, null);
    await expect(
      dialog(page).locator(".place b").getByText(place, { exact: true }),
    ).toBeVisible();
  });

test("P-A96 ca 2, 3, 7: the sample bridge orders volumes like the core", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một", "Hai", "Ba"], chapters: [[1], [2]] });
  const result = await page.evaluate(
    async ({ story_id, ids }) => {
      const { sampleCommands } =
        await import("/src/lib/bridge/sample-commands.ts");
      const commands = sampleCommands(sessionStorage, {
        empty: false,
        failLibraryWith: null,
      });
      const move = (volume_id, before_volume_id, op_id = crypto.randomUUID()) =>
        commands
          .libVolumeMove({ op_id, story_id, volume_id, before_volume_id })
          .then(
            ({ volumes }) => volumes.map((item) => ids.indexOf(item.volume_id)),
            (error) => error.code,
          );
      const op = crypto.randomUUID();
      return [
        await move(ids[2], ids[0], op),
        await move(ids[2], ids[0], op),
        await move(ids[2], null),
        await move(ids[0], ids[0]),
        await move(ids[0], ids[1]),
        await move(ids[2], null),
        await move(ids[0], crypto.randomUUID()),
      ];
    },
    { story_id: STORY, ids: [1, 2, 3].map(volumeId) },
  );
  expect(result).toEqual([
    [2, 0, 1],
    [2, 0, 1],
    [0, 1, 2],
    "input.invalid",
    "input.invalid",
    "input.invalid",
    "notfound.object",
  ]);
});

test("a chapter added elsewhere while the box is open: nothing is written until reviewed again", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [[1], [0], [0]] });
  await open(page, STORY_URL);
  await preview(page);
  const [{ stamp: _, ...first }] = await page.evaluate(
    (key) => [JSON.parse(sessionStorage.getItem(key))],
    SAMPLE_KEY,
  );
  const added = {
    ...first.chapters[2],
    chapter_id: chapterId(9),
    title: "Tên 9",
    position_no: 4,
    chapter_no: 4,
    sort_key: "00000004",
  };
  await ipc(page).fail("libChaptersMove", 1, "conflict.stale");
  const reads = (await calls(page, "libChapterList")).length;
  await page.evaluate((fault) => globalThis.lilikanSample.faults.push(fault), {
    command: "libChapterList",
    callNumber: reads + 1,
    patch: { chapters: [...first.chapters, added], stamp: "elsewhere" },
  });
  const before = await stored(page);
  await submit(page);
  await expect(dialog(page).getByRole("alert")).toContainText(
    "Vị trí kể đã đổi từ lúc mở hộp này.",
  );
  await expect(inDialog(page, /^Gom /)).toBeDisabled();
  expect(await stored(page)).toEqual(before);
  await inDialog(page, "Xem trước lại").click();
  await inDialog(page, "Quay lại").click();
  await expect(dialog(page).getByRole("checkbox")).toHaveCount(3);
  await inDialog(page, "Tiếp").click();
  await submit(page);
  await expect
    .poll(async () => (await calls(page, "libChaptersMove")).length)
    .toBe(2);
  const sent = await calls(page, "libChaptersMove");
  expect(sent[1].stamp).toBe("elsewhere");
  expect(sent[1].op_id).not.toBe(sent[0].op_id);
});

test("a timeout after the core has gathered: pressing again resends the same write, one volume", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [[1], [0], [0]] });
  await open(page, STORY_URL);
  await preview(page, "+ Quyển mới…");
  await ipc(page).fail("libChaptersMove", 1, "op.timeout", { after: true });
  await submit(page);
  await expect(dialog(page)).toContainText("Việc đang chạy mất quá nhiều");
  await submit(page);
  await expect(toast(page)).toContainText("Đã gom 2 Chương vào Quyển 2 mới.");
  const [first, second] = await calls(page, "libChaptersMove");
  expect(second).toEqual(first);
  expect((await stored(page)).volumes).toHaveLength(2);
});

for (const [name, after] of [
  ["written", true],
  ["not written", false],
])
  test(`another choice after a timeout that was ${name}`, async ({ page }) => {
    await seed(page, { volumes: ["Một"], chapters: [[1], [0], [0]] });
    await open(page, STORY_URL);
    await preview(page, "+ Quyển mới…");
    await ipc(page).fail("libChaptersMove", 1, "op.timeout", { after });
    await submit(page);
    await expect(dialog(page)).toContainText("Việc đang chạy mất quá nhiều");
    await inDialog(page, "Quay lại").click();
    await dialog(page).getByRole("checkbox", { name: "Tên 3" }).uncheck();
    await inDialog(page, "Tiếp").click();
    await submit(page);
    if (after) {
      await expect(dialog(page).getByRole("alert")).toContainText(
        "Vị trí kể đã đổi",
      );
      expect(await calls(page, "libChaptersMove")).toHaveLength(1);
    } else {
      await expect(toast(page)).toContainText("Đã gom 1 Chương");
      const [first, second] = await calls(page, "libChaptersMove");
      expect(second.op_id).not.toBe(first.op_id);
    }
  });

test("a refused gather keeps the box and the choice; closing after a lost answer reads again", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [[1], [0], [0]] });
  await open(page, STORY_URL);
  await preview(page, /^Quyển 1/, ["Tên 3"]);
  await ipc(page).fail("libChaptersMove", 1, "db.busy");
  await ipc(page).fail("libChaptersMove", 2, "op.timeout", { after: true });
  await submit(page);
  await expect(dialog(page)).toContainText("Kho đang bận");
  await expect(inDialog(page, "Gom 1 Chương")).toBeEnabled();
  await submit(page);
  await expect(dialog(page)).toContainText("Việc đang chạy mất quá nhiều");
  await inDialog(page, "Hủy").click();
  await expect(page.locator("[data-chapter]")).toHaveCount(1);
});

test("the core reopening an empty volume: the message names it and does not claim a new one", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [[1], [0]] });
  await open(page, STORY_URL);
  await preview(page, "+ Quyển mới…");
  await page.evaluate((fault) => globalThis.lilikanSample.faults.push(fault), {
    command: "libChaptersMove",
    callNumber: 1,
    patch: { volume_id: volumeId(1), volume_created: false },
  });
  await submit(page);
  await expect(toast(page)).toContainText("Đã gom 1 Chương vào Quyển 1 · Một.");
});

test("a gathered chapter that moved on cannot be undone; a named volume stays", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [[1], [0], [0]] });
  await open(page, STORY_URL);
  await preview(page, "+ Quyển mới…");
  await submit(page);
  await expect(toast(page)).toContainText("Đã gom 2 Chương");
  // Giữ nút Hoàn tác của lượt gom rồi để nơi khác dời tiếp: bản mẫu trả lỗi như lõi.
  await ipc(page).fail("libChaptersMoveUndo", 1, "conflict.state");
  const gathered = await stored(page);
  await undo(page);
  await expect(toast(page)).toHaveText(
    "Vị trí kể đã đổi, không hoàn tác được.",
  );
  expect(await stored(page)).toEqual(gathered);

  await seed(page, { volumes: ["Một"], chapters: [[1], [0], [0]] });
  await open(page, STORY_URL);
  await preview(page, "+ Quyển mới…");
  await submit(page);
  await expect(toast(page)).toContainText("Đã gom 2 Chương");
  await page.getByRole("button", { name: /^Đổi tên .*chưa đặt tên/i }).click();
  await page.keyboard.type("Mùa nước nổi");
  await page.keyboard.press("Enter");
  await expect(page.getByText("Quyển 2 · Mùa nước nổi")).toBeVisible();
  // Lượt đầu mất phản hồi: bấm lại gửi cùng `op_id`.
  await ipc(page).fail("libChaptersMoveUndo", 1, "op.timeout", { after: true });
  await undo(page);
  await expect(toast(page)).toContainText("Chưa hoàn tác được.");
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác lượt gom.");
  await expect(toast(page)).toContainText("vẫn còn.");
  const [first, second] = await calls(page, "libChaptersMoveUndo");
  expect(second).toEqual(first);
  const { volumes, chapters } = await stored(page);
  expect(volumes).toHaveLength(2);
  expect(chapters.map(([, , volume]) => volume)).toEqual([
    volumeId(1),
    null,
    null,
  ]);
});

// Chương 1 xong nháp ở bản ngày 5, viết thêm tới ngày 7. Chương 2 xong nháp ở bản không còn. Chương 3 chưa viết.
const LABELS = {
  volumes: ["Một"],
  chapters: [
    [1, "main", 7],
    [1, "main", 7],
    [1, "main", 0],
  ],
  marks: [
    [1, "draft_done", "old", 5, 10],
    [2, "draft_done", "gone", null, 11],
  ],
};

test("draft done on the newer save, then undo: the very same row and date", async ({
  page,
}) => {
  await seed(page, LABELS);
  await open(page, volumeUrl(1));
  const older =
    "Xong nháp ở bản lưu 12:00 05/10/2026, bản mới nhất là bản lưu 12:00 07/10/2026";
  await expect(row(page, "Tên 1")).toContainText(older);
  await expect(row(page, "Tên 2")).toContainText("Xong nháp ở bản cũ hơn");
  const before = await stored(page);
  await setStage(page, "Tên 1", "Xong nháp");
  await expect(toast(page)).toContainText("ở bản lưu 12:00 07/10/2026.");
  await expect(row(page, "Tên 1")).not.toContainText("05/10/2026");
  await undo(page);
  await expect(toast(page)).toContainText(
    "Đã hoàn tác. Nhãn Chương 1 về Xong nháp ở bản lưu 12:00 05/10/2026.",
  );
  await expect(row(page, "Tên 1")).toContainText(older);
  expect((await stored(page)).marks).toEqual(before.marks);
  expect(await calls(page, "libProgressConfirm")).toHaveLength(1);
  expect(await calls(page, "libProgressRevoke")).toEqual([]);
});

test("no saved text, publishing on or off, a read-only vault", async ({
  page,
}) => {
  await seed(page, LABELS);
  await open(page, volumeUrl(1));
  await label(page, "Tên 3").click();
  await expect(choice(page, "Đang viết")).toBeEnabled();
  await expect(choice(page, "Xong nháp")).toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await page.keyboard.press("Escape");
  // Bản mẫu bật `lib.pub` theo mặc định từ P-E09: hai nhãn đăng do Tiến độ quản lý.
  await label(page, "Tên 1").click();
  for (const name of ["Sẵn sàng đăng", "Đã đăng"])
    await expect(choice(page, name)).toHaveAttribute("aria-disabled", "true");
  await expect(choice(page, "Đã biên tập")).not.toHaveAttribute(
    "aria-disabled",
    "true",
  );
  await page.keyboard.press("Escape");
  expect(
    (await calls(page, "cfgScopeGet")).map((req) => req.target),
  ).toContainEqual({
    kind: "volume",
    id: volumeId(1),
  });

  await page.addInitScript(() =>
    globalThis.lilikanSample.faults.push({
      command: "cfgScopeGet",
      patch: {
        features: { "lib.pub": { value: false, source: { kind: "catalog" } } },
      },
    }),
  );
  await page.reload();
  await label(page, "Tên 1").click();
  await expect(choice(page, "Đã đăng")).not.toHaveAttribute(
    "aria-disabled",
    "true",
  );

  await open(page, volumeUrl(1), "?vault=read-only");
  await expect(label(page, "Tên 1")).toBeDisabled();
});

test("a read-only vault greys gathering; no chapter outside a volume hides it", async ({
  page,
}) => {
  await seed(page, { volumes: ["Một"], chapters: [[1], [0]] });
  await open(page, STORY_URL, "?vault=read-only");
  await expect(gatherButton(page)).toBeDisabled();
  await seed(page, { volumes: ["Một"], chapters: [[1]] });
  await open(page, STORY_URL);
  await expect(page.getByText("Chưa có Chương ngoài Quyển.")).toBeVisible();
  await expect(gatherButton(page)).toHaveCount(0);
});

test("labels that cannot be read leave the list; retry brings them", async ({
  page,
}) => {
  await seed(page, LABELS);
  await page.addInitScript(() =>
    globalThis.lilikanSample.faults.push({
      command: "libChapterStagesGet",
      callNumber: 1,
      code: "db.busy",
    }),
  );
  await open(page, volumeUrl(1));
  await expect(page.locator("[data-chapter]")).toHaveCount(3);
  await expect(page.locator("[data-stage]")).toHaveCount(0);
  await expect(page.getByText("Chưa đọc được nhãn Chương.")).toBeVisible();
  await page.getByRole("button", { name: "Thử lại" }).click();
  await expect(label(page, "Tên 1")).toHaveText("Xong nháp");
  await expect(page.getByText("Chưa đọc được nhãn Chương.")).toHaveCount(0);
  await expect(page.getByRole("heading", { level: 2 }).first()).toBeFocused();
});

test("a label whose answer is lost: written counts as done, unwritten resends the same id", async ({
  page,
}) => {
  await seed(page, LABELS);
  await open(page, volumeUrl(1));
  await ipc(page).fail("libProgressConfirm", 1, "op.timeout", { after: true });
  await setStage(page, "Tên 1", "Đã biên tập");
  await expect(toast(page)).toContainText("thành Đã biên tập");
  await ipc(page).fail("libProgressConfirm", 2, "op.timeout");
  await setStage(page, "Tên 2", "Đã biên tập");
  await expect(toast(page)).toContainText("Chưa đổi được nhãn Chương 2.");
  await setStage(page, "Tên 2", "Đã biên tập");
  await expect(label(page, "Tên 2")).toHaveText("Đã biên tập");
  const [, second, third] = await calls(page, "libProgressConfirm");
  expect(third).toEqual(second);
});

test("undoing a label: a lost answer is read back, a newer confirmation is left alone", async ({
  page,
}) => {
  await seed(page, LABELS);
  await open(page, volumeUrl(1));
  await setStage(page, "Tên 1", "Xong nháp");
  await expect(toast(page)).toContainText("Đã đổi nhãn");
  await ipc(page).fail("libProgressUndo", 1, "op.timeout", { after: true });
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác. Nhãn Chương 1");

  await setStage(page, "Tên 1", "Xong nháp");
  await expect(toast(page)).toContainText("Đã đổi nhãn");
  // Nơi khác đã xác nhận mới hơn: lõi từ chối và lượt đọc lại thấy mốc khác.
  await ipc(page).fail("libProgressUndo", 2, "conflict.state");
  const reads = (await calls(page, "libChapterStagesGet")).length;
  await page.evaluate(
    ([callNumber, chapters]) =>
      globalThis.lilikanSample.faults.push({
        command: "libChapterStagesGet",
        callNumber,
        patch: { chapters },
      }),
    [
      reads + 1,
      [1, 2, 3].map((number) => ({
        chapter_id: chapterId(number),
        doc_id: docId(number),
        language_tag: "vi",
        latest_revision_id: "newest",
        latest_saved_utc_ms: saved(9),
        stages: [
          {
            progress_id: uuid(5, number),
            stage_code: "edited",
            doc_id: docId(number),
            revision_id: "newest",
            confirmed_utc_ms: saved(9),
            revision_saved_utc_ms: saved(9),
          },
        ],
      })),
    ],
  );
  await undo(page);
  await expect(toast(page)).toHaveText("Nhãn đã đổi, không hoàn tác được.");
  await expect(label(page, "Tên 1")).toHaveText("Đã biên tập");
});

test("undoing a label after leaving the page still writes, and the page now shown reads again", async ({
  page,
}) => {
  await seed(page, LABELS);
  await open(page, volumeUrl(1));
  const before = await stored(page);
  await setStage(page, "Tên 1", "Đã biên tập");
  await expect(toast(page)).toContainText("Đã đổi nhãn");
  await page.evaluate(
    (url) => {
      globalThis.location.hash = url;
    },
    STORY_URL.replace("/#", ""),
  );
  await expect(
    page.getByRole("heading", { name: "Mùa gió chướng" }),
  ).toBeVisible();
  await undo(page);
  await expect(toast(page)).toContainText("Đã hoàn tác. Nhãn Chương 1");
  expect((await stored(page)).marks).toEqual(before.marks);
});

test("3,000 chapters: one read of the labels, and the gather box opens", async ({
  page,
}) => {
  test.setTimeout(90_000);
  await seed(page, {
    volumes: Array.from({ length: 100 }, (_, index) => `Quyển ${index}`),
    chapters: Array.from({ length: 3000 }, (_, index) => [
      index < 2500 ? 1 + Math.floor(index / 25) : 0,
    ]),
  });
  await open(page, STORY_URL);
  await expect(gatherButton(page)).toBeVisible({ timeout: 60_000 });
  expect(await calls(page, "libChapterStagesGet")).toHaveLength(1);
  const started = Date.now();
  await gatherButton(page).click();
  await expect(dialog(page).getByRole("checkbox").first()).toBeVisible({
    timeout: 30_000,
  });
  test.info().annotations.push({
    type: "gather-open-ms",
    description: String(Date.now() - started),
  });
  await expect(dialog(page).getByRole("checkbox")).toHaveCount(500);
});

for (const width of [840, 1280])
  test(`the gather button shares the heading row and nothing overflows at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 720 });
    await seed(page, { volumes: ["Một"], chapters: [[1], [0], [0]] });
    await open(page, STORY_URL);
    const heading = await page
      .getByRole("heading", { name: "Chương ngoài Quyển" })
      .boundingBox();
    const button = await gatherButton(page).boundingBox();
    expect(
      Math.abs(heading.y + heading.height / 2 - button.y - button.height / 2),
    ).toBeLessThan(6);
    expect(button.x).toBeGreaterThan(heading.x + heading.width);
    expect(await pageWidth(page)).toBe(
      await page.evaluate(() => globalThis.innerWidth),
    );
  });
