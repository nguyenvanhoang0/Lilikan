// nhóm: wiki-browse
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Đổi tên hồ sơ có thay chữ trong bản văn, trên cầu mẫu (phiếu P-F21).
const uuid = (i) => "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
const STORY = uuid(10);
const CONTEXT = uuid(11);
const SAU = uuid(20);
const VOLUMES = [
  [uuid(30), "Quyển 1 · Bến cũ"],
  [uuid(31), "Quyển 2 · Nước lên"],
];
const chapterId = (no) => uuid(100 + no);
const docId = (no) => uuid(200 + no);
const versionId = (no) => uuid(300 + no);

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const box = (page) => page.getByRole("dialog");
const toast = (page) => page.locator("[data-toast]");
const title = (page, name) =>
  page.getByRole("heading", { level: 1, name, exact: true });
const nameField = (page) => box(page).getByRole("textbox", { name: "Tên mới" });
const replaceBox = (page) =>
  box(page).getByRole("checkbox", { name: /^Thay chữ/ });
const profileUrl = `/#/p/wiki-profile?id=${SAU}`;
const studioUrl = (no) => `/#/studio/${CONTEXT}/${docId(no)}`;

const paragraph = (text, index) => ({
  type: "paragraph",
  attrs: { id: `p-${index + 1}` },
  content: [{ type: "text", text }],
});

// Mỗi Chương: đoạn văn, và các chỗ ghi «Ông Sáu» đã xác nhận tìm theo chữ, không phân biệt hoa thường.
function library(
  chapters,
  { name = "Ông Sáu", places = [], versions = {} } = {},
) {
  let anchor = 1000;
  const found = [];
  const docs = {};
  chapters.forEach((texts, index) => {
    const no = index + 1;
    docs[docId(no)] = {
      context_id: CONTEXT,
      version_id: versionId(no),
      revision_id: uuid(400 + no),
      content: { type: "doc", content: texts.map(paragraph) },
      ...versions[no],
    };
    texts.forEach((text, at) => {
      const lower = text.toLowerCase();
      const wanted = name.toLowerCase();
      for (
        let start = lower.indexOf(wanted);
        start !== -1;
        start = lower.indexOf(wanted, start + 1)
      )
        found.push({
          profile_id: SAU,
          anchor_id: uuid(anchor++),
          context_id: CONTEXT,
          doc_id: docId(no),
          paragraph_id: `p-${at + 1}`,
          start,
          end: start + name.length,
        });
    });
  });
  return {
    stories: [
      {
        story: { story_id: STORY, title: "Mùa gió chướng", updated_utc_ms: 0 },
        context_id: CONTEXT,
        volumes: VOLUMES.map(([volume_id, label], index) => ({
          volume_id,
          title: label,
          position_no: index + 1,
        })),
      },
    ],
    chapters: chapters.map((_, index) => ({
      chapter_id: chapterId(index + 1),
      story_id: STORY,
      volume_id: VOLUMES[index < 2 ? 0 : 1][0],
      title: `Bến ${index + 1}`,
      kind_id: "main",
      position_no: index + 1,
      chapter_no: index + 1,
      sort_key: String(index).padStart(6, "0"),
      doc_id: docId(index + 1),
    })),
    docs,
    ops: {},
    diagnostics: [],
    doc_points: {},
    space_point: null,
    archive: { rows: [], restored: {} },
    wiki: [
      {
        id: SAU,
        scope_id: STORY,
        title: name,
        summary: null,
        type_codes: [],
        types: [],
        archived: false,
        shared: false,
        updated_utc_ms: 0,
        redirected_from: null,
        sections: [],
        suggestions: [],
        tags: [],
        aliases: [],
        other_names: [],
      },
    ],
    wikiTextPlaces: [...found, ...places],
  };
}

