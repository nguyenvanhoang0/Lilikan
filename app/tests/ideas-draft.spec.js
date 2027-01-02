// nhóm: ideas, library
// «Viết từ ý này» và «Sao chép để dùng riêng…» cho ý bất kỳ (phiếu P-F38) trên bộ lệnh mẫu.
import { readFile } from "node:fs/promises";
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const workspace = JSON.parse(
  await readFile(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const LIBRARY = workspace.library_context_id;
const STORY = workspace.stories[0];
const BODY = "Hạnh giấu lá thư\ntrong mái chèo";
const WRITE = "Viết từ ý này";
const COPY = "Sao chép để dùng riêng…";
const SHARE = "Dùng trong Truyện…";

const button = (root, name) => root.getByRole("button", { name, exact: true });
const option = (root, name) => root.getByRole("option", { name });
const detail = (page) => page.locator("[data-idea-detail]");
const body = (page) => detail(page).getByLabel("Nội dung");
const box = (page, name = WRITE) => page.getByRole("dialog", { name });
const toast = (page) => page.locator("[data-toast]");
const rows = (page) => page.locator("[data-idea-id]");
const paper = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const paragraphs = (page) => paper(page).locator("p");
const more = (page) => button(detail(page), "Thêm lệnh của ý");
const entry = (page, name) => page.getByRole("menuitem", { name });
const ipc = (page) => sampleIpc(page.evaluate.bind(page));
const sent = async (page, command) =>
  (await ipc(page).calls())
    .filter((call) => call.command === command)
    .map((call) => call.req);

async function start(page, query = "") {
  await page.addInitScript(installSampleHook);
  await page.goto(`/${query}#/p/ideas`);
}
async function capture(page, scope = "Thư viện", text = BODY) {
  await button(page, "Ghi ý").first().click();
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("combobox", { name: "Nơi chứa" }).click();
  await option(page, scope).first().click();
  await dialog.getByLabel("Nội dung").fill(text);
  await button(dialog, "Ghi ý").click();
  await expect(body(page)).toHaveValue(text);
}
async function share(page) {
  await button(detail(page), SHARE).click();
  const dialog = box(page, "Dùng trong Truyện");
  await option(dialog, STORY.title).click();
  await button(dialog, "Dùng").click();
  await expect(dialog).toBeHidden();
  await expect(
    detail(page).getByRole("list", { name: "Dùng chung trong Truyện" }),
  ).toContainText(STORY.title);
}
async function filter(page, scope) {
  await page.getByRole("combobox", { name: "Phạm vi" }).click();
  await option(page, scope).first().click();
}
async function expectPaper(page, context, lines = BODY.split("\n")) {
  await expect.poll(() => page.url()).toContain(`#/studio/${context}/`);
  await expect(paragraphs(page)).toHaveText(lines);
  await expect(paper(page)).toBeFocused();
}
async function compose(page, steps, committed) {
  const client = await page.context().newCDPSession(page);
  for (const text of steps)
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await client.send("Input.insertText", { text: committed });
}

// Ca 1, 3, 4, 8, 9: viết ngay bằng Telex ở cuối, chữ đổ sẵn không thành chữ gõ; viết lần hai là bản thảo khác.
test("F38-1 writes on from the end of the idea and says it is planned", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await button(detail(page), WRITE).click();
  await expectPaper(page, LIBRARY);
  await compose(page, [" d", " đ", " đê", " đêm"], " đêm");
  await page.keyboard.type(" qua");
  await expect(paragraphs(page)).toHaveText([
    "Hạnh giấu lá thư",
    "trong mái chèo đêm qua",
  ]);
  const marks = async () =>
    (await sent(page, "cfgActivityMark")).flatMap((req) => req.marks);
  await expect.poll(async () => (await marks()).length).toBeGreaterThan(0);
  const added = (await marks()).reduce((sum, mark) => sum + mark.added, 0);
  expect(added).toBeLessThanOrEqual(2);
  await expect.poll(() => sent(page, "edDocSave")).not.toHaveLength(0);

  await page.goto("/#/p/ideas");
  await expect(rows(page).first()).toContainText("Dự định dùng · 1");
  if (!(await detail(page).isVisible()))
    await button(page, "Mở ý").first().click();
  await expect(body(page)).toHaveValue(BODY);
  await more(page).click();
  await entry(page, WRITE).click();
  await expectPaper(page, LIBRARY);
  const made = await sent(page, "ideaDraftCreate");
  expect(new Set(made.map((req) => req.op_id)).size).toBe(made.length);
  await page.goto("/#/p/ideas");
  await expect(rows(page).first()).toContainText("Dự định dùng · 2");
});

// Ca 1: ý dài hơn một màn thì vẫn thấy dòng cuối, nơi con trỏ đứng.
test("F38-1 shows the last line of a long idea", async ({ page }) => {
  await start(page);
  const lines = Array.from({ length: 60 }, (_, index) => `Dòng ${index + 1}`);
  await capture(page, "Thư viện", lines.join("\n"));
  await button(detail(page), WRITE).click();
  await expectPaper(page, LIBRARY, lines);
  await expect(paragraphs(page).last()).toBeInViewport();
  await page.keyboard.type("!");
  await expect(paragraphs(page).last()).toHaveText("Dòng 60!");
});

// Con trỏ ở cuối là yêu cầu dùng một lần: mở lại bài thì về chỗ viết cũ.
test("F38-1 reopening the draft returns to where the writing stopped", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await button(detail(page), WRITE).click();
  await expectPaper(page, LIBRARY);
  await page.keyboard.press("Control+Home");
  await page.keyboard.type("Đêm. ");
  await expect.poll(() => sent(page, "edDocSave")).not.toHaveLength(0);
  const draft = page.url();
  await page.goto("/#/p/ideas");
  await expect(rows(page)).toHaveCount(1);
  await page.goto(draft);
  await expect(paper(page)).toBeFocused();
  await page.keyboard.type("Mưa. ");
  await expect(paragraphs(page).first()).toHaveText(
    "Đêm. Mưa. Hạnh giấu lá thư",
  );
});

