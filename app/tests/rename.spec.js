// nhóm: library, structure
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import {
  installSampleHook,
  isWorkingProbe,
  sampleIpc,
} from "./support/sample-ipc.js";
import { paperName } from "./support/paper-name.js";

// Đổi tên tại chỗ (phiếu P-B57) trên bộ lệnh mẫu. Mỗi dòng Nghiệm thu một nhóm ca:
//   B57-1 đổi tên Truyện, Quyển, Chương, Bản thảo; tải lại vẫn đúng tên;
//   B57-2 rê chuột và Tab đều hiện bút, chữ không nhảy; dòng danh sách vẫn mở mục khi bấm;
//   B57-3 dấu cách và bút ở dòng Quyển không gập, không mở Quyển;
//   B57-4 chữ không đổi và Esc không gọi lệnh; bàn phím đủ đường; dán nhiều dòng;
//   B57-5 kho chỉ đọc không có bút, tên không phải nút;
//   B57-6 Enter khi đang tổ hợp không chốt;
//   B57-7 `db.busy` giữ chữ, thử lại cùng `op_id`; rời ô khi đang lưu không gửi hai lần;
//   B57-8 đổi tên khi vùng viết còn chữ chưa lưu: chữ được lưu, con trỏ giữ chỗ, không mở lại Doc;
//   B57-9 sáu chủ đề và Tương phản cao: bút và vòng focus thấy rõ.
const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const STORY = workspace.stories[0];
const VOLUME = workspace.volumes[0];
const CHAPTER = workspace.chapters.find((item) => item.doc_id !== null);
const CHAPTER_WITHOUT_DOC = workspace.chapters.find(
  (item) => item.doc_id === null,
);
const DRAFT = workspace.docs.find((doc) => doc.title === "Ghi chép về Bến Gió");
const STORY_URL = `#/story/${STORY.story_id}`;
const VOLUME_URL = `${STORY_URL}/volume/${VOLUME.volume_id}`;
const CHAPTER_URL = `#/studio/${STORY.context_id}/${CHAPTER.doc_id}`;
const DRAFT_URL = `#/studio/${DRAFT.context_id}/${DRAFT.doc_id}`;
const HINT = "Bấm để sửa tên · Enter lưu, Esc bỏ";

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
const nameButton = (page) =>
  paperName(page).or(heading(page).getByRole("button"));
const pencil = (page, name) =>
  page.getByRole("button", { name: `Đổi tên ${name}`, exact: true });
const field = (page) => page.getByRole("textbox", { name: /^Đổi tên / });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const opacity = (locator) =>
  locator.evaluate((element) => getComputedStyle(element).opacity);
const box = (locator) =>
  locator.evaluate((element) => {
    const { x, y, width, height } = element.getBoundingClientRect();
    return { x, y, width, height };
  });

async function open(page, hash, search = "") {
  await page.goto(`/${search}${hash}`);
  await expect(heading(page)).toBeVisible();
}

test("B57-1 a new Story is renamed in place and keeps the saved name on the shelf and after reload", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await expect(heading(page)).toHaveText("Truyện chưa đặt tên");
  await nameButton(page).click();
  await expect(field(page)).toBeFocused();
  await expect(field(page)).toHaveValue("");
  await page.keyboard.type("  Bến sông mùa gió  ");
  await page.keyboard.press("Enter");
  // Tên hiện ra là tên lõi trả về, đã bỏ khoảng trắng hai đầu.
  await expect(nameButton(page)).toBeFocused();
  expect(await nameButton(page).textContent()).toBe("Bến sông mùa gió");

  await page.reload();
  await expect(heading(page)).toHaveText("Bến sông mùa gió");
  await page.getByRole("link", { name: "← Thư viện" }).click();
  await expect(
    page.getByRole("link", { name: /^Bến sông mùa gió/ }),
  ).toBeVisible();
});

test("B57-1 a Volume shows its untitled text, takes a name, and goes back to untitled when cleared", async ({
  page,
}) => {
  await open(page, VOLUME_URL);
  await nameButton(page).click();
  await page.keyboard.press("Delete");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Chưa đặt tên");
  await page.reload();
  await expect(heading(page)).toHaveText("Chưa đặt tên");

  await nameButton(page).click();
  await expect(field(page)).toHaveValue("");
  await page.keyboard.type("Mùa nước nổi");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Mùa nước nổi");
  await page.reload();
  await expect(heading(page)).toHaveText("Mùa nước nổi");
});