// Bản chính của Chương là v1, đang viết v2; hai bản cùng chữ.
function writeBesideMain(stored, no) {
  const main = uuid(900);
  const doc = stored.docs[docId(no)];
  const version = (version_id, version_no, tip_revision_id) => ({
    version_id,
    version_no,
    label: null,
    tip_revision_id,
    created_utc_ms: 0,
    is_archived: false,
  });
  const revision = (version_id, revision_id) => ({
    revision_id,
    version_id,
    parent_revision_id: null,
    save_kind: "auto",
    is_content_write: true,
    saved_utc_ms: 0,
  });
  doc.versions = {
    list: {
      main_version_id: main,
      main_auto: false,
      working_revision_id: doc.revision_id,
      versions: [
        version(main, 1, uuid(901)),
        version(doc.version_id, 2, doc.revision_id),
      ],
      revisions: [
        revision(main, uuid(901)),
        revision(doc.version_id, doc.revision_id),
      ],
      checkpoints: [],
    },
    contents: {
      [uuid(901)]: doc.content,
      [doc.revision_id]: doc.content,
    },
  };
}

async function open(page, url, stored, faults = []) {
  await page.addInitScript(
    ({ stored, faults }) => {
      if (!sessionStorage.getItem("lilikan.sample"))
        sessionStorage.setItem("lilikan.sample", JSON.stringify(stored));
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    { stored, faults },
  );
  await page.goto(url);
  return sampleIpc(page.evaluate.bind(page));
}

const sent = async (ipc, command) =>
  (await ipc.calls()).filter((call) => call.command === command);
const texts = (page, no) =>
  page.evaluate(
    (id) =>
      JSON.parse(sessionStorage.getItem("lilikan.sample")).docs[
        id
      ].content.content.map(({ content }) =>
        (content ?? []).map(({ text }) => text).join(""),
      ),
    docId(no),
  );

async function openBox(page) {
  await expect(title(page, "Ông Sáu")).toBeVisible();
  await button(page, "Lệnh của hồ sơ").click();
  await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
  await expect(nameField(page)).toBeFocused();
}

const CHAPTERS = [
  ["Ông Sáu chống sào. Bà Tư gọi Ông Sáu.", "Chiều, ông Sáu về."],
  ["Ngày trước người ta gọi là Ông Sáu."],
  ["ÔNG SÁU ƠI!", "Nhớ Ông Sáu."],
];

test("replaces the chosen places with the name and undoes them together", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl, library(CHAPTERS));
  await openBox(page);
  // Mặc định: giữ tên cũ, không thay chữ.
  await expect(
    box(page).getByRole("checkbox", { name: "Giữ tên cũ làm tên khác" }),
  ).toBeChecked();
  await expect(replaceBox(page)).not.toBeChecked();
  await nameField(page).fill("Ông Tám");
  await box(page).getByText("Thay chữ ở 6 chỗ đã xác nhận").click();
  await expect(box(page)).toContainText("6 chỗ sẽ thay · Ông Sáu → Ông Tám");

  // Theo Quyển, gập sẵn; mở ra thấy từng chỗ với đúng chữ sẽ viết.
  const volume = (index) =>
    box(page).getByRole("button", { name: new RegExp(VOLUMES[index][1]) });
  await expect(volume(0)).toHaveAttribute("aria-expanded", "false");
  await expect(volume(0)).toContainText("4");
  await volume(0).press("Enter");
  const first = box(page).getByRole("region", { name: "Chương 1 · Bến 1" });
  await expect(first.getByRole("listitem")).toHaveCount(3);
  await expect(first.getByRole("listitem").nth(2)).toHaveText(
    /Chiều, ông Sáu\s*ông Tám về\./,
  );
  await volume(1).click();
  await expect(box(page).locator("ins")).toHaveText([
    "Ông Tám",
    "Ông Tám",
    "ông Tám",
    "Ông Tám",
    "ÔNG TÁM",
    "Ông Tám",
  ]);
  const told = box(page)
    .getByRole("region", { name: "Chương 2 · Bến 2" })
    .getByRole("checkbox");
  await told.press("Space");
  await expect(told).not.toBeChecked();
  await expect(box(page)).toContainText("5 chỗ sẽ thay");
  await expect(volume(0)).toContainText("3");

  await button(box(page), "Lưu tên").click();
  await expect(title(page, "Ông Tám")).toBeVisible();
  await expect(toast(page)).toContainText(
    "Đã đổi tên «Ông Sáu» thành «Ông Tám» và thay 5 chỗ. Còn 1 chỗ ghi «Ông Sáu».",
  );
  expect(await texts(page, 1)).toEqual([
    "Ông Tám chống sào. Bà Tư gọi Ông Tám.",
    "Chiều, ông Tám về.",
  ]);
  expect(await texts(page, 2)).toEqual(CHAPTERS[1]);
  expect(await texts(page, 3)).toEqual(["ÔNG TÁM ƠI!", "Nhớ Ông Tám."]);

  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(
    "Đã khôi phục tên «Ông Sáu» và 5 chỗ.",
  );
  await expect(title(page, "Ông Sáu")).toBeVisible();
  for (const no of [1, 2, 3])
    expect(await texts(page, no)).toEqual(CHAPTERS[no - 1]);
  const [renamed] = await sent(ipc, "wikiProfileRename");
  const [undone] = await sent(ipc, "wikiProfileRenameUndo");
  expect(undone.req.target_op_id).toBe(renamed.req.op_id);
});

