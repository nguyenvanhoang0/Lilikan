// nhóm: library, studio-tabs
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params";
import {
  installSampleHook,
  isWorkingProbe,
  sampleIpc,
} from "./support/sample-ipc.js";
import { paperName } from "./support/paper-name.js";

// Tạo nháp và danh sách bản thảo (phiếu P-B59) trên bộ lệnh mẫu. Mỗi dòng Nghiệm thu một nhóm ca:
//   B59-1 kho mới: một lần bấm là gõ được; về Thư viện thấy dòng mang chữ đầu, bấm vào mở lại đúng chỗ;
//   B59-2 bản đầu còn trống thì mở lại chính nó;
//   B59-3 bản thảo tạo ở Quyển chỉ có ở Quyển đó;
//   B59-4 Ctrl+N ở Studio: kết phiên trước, tạo sau; lưu lỗi, tạo lỗi, đang ghép chữ;
//   B59-5 mở lại app vào đúng bản thảo, đúng đoạn;
//   B59-6 kho chỉ đọc: nút và Ctrl+N khóa, có câu giải thích, không gọi lệnh;
//   B59-7 25 bản thảo: 10, 20, 25;
//   B59-8 nút quay lại về đúng nơi mở;
//   B59-9 lỗi đọc, lỗi tạo và cửa sổ hẹp;
//   B59-10 đang sửa tên mà tạo bản thảo hay rời trang: tên vào đúng bản đang sửa, lưu lỗi thì ở lại.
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
const CHAPTER = workspace.chapters.find((item) => item.doc_id !== null);
const LIBRARY = workspace.library_context_id;
const DRAFT = workspace.docs.find((doc) => doc.title === "Ghi chép về Bến Gió");
const VOLUME_CHAPTER = workspace.chapters.find(
  (item) => item.volume_id === VOLUME.volume_id && item.doc_id !== null,
);
const STORY_URL = `#/story/${STORY.story_id}`;
const VOLUME_URL = `${STORY_URL}/volume/${VOLUME.volume_id}`;
const CHAPTER_URL = `#/studio/${STORY.context_id}/${CHAPTER.doc_id}`;
const DRAFT_URL = `#/studio/${DRAFT.context_id}/${DRAFT.doc_id}`;
const SAMPLE_KEY = "lilikan.sample";
const LOCKED = messages["library.draft.locked"];
const READ_ONLY = messages["loi.vault.read_only"];

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
});

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const calls = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req)
    .filter((req) => command !== "edDocOpen" || !isWorkingProbe(req));
const heading = (page) => page.getByRole("heading", { level: 1 });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const button = (page, name) => page.getByRole("button", { name, exact: true });
const draftTab = (page) => page.getByRole("tab", { name: /^Bản thảo / });
const rows = (page) => page.getByRole("tabpanel").getByRole("listitem");
const section = (page) => page.getByRole("region", { name: /^Bản thảo · / });
const nameField = (page) => page.getByRole("textbox", { name: /^Đổi tên / });
const sequence = async (page, names) =>
  (await ipc(page).calls())
    .map((call) => call.command)
    .filter((command) => names.includes(command));
const back = (page) => page.getByRole("link", { name: /^(← |Về )/ });
const state = (page) =>
  page.evaluate((key) => JSON.parse(sessionStorage.getItem(key)), SAMPLE_KEY);

const caret = (page) =>
  page.evaluate(() => {
    const { anchorNode, anchorOffset } = window.getSelection();
    const element = anchorNode.parentElement.closest("p") ?? anchorNode;
    return [element.textContent, anchorOffset];
  });

