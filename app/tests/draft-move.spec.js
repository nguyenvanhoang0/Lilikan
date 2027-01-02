// nhóm: library
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Đưa bản thảo vào Truyện và Tạo Chương từ bản thảo (phiếu P-B60) trên bộ lệnh mẫu:
//   B60-1 ca ở Mục tiêu từ Thư viện, trang Quyển và Studio;
//   B60-2 danh sách đã «Hiện thêm» rồi dời một dòng ở lượt đầu;
//   B60-3 nút Viết và lùi lịch sử vào đúng bài ở ngữ cảnh mới;
//   B60-4 Hủy không gọi lệnh ghi nào; Truyện mới tạo trong hộp;
//   B60-5 dời khi còn chữ chưa lưu, lưu lỗi, lệnh lỗi;
//   B60-6 dữ liệu đổi giữa hai bước;
//   B60-7 gửi lại cùng `op_id`;
//   B60-8 chỉ dùng bàn phím; cửa sổ hẹp; kho chỉ đọc;
//   B60-9 số Chương ở bước xem trước khớp số sau khi tạo;
//   B60-10 mất kết quả rồi Hủy thì danh sách vẫn đọc lại;
//   B60-11 chữ và bề rộng ô chọn theo A21 mục 3.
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
const VOLUME = workspace.volumes[0];
const LIBRARY = workspace.library_context_id;
const DRAFT = workspace.docs.find((doc) => doc.title === "Ghi chép về Bến Gió");
const VOLUME_URL = `#/story/${STORY.story_id}/volume/${VOLUME.volume_id}`;
const OLD_URL = `#/studio/${LIBRARY}/${DRAFT.doc_id}`;
const NEW_URL = `#/studio/${STORY.context_id}/${DRAFT.doc_id}`;
const SAMPLE_KEY = "lilikan.sample";
const PARAGRAPH = { type: "doc", content: [{ type: "paragraph" }] };

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);
const heading = (page) => page.getByRole("heading", { level: 1 });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const dialog = (page) => page.getByRole("dialog", { name: /«|Tạo Chương/ });
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const rows = (page) => page.getByRole("tabpanel").getByRole("listitem");
const section = (page) => page.getByRole("region", { name: /^Bản thảo/ });
const toast = (page) => page.locator("[data-toast]");
const back = (page) => page.getByRole("link", { name: /^(← |Về )/ });
const hash = (page) => page.evaluate(() => location.hash);
const move = (page) => page.getByRole("button", { name: "Dời vào Truyện…" });

// Sửa dữ liệu mẫu đã lưu rồi mở lại trang từ đầu.
async function reseed(page, url, edit, arg) {
  // Bản mẫu chỉ ghi vào `sessionStorage` khi có mutation.
  await page.goto(`/#/story/${STORY.story_id}`);
  await page
    .getByRole("button", { name: /^Đổi tên / })
    .first()
    .click();
  await page.getByRole("textbox", { name: /^Đổi tên / }).fill("Tạm");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Tạm");
  await page.evaluate(
    ([key, source, title, value]) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      state.stories.find((item) => item.story.title === "Tạm").story.title =
        title;
      new Function("state", "arg", source)(state, value);
      sessionStorage.setItem(key, JSON.stringify(state));
    },
    [SAMPLE_KEY, edit, STORY.title, arg],
  );
  await page.goto("about:blank");
  await page.goto(`/${url}`);
}

async function chooseStory(page, title = STORY.title) {
  await dialog(page)
    .getByRole("button", { name: /^Truyện:/ })
    .click();
  await page.getByRole("option", { name: title }).click();
}

async function chooseOption(page, label, name) {
  await dialog(page).getByRole("combobox", { name: label }).click();
  await page.getByRole("option", { name }).click();
}

async function toPreview(page, volume = /^Quyển 1/) {
  await chooseStory(page);
  if (volume) await chooseOption(page, /Nơi đến/, volume);
  await inDialog(page, "Tiếp").click();
}

async function docMenu(page, item) {
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  await page.getByRole("menuitem", { name: item }).click();
}