test("B57-1 the Studio renames a Chapter through the Chapter and updates the find bar and export name", async ({
  page,
}) => {
  await open(page, CHAPTER_URL);
  await expect(heading(page)).toHaveText(CHAPTER.title);
  await nameButton(page).click();
  await page.keyboard.type("Đêm lũ");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Đêm lũ");
  expect(await calls(page, "edDocRename")).toEqual([]);
  const [request, ...rest] = await calls(page, "libChapterUpdate");
  expect(rest).toEqual([]);
  expect(request).toMatchObject({
    story_id: STORY.story_id,
    chapter_id: CHAPTER.chapter_id,
    title: "Đêm lũ",
  });

  await page.keyboard.press("Control+f");
  await page.keyboard.type("zzz");
  await expect(page.getByRole("search")).toContainText("Đêm lũ");
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Lệnh của tài liệu" }).click();
  await page.getByRole("menuitem", { name: "Xuất Markdown…" }).click();
  await expect(page.getByText("Xuất Markdown · Đêm lũ")).toBeVisible();

  await page.reload();
  await expect(heading(page)).toHaveText("Đêm lũ");
});

test("B57-1 the Studio renames a draft through the document", async ({
  page,
}) => {
  await open(page, DRAFT_URL);
  await expect(heading(page)).toHaveText(DRAFT.title);
  await nameButton(page).click();
  await page.keyboard.type("Cảnh đoàn tụ");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Cảnh đoàn tụ");
  expect(await calls(page, "libChapterUpdate")).toEqual([]);
  expect(await calls(page, "edDocRename")).toMatchObject([
    {
      context_id: DRAFT.context_id,
      doc_id: DRAFT.doc_id,
      title: "Cảnh đoàn tụ",
    },
  ]);
  await page.reload();
  await expect(heading(page)).toHaveText("Cảnh đoàn tụ");

  await nameButton(page).click();
  await page.keyboard.press("Delete");
  await page.keyboard.press("Enter");
  // Tên trống thì chữ đầu của bài đứng thay tên (P-B59).
  const [first] = DRAFT.content.content;
  await expect(heading(page)).toHaveText(
    first.content.map((node) => node.text).join(""),
  );
});

for (const [place, url, title] of [
  ["Story", STORY_URL, STORY.title],
  ["Volume", VOLUME_URL, VOLUME.title],
  ["Studio", CHAPTER_URL, CHAPTER.title],
]) {
  test(`B57-2 the ${place} name reveals its pencil on hover and on Tab without moving the text`, async ({
    page,
  }) => {
    await open(page, url);
    const button = pencil(page, title);
    await expect(nameButton(page)).toHaveText(title);
    await expect(nameButton(page)).toHaveAttribute("title", HINT);
    await page.mouse.move(0, 0);
    await expect.poll(() => opacity(button)).toBe("0");
    const before = await box(nameButton(page));

    await nameButton(page).hover();
    await expect.poll(() => opacity(button)).toBe("1");
    expect(await box(nameButton(page))).toEqual(before);
    await page.mouse.move(0, 0);
    await expect.poll(() => opacity(button)).toBe("0");

    // Trang Truyện và Quyển có ô bìa đứng ngay trước tên (P-B58); ở Studio tên đứng ngay trước vùng viết (P-F63).
    if (place === "Studio") {
      await page.getByRole("textbox", { name: "Vùng viết" }).focus();
      await page.keyboard.press("Shift+Tab");
      await expect(button).toBeFocused();
      await page.keyboard.press("Shift+Tab");
    } else {
      await page.locator("button.cover").focus();
      await page.keyboard.press("Tab");
    }
    await expect(nameButton(page)).toBeFocused();
    await expect.poll(() => opacity(button)).toBe("1");
    await page.keyboard.press("Tab");
    await expect(button).toBeFocused();
    await expect.poll(() => opacity(button)).toBe("1");

    // Bấm bút cũng vào sửa. Ô thay đúng chỗ của tên: cùng gốc trái, cùng cỡ chữ, không đẩy phần dưới.
    const font = await nameButton(page).evaluate(
      (element) => getComputedStyle(element).fontSize,
    );
    await button.click();
    await expect(field(page)).toBeFocused();
    const input = await box(field(page));
    expect(Math.abs(input.x - before.x)).toBeLessThanOrEqual(1);
    expect(Math.abs(input.y - before.y)).toBeLessThanOrEqual(1);
    expect(Math.abs(input.height - before.height)).toBeLessThanOrEqual(1);
    await expect(field(page)).toHaveCSS("font-size", font);
    expect(
      await field(page).evaluate((element) => [
        element.selectionStart,
        element.selectionEnd,
      ]),
    ).toEqual([0, title.length]);
  });
}