test("offers the places left behind on the profile itself", async ({
  page,
}) => {
  await open(page, profileUrl, library(CHAPTERS));
  await openBox(page);
  await nameField(page).fill("Ông Tám");
  await page.keyboard.press("Enter");
  await expect(toast(page)).toContainText("Còn 6 chỗ ghi «Ông Sáu».");
  await button(toast(page), "Thay chữ…").click();
  await expect(box(page)).toContainText("Thay chữ «Ông Sáu» trong bản văn");
  await expect(nameField(page)).toHaveCount(0);
  await expect(box(page)).toContainText("6 chỗ sẽ thay · Ông Sáu → Ông Tám");
  await page.keyboard.press("Escape");

  // Tên vừa đổi chưa ghi ở chỗ nào: ô thay chữ mờ và nói lý do.
  await button(page, "Lệnh của hồ sơ").click();
  await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
  await expect(box(page)).toContainText(
    "Không có chỗ nào trong bản văn đã xác nhận ghi «Ông Tám».",
  );
  await expect(replaceBox(page)).toBeDisabled();
});

test("«Thay chữ…» pressed elsewhere returns to the profile and replaces the rest", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl, library(CHAPTERS));
  await openBox(page);
  await nameField(page).fill("Ông Tám");
  await page.keyboard.press("Enter");
  await expect(title(page, "Ông Tám")).toBeVisible();
  await button(page, "Quay lại").click();
  await expect(title(page, "Ông Tám")).toHaveCount(0);
  await button(toast(page), "Thay chữ…").click();
  await expect(box(page)).toContainText("6 chỗ sẽ thay");
  await button(box(page), "Thay chữ").click();
  await expect(toast(page)).toContainText(
    "Đã thay «Ông Sáu» thành «Ông Tám» ở 6 chỗ.",
  );
  expect(await texts(page, 3)).toEqual(["ÔNG TÁM ƠI!", "Nhớ Ông Tám."]);
  const calls = await sent(ipc, "wikiProfileRename");
  expect(calls[1].req).toMatchObject({
    title: "Ông Tám",
    replaced_name: "Ông Sáu",
  });
  // Hoàn tác lượt này chỉ trả chữ.
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Đã trả lại «Ông Sáu» ở 6 chỗ.");
  await expect(title(page, "Ông Tám")).toBeVisible();
  expect(await texts(page, 1)).toEqual(CHAPTERS[0]);
});

test("names what stays: other names, lost links, archived chapters, main versions", async ({
  page,
}) => {
  const base = { profile_id: SAU, context_id: CONTEXT, paragraph_id: "p-1" };
  const stored = library(
    [
      ["Ông Sáu cười. Sáu Đò chống sào."],
      ["Nhớ Ông Sáu."],
      ["Ông Sáu đi."],
      ["Ông Sáu về."],
    ],
    {
      places: [
        { ...base, anchor_id: uuid(1), doc_id: docId(1), start: 14, end: 20 },
        {
          ...base,
          anchor_id: uuid(2),
          doc_id: docId(1),
          start: 0,
          end: 0,
          lost: "Ông Sáu",
        },
      ],
    },
  );
  stored.chapters[2].archived = true;
  writeBesideMain(stored, 4);
  await open(page, profileUrl, stored);
  await openBox(page);
  await nameField(page).fill("Ông Tám");
  await box(page).getByText("Thay chữ ở 3 chỗ đã xác nhận").click();
  await expect(
    box(page).getByText("1 chỗ gọi bằng tên khác: «Sáu Đò»"),
  ).toBeVisible();
  await expect(
    box(page).getByText("1 chỗ đã mất liên kết, cần gắn lại: Chương 1 · Bến 1"),
  ).toBeVisible();
  await expect(
    box(page).getByText("1 chỗ ở Lưu trữ: Chương 3 · Bến 3"),
  ).toBeVisible();
  const behind =
    "1 Chương có bản chính khác bản đang viết: bản chính vẫn ghi «Ông Sáu». Chương 4 · Bến 4.";
  await expect(box(page)).toContainText(behind);
  await button(box(page), "Lưu tên").click();
  await expect(toast(page)).toContainText(behind);
  expect(await texts(page, 1)).toEqual(["Ông Tám cười. Sáu Đò chống sào."]);
  expect(await texts(page, 3)).toEqual(["Ông Sáu đi."]);
});

