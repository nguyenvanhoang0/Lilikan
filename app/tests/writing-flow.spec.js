import { expect, test } from "@playwright/test";

// Luồng viết của phiếu P-B10 trên bộ lệnh mẫu (dữ liệu giữ trong sessionStorage của tab, như kho trên máy).
// Bất biến (phien-code.md §6), mỗi bất biến một ca:
//   B10-1 tạo Truyện, Chương, gõ, chờ nhịp lưu; tải lại và mở lại app đều vào đúng Doc và vị trí;
//   B10-2 rời Studio trước nhịp lưu vẫn chốt `session_end`: chữ còn khi mở lại Chương;
//   B10-3 khởi động không có điểm Viết tiếp thì vào Thư viện và báo lượt thiếu ngữ cảnh.
const SAMPLE_KEY = "lilikan.sample";

const sampleState = (page) =>
  page.evaluate((key) => JSON.parse(sessionStorage.getItem(key)), SAMPLE_KEY);
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const saveStatus = (page) => page.getByRole("status");

// Đoạn đang chứa con trỏ và vị trí của con trỏ trong đoạn (UTF-16), đọc từ vùng chọn của trang.
const caretInPage = (page) =>
  page.evaluate(() => {
    const selection = window.getSelection();
    const node = selection.anchorNode;
    const element =
      node.nodeType === Node.ELEMENT_NODE ? node : node.parentElement;
    const block = element.closest("p, h2, h3");
    const range = document.createRange();
    range.setStart(block, 0);
    range.setEnd(selection.anchorNode, selection.anchorOffset);
    return { text: block.textContent, offset: range.toString().length };
  });

async function createChapter(page) {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.getByRole("button", { name: "Truyện mới" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Truyện chưa đặt tên",
  );
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Đang viết");
  await expect(editor(page)).toBeFocused();
}

// Nghiệm thu P-B10: tạo Truyện, Chương, gõ, chờ nhịp lưu, tải lại trang, vào đúng Doc và vị trí.
test("B10-1 writing survives a reload and a relaunch at the same doc and caret", async ({
  page,
}) => {
  await createChapter(page);
  const studioUrl = page.url();
  await page.keyboard.type("Mưa đầu mùa.");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Gió chướng về.");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  const expected = {
    text: "Gió chướng về.",
    offset: "Gió chướng về.".length - 3,
  };
  expect(await caretInPage(page)).toEqual(expected);

  // Nhịp lưu `[luu] tu_luu_lang`, rồi điểm Viết tiếp của Doc và không gian trỏ revision vừa lưu.
  await expect(saveStatus(page)).toHaveText("Đã lưu");
  await expect
    .poll(async () => (await sampleState(page)).space_point?.caret ?? null)
    .toEqual(expect.objectContaining({ offset: expected.offset }));
  const saved = await sampleState(page);
  const { target, revision_id: revision } = saved.space_point;
  expect(saved.docs[target.doc_id].revision_id).toBe(revision);

  // Tải lại trang ở Studio: mở lại đúng Doc theo điểm Viết tiếp của Doc.
  await page.reload();
  await expect(editor(page)).toContainText("Mưa đầu mùa.Gió chướng về.");
  await expect(editor(page)).toBeFocused();
  expect(page.url()).toBe(studioUrl);
  expect(await caretInPage(page)).toEqual(expected);

  // Mở lại app (địa chỉ không chỉ trang): Viết tiếp cấp không gian vào đúng Doc và vị trí.
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Đang viết");
  expect(page.url()).toBe(studioUrl);
  await expect(editor(page)).toBeFocused();
  expect(await caretInPage(page)).toEqual(expected);

  // Hành động có ích đầu khép mẫu SD-02; HP-01 có đủ ba mốc.
  await page.keyboard.type("!");
  await expect
    .poll(async () =>
      (await sampleState(page)).diagnostics
        .map((req) => req.observation)
        .filter(
          (item) => item.kind === "resume" && item.result !== "missing_context",
        ),
    )
    .toEqual([
      expect.objectContaining({
        entry: "automatic",
        result: "right_doc_right_position",
        editable_ms: expect.any(Number),
        first_useful_ms: expect.any(Number),
      }),
    ]);
  const marks = (await sampleState(page)).diagnostics
    .map((req) => req.observation)
    .filter((item) => item.kind === "ready")
    .map((item) => item.mark);
  expect(new Set(marks)).toEqual(
    new Set(["first_window", "library_ready", "resume_editable"]),
  );
});

test("B10-2 leaving the studio before the autosave tick still saves the text", async ({
  page,
}) => {
  await createChapter(page);
  await page.keyboard.type("Chưa tới nhịp lưu");
  await expect(saveStatus(page)).toHaveText("Đang chờ lưu");
  // Rời Studio ngay: `session_end` chốt chữ dù chưa tới `[luu] tu_luu_lang`.
  await page.getByRole("link", { name: "← Thư viện" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");

  await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
  await page.getByRole("link", { name: "Chương chưa đặt tên" }).click();
  await expect(editor(page)).toContainText("Chưa tới nhịp lưu");
  await expect(editor(page)).toBeFocused();
  expect(await caretInPage(page)).toEqual({
    text: "Chưa tới nhịp lưu",
    offset: "Chưa tới nhịp lưu".length,
  });
});

test("B10-3 startup without a resume point opens the Library", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await expect
    .poll(async () =>
      (await sampleState(page)).diagnostics.map((req) => req.observation),
    )
    .toEqual(
      expect.arrayContaining([
        expect.objectContaining({
          kind: "resume",
          entry: "automatic",
          result: "missing_context",
          editable_ms: null,
        }),
      ]),
    );
});