for (const [place, url] of [
  ["Story", STORY_URL],
  ["Volume", VOLUME_URL],
]) {
  test(`B57-2 a Chapter row on the ${place} page still opens the Studio and renames from its pencil`, async ({
    page,
  }) => {
    await open(page, url);
    const link = page.getByRole("link", { name: CHAPTER.title, exact: true });
    const row = page.getByRole("listitem").filter({ has: link });
    const button = pencil(page, CHAPTER.title);
    await expect.poll(() => opacity(button)).toBe("0");
    // Rê chuột không được tự cuộn trang giữa hai lần đo.
    await row.scrollIntoViewIfNeeded();
    const before = await box(row);
    await link.hover();
    await expect.poll(() => opacity(button)).toBe("1");
    expect(await box(row)).toEqual(before);
    // Bút nằm ở cuối dòng; trang Quyển còn nút nhãn (P-E11) rồi nút ⋯ (P-E02) sau bút.
    const right = await box(button);
    const stage = row.locator("[data-stage]");
    const end =
      place === "Volume" ? (await box(stage)).x : before.x + before.width;
    const gap = end - (right.x + right.width);
    expect(gap).toBeGreaterThanOrEqual(place === "Volume" ? 0 : -1);
    expect(gap).toBeLessThanOrEqual(place === "Volume" ? 16 : 1);

    await link.focus();
    await page.keyboard.press("F2");
    await expect(field(page)).toHaveValue(CHAPTER.title);
    await page.keyboard.type("Đêm lũ");
    await page.keyboard.press("Enter");
    const renamed = page.getByRole("link", { name: "Đêm lũ", exact: true });
    await expect(renamed).toBeFocused();
    await page.reload();
    await renamed.click();
    await expect(page).toHaveURL(new RegExp(`${CHAPTER.doc_id}$`));
    await expect(heading(page)).toHaveText("Đêm lũ");
  });
}

test("B57-2 a Chapter without a document is renamed from its pencil", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await pencil(page, CHAPTER_WITHOUT_DOC.title).click();
  await page.keyboard.type("Lời tựa");
  await page.keyboard.press("Enter");
  await expect(pencil(page, "Lời tựa")).toBeFocused();
  await expect(page.getByText("Lời tựa", { exact: true })).toBeVisible();
});