test("B59-1 a new vault takes one click from the Library to the first word", async ({
  page,
}) => {
  await page.goto("/?sample=empty");
  const title = page.getByRole("heading", {
    level: 2,
    name: /^Chưa có gì trong Thư viện/,
  });
  await expect(title).toHaveText(
    /^Chưa có gì trong Thư viện\.\s+Viết câu đầu tiên đi\.$/,
  );
  // Tiêu đề hai dòng, «Tạo nháp» là nút chính và đứng trước «Truyện mới».
  const lines = await title.evaluate(
    (element) =>
      element.getBoundingClientRect().height /
      parseFloat(getComputedStyle(element).lineHeight),
  );
  expect(Math.round(lines)).toBe(2);
  await expect(
    page
      .getByRole("main")
      .getByRole("button", { name: /^(Tạo nháp|\+ Tạo Truyện)$/ }),
  ).toHaveText(["Tạo nháp", "+ Tạo Truyện"]);
  await expect(button(page, "Tạo nháp")).toHaveClass(/primary/);

  await button(page, "Tạo nháp").click();
  await expect(editor(page)).toBeFocused();
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  expect(await calls(page, "edDocCreate")).toEqual([
    {
      op_id: expect.any(String),
      context_id: LIBRARY,
      title: "",
      doc_kind: "prose",
      language_tag: "",
    },
  ]);
  await page.keyboard.type("Chiều nay nước lên…");
  // Chữ thay tên theo bài đang gõ và in mờ; mở ô sửa thì ô vẫn trống, chữ thường.
  await expect(heading(page)).toHaveText("Chiều nay nước lên…");
  const color = (locator) =>
    locator.evaluate((element) => getComputedStyle(element).color);
  const muted = await color(page.locator("[data-status-bar]"));
  expect(await color(paperName(page))).toBe(muted);
  await paperName(page).click();
  const field = page.getByRole("textbox", { name: /^Đổi tên / });
  await expect(field).toHaveValue("");
  expect(await color(field)).not.toBe(muted);
  await page.keyboard.press("Escape");
  await editor(page).click();
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");

  await back(page).click();
  await expect(draftTab(page)).toHaveText("Bản thảo 1");
  await expect(
    page.getByRole("heading", { name: /Chưa có gì trong/ }),
  ).toHaveCount(0);
  await expect(page.getByText("Chưa có Truyện nào.")).toBeVisible();
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).toContainText("Chưa thuộc Truyện");
  await expect(rows(page).getByRole("time")).toHaveText("Hôm nay");
  const row = rows(page).getByRole("link", { name: /^Chiều nay nước lên…/ });
  expect(await color(row.locator(".name"))).toBe(muted);
  await row.click();
  await expect(editor(page)).toBeFocused();
  await expect(editor(page)).toHaveText("Chiều nay nước lên…");
  await expect
    .poll(() => caret(page))
    .toEqual(["Chiều nay nước lên…", "Chiều nay nước lên…".length - 1]);
});

test("B59-1 a named draft keeps its name and the Library action comes first", async ({
  page,
}) => {
  await page.goto("/");
  const actions = page.getByRole("main").getByRole("button");
  await expect(actions.nth(0)).toHaveText("+ Tạo nháp");
  await expect(actions.nth(1)).toHaveAccessibleName("Lệnh của Thư viện");
  await expect(draftTab(page)).toHaveText("Bản thảo 1");
  await expect(rows(page)).toContainText("Ghi chép về Bến Gió");
  // Dải tab nằm dưới nhóm Truyện như bảng B1.
  const shelf = await page
    .getByRole("region", { name: /^Truyện · / })
    .boundingBox();
  const strip = await page.getByRole("tablist").boundingBox();
  expect(strip.y).toBeGreaterThanOrEqual(shelf.y + shelf.height);
});

test("B59-2 creating again while the first draft is blank reopens it", async ({
  page,
}) => {
  await page.goto("/?sample=empty");
  await button(page, "Tạo nháp").click();
  await expect(editor(page)).toBeFocused();
  const first = page.url();
  await back(page).click();
  await expect(draftTab(page)).toHaveText("Bản thảo 1");
  await expect(rows(page)).toContainText("Bản thảo chưa đặt tên");
  await button(page, "+ Tạo nháp").click();
  await expect(editor(page)).toBeFocused();
  expect(page.url()).toBe(first);

  // Đang ở chính bản trống đó: Ctrl+N mở lại và gõ được ngay.
  await page.keyboard.press("Control+n");
  await expect
    .poll(async () => (await calls(page, "edDocOpen")).length)
    .toBe(3);
  await expect(editor(page)).toBeFocused();
  expect(page.url()).toBe(first);
  await page.keyboard.type("Gió");
  await expect(editor(page)).toHaveText("Gió");
  await back(page).click();
  await expect(rows(page)).toHaveCount(1);
});