const BESIDE_MAIN = [["Ông Sáu về."], ["Nhớ Ông Sáu."]];

// Ca 7b: thay hết mọi chỗ ở bản đang viết, bản chính còn tên cũ.
async function renameBesideMain(page) {
  const stored = library(BESIDE_MAIN);
  writeBesideMain(stored, 1);
  const ipc = await open(page, profileUrl, stored);
  await openBox(page);
  await nameField(page).fill("Ông Tám");
  await box(page).getByText("Thay chữ ở 2 chỗ đã xác nhận").click();
  await button(box(page), "Lưu tên").click();
  await expect(toast(page)).toContainText("bản chính vẫn ghi «Ông Sáu»");
  expect(await texts(page, 1)).toEqual(["Ông Tám về."]);
  return ipc;
}

async function writeMain(page) {
  await page.evaluate((url) => (location.hash = url), studioUrl(1).slice(1));
  await page.locator('[data-tool-button="versions"]').click();
  await page
    .locator("[data-version]")
    .filter({ has: page.locator("b", { hasText: /^v1( ·|$)/ }) })
    .getByRole("button", { name: "Viết bản này", exact: true })
    .click();
  await expect.poll(() => texts(page, 1)).toEqual(["Ông Sáu về."]);
}

// Nút mở phần thay chữ của một tên khác, trong hộp «Đổi tên…».
const replaceOther = (page, name) =>
  button(box(page), `Thay chữ «${name}» trong bản văn`);
async function openRename(page, name) {
  await expect(title(page, name)).toBeVisible();
  await button(page, "Lệnh của hồ sơ").click();
  await page.getByRole("menuitem", { name: "Đổi tên…" }).click();
  await expect(nameField(page)).toBeFocused();
}