test("B57-3 renaming a Volume row edits only the name and never toggles the Volume", async ({
  page,
}) => {
  await open(page, STORY_URL);
  const details = page.locator("details");
  const summary = page.locator("summary");
  const chapterLink = page.getByRole("link", {
    name: CHAPTER.title,
    exact: true,
  });
  const button = pencil(page, VOLUME.title);
  await expect(details).toHaveAttribute("open", "");
  await expect.poll(() => opacity(button)).toBe("0");
  await summary.hover();
  await expect.poll(() => opacity(button)).toBe("1");
  const chapterBefore = await box(chapterLink);

  await button.click();
  await expect(field(page)).toHaveValue(VOLUME.title);
  await expect(details).toHaveAttribute("open", "");
  // Phần «Quyển 1 ·» vẫn hiện, không nằm trong ô; danh sách Chương không bị đẩy.
  await expect(page.getByText("Quyển 1 ·", { exact: true })).toBeVisible();
  const chapterEditing = await box(chapterLink);
  expect(Math.abs(chapterEditing.y - chapterBefore.y)).toBeLessThanOrEqual(1);
  await page.keyboard.type("Mùa nước nổi");
  await expect(details).toHaveAttribute("open", "");
  await page.keyboard.press("Enter");
  await expect(summary).toContainText("Quyển 1 · Mùa nước nổi");
  await expect(summary).toBeFocused();
  await expect(details).toHaveAttribute("open", "");
  expect(await calls(page, "libVolumeUpdate")).toMatchObject([
    {
      story_id: STORY.story_id,
      volume_id: VOLUME.volume_id,
      title: "Mùa nước nổi",
    },
  ]);

  // Quyển đang gập: F2 ở dòng, gõ dấu cách, Esc đều không mở ra.
  await summary.click();
  await expect(details).not.toHaveAttribute("open");
  await page.keyboard.press("F2");
  await expect(field(page)).toBeFocused();
  await page.keyboard.type("a b ");
  await page.keyboard.press("Escape");
  await expect(summary).toBeFocused();
  await expect(details).not.toHaveAttribute("open");
  await expect(summary).toContainText("Quyển 1 · Mùa nước nổi");
  expect(await calls(page, "libVolumeUpdate")).toHaveLength(1);

  // Bấm vào tên vẫn gập, mở như trước.
  await summary.click();
  await expect(details).toHaveAttribute("open", "");

  // Kiểu Lưới không có bút.
  await page.getByRole("radio", { name: "Lưới" }).check({ force: true });
  await expect(
    page.locator(".volume-grid").getByRole("button", { name: /^Đổi tên / }),
  ).toHaveCount(0);
  await expect(page.locator(".volume-grid")).toContainText("Mùa nước nổi");
});

test("B57-4 the keyboard path renames, and Escape or an unchanged name sends nothing", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await page.locator("button.cover").focus();
  await page.keyboard.press("Tab");
  await page.keyboard.press("F2");
  await expect(field(page)).toBeFocused();
  await page.keyboard.type("Tên bỏ đi");
  await page.keyboard.press("Escape");
  await expect(heading(page)).toHaveText(STORY.title);
  await expect(nameButton(page)).toBeFocused();

  // Chỉ thêm khoảng trắng hai đầu cũng là không đổi, vì lõi bỏ khoảng trắng đó.
  await page.keyboard.press("F2");
  await page.keyboard.press("Enter");
  await expect(nameButton(page)).toBeFocused();
  await page.keyboard.press("F2");
  await page.keyboard.type(`  ${STORY.title} `);
  await page.keyboard.press("Enter");
  await expect(nameButton(page)).toBeFocused();
  expect(await calls(page, "libStoryUpdate")).toEqual([]);

  await page.keyboard.press("F2");
  await page.keyboard.type("Tên mới");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Tên mới");
  await expect(nameButton(page)).toBeFocused();
  expect(await calls(page, "libStoryUpdate")).toHaveLength(1);
});

test("B57-4 leaving the field saves once and does not pull focus back", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await nameButton(page).click();
  await page.keyboard.type("Tên mới");
  await page.getByRole("radio", { name: "Lưới" }).check({ force: true });
  await expect(heading(page)).toHaveText("Tên mới");
  await expect(page.getByRole("radio", { name: "Lưới" })).toBeFocused();
  expect(await calls(page, "libStoryUpdate")).toHaveLength(1);
});

test("B57-4 pasted line breaks and tabs become spaces", async ({
  page,
  context,
}) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await open(page, STORY_URL);
  await page.evaluate(() =>
    navigator.clipboard.writeText("Mùa\r\ngió\tchướng\nlớn"),
  );
  await nameButton(page).click();
  await page.keyboard.press("Control+v");
  await expect(field(page)).toHaveValue("Mùa gió chướng lớn");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Mùa gió chướng lớn");
});

test("B57-4 a name over the limit is refused by the core and stays in the field", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await nameButton(page).click();
  await expect(field(page)).not.toHaveAttribute("maxlength");
  const long = "gió ".repeat(60).trim();
  await field(page).fill(long);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("alert")).toBeVisible();
  await expect(field(page)).toHaveValue(long);
  await expect(field(page)).toHaveAttribute("aria-invalid", "true");
  await expect(field(page)).toBeFocused();
  // Lỗi nằm ngay dưới ô.
  const input = await box(field(page));
  const alert = await box(page.getByRole("alert"));
  expect(alert.y).toBeGreaterThanOrEqual(input.y + input.height);
  expect(alert.y - (input.y + input.height)).toBeLessThanOrEqual(16);
});