test("B59-3 a draft made in a Volume is listed only there", async ({
  page,
}) => {
  await page.goto(`/${VOLUME_URL}`);
  await expect(section(page)).toContainText("Chưa có bài nào để ngoài Chương.");
  await button(page, "+ Bản thảo").click();
  await expect(editor(page)).toBeFocused();
  expect(await calls(page, "edDocCreate")).toMatchObject([
    { context_id: STORY.context_id, volume_id: VOLUME.volume_id },
  ]);
  await page.keyboard.type("Đêm ở bến");
  await expect(back(page)).toHaveAccessibleName("Về Quyển");
  await back(page).click();
  await expect(heading(page)).toHaveText(VOLUME.title);
  await expect(section(page).getByRole("link")).toHaveText(/^Đêm ở bến/);

  await page.goto(`/${STORY_URL}`);
  await expect(section(page)).toContainText("Bản thảo · 0");
  await page.goto("/#/library");
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page)).not.toContainText("Đêm ở bến");
});

test("B59-4 Ctrl+N in the Studio saves before it creates", async ({ page }) => {
  await page.goto(`/${CHAPTER_URL}`);
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Chưa lưu. ");
  await ipc(page).hold("edDocSave", 1);
  await page.keyboard.press("Control+n");
  await expect.poll(async () => (await ipc(page).held()).length).toBe(1);
  await expect(editor(page)).toHaveAttribute("contenteditable", "false");
  expect(await calls(page, "edDocCreate")).toEqual([]);
  await ipc(page).release("edDocSave", 1);

  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  await expect(editor(page)).toBeFocused();
  expect(await calls(page, "edDocCreate")).toHaveLength(1);
  const saved = await state(page);
  expect(JSON.stringify(saved.docs[CHAPTER.doc_id].content)).toContain(
    "Chưa lưu. ",
  );
});

test("B59-4 a failed save keeps the author in the doc and creates nothing", async ({
  page,
}) => {
  await page.goto(`/${CHAPTER_URL}`);
  await expect(editor(page)).toBeFocused();
  // Soạn thảo tự đọc ID Thư viện đúng một lần lúc mở (P-E99); tạo bản thảo mới đọc thêm lần nữa.
  await expect
    .poll(async () => (await calls(page, "libShelfList")).length)
    .toBe(1);
  await ipc(page).fail("edDocSave", undefined, "db.disk_full");
  await page.keyboard.type("Giữ chữ. ");
  await page.keyboard.press("Control+n");
  await expect(page.getByText(messages["loi.db.disk_full"])).toBeVisible();
  expect(page.url()).toContain(CHAPTER_URL);
  await expect(editor(page)).toContainText("Giữ chữ. ");
  await expect(editor(page)).toHaveAttribute("contenteditable", "true");
  expect(await calls(page, "edDocCreate")).toEqual([]);
  expect(await calls(page, "libShelfList")).toHaveLength(1);
});

test("B59-4 a failed creation reopens the doc and retries with the same op_id", async ({
  page,
}) => {
  await page.goto(`/${CHAPTER_URL}`);
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Đã lưu. ");
  await ipc(page).fail("edDocCreate", 1, "db.busy", { after: true });
  await page.keyboard.press("Control+n");
  await expect(page.getByText(messages["loi.db.busy"])).toBeVisible();
  await expect(editor(page)).toContainText("Đã lưu. ");
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Viết tiếp. ");
  await expect(editor(page)).toContainText("Đã lưu. Viết tiếp. ");

  await button(page, "Thử lại").click();
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  await expect(page.getByText(messages["loi.db.busy"])).toHaveCount(0);
  const [first, second] = await calls(page, "edDocCreate");
  expect(second).toEqual(first);
  const saved = await state(page);
  expect(JSON.stringify(saved.docs[CHAPTER.doc_id].content)).toContain(
    "Viết tiếp. ",
  );
});