test("B60-1 a Library draft is moved into a Volume, then becomes a Chapter", async ({
  page,
}) => {
  await page.goto("/#/library");
  await move(page).click();
  await expect(dialog(page)).toBeVisible();
  await expect(inDialog(page, "Tiếp")).toBeDisabled();
  await chooseStory(page);
  await chooseOption(page, /Nơi đến/, /^Quyển 1/);
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText(
    "Giữ nguyên lịch sử và liên kết. Bản thảo sẽ không còn ở Thư viện và chưa thành Chương.",
  );
  expect(await calls(page, "libDraftMove")).toEqual([]);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(rows(page)).toHaveCount(0);
  await expect(toast(page)).toContainText("Đã dời «Ghi chép về Bến Gió»");
  await expect(page.locator("#library-title")).toBeFocused();
  expect(await calls(page, "libDraftMove")).toEqual([
    {
      op_id: expect.any(String),
      doc_id: DRAFT.doc_id,
      from_context_id: LIBRARY,
      story_id: STORY.story_id,
      volume_id: VOLUME.volume_id,
    },
  ]);

  await page.goto(`/${VOLUME_URL}`);
  await expect(section(page).getByRole("listitem")).toHaveCount(1);
  await page.getByRole("button", { name: "Tạo Chương từ bản thảo…" }).click();
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).toContainText("Ghi chép về Bến Gió → Chương 2");
  expect(await calls(page, "libDraftToChapter")).toEqual([]);
  await inDialog(page, "Tạo Chương").click();
  await expect(toast(page)).toContainText("Đã tạo Chương 2");
  await expect(section(page).getByRole("listitem")).toHaveCount(0);
  await expect(section(page).getByRole("heading")).toBeFocused();
  await expect(
    page.getByRole("link", { name: /Ghi chép về Bến Gió/ }),
  ).toBeVisible();
  await toast(page).getByRole("button", { name: "Mở" }).click();
  await expect(heading(page)).toHaveText("Ghi chép về Bến Gió");
  expect(await hash(page)).toBe(NEW_URL);
});