for (const [place, url, title] of [
  ["Story", STORY_URL, STORY.title],
  ["Volume", VOLUME_URL, VOLUME.title],
  ["Studio", CHAPTER_URL, CHAPTER.title],
]) {
  test(`B57-5 a read-only vault shows the ${place} name as plain text`, async ({
    page,
  }) => {
    await open(page, url, "?vault=read-only");
    await expect(heading(page)).toHaveText(title);
    await expect(page.getByRole("button", { name: /^Đổi tên / })).toHaveCount(
      0,
    );
    await expect(nameButton(page)).toHaveCount(0);
    await (
      place === "Studio" ? page.locator("[data-paper-name]") : heading(page)
    ).click();
    await expect(field(page)).toHaveCount(0);
    const summary = page.locator("summary");
    if ((await summary.count()) > 0) {
      await summary.focus();
      await page.keyboard.press("F2");
      await expect(field(page)).toHaveCount(0);
    }
  });
}

test("B57-6 Enter during composition belongs to the input method", async ({
  page,
}) => {
  await open(page, CHAPTER_URL);
  await nameButton(page).click();
  await page.keyboard.press("Delete");
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.insertText", { text: "Cầu Bến " });
  await cdp.send("Input.imeSetComposition", {
    text: "Gió",
    selectionStart: 3,
    selectionEnd: 3,
  });
  await cdp.send("Input.dispatchKeyEvent", {
    type: "rawKeyDown",
    key: "Enter",
    code: "Enter",
    windowsVirtualKeyCode: 229,
  });
  await field(page).evaluate((element) => {
    for (const key of ["Enter", "Escape"])
      element.dispatchEvent(
        new KeyboardEvent("keydown", {
          key,
          bubbles: true,
          cancelable: true,
          isComposing: true,
        }),
      );
  });
  await expect(field(page)).toBeFocused();
  await expect(field(page)).toHaveValue("Cầu Bến Gió");
  expect(await calls(page, "libChapterUpdate")).toEqual([]);

  await cdp.send("Input.insertText", { text: "Gió" });
  await page.keyboard.type(" cũ");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Cầu Bến Gió cũ");
});

test("B57-7 a busy vault keeps the typed name and retries with the same op_id", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await ipc(page).fail("libStoryUpdate", 1, "db.busy");
  await ipc(page).fail("libStoryUpdate", 2, "db.busy");
  await ipc(page).fail("libStoryUpdate", 3, "db.busy");
  await nameButton(page).click();
  await page.keyboard.type("Tên mới");
  await page.keyboard.press("Enter");
  const retry = page.getByRole("button", { name: "Thử lại" });
  await expect(retry).toBeVisible();
  await expect(field(page)).toHaveValue("Tên mới");
  // Bấm Thử lại làm ô mất focus: chỉ một lượt gửi, cùng `op_id`.
  await retry.click();
  await expect.poll(() => calls(page, "libStoryUpdate")).toHaveLength(2);
  await expect(retry).toBeVisible();
  await expect(field(page)).toBeFocused();
  // Đổi chữ là một yêu cầu khác nên có `op_id` mới.
  await page.keyboard.press("End");
  await page.keyboard.type(" hơn");
  await page.keyboard.press("Enter");
  await expect.poll(() => calls(page, "libStoryUpdate")).toHaveLength(3);
  await expect(retry).toBeVisible();
  await retry.focus();
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Tên mới hơn");
  await expect(nameButton(page)).toBeFocused();
  const sent = await calls(page, "libStoryUpdate");
  expect(sent.map((req) => req.title)).toEqual([
    "Tên mới",
    "Tên mới",
    "Tên mới hơn",
    "Tên mới hơn",
  ]);
  expect(sent[1].op_id).toBe(sent[0].op_id);
  expect(sent[2].op_id).not.toBe(sent[0].op_id);
  expect(sent[3].op_id).toBe(sent[2].op_id);
});

test("B57-7 leaving the field while a save is in flight does not send twice", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await ipc(page).hold("libStoryUpdate", 1);
  await nameButton(page).click();
  await page.keyboard.type("Tên mới");
  await page.keyboard.press("Enter");
  await expect(field(page)).toHaveAttribute("aria-busy", "true");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await page.getByRole("link", { name: "← Thư viện" }).focus();
  await ipc(page).release("libStoryUpdate", 1);
  await expect(heading(page)).toHaveText("Tên mới");
  await expect(page.getByRole("link", { name: "← Thư viện" })).toBeFocused();
  expect(await calls(page, "libStoryUpdate")).toHaveLength(1);
});