test("B59-4 Ctrl+N keeps the word being composed", async ({ page }) => {
  await page.goto(`/${CHAPTER_URL}`);
  await expect(editor(page)).toBeFocused();
  const client = await page.context().newCDPSession(page);
  for (const text of ["n", "nu", "nướ", "nước"]) {
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  }
  // Phím tắt tới khi bộ gõ còn giữ từ: sự kiện mang cờ `isComposing`.
  await editor(page).evaluate((element) =>
    element.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "n",
        ctrlKey: true,
        isComposing: true,
        bubbles: true,
        cancelable: true,
      }),
    ),
  );
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  const saved = await state(page);
  expect(JSON.stringify(saved.docs[CHAPTER.doc_id].content)).toContain("nước");
});

test("B59-4 Ctrl+N works on every page, always for the Library, and never reaches the browser", async ({
  page,
}) => {
  await page.addInitScript(() => {
    window.addEventListener("keydown", (event) => {
      if (event.key !== "n") return;
      setTimeout(() => (window.prevented = event.defaultPrevented), 0);
    });
  });
  for (const hash of [STORY_URL, VOLUME_URL, "#/search", "#/settings/data"]) {
    await page.goto("about:blank");
    await page.goto(`/${hash}`);
    await expect(
      page.getByRole("navigation", { name: "Điều hướng chính" }),
    ).toBeVisible();
    await page.keyboard.press("Control+n");
    await expect.poll(() => page.evaluate(() => window.prevented)).toBe(true);
    await expect(editor(page)).toBeFocused();
    expect(await calls(page, "edDocCreate")).toMatchObject([
      { context_id: LIBRARY },
    ]);
  }
});

test("B59-4 leaving while the draft is being created is not undone", async ({
  page,
}) => {
  await page.goto("/");
  await expect(draftTab(page)).toBeVisible();
  await ipc(page).hold("edDocCreate", 1);
  await button(page, "+ Tạo nháp").click();
  await expect(button(page, "+ Tạo nháp")).toHaveAttribute("aria-busy", "true");
  await page.keyboard.press("Control+n");
  await page.getByRole("link", { name: STORY.title, exact: true }).click();
  await expect(heading(page)).toHaveText(STORY.title);
  await ipc(page).release("edDocCreate", 1);
  await expect(button(page, "+ Bản thảo")).toHaveAttribute(
    "aria-busy",
    "false",
  );
  await expect(heading(page)).toHaveText(STORY.title);
  expect(await calls(page, "edDocCreate")).toHaveLength(1);
});

test("B59-5 relaunching returns to the draft and its paragraph", async ({
  page,
}) => {
  await page.goto("/?sample=empty");
  await button(page, "Tạo nháp").click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Đoạn một");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Đoạn hai");
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i);
  await expect
    .poll(async () => (await state(page)).space_point?.caret?.offset)
    .toBe("Đoạn hai".length);
  await page.goto("about:blank");
  await page.goto("/?sample=empty");
  await expect(editor(page)).toBeFocused();
  await expect(heading(page)).toHaveText("Đoạn một");
  await expect.poll(() => caret(page)).toEqual(["Đoạn hai", "Đoạn hai".length]);
});