// Ca 1: đang lọc một Truyện thì bản thảo vào đúng Truyện đó, không hỏi.
test("F38-1 a filtered story takes the draft without asking", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await share(page);
  await filter(page, STORY.title);
  await button(detail(page), WRITE).click();
  await expectPaper(page, STORY.context_id);
});

// Ca 1b: ý Dùng chung, không lọc Truyện: hỏi nơi viết. Chỉ bàn phím cũng đi hết được.
test("F38-1b asks where to write a shared idea", async ({ page }) => {
  await start(page);
  await capture(page);
  await share(page);
  await more(page).focus();
  await page.keyboard.press("Enter");
  await expect(entry(page, WRITE)).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(box(page).getByRole("option")).toHaveText([
    "Thư viện",
    STORY.title,
  ]);
  expect(await sent(page, "ideaDraftCreate")).toHaveLength(0);
  await page.keyboard.press("Escape");
  await expect(box(page)).toBeHidden();
  await expect(more(page)).toBeFocused();
  // Lọc đúng «Thư viện» thì vẫn hỏi, vì ý còn dùng ở một Truyện.
  await filter(page, "Thư viện");

  await button(detail(page), WRITE).click();
  await option(box(page), STORY.title).focus();
  await page.keyboard.press("Enter");
  await button(box(page), "Viết").press("Enter");
  await expectPaper(page, STORY.context_id);
});

// Ca 6: mất phản hồi thì «Thử lại» gửi đúng lượt cũ, chỉ có một bản thảo.
test("F38-6 resends the same request after a lost reply", async ({ page }) => {
  await start(page);
  await capture(page);
  await ipc(page).fail("ideaDraftCreate", undefined, "op.timeout", {
    after: true,
  });
  await button(detail(page), WRITE).click();
  await button(page.getByRole("alert"), "Thử lại").click();
  await expectPaper(page, LIBRARY);
  const [first, second, ...rest] = await sent(page, "ideaDraftCreate");
  expect(second).toEqual(first);
  expect(rest).toHaveLength(0);
  await page.goto("/#/p/ideas");
  await expect(rows(page).first()).toContainText("Dự định dùng · 1");
});

// Ca 7: nút và ⋯ cùng mờ, ⋯ nói lý do.
async function expectDimmed(page, reason, shown = detail(page)) {
  await expect(button(detail(page), WRITE)).toBeDisabled();
  await expect(shown).toContainText(reason);
  await more(page).click();
  await expect(entry(page, WRITE)).toHaveAttribute("aria-disabled", "true");
  await expect(entry(page, WRITE)).toContainText(reason);
  await page.keyboard.press("Escape");
}