test("after every place changed, the main version is replaced once it is being written", async ({
  page,
}) => {
  // Ca 7c: chuyển về viết v1 thì thông báo của «Viết bản này» thay thông báo đổi tên; lối còn lại ở hộp «Đổi tên…».
  const ipc = await renameBesideMain(page);
  await openRename(page, "Ông Tám");
  await expect(box(page)).toContainText("Thay chữ ở 2 chỗ đã xác nhận");
  await expect(replaceOther(page, "Ông Sáu")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await writeMain(page);
  await page.evaluate((url) => (location.hash = url), profileUrl.slice(1));
  await openRename(page, "Ông Tám");
  await expect(box(page)).toContainText("1 chỗ gọi bằng tên khác: «Ông Sáu»");
  await replaceOther(page, "Ông Sáu").press("Enter");
  await expect(box(page)).toContainText("1 chỗ sẽ thay · Ông Sáu → Ông Tám");
  await expect(nameField(page)).toHaveCount(0);
  await button(box(page), "Thay chữ").click();
  await expect(toast(page)).toContainText(
    "Đã thay «Ông Sáu» thành «Ông Tám» ở 1 chỗ.",
  );
  await expect(toast(page)).not.toContainText("bản chính vẫn ghi");
  expect(await texts(page, 1)).toEqual(["Ông Tám về."]);
  const calls = await sent(ipc, "wikiProfileRename");
  expect(calls[1].req).toMatchObject({
    title: "Ông Tám",
    replaced_name: "Ông Sáu",
  });
  // Không còn bản nào ghi tên cũ thì thôi mời.
  await openRename(page, "Ông Tám");
  await expect(box(page)).toContainText("Thay chữ ở 2 chỗ đã xác nhận");
  await expect(replaceOther(page, "Ông Sáu")).toHaveCount(0);
});

test("places left behind can still be replaced after the message is gone", async ({
  page,
}) => {
  await open(page, profileUrl, library(CHAPTERS));
  await openRename(page, "Ông Sáu");
  await nameField(page).fill("Ông Tám");
  await page.keyboard.press("Enter");
  await expect(toast(page)).toContainText("Còn 6 chỗ ghi «Ông Sáu».");
  await page.reload();
  await openRename(page, "Ông Tám");
  // «Ông Sáu», «ông Sáu», «ÔNG SÁU» là một tên. Đang gõ tên mới thì chưa mời.
  await expect(
    box(page).getByRole("button", { name: /^Thay chữ «/ }),
  ).toHaveCount(1);
  await nameField(page).fill("Ông Chín");
  await expect(replaceOther(page, "Ông Sáu")).toHaveCount(0);
  await nameField(page).fill("Ông Tám");
  await replaceOther(page, "Ông Sáu").click();
  await expect(box(page)).toContainText("6 chỗ sẽ thay · Ông Sáu → Ông Tám");
  await page.keyboard.press("Escape");
  await expect(box(page)).toHaveCount(0);
  await expect(button(page, "Lệnh của hồ sơ")).toBeFocused();
});

// Chưa biết còn bao nhiêu chỗ thì vẫn mời thay, không nói số (ca 3c).
for (const [state, fault] of [
  ["still being read", { hold: true }],
  ["could not be read", { code: "db.busy" }],
])
  test(`offers to replace the text when the places ${state}`, async ({
    page,
  }) => {
    await open(page, profileUrl, library(CHAPTERS), [
      { command: "wikiProfileRenamePreview", callNumber: 1, ...fault },
    ]);
    await openBox(page);
    await nameField(page).fill("Ông Tám");
    await button(box(page), "Lưu tên").click();
    await expect(toast(page)).toContainText(
      "Đã đổi tên «Ông Sáu» thành «Ông Tám».",
    );
    await expect(toast(page)).not.toContainText("Còn");
    await button(toast(page), "Thay chữ…").click();
    await expect(box(page)).toContainText("6 chỗ sẽ thay · Ông Sáu → Ông Tám");
  });

test("a name with no place left in the text is renamed without an offer", async ({
  page,
}) => {
  await open(page, profileUrl, library([["Trời hửng."]]));
  await openBox(page);
  await expect(box(page)).toContainText("Không có chỗ nào trong bản văn");
  await nameField(page).fill("Ông Tám");
  await button(box(page), "Lưu tên").click();
  await expect(button(toast(page), "Hoàn tác")).toBeVisible();
  await expect(button(toast(page), "Thay chữ…")).toHaveCount(0);
});

for (const [name, fault, sends] of [
  ["a busy vault", { code: "db.busy" }, 2],
  ["a lost reply", { code: "op.timeout", after: true }, 1],
])
  test(`keeps the choices after ${name} and retries`, async ({ page }) => {
    const ipc = await open(page, profileUrl, library(CHAPTERS), [
      { command: "wikiProfileRename", callNumber: 1, ...fault },
    ]);
    await openBox(page);
    await nameField(page).fill("Ông Tám");
    await box(page).getByText("Thay chữ ở 6 chỗ").click();
    await button(box(page), "Lưu tên").click();
    await expect(box(page).getByRole("alert")).toBeVisible();
    await expect(nameField(page)).toHaveValue("Ông Tám");
    await expect(replaceBox(page)).toBeChecked();
    await button(box(page), "Thử lại").click();
    await expect(toast(page)).toContainText("và thay 6 chỗ.");
    const calls = await sent(ipc, "wikiProfileRename");
    expect(calls).toHaveLength(2);
    // Chưa rõ lõi đã ghi hay chưa thì gửi lại đúng mã lượt cũ.
    const ids = new Set(calls.map(({ req }) => req.op_id));
    expect(ids.size).toBe(sends);
    expect(await texts(page, 2)).toEqual([
      "Ngày trước người ta gọi là Ông Tám.",
    ]);
  });

test("reads the list again when the text changed, and keeps what was left out", async ({
  page,
}) => {
  await open(page, profileUrl, library(CHAPTERS), [
    { command: "wikiProfileRename", callNumber: 1, code: "conflict.stale" },
  ]);
  await openBox(page);
  await nameField(page).fill("Ông Tám");
  await box(page).getByText("Thay chữ ở 6 chỗ").click();
  await box(page)
    .getByRole("button", { name: new RegExp(VOLUMES[1][1]) })
    .click();
  await box(page).locator("section").getByRole("checkbox").first().uncheck();
  await button(box(page), "Lưu tên").click();
  await expect(box(page)).toContainText(
    "Bản văn đã đổi ở chỗ cần thay. Danh sách đã đọc lại, xem lại trước khi lưu.",
  );
  await expect(box(page)).toContainText("5 chỗ sẽ thay");
  await button(box(page), "Lưu tên").click();
  await expect(toast(page)).toContainText("và thay 5 chỗ.");
});

test("the name still saves when the places cannot be read", async ({
  page,
}) => {
  await open(page, profileUrl, library(CHAPTERS), [
    { command: "wikiProfileRenamePreview", callNumber: 1, code: "db.busy" },
  ]);
  await openBox(page);
  await expect(box(page)).toContainText(
    "Chưa đọc được các chỗ ghi tên này trong bản văn.",
  );
  await expect(replaceBox(page)).toBeDisabled();
  await button(box(page), "Thử lại").click();
  await expect(replaceBox(page)).toBeEnabled();
  await nameField(page).fill("Ông Tám");
  await button(box(page), "Lưu tên").click();
  await expect(title(page, "Ông Tám")).toBeVisible();
});

const editor = (page) =>
  page.locator('.ProseMirror[contenteditable="true"]').first();
// Đoạn đang có con trỏ và chữ đứng trước con trỏ.
const caret = (page) =>
  page.evaluate(() => {
    const selection = getSelection();
    const block = selection.anchorNode?.parentElement?.closest("p");
    if (!block) return null;
    const range = document.createRange();
    range.setStart(block, 0);
    range.setEnd(selection.anchorNode, selection.anchorOffset);
    return range.toString();
  });

// Đặt con trỏ sau `before` trong đoạn thứ `index`.
async function placeCaret(page, index, before) {
  await editor(page).locator("p").nth(index).click();
  await page.keyboard.press("Home");
  for (const _ of before) await page.keyboard.press("ArrowRight");
  await expect.poll(() => caret(page)).toBe(before);
}

for (const [place, before, after] of [
  ["after the name", "Ông Tám Đò chống", "Ông Sáu chống"],
  ["inside the name", "Ông Tám", "Ông Sáu"],
])
  test(`undo from an open chapter saves the typing first and keeps the caret ${place}`, async ({
    page,
  }) => {
    // Ca 5: đổi tên ở trang hồ sơ, vào Chương gõ tiếp, rồi bấm Hoàn tác khi chữ vừa gõ chưa lưu.
    const ipc = await open(page, profileUrl, library(CHAPTERS));
    await openBox(page);
    await nameField(page).fill("Ông Tám Đò");
    await box(page).getByText("Thay chữ ở 6 chỗ").click();
    await button(box(page), "Lưu tên").click();
    await expect(toast(page)).toContainText("và thay 6 chỗ.");
    await page.evaluate((url) => (location.hash = url), studioUrl(1).slice(1));
    await expect(editor(page)).toContainText("Ông Tám Đò chống sào.");
    await editor(page).locator("p").nth(1).click();
    await page.keyboard.press("End");
    await page.keyboard.type(" Trăng lên.");
    await placeCaret(page, 0, before);
    await button(toast(page), "Hoàn tác").click();
    await expect(toast(page)).toContainText("và 6 chỗ.");
    await expect(editor(page).locator("p").first()).toHaveText(CHAPTERS[0][0]);
    await expect(editor(page).locator("p").nth(1)).toHaveText(
      "Chiều, ông Sáu về. Trăng lên.",
    );
    await expect.poll(() => caret(page)).toBe(after);

    // Ctrl+Z không lùi qua lượt thay; gõ tiếp thì lưu được trên bản mới.
    await page.keyboard.press("ControlOrMeta+z");
    await expect(editor(page).locator("p").first()).toHaveText(CHAPTERS[0][0]);
    await page.keyboard.type("!");
    const typed = `${after}!${CHAPTERS[0][0].slice(after.length)}`;
    await expect.poll(async () => (await texts(page, 1))[0]).toBe(typed);
    expect(await texts(page, 2)).toEqual(CHAPTERS[1]);
    // Bất biến 5: nhật ký chỉ có hai tiếng vừa gõ, không có tiếng nào lõi thay.
    const marks = async () =>
      (await sent(ipc, "cfgActivityMark")).flatMap(({ req }) => req.marks);
    await expect
      .poll(async () =>
        (await marks()).reduce((sum, { added }) => sum + added, 0),
      )
      .toBe(2);
    expect(new Set((await marks()).map(({ kind }) => kind))).toEqual(
      new Set(["typing"]),
    );
  });

test("undo waits when the open chapter cannot be saved", async ({ page }) => {
  await open(page, profileUrl, library(CHAPTERS));
  await openBox(page);
  await nameField(page).fill("Ông Tám");
  await box(page).getByText("Thay chữ ở 6 chỗ").click();
  await button(box(page), "Lưu tên").click();
  await expect(toast(page)).toContainText("và thay 6 chỗ.");
  await page.evaluate((url) => (location.hash = url), studioUrl(1).slice(1));
  await expect(editor(page)).toContainText("Ông Tám chống sào.");
  await page.evaluate(() => {
    for (let callNumber = 1; callNumber <= 12; callNumber += 1)
      window.lilikanSample.faults.push({
        command: "edDocSave",
        callNumber,
        code: "db.disk_full",
      });
  });
  await editor(page).locator("p").nth(1).click();
  await page.keyboard.press("End");
  await page.keyboard.type(" Trăng lên.");
  await button(toast(page), "Hoàn tác").click();
  await expect(button(toast(page), "Thử lại")).toBeVisible();
  // Chưa lưu được thì chưa trả chữ nào, và chữ đang gõ còn trên màn.
  expect(await texts(page, 3)).toEqual(["ÔNG TÁM ƠI!", "Nhớ Ông Tám."]);
  await expect(editor(page)).toContainText("Trăng lên.");
});

test("five thousand places stay responsive and say what is running", async ({
  page,
}) => {
  const chapters = Array.from({ length: 50 }, () =>
    Array.from({ length: 50 }, () => "Ông Sáu gọi, ông Sáu thưa."),
  );
  const ipc = await open(page, profileUrl, library(chapters));
  await openBox(page);
  await nameField(page).fill("Ông Tám");
  await box(page).getByText("Thay chữ ở 5.000 chỗ đã xác nhận").click();
  const volume = box(page).getByRole("button", {
    name: new RegExp(VOLUMES[1][1]),
  });
  await volume.click();
  await expect(box(page).locator("ins").first()).toBeVisible();
  await nameField(page).fill("Ông Chín");
  await expect(box(page)).toContainText(
    "5.000 chỗ sẽ thay · Ông Sáu → Ông Chín",
  );
  await volume.click();
  await ipc.hold("wikiProfileRename", 1);
  await button(box(page), "Lưu tên").click();
  await expect(box(page).getByText("Đang thay ở 5.000 chỗ…")).toBeVisible();
  await ipc.release("wikiProfileRename", 1);
  await expect(toast(page)).toContainText("và thay 5.000 chỗ.");
});

for (const width of [1100, 1440])
  test(`the list fits the dialog at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 720 });
    const long =
      "Một câu dài về bến nước và con đò chở người qua sông, ".repeat(4);
    await open(
      page,
      profileUrl,
      library([[`${long}Ông Sáu ${long}`], ...CHAPTERS]),
    );
    await openBox(page);
    await nameField(page).fill("Ông Tám Lái Đò Ở Bến Sông Gió Chướng");
    await box(page).getByText("Thay chữ ở 7 chỗ").click();
    await box(page)
      .getByRole("button", { name: new RegExp(VOLUMES[0][1]) })
      .click();
    const overflow = await box(page).evaluate((dialog) => {
      const frame = dialog.getBoundingClientRect();
      return [...dialog.querySelectorAll(".content *")]
        .filter((node) => node.getClientRects().length > 0)
        .map((node) => node.getBoundingClientRect())
        .filter(
          ({ width, left, right }) =>
            width > 1 && (left < frame.left || right > frame.right),
        ).length;
    });
    expect(overflow).toBe(0);
    await expect(button(box(page), "Lưu tên")).toBeInViewport();
  });