test("B59-6 a read-only vault locks the buttons and Ctrl+N and says why", async ({
  page,
}) => {
  for (const [hash, name] of [
    ["#/library", "+ Tạo nháp"],
    [STORY_URL, "+ Bản thảo"],
    [VOLUME_URL, "+ Bản thảo"],
    // Kho trống. Đứng cuối vì kho mẫu giữ trong sessionStorage của tab.
    ["&sample=empty#/library", "Tạo nháp"],
  ]) {
    // Thư viện đã có dải báo chỉ đọc nên nút và Ctrl+N nói đúng câu của dải đó (P-E73).
    const why = hash.startsWith("#/story") ? LOCKED : READ_ONLY;
    await page.goto("about:blank");
    if (name === "Tạo nháp") {
      await page.goto("/");
      await page.evaluate(() => sessionStorage.clear());
      await page.goto("about:blank");
    }
    await page.goto(`/?vault=read-only${hash}`);
    await expect(button(page, name)).toBeDisabled();
    await expect(
      page.getByRole("group", { name, exact: true }),
    ).toHaveAccessibleDescription(why);
    await page.keyboard.press("Control+n");
    await expect(
      page.locator("[data-toast]").filter({ hasText: why }),
    ).toBeVisible();
    expect(await calls(page, "edDocCreate")).toEqual([]);
  }
});

test("B59-7 twenty-five drafts show 10, then 20, then 25", async ({ page }) => {
  await page.goto("/");
  await expect(draftTab(page)).toBeVisible();
  await button(page, "+ Tạo Truyện").click();
  await expect(heading(page)).toHaveText("Truyện chưa đặt tên");
  await page.evaluate(
    ([key, context]) => {
      const saved = JSON.parse(sessionStorage.getItem(key));
      for (const [id, doc] of Object.entries(saved.docs))
        if (doc.draft) delete saved.docs[id];
      for (let index = 1; index <= 25; index += 1)
        saved.docs[crypto.randomUUID()] = {
          context_id: context,
          version_id: "v",
          revision_id: "r",
          content: { type: "doc", content: [{ type: "paragraph" }] },
          title: `Nháp ${index}`,
          draft: { volume_id: null },
          updated_utc_ms: Date.now() - index * 60_000,
          blank_history: false,
        };
      sessionStorage.setItem(key, JSON.stringify(saved));
    },
    [SAMPLE_KEY, LIBRARY],
  );
  await page.goto("about:blank");
  await page.goto("/#/library");
  const more = button(page, "Hiện thêm");
  await expect(draftTab(page)).toHaveText("Bản thảo 25");
  await expect(rows(page)).toHaveCount(10);
  await expect(rows(page).first()).toContainText("Nháp 1");
  await more.click();
  await expect(rows(page)).toHaveCount(20);
  await expect(more).toBeFocused();

  // Lượt sau lỗi: giữ dòng đã có, thử lại tải đúng lượt đó.
  await ipc(page).fail("libDraftList", 3, "db.busy");
  await more.click();
  await expect(page.getByText(messages["loi.db.busy"])).toBeVisible();
  await expect(rows(page)).toHaveCount(20);
  await button(page, "Thử lại").click();
  await expect(rows(page)).toHaveCount(25);
  await expect(more).toHaveCount(0);
  await expect(rows(page).nth(20).getByRole("link")).toBeFocused();
  const limit = PARAMS.thu_vien.ban_thao_moi_lan;
  expect(limit).toBe(10);
  expect(
    (await calls(page, "libDraftList")).map((req) => [req.offset, req.limit]),
  ).toEqual([
    [0, limit],
    [10, limit],
    [20, limit],
    [20, limit],
  ]);
});

test("B59-8 the way back returns to the page that opened the draft", async ({
  page,
}) => {
  await page.goto(`/${STORY_URL}`);
  await button(page, "+ Bản thảo").click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Nháp của Truyện");
  await back(page).click();
  await expect(heading(page)).toHaveText(STORY.title);
  await section(page)
    .getByRole("link", { name: /^Nháp của Truyện/ })
    .click();
  await expect(editor(page)).toBeFocused();
  await expect(back(page)).toHaveAccessibleName("Về Truyện");

  // Tải lại, ghé Cài đặt rồi về, và bản thảo kế tạo bằng Ctrl+N vẫn giữ nơi mở.
  await page.reload();
  await expect(back(page)).toHaveAccessibleName("Về Truyện");
  await page.goto(`/#/settings/data`);
  await button(page, "Trở lại chỗ đang viết").click();
  await expect(back(page)).toHaveAccessibleName("Về Truyện");
  await expect(editor(page)).toBeFocused();
  await page.keyboard.press("Control+n");
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  await back(page).click();
  await expect(heading(page)).toHaveText(STORY.title);

  // Mở thẳng bằng địa chỉ thì không có nơi mở: Chương thuộc Truyện nào về Truyện đó (phiếu P-E81, ca 9).
  await page.goto("about:blank");
  await page.goto(`/${CHAPTER_URL}`);
  await expect(back(page)).toHaveAccessibleName("Về Truyện");
});