test("B60-1 from the Studio the same doc reopens in the Story and goes back there", async ({
  page,
}) => {
  await page.goto(`/${OLD_URL}`);
  await editor(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Thêm");
  const caret = () =>
    page.evaluate(() => {
      const { anchorNode, anchorOffset } = getSelection();
      return [anchorNode.textContent, anchorOffset];
    });
  const before = await caret();
  await docMenu(page, "Dời vào Truyện…");
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect.poll(() => hash(page)).toBe(NEW_URL);
  await expect(editor(page)).toBeFocused();
  await expect(editor(page)).toContainText("Thêm");
  await expect.poll(caret).toEqual(before);
  // Lưu trước, dời sau.
  const order = (await ipc(page).calls())
    .map((call) => call.command)
    .filter((name) => ["edDocSave", "libDraftMove"].includes(name));
  expect(order.at(-1)).toBe("libDraftMove");
  expect(order).toContain("edDocSave");
  // Viết tiếp và lưu được ở chỗ mới.
  await page.keyboard.type("!");
  await back(page).click();
  await expect(page.getByRole("heading", { name: "Quyển 2" })).toBeVisible();
  expect((await calls(page, "edDocSave")).at(-1).context_id).toBe(
    STORY.context_id,
  );
});

test("B60-1 Create Chapter on a Library draft moves first, then asks", async ({
  page,
}) => {
  await page.goto(`/${OLD_URL}`);
  await expect(editor(page)).toBeFocused();
  await docMenu(page, "Tạo Chương từ bản thảo…");
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(inDialog(page, "Tạo Chương luôn")).toBeVisible();
  expect(await calls(page, "libDraftToChapter")).toEqual([]);
  await inDialog(page, "Tạo Chương luôn").click();
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Tạo Chương").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText("Đã tạo Chương 2");
  await expect(editor(page)).toBeFocused();
  // Đã là Chương: menu không còn lệnh của bản thảo, có thêm «Mục tiêu viết…» (P-F51, HD-418).
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  await expect(page.getByRole("menuitem")).toHaveCount(8);
  await expect(page.getByRole("menu").locator(".heading")).toHaveText([
    /^Tài liệu · /,
    "Tab",
  ]);
});

test("B60-1 Later keeps the moved draft and returns to the page", async ({
  page,
}) => {
  await page.goto(`/${OLD_URL}`);
  await expect(editor(page)).toBeFocused();
  await docMenu(page, "Tạo Chương từ bản thảo…");
  await toPreview(page, null);
  await inDialog(page, "Dời vào Truyện").click();
  await inDialog(page, "Để sau").click();
  await expect(editor(page)).toBeFocused();
  expect(await calls(page, "libDraftToChapter")).toEqual([]);
  await expect(back(page)).toHaveAccessibleName("Về Truyện");
});

test("B60-2 moving a first-page row after Show more rebuilds the list", async ({
  page,
}) => {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await reseed(
    page,
    "#/library",
    `for (const [id, doc] of Object.entries(state.docs))
       if (doc.draft) delete state.docs[id];
     for (let index = 1; index <= 12; index += 1)
       state.docs[crypto.randomUUID()] = {
         context_id: arg.context, version_id: "v", revision_id: "r",
         content: arg.content, title: "Nháp " + index,
         draft: { volume_id: null },
         updated_utc_ms: Date.now() - index * 60000, blank_history: false,
       };`,
    { context: LIBRARY, content: PARAGRAPH },
  );
  await expect(rows(page)).toHaveCount(10);
  await page.getByRole("button", { name: "Hiện thêm" }).click();
  await expect(rows(page)).toHaveCount(12);
  await rows(page).nth(2).getByRole("button").click();
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(page.getByRole("tab", { name: "Bản thảo 11" })).toBeVisible();
  await expect(rows(page)).toHaveCount(10);
  await expect(page.getByText("Nháp 3", { exact: true })).toHaveCount(0);
  await expect(rows(page).nth(2)).toContainText("Nháp 4");
  await expect(rows(page).nth(2).getByRole("link")).toBeFocused();
  await page.getByRole("button", { name: "Hiện thêm" }).click();
  await expect(rows(page)).toHaveCount(11);
  expect(errors).toEqual([]);
});

test("B60-3 the Write button and history open the doc in its new context", async ({
  page,
}) => {
  await page.goto("/#/library");
  await rows(page).getByRole("link").click();
  await expect(editor(page)).toBeFocused();
  await back(page).click();
  await move(page).click();
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(rows(page)).toHaveCount(0);

  // Mục lịch sử cũ còn giữ địa chỉ ở Thư viện.
  await page.goBack();
  await expect(editor(page)).toBeFocused();
  expect(await hash(page)).toBe(NEW_URL);
  await expect(heading(page)).toHaveText("Ghi chép về Bến Gió");

  await page.getByRole("link", { name: "Tìm kiếm" }).click();
  await page.getByRole("link", { name: "Trở lại vùng viết" }).click();
  await expect(editor(page)).toBeFocused();
  expect(await hash(page)).toBe(NEW_URL);
});

test("B60-3 the Write button set before the move follows the doc", async ({
  page,
}) => {
  await page.goto("/#/library");
  await rows(page).getByRole("link").click();
  await expect(editor(page)).toBeFocused();
  await back(page).click();
  await move(page).click();
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(rows(page)).toHaveCount(0);
  await page.getByRole("link", { name: "Tìm kiếm" }).click();
  await expect(
    page.getByRole("link", { name: "Trở lại vùng viết" }),
  ).toHaveAttribute("href", NEW_URL);
});

test("B60-4 cancelling at either step writes nothing and returns focus", async ({
  page,
}) => {
  await page.goto("/#/library");
  await move(page).click();
  await chooseStory(page);
  await inDialog(page, "Hủy").click();
  await expect(move(page)).toBeFocused();
  await move(page).click();
  await toPreview(page);
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(move(page)).toBeFocused();
  for (const name of ["libDraftMove", "libStoryCreate", "libDraftToChapter"])
    expect(await calls(page, name)).toEqual([]);
});

test("B60-4 a vault without a Story offers a new one, kept after Cancel", async ({
  page,
}) => {
  await page.goto("/?sample=empty");
  await page.getByRole("button", { name: "Tạo nháp" }).click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Câu đầu");
  await back(page).click();
  await move(page).click();
  await expect(dialog(page)).toHaveAccessibleName(
    "Dời «Chưa đặt tên» vào Truyện",
  );
  await inDialog(page, "+ Tạo Truyện").click();
  await expect(
    dialog(page).getByRole("button", { name: /^Truyện: Truyện chưa đặt tên/ }),
  ).toBeVisible();
  await expect(inDialog(page, "Tiếp")).toBeEnabled();
  await inDialog(page, "Hủy").click();
  await expect(page.locator("[data-story-id]")).toHaveCount(1);
  await expect(rows(page)).toHaveCount(1);
  expect(await calls(page, "libDraftMove")).toEqual([]);
});

test("B60-5 a failed save moves nothing and keeps the text", async ({
  page,
}) => {
  await page.goto(`/${OLD_URL}`);
  await editor(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Chưa lưu");
  await docMenu(page, "Dời vào Truyện…");
  await toPreview(page);
  await ipc(page).fail("edDocSave", undefined, "vault.disk_full", {
    match: { save_kind: "auto" },
  });
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toContainText(messages["library.move.unsaved"]);
  expect(await calls(page, "libDraftMove")).toEqual([]);
  await inDialog(page, "Hủy").click();
  await expect(editor(page)).toContainText("Chưa lưu");
  expect(await hash(page)).toBe(OLD_URL);
});

test("B60-5 a failed move reopens the doc where it was and names the module", async ({
  page,
}) => {
  await page.goto(`/${OLD_URL}`);
  await editor(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Còn đủ");
  await ipc(page).fail("libDraftMove", 1, "conflict.state", {
    fields: [{ field: "m04_tl", reason_key: "in_use" }],
  });
  await docMenu(page, "Dời vào Truyện…");
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toContainText("Bản thảo còn gắn với Timeline");
  await inDialog(page, "Hủy").click();
  await expect(editor(page)).toBeFocused();
  await expect(editor(page)).toContainText("Còn đủ");
  expect(await hash(page)).toBe(OLD_URL);
  await page.keyboard.type("!");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i, {
    timeout: 15_000,
  });
});

test("B60-6 a Volume deleted after step 1 asks for another review", async ({
  page,
}) => {
  await page.goto("/#/library");
  await move(page).click();
  await toPreview(page);
  await ipc(page).fail("libStoryGet", undefined, undefined, {
    patch: { volumes: [] },
  });
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page).getByRole("alert")).toContainText(
    "đã đổi từ lúc mở hộp này",
  );
  await expect(inDialog(page, "Dời vào Quyển 1")).toBeDisabled();
  await inDialog(page, "Xem trước lại").click();
  await expect(inDialog(page, "Dời vào Truyện")).toBeEnabled();
  expect(await calls(page, "libDraftMove")).toEqual([]);
});