test("B57-8 renaming with unsaved text keeps the text, the caret, and the open document", async ({
  page,
}) => {
  await open(page, CHAPTER_URL);
  await expect(editor(page)).toBeFocused();
  await page.keyboard.press("Control+Home");
  await page.keyboard.type("Đêm ấy ");
  const caret = () =>
    editor(page).evaluate((element) => {
      const { from, to } = element.editor.state.selection;
      return [from, to];
    });
  const before = await caret();
  await nameButton(page).click();
  await page.keyboard.type("Đêm lũ");
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Đêm lũ");
  expect(await caret()).toEqual(before);
  expect(await calls(page, "edDocOpen")).toHaveLength(1);
  await expect
    .poll(async () =>
      (await calls(page, "edDocSave")).some((req) =>
        JSON.stringify(req.content).includes("Đêm ấy "),
      ),
    )
    .toBe(true);

  // Ctrl+Z trong vùng viết chỉ hoàn tác chữ. Gõ tiếp vào đúng chỗ cũ.
  await editor(page).focus();
  expect(await caret()).toEqual(before);
  await page.keyboard.type("khuya ");
  await expect(editor(page)).toContainText("Đêm ấy khuya ");
  await page.keyboard.press("Control+z");
  await expect(heading(page)).toHaveText("Đêm lũ");
  expect(await calls(page, "libChapterUpdate")).toHaveLength(1);
});

test("B57-9 the pencil and focus ring are visible in every theme and in forced colors", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await page.locator("button.cover").focus();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  const button = pencil(page, STORY.title);
  await expect(button).toBeFocused();
  // Tương phản với nền trang theo WCAG; nền là màu của `<html>` hoặc của vùng chứa gần nhất có tô màu.
  const look = () =>
    button.evaluate((element) => {
      const channels = (color) => color.match(/[\d.]+/g).map(Number);
      const luminance = (color) => {
        const [r, g, b] = channels(color)
          .slice(0, 3)
          .map((value) => value / 255)
          .map((value) =>
            value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4,
          );
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
      };
      let painted = element;
      while (
        painted.parentElement !== null &&
        channels(getComputedStyle(painted).backgroundColor)[3] === 0
      )
        painted = painted.parentElement;
      const background = getComputedStyle(painted).backgroundColor;
      const contrast = (color) => {
        const [light, dark] = [luminance(color), luminance(background)].sort(
          (left, right) => right - left,
        );
        return (light + 0.05) / (dark + 0.05);
      };
      const style = getComputedStyle(element);
      return {
        background,
        opacity: style.opacity,
        pencil: contrast(style.color),
        ring: contrast(style.outlineColor),
        ringStyle: style.outlineStyle,
        ringWidth: Number.parseFloat(style.outlineWidth),
      };
    });
  async function expectVisible(name) {
    await expect.poll(async () => (await look()).opacity, name).toBe("1");
    const seen = await look();
    expect(seen.pencil, name).toBeGreaterThanOrEqual(3);
    expect(seen.ring, name).toBeGreaterThanOrEqual(3);
    expect(seen.ringStyle, name).toBe("solid");
    expect(seen.ringWidth, name).toBeGreaterThanOrEqual(2);
    return seen.background;
  }
  const backgrounds = new Map();
  for (const theme of ["sys", "sang", "nga", "dong_co", "giay_am", "dark"]) {
    // `sang` không theo Windows: thử khi máy tối, vì ở máy sáng nó luôn trùng `sys` (P-B90).
    await page.emulateMedia({
      colorScheme: theme === "sang" ? "dark" : "light",
    });
    await page.evaluate((value) => {
      document.documentElement.dataset.chuDe = value;
    }, theme);
    backgrounds.set(theme, await expectVisible(theme));
  }
  // Ca này thật sự đã đổi chủ đề: mỗi chủ đề có nền riêng, trừ `sang` trùng `sys` khi máy sáng.
  expect(backgrounds.get("sang")).toBe(backgrounds.get("sys"));
  expect(new Set(backgrounds.values()).size).toBe(5);
  await page.emulateMedia({ forcedColors: "active" });
  await expectVisible("forced colors");
  await page.keyboard.press("Enter");
  await expect(field(page)).toHaveCSS("outline-style", "solid");
});