test("B59-8 a Chapter also returns to the page that opened it", async ({
  page,
}) => {
  for (const [hash, label, title] of [
    [VOLUME_URL, "Về Quyển", VOLUME.title],
    [STORY_URL, "Về Truyện", STORY.title],
  ]) {
    await page.goto("about:blank");
    await page.goto(`/${hash}`);
    await page
      .getByRole("main")
      .locator(`a[href$="${VOLUME_CHAPTER.doc_id}"]`)
      .click();
    await expect(editor(page)).toBeFocused();
    await expect(back(page)).toHaveAccessibleName(label);
    await page.reload();
    await expect(back(page)).toHaveAccessibleName(label);
    await back(page).click();
    await expect(heading(page)).toHaveText(title);
  }

  // Từ Thư viện thì về Thư viện.
  await page.goto("about:blank");
  await page.goto("/#/library");
  await expect(draftTab(page)).toBeVisible();
  await page.evaluate((hash) => {
    location.hash = hash;
  }, CHAPTER_URL);
  await expect(editor(page)).toBeFocused();
  await expect(back(page)).toHaveAccessibleName("Về Thư viện");
  await back(page).click();
  await expect(heading(page)).toHaveText("Thư viện");
});

test("B59-8 a failed leave keeps the way back", async ({ page }) => {
  await page.goto(`/${VOLUME_URL}`);
  await button(page, "+ Bản thảo").click();
  await expect(editor(page)).toBeFocused();
  await ipc(page).fail("edDocSave", undefined, "db.disk_full");
  await page.keyboard.type("Còn đây");
  await back(page).click();
  await expect(page.getByText(messages["loi.db.disk_full"])).toBeVisible();
  await page.keyboard.type("!");
  // Lượt lỗi gửi lại sau `thu_lai_khi_loi_dau` (P-E93).
  await expect(page.locator("[data-status-save]")).toHaveText(/đã lưu/i, {
    timeout: PARAMS.luu.thu_lai_khi_loi_dau + 5000,
  });
  await page.reload();
  await expect(back(page)).toHaveAccessibleName("Về Quyển");
});

test("B59-9 a failed draft list leaves the shelf usable", async ({ page }) => {
  await page.addInitScript(() => {
    globalThis.lilikanSample.faults.push({
      command: "libDraftList",
      callNumber: 1,
      code: "db.busy",
    });
  });
  await page.goto("/");
  await expect(page.getByRole("region", { name: /^Truyện · / })).toBeVisible();
  await expect(page.getByText(messages["loi.db.busy"])).toBeVisible();
  await expect(draftTab(page)).toHaveCount(0);
  await button(page, "Thử lại").click();
  await expect(draftTab(page)).toHaveText("Bản thảo 1");
});

test("B59-9 a failed draft list leaves the Story and Volume pages usable", async ({
  page,
}) => {
  await page.addInitScript(() => {
    globalThis.lilikanSample.faults.push({
      command: "libDraftList",
      callNumber: 1,
      code: "db.busy",
    });
  });
  for (const hash of [STORY_URL, VOLUME_URL]) {
    await page.goto("about:blank");
    await page.goto(`/${hash}`);
    const drafts = page.getByRole("region", { name: /^Bản thảo/ });
    await expect(drafts).toContainText(messages["loi.db.busy"]);
    await expect(
      page.getByRole("main").locator(`a[href$="${VOLUME_CHAPTER.doc_id}"]`),
    ).toBeVisible();
    await expect(button(page, "+ Bản thảo")).toBeEnabled();
    const before = (await calls(page, "libChapterList")).length;

    // Thử lại chỉ đọc lại bản thảo; focus không rơi khỏi mục.
    await drafts.getByRole("button", { name: "Thử lại" }).click();
    await expect(section(page)).toContainText(
      "Chưa có bài nào để ngoài Chương.",
    );
    await expect(section(page).getByRole("heading")).toBeFocused();
    expect(await calls(page, "libDraftList")).toHaveLength(2);
    expect(await calls(page, "libChapterList")).toHaveLength(before);
  }
});