test("B60-6 a draft that became a Chapter elsewhere is not written again", async ({
  page,
}) => {
  await reseed(
    page,
    VOLUME_URL,
    "state.docs[arg.doc].context_id = arg.context; state.docs[arg.doc].draft = { volume_id: arg.volume };",
    {
      doc: DRAFT.doc_id,
      context: STORY.context_id,
      volume: VOLUME.volume_id,
    },
  );
  await page.getByRole("button", { name: "Tạo Chương từ bản thảo…" }).click();
  await inDialog(page, "Tiếp").click();
  await ipc(page).fail("libDocPlaceGet", undefined, undefined, {
    patch: { kind: "chapter" },
  });
  await inDialog(page, "Tạo Chương").click();
  await inDialog(page, "Xem trước lại").click();
  await expect(dialog(page)).toContainText(messages["library.promote.gone"]);
  await expect(inDialog(page, "Tạo Chương")).toBeDisabled();
  expect(await calls(page, "libDraftToChapter")).toEqual([]);
});

test("B60-7 a lost reply is retried with the same op_id", async ({ page }) => {
  await page.goto("/#/library");
  await ipc(page).fail("libDraftMove", 1, "db.busy", { after: true });
  await move(page).click();
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toContainText(messages["loi.db.busy"]);
  await inDialog(page, "Thử lại").click();
  await expect(toast(page)).toContainText("Đã dời");
  const [first, second] = await calls(page, "libDraftMove");
  expect(second).toEqual(first);
});