test("B57-1 names used elsewhere follow the rename", async ({ page }) => {
  await open(page, STORY_URL);
  await nameButton(page).click();
  await page.keyboard.type("Tên mới");
  await page.keyboard.press("Enter");
  await page.getByRole("radio", { name: "Lưới" }).check({ force: true });
  await expect(page.locator(".volume-grid")).toContainText("Tên mới");
  await page.locator(".volume-grid").getByRole("link").click();
  await expect(page.getByRole("link", { name: "← Tên mới" })).toBeVisible();
});

test("B57-1 a failed name lookup keeps the document open and can be read again", async ({
  page,
}) => {
  await page.addInitScript(() => {
    globalThis.lilikanSample.faults.push({
      command: "libDocPlaceGet",
      callNumber: 1,
      code: "db.busy",
    });
  });
  await open(page, CHAPTER_URL);
  await expect(editor(page)).toBeVisible();
  await expect(heading(page)).toHaveText("Đang viết");
  await page.getByRole("button", { name: "Thử lại" }).click();
  await expect(heading(page)).toHaveText(CHAPTER.title);
  await expect(page.getByRole("button", { name: "Thử lại" })).toHaveCount(0);
});

test("B57-7 leaving the Column view after a failed Volume save does not reopen an empty field", async ({
  page,
}) => {
  await open(page, STORY_URL);
  await ipc(page).fail("libVolumeUpdate", 1, "db.busy");
  await ipc(page).fail("libVolumeUpdate", 2, "db.busy");
  await pencil(page, VOLUME.title).click();
  await page.keyboard.type("Mùa nước nổi");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("button", { name: "Thử lại" })).toBeVisible();
  await page.getByRole("radio", { name: "Lưới" }).check({ force: true });
  await expect.poll(() => calls(page, "libVolumeUpdate")).toHaveLength(2);
  await page.getByRole("radio", { name: "Danh sách" }).check({ force: true });
  await expect(page.locator("summary")).toContainText(
    `Quyển 1 · ${VOLUME.title}`,
  );
  await expect(field(page)).toHaveCount(0);
});

test("B57-2 the Studio field stays usable when the name is empty", async ({
  page,
}) => {
  await open(page, CHAPTER_URL);
  await nameButton(page).click();
  await page.keyboard.press("Delete");
  expect((await box(field(page))).width).toBeGreaterThanOrEqual(240);
  // Cửa sổ hẹp: ô co lại, không tràn ngang.
  await page.setViewportSize({ width: 360, height: 640 });
  // Thanh định dạng dồn nút ở khung hình kế tiếp, nên chờ bố cục ổn định rồi mới kết luận.
  await expect
    .poll(() =>
      page.evaluate(
        () =>
          document.querySelector("[data-scroll-pane]").scrollWidth -
          document.querySelector("[data-scroll-pane]").clientWidth,
      ),
    )
    .toBeLessThanOrEqual(0);
  const input = await box(field(page));
  expect(input.x + input.width).toBeLessThanOrEqual(360);
});

test("P-E56 case 12 leaving the page while a name is being saved raises no error", async ({
  page,
}) => {
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await open(page, STORY_URL);
  await ipc(page).hold("libStoryUpdate", 1);
  await nameButton(page).click();
  await page.keyboard.type("Tên mới");
  await page.keyboard.press("Enter");
  await expect(field(page)).toHaveAttribute("aria-busy", "true");
  await page.evaluate(() => {
    location.hash = "#/library";
  });
  // Lưu xong mới rời trang (P-F25, ca 3).
  await expect(field(page)).toHaveAttribute("aria-busy", "true");
  await ipc(page).release("libStoryUpdate", 1);
  await expect(heading(page)).toHaveText("Thư viện");
  await expect
    .poll(async () => (await ipc(page).calls()).every(({ done }) => done))
    .toBe(true);
  await page.evaluate(() => new Promise((resolve) => setTimeout(resolve)));
  expect(errors).toEqual([]);
});