test("B59-9 a vault that turned read-only shows the catalog error", async ({
  page,
}) => {
  await page.goto("/");
  await expect(draftTab(page)).toBeVisible();
  await ipc(page).fail("edDocCreate", 1, "vault.read_only");
  await button(page, "+ Tạo nháp").click();
  await expect(page.getByText(messages["loi.vault.read_only"])).toBeVisible();
  await expect(heading(page)).toHaveText("Thư viện");
});

test("B59-9 a long first line fits a narrow window", async ({ page }) => {
  await page.setViewportSize({ width: 480, height: 700 });
  await page.goto("/?sample=empty");
  await button(page, "Tạo nháp").click();
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("nước".repeat(40));
  // Đầu Studio và danh sách cùng cắt ở 80 ký tự như lõi.
  await expect(heading(page)).toHaveText("nước".repeat(20));
  const fits = () =>
    page.evaluate(
      () =>
        document.querySelector("[data-scroll-pane]").scrollWidth <=
        document.querySelector("[data-scroll-pane]").clientWidth,
    );
  expect(await fits()).toBe(true);
  await back(page).click();
  await expect(rows(page).locator(".name")).toHaveText("nước".repeat(20));
  expect(await fits()).toBe(true);
});

test("B59-10 Ctrl+N saves the open name on its own draft first", async ({
  page,
}) => {
  await page.goto(`/${DRAFT_URL}`);
  await paperName(page).click();
  await page.keyboard.type("Tên mới gõ");
  await page.keyboard.press("Control+n");
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  await expect(editor(page)).toBeFocused();
  expect(await calls(page, "edDocRename")).toMatchObject([
    { doc_id: DRAFT.doc_id, title: "Tên mới gõ" },
  ]);
  expect(await sequence(page, ["edDocRename", "edDocCreate"])).toEqual([
    "edDocRename",
    "edDocCreate",
  ]);
  await page.goto("/#/library");
  await expect(rows(page)).toHaveCount(2);
  await expect(rows(page).filter({ hasText: "Tên mới gõ" })).toHaveCount(1);
  await expect(
    rows(page).filter({ hasText: "Bản thảo chưa đặt tên" }),
  ).toHaveCount(1);
});

test("B59-10 a name that cannot be saved keeps the author there and creates nothing", async ({
  page,
}) => {
  await page.goto(`/${DRAFT_URL}`);
  await ipc(page).fail("edDocRename", 1, "db.busy");
  await paperName(page).click();
  await page.keyboard.type("Tên mới gõ");
  await page.keyboard.press("Control+n");
  await expect(page.getByText(messages["loi.db.busy"])).toBeVisible();
  await expect(nameField(page)).toHaveValue("Tên mới gõ");
  await expect(nameField(page)).toBeFocused();
  expect(page.url()).toContain(DRAFT_URL);
  await expect(editor(page)).toHaveAttribute("contenteditable", "true");
  expect(await calls(page, "edDocCreate")).toEqual([]);

  // Bấm lại: gửi lại đúng lượt lưu tên rồi mới tạo.
  await page.keyboard.press("Control+n");
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  const [first, second] = await calls(page, "edDocRename");
  expect(second).toEqual(first);
  expect(await calls(page, "edDocCreate")).toHaveLength(1);
});