test("B60-7 a lost reply in Studio gives the main frame back to write on", async ({
  page,
}) => {
  await page.goto(`/${OLD_URL}`);
  await editor(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" Trước.");
  await ipc(page).fail("libDraftMove", 1, "db.busy", { after: true });
  await docMenu(page, "Dời vào Truyện…");
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toContainText(messages["loi.db.busy"]);
  await inDialog(page, "Thử lại").click();
  await expect(toast(page)).toContainText("Đã dời");
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type(" Sau.");
  await expect(editor(page)).toContainText("Trước. Sau.");
  expect(await hash(page)).toBe(NEW_URL);
  await expect
    .poll(() =>
      page.evaluate(
        ([key, id]) =>
          JSON.stringify(JSON.parse(sessionStorage.getItem(key)).docs[id]),
        [SAMPLE_KEY, DRAFT.doc_id],
      ),
    )
    .toContain("Trước. Sau.");
});

test("B60-7 another choice after a failure is a new request", async ({
  page,
}) => {
  await page.goto("/#/library");
  await ipc(page).fail("libDraftMove", 1, "db.busy");
  await move(page).click();
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toContainText(messages["loi.db.busy"]);
  await inDialog(page, "Quay lại").click();
  await chooseOption(page, /Nơi đến/, "Bản thảo của Truyện");
  await inDialog(page, "Tiếp").click();
  await expect(dialog(page)).not.toContainText(messages["loi.db.busy"]);
  await inDialog(page, "Dời vào Truyện").click();
  await expect(toast(page)).toContainText("Đã dời");
  const [first, second] = await calls(page, "libDraftMove");
  expect(second.op_id).not.toBe(first.op_id);
  expect(second.volume_id).toBeNull();
});

test("B60-10 cancelling after a lost move re-reads the Library list", async ({
  page,
}) => {
  await page.goto("/#/library");
  await ipc(page).fail("libDraftMove", 1, "db.busy", { after: true });
  await move(page).click();
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toContainText(messages["loi.db.busy"]);
  await inDialog(page, "Hủy").click();
  await expect(rows(page)).toHaveCount(0);
  await expect(page.locator("#library-title")).toBeFocused();
});

test("B60-10 cancelling after a move that failed keeps the row and focus", async ({
  page,
}) => {
  await page.goto("/#/library");
  await ipc(page).fail("libDraftMove", 1, "db.busy");
  await move(page).click();
  await toPreview(page);
  await inDialog(page, "Dời vào Quyển 1").click();
  await expect(dialog(page)).toContainText(messages["loi.db.busy"]);
  await inDialog(page, "Hủy").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).getByRole("link")).toBeFocused();
});

test("B60-10 cancelling after a lost Create Chapter re-reads the Volume", async ({
  page,
}) => {
  await reseed(
    page,
    VOLUME_URL,
    "state.docs[arg.doc].context_id = arg.context; state.docs[arg.doc].draft = { volume_id: arg.volume };",
    { doc: DRAFT.doc_id, context: STORY.context_id, volume: VOLUME.volume_id },
  );
  await ipc(page).fail("libDraftToChapter", 1, "db.busy", { after: true });
  await page.getByRole("button", { name: "Tạo Chương từ bản thảo…" }).click();
  await inDialog(page, "Tiếp").click();
  await inDialog(page, "Tạo Chương").click();
  await expect(dialog(page)).toContainText(messages["loi.db.busy"]);
  await inDialog(page, "Hủy").click();
  await expect(section(page).getByRole("listitem")).toHaveCount(0);
  await expect(
    page.getByRole("link", { name: /Ghi chép về Bến Gió/ }),
  ).toBeVisible();
});