test("F38-7 dims the command and says why", async ({ page }) => {
  await start(page);
  await capture(page);
  await expect(button(detail(page), WRITE)).toBeEnabled();
  await page.goto("/?vault=read-only#/p/ideas");
  await button(page, "Mở ý").click();
  // Kho chỉ đọc báo một lần ở đầu Thư viện, không nhắc lại trong cột (phiếu P-F45, hàng 7).
  const top = page.locator("main");
  await expectDimmed(page, "Kho đang mở chỉ đọc.", top);
  await page.goto("/#/p/ideas");
  if (!(await detail(page).isVisible())) await button(page, "Mở ý").click();
  await button(detail(page), "Lưu trữ").click();
  await page.getByRole("combobox", { name: "Vòng đời" }).click();
  await option(page, "Lưu trữ").click();
  await button(page, "Mở ý").click();
  await expectDimmed(page, "Ý đang ở Lưu trữ nên chỉ xem được.");
});

test("F38-7 dims the command for an old idea without a document", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await page.goto("/?old#/p/ideas");
  const { op_id: id, scope_id } = await page.evaluate(() => {
    const [row] = JSON.parse(sessionStorage.getItem("lilikan.ideas")).rows;
    return { op_id: row.idea.id, scope_id: row.idea.scope_id };
  });
  await page.evaluate(
    (idea) =>
      window.lilikanSample.faults.push({ command: "ideaGet", patch: { idea } }),
    {
      id,
      scope_id,
      title: "Ý cũ",
      body: "",
      revision_id: null,
      lifecycle_code: "new",
      archived: false,
    },
  );
  await button(page, "Mở ý").click();
  await expectDimmed(page, "Ý cũ chưa có bản văn nên chỉ xem được.");
});

test("F38-7 dims the command when the receiving story has ideas off", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await share(page);
  await filter(page, STORY.title);
  // Lõi báo tắt giữa chừng: lượt hỏi lại thấy công tắc mới.
  await ipc(page).fail("ideaDraftCreate", undefined, "module.off");
  await page.evaluate(() =>
    window.lilikanSample.faults.push({
      command: "cfgScopeGet",
      patch: {
        features: {
          "idea.quick": { value: false, source: { kind: "catalog" } },
        },
      },
    }),
  );
  await button(detail(page), WRITE).click();
  await expect(page.getByRole("alert")).toContainText("đang tắt");
  await expectDimmed(page, "Ý tưởng đang tắt ở Truyện này");
});

// Ca 8b: chữ chưa lưu và từ đang ghép vào kho trước, rồi mới tạo; cả khi bấm trong lúc lượt lưu còn chờ.
test("F38-8b saves the text being typed before writing from it", async ({
  page,
}) => {
  await start(page);
  await capture(page);
  await ipc(page).hold("ideaUpdate");
  await body(page).click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(", mùa");
  const client = await page.context().newCDPSession(page);
  for (const text of [" n", " nư", " nướ", " nước"])
    await client.send("Input.imeSetComposition", {
      text,
      selectionStart: text.length,
      selectionEnd: text.length,
    });
  await button(detail(page), WRITE).click();
  await expect.poll(() => sent(page, "ideaUpdate")).toHaveLength(1);
  expect(await sent(page, "ideaDraftCreate")).toHaveLength(0);
  await ipc(page).release("ideaUpdate", 1);
  await expectPaper(page, LIBRARY, [
    "Hạnh giấu lá thư",
    "trong mái chèo, mùa nước",
  ]);
});

test("F38-8b stays with the text when it cannot be saved", async ({ page }) => {
  await start(page);
  await capture(page, STORY.title);
  const typed = `${BODY}, chưa lưu`;
  // Mở ⋯ làm ô nội dung mất focus nên đã lưu hỏng một lần; chọn lệnh thì thử lại, vẫn hỏng.
  for (const name of [WRITE, COPY]) {
    await ipc(page).fail("ideaUpdate", undefined, "db.disk_full");
    await ipc(page).fail("ideaUpdate", undefined, "db.disk_full");
    await body(page).fill(typed);
    const before = (await sent(page, "ideaUpdate")).length;
    await more(page).click();
    await entry(page, name).click();
    await expect
      .poll(async () => (await sent(page, "ideaUpdate")).length)
      .toBe(before + 2);
    await expect(detail(page).getByRole("alert")).toBeVisible();
    await expect(body(page)).toHaveValue(typed);
    await expect(page.getByRole("dialog")).toHaveCount(0);
  }
  expect(await sent(page, "ideaDraftCreate")).toHaveLength(0);
  expect(await sent(page, "ideaCopy")).toHaveLength(0);
  expect(page.url()).toContain("#/library?tab=ideas");
});