test("B59-10 a name already being saved finishes before the new draft", async ({
  page,
}) => {
  await page.goto(`/${DRAFT_URL}`);
  await ipc(page).hold("edDocRename", 1);
  await paperName(page).click();
  await page.keyboard.type("Đang lưu");
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await ipc(page).held()).length).toBe(1);
  await page.keyboard.press("Control+n");
  await expect(nameField(page)).toHaveValue("Đang lưu");
  expect(await calls(page, "edDocCreate")).toEqual([]);
  await ipc(page).release("edDocRename", 1);
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  expect(await calls(page, "edDocRename")).toHaveLength(1);
  expect(await calls(page, "edDocCreate")).toHaveLength(1);
});

test("B59-10 an unchanged name is not sent and a Chapter name goes to its Chapter", async ({
  page,
}) => {
  await page.goto(`/${DRAFT_URL}`);
  await paperName(page).click();
  await expect(nameField(page)).toBeFocused();
  await page.keyboard.press("Control+n");
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  expect(await calls(page, "edDocRename")).toEqual([]);

  await page.goto("about:blank");
  await page.goto(`/${CHAPTER_URL}`);
  await paperName(page).click();
  await page.keyboard.type("Chương đổi tên");
  await page.keyboard.press("Control+n");
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  expect(await calls(page, "libChapterUpdate")).toMatchObject([
    { chapter_id: CHAPTER.chapter_id, title: "Chương đổi tên" },
  ]);
  expect(await sequence(page, ["libChapterUpdate", "edDocCreate"])).toEqual([
    "libChapterUpdate",
    "edDocCreate",
  ]);
});

test("B59-10 a name being composed is saved whole", async ({ page }) => {
  await page.goto(`/${DRAFT_URL}`);
  await paperName(page).click();
  await expect(nameField(page)).toBeFocused();
  const client = await page.context().newCDPSession(page);
  for (const text of ["n", "nu", "nướ", "nước"]) {
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  }
  await nameField(page).evaluate((element) =>
    element.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "n",
        ctrlKey: true,
        isComposing: true,
        bubbles: true,
        cancelable: true,
      }),
    ),
  );
  await expect(heading(page)).toHaveText("Bản thảo chưa đặt tên");
  expect(await calls(page, "edDocRename")).toMatchObject([
    { doc_id: DRAFT.doc_id, title: "nước" },
  ]);
});

test("B59-10 going back in history keeps the name on the draft it was typed for", async ({
  page,
}) => {
  await page.goto(`/${CHAPTER_URL}`);
  await expect(editor(page)).toBeFocused();
  await page.evaluate((hash) => {
    location.hash = hash;
  }, DRAFT_URL);
  await expect(heading(page)).toHaveText(DRAFT.title);
  await paperName(page).click();
  await page.keyboard.type("Tên trước khi lùi");
  await page.evaluate(() => history.back());
  await expect(heading(page)).toHaveText(CHAPTER.title);
  await expect
    .poll(() => calls(page, "edDocRename"))
    .toMatchObject([{ doc_id: DRAFT.doc_id, title: "Tên trước khi lùi" }]);
});

for (const fail of [false, true]) {
  test(`settings shortcut waits for chapter save, failure=${fail}`, async ({
    page,
  }) => {
    await page.goto(`/${CHAPTER_URL}`);
    await expect(editor(page)).toBeFocused();
    if (fail) await ipc(page).fail("edDocSave", undefined, "db.disk_full");
    else await ipc(page).hold("edDocSave", 1);
    await page.keyboard.type("Giữ chữ. ");
    await page.keyboard.press("Control+,");
    if (fail) {
      await expect(page.getByText(messages["loi.db.disk_full"])).toBeVisible();
      await expect(editor(page)).toHaveAttribute("contenteditable", "true");
      expect(page.url()).toContain(CHAPTER_URL);
      await expect(editor(page)).toContainText("Giữ chữ.");
    } else {
      await expect.poll(() => ipc(page).held()).toHaveLength(1);
      await expect(editor(page)).toHaveAttribute("contenteditable", "false");
      await ipc(page).release("edDocSave", 1);
      await expect(page).toHaveURL(/#\/settings$/);
      await expect(page.locator("[data-settings-general]")).toBeVisible();
    }
  });
}