test("B60-11 the Story box is as wide as the destination box", async ({
  page,
}) => {
  await page.goto("/#/library");
  await move(page).click();
  await chooseStory(page);
  for (const width of [1440, 480]) {
    await page.setViewportSize({ width, height: 800 });
    const story = await dialog(page)
      .getByRole("button", { name: /^Truyện:/ })
      .boundingBox();
    const home = await dialog(page)
      .getByRole("combobox", { name: /Nơi đến/ })
      .boundingBox();
    expect(story.x).toBeCloseTo(home.x, 0);
    expect(story.width).toBeCloseTo(home.width, 0);
  }
});

test("B60-8 both flows work with the keyboard alone", async ({ page }) => {
  await page.goto("/#/library");
  await move(page).focus();
  await page.keyboard.press("Enter");
  await expect(
    dialog(page).getByRole("button", { name: /^Truyện:/ }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await page.keyboard.type("mua gio");
  await page.keyboard.press("Enter");
  await expect(
    dialog(page).getByRole("button", { name: `Truyện: ${STORY.title}` }),
  ).toBeFocused();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(inDialog(page, "Tiếp")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(
    dialog(page).getByRole("group", { name: "Xem trước" }),
  ).toBeFocused();
  for (let step = 0; step < 3; step += 1) await page.keyboard.press("Tab");
  await expect(inDialog(page, "Dời vào Quyển 1")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(toast(page)).toContainText("Đã dời");

  await page.goto(`/${VOLUME_URL}`);
  const promote = page.getByRole("button", { name: "Tạo Chương từ bản thảo…" });
  await promote.focus();
  await page.keyboard.press("Enter");
  await expect(
    dialog(page).getByRole("combobox", { name: /Quyển/ }).first(),
  ).toBeFocused();
  for (let step = 0; step < 3; step += 1) await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(
    dialog(page).getByRole("group", { name: "Xem trước" }),
  ).toBeFocused();
  for (let step = 0; step < 3; step += 1) await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(toast(page)).toContainText("Đã tạo Chương 2");
});

test("B60-8 a read-only vault locks both commands", async ({ page }) => {
  await page.goto("/?vault=read-only#/library");
  await expect(move(page)).toBeDisabled();
  await page.goto(`/?vault=read-only${OLD_URL}`);
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  for (const name of ["Dời vào Truyện…", "Tạo Chương từ bản thảo…"])
    await expect(page.getByRole("menuitem", { name })).toBeDisabled();
});

test("B60-8 the row and the dialog fit a narrow window", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 600 });
  await page.goto("/#/library");
  await move(page).click();
  await toPreview(page);
  const box = await dialog(page).boundingBox();
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(360);
  expect(
    await page.evaluate(
      () =>
        document.querySelector("[data-scroll-pane]").scrollWidth -
        document.querySelector("[data-scroll-pane]").clientWidth,
    ),
  ).toBeLessThanOrEqual(0);
});

// Chương 3 ngoài Quyển đứng trước Quyển 2 gồm Chương 4–6; Quyển 3 trống.
const LAYOUT = `
  const { story } = arg;
  const found = state.stories.find((item) => item.story.story_id === story);
  found.volumes = ["q1", "q2", "q3"].map((id) => ({
    volume_id: id, title: "", cover_asset_id: null,
  }));
  const homes = arg.empty ? [] : ["q1", "q1", null, "q2", "q2", "q2"];
  state.chapters = state.chapters.filter((item) => item.story_id !== story)
    .concat(homes.map((volume_id, index) => ({
      chapter_id: "c" + (index + 1), story_id: story, volume_id,
      title: "Tên " + (index + 1), kind_id: "main",
      position_no: index + 1, chapter_no: index + 1,
      sort_key: String(index + 1).padStart(8, "0"), doc_id: null,
    })));
  state.docs.draft = {
    context_id: found.context_id, version_id: "v", revision_id: "r",
    content: arg.content, title: "Cảnh đoàn tụ (nháp)",
    draft: { volume_id: arg.home }, updated_utc_ms: Date.now(),
    blank_history: false,
  };`;
// `shown`: dòng «Vị trí» ở bước xem trước, theo câu của A21.
const PLACES = [
  {
    // Hồi quy, xanh trên mã cũ.
    name: "an empty story",
    empty: true,
    volume: "Quyển 1",
    shown: "Cuối Quyển 1",
    number: 1,
    shift: "Không Chương nào khác đổi số.",
  },
  {
    name: "end of a middle Volume",
    volume: "Quyển 1",
    shown: "Cuối Quyển 1, sau Chương 2",
    number: 3,
    shift: "4 Chương khác đổi số (3–6 → 4–7).",
  },
  {
    name: "end of the last Volume",
    volume: "Quyển 2",
    shown: "Cuối Quyển 2, sau Chương 6",
    number: 7,
    shift: "Không Chương nào khác đổi số.",
  },
  {
    name: "after a chosen Chapter",
    volume: "Quyển 2",
    after: "Sau Chương 5",
    shown: "Quyển 2, sau Chương 5 · Tên 5",
    number: 6,
    shift: "1 Chương khác đổi số (6 → 7).",
  },
  {
    name: "outside, before Volume 2",
    volume: "Chương ngoài Quyển",
    shown: "Sau các Chương ngoài Quyển",
    number: 4,
    shift: "3 Chương khác đổi số (4–6 → 5–7).",
  },
  {
    name: "an empty Volume",
    volume: "Quyển 3",
    shown: "Cuối Quyển 3",
    number: 7,
    shift: "Không Chương nào khác đổi số.",
  },
];
for (const place of PLACES)
  test(`B60-9 the previewed number is the created one: ${place.name}`, async ({
    page,
  }) => {
    await reseed(page, `#/story/${STORY.story_id}`, LAYOUT, {
      empty: place.empty,
      story: STORY.story_id,
      content: PARAGRAPH,
      home: null,
    });
    await page.getByRole("button", { name: "Tạo Chương từ bản thảo…" }).click();
    await chooseOption(page, /^Quyển/, new RegExp(`^${place.volume}`));
    if (place.after)
      await chooseOption(page, /^Vị trí/, new RegExp(`^${place.after}`));
    await expect(
      dialog(page).getByRole("listitem").filter({ hasText: "1 · Nơi đến" }),
    ).toHaveAttribute("aria-current", "step");
    await inDialog(page, "Tiếp").click();
    await expect(
      dialog(page).getByText(`Vị trí ${place.shown}`, { exact: true }),
    ).toBeVisible();
    await expect(dialog(page)).toContainText(
      `Cảnh đoàn tụ (nháp) → Chương ${place.number}`,
    );
    await expect(dialog(page)).toContainText(place.shift);
    await inDialog(page, "Tạo Chương").click();
    await expect(toast(page)).toContainText(`Đã tạo Chương ${place.number} từ`);
    const created = await page.evaluate((key) => {
      const state = JSON.parse(sessionStorage.getItem(key));
      return state.chapters.find((item) => item.doc_id === "draft");
    }, SAMPLE_KEY);
    expect(created.chapter_no).toBe(place.number);
    // Tên chép nguyên, không bỏ «(nháp)».
    expect(created.title).toBe("Cảnh đoàn tụ (nháp)");
  });

// Phiếu P-E17: nhóm «Bản thảo» của menu ⋯ chỉ có tiêu đề khi có mục, và mục mờ vẫn có dòng phụ.
test("P-E17 the draft commands form their own described group in the ⋯ menu", async ({
  page,
}) => {
  const describe = async (name, detail) =>
    await expect(
      page.getByRole("menuitem", { name, exact: true }),
    ).toHaveAccessibleDescription(detail);
  await page.goto(`/?vault=read-only${OLD_URL}`);
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  await expect(page.getByRole("menu").locator(".heading")).toHaveText([
    /^Tài liệu · /,
    "Tab",
  ]);
  // Vạch thứ hai tách «Tập trung» khỏi nhóm của tab (P-E87).
  await expect(page.getByRole("separator")).toHaveCount(2);
  await describe("Dời vào Truyện…", "giữ nguyên lịch sử");
  await describe("Tạo Chương từ bản thảo…", "thành một Chương của Truyện");
});