// Ca 10, 11, 13: ý của Truyện sao chép được về Thư viện, mở từ ⋯; không dùng chung được.
test("F38-10 copies an idea of a story to the library", async ({ page }) => {
  await start(page);
  await capture(page, STORY.title);
  await expect(button(detail(page), SHARE)).toHaveCount(0);
  await more(page).click();
  await expect(page.getByRole("menuitem")).toHaveText([WRITE, COPY]);
  await entry(page, COPY).click();
  const dialog = box(page, "Sao chép để dùng riêng");
  await expect(dialog).toContainText("Nơi nhận có bản riêng, giữ tag");
  const places = dialog.getByRole("option");
  await expect(places.first()).toHaveText("Thư viện");
  await expect(places.filter({ hasText: STORY.title })).toHaveCount(0);
  await option(dialog, "Thư viện").click();
  await button(dialog, "Sao chép").click();
  await expect(toast(page)).toContainText("Đã sao chép ý vào Thư viện.");
  await expect(button(toast(page), "Hoàn tác")).toHaveCount(0);
  await expect(rows(page)).toHaveCount(2);
  await expect(body(page)).toHaveValue(BODY);
  await filter(page, "Thư viện");
  await expect(rows(page)).toHaveCount(1);
  await button(page, "Mở ý").click();
  await expect(detail(page).locator("[data-idea-origin]")).toHaveText(
    "Sao chép từ «Hạnh giấu lá thư»",
  );
  // Ý của Thư viện thì ⋯ có đủ ba lệnh, và không tự sao chép về Thư viện.
  await more(page).click();
  await expect(page.getByRole("menuitem")).toHaveText([WRITE, COPY, SHARE]);
  await entry(page, COPY).click();
  await expect(option(dialog, STORY.title)).toBeVisible();
  await expect(option(dialog, "Thư viện")).toHaveCount(0);
});

// Ca 12: kho chỉ có một Truyện thì ý của Truyện vẫn sao chép được về Thư viện.
test("F38-12 copies to the library when the vault has one story", async ({
  page,
}) => {
  await start(page);
  await capture(page, STORY.title);
  // Ý tưởng mở trong Thư viện nên Kệ cũng được vẽ: kho giả trả đủ số liệu của thẻ.
  const card = {
    ...STORY,
    volume_count: 1,
    chapter_count: 1,
    last_edited: { utc_ms: 0, chapter: null },
  };
  await page.addInitScript(
    (stories) => {
      for (let index = 0; index < 4; index += 1)
        globalThis.lilikanSample.faults.push({
          command: "libShelfList",
          patch: { stories, total_stories: 1 },
        });
    },
    [card],
  );
  await page.reload();
  await button(page, "Mở ý").click();
  await button(detail(page), COPY).click();
  const dialog = box(page, "Sao chép để dùng riêng");
  await expect(dialog.getByRole("option")).toHaveText(["Thư viện"]);
  await dialog.getByRole("option").click();
  await button(dialog, "Sao chép").click();
  await expect(toast(page)).toContainText("Đã sao chép ý vào Thư viện.");
});

// Khung tạm: nút và ⋯ nằm trọn trong cột chi tiết, không chồng nhau.
for (const width of [1100, 1440])
  test(
    `F38 fits the detail column at ${width} px`,
    { tag: width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize({ width, height: 800 });
      await start(page);
      await capture(page, STORY.title);
      const column = await detail(page).boundingBox();
      const [menu, close, write] = await Promise.all(
        ["Thêm lệnh của ý", "Đóng chi tiết", WRITE].map((name) =>
          button(detail(page), name).boundingBox(),
        ),
      );
      for (const each of [menu, close, write]) {
        expect(each.x).toBeGreaterThanOrEqual(column.x);
        expect(each.x + each.width).toBeLessThanOrEqual(
          column.x + column.width,
        );
      }
      expect(menu.x + menu.width).toBeLessThanOrEqual(close.x);
    },
  );
