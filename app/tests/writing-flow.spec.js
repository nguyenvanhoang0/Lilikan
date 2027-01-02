// nhóm: chinh, workspace
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params";
import {
  freezePageClock,
  isWorkingProbe,
  sampleIpc,
} from "./support/sample-ipc.js";

// Luồng viết của phiếu P-B10 trên bộ lệnh mẫu (dữ liệu giữ trong sessionStorage của tab, như kho trên máy).
// Bất biến (phien-code.md §6), mỗi bất biến một ca:
//   B10-1 tạo Truyện, Chương, gõ, chờ nhịp lưu; tải lại và mở lại app đều vào đúng Doc và vị trí;
//   B10-2 rời Studio trước nhịp lưu vẫn chốt: chữ còn khi mở lại Chương;
//   B10-3 khởi động không có điểm Viết tiếp thì vào Thư viện và báo lượt thiếu ngữ cảnh.
// Bất biến kết phiên (17 §5.2, duyệt vòng 1 #81), chạy với móc lỗi/giữ lệnh của bộ lệnh mẫu:
//   B10-4 cổng kết phiên chờ lượt chốt: chưa có kết quả thì chưa rời Doc, vùng viết khóa (C2, C8);
//   B10-5 lưu lỗi có thể thử: hủy việc rời Doc, mở lại vùng viết, giữ chữ, hiện lỗi (C1);
//   B10-6 phiên chỉ xem không đổi đích Viết tiếp cấp không gian (C3);
//   B10-7 vị trí trong điểm Viết tiếp thuộc revision đã lưu (C4);
//   B10-8 đọc điểm lỗi lúc khởi động (mọi mã) thì hiện lỗi kèm nút đọc lại (C5, R2-04);
//   B10-9 ghi điểm lỗi có thể thử thì gửi lại cùng `op_id` (C5);
//   B10-10 cửa sổ đang đóng (chờ mẫu SD-02) không nhận điều hướng, không mở Doc khác (bất biến 7, R3-01).
// Yêu cầu đóng có mã thế hệ (phiếu P-B13, 17 §5.2 bất biến 7):
//   B13-1 đúng chuỗi R4-01 của duyệt vòng 4 #81: sau Tiếp tục viết, mẫu SD-02 trả về không hủy cửa sổ, B được lưu;
//   B13-2 yêu cầu đóng khi hộp xác nhận đang mở chỉ đưa focus về hộp, không có lượt chờ mới.
// Sự kiện đóng cửa sổ chỉ có trong Tauri: B10-10, B13-1, B13-2 gọi cùng đường đóng qua móc dev; các ca còn lại của đường đóng
// (C1, C7, C8, bridge mô phỏng) ở writing-session.test.js.
const SAMPLE_KEY = "lilikan.sample";
// Lỗi đặt trước cho lần tải trang kế (móc chỉ có khi chạy dev, xem sample-commands.ts).
const FAULTS_KEY = "lilikan.sample.faults";

test.beforeEach(async ({ page }) => {
  await page.addInitScript((key) => {
    window.lilikanSample = {
      faults: JSON.parse(sessionStorage.getItem(key) ?? "[]"),
      held: [],
      calls: [],
    };
    sessionStorage.removeItem(key);
  }, FAULTS_KEY);
});

const addFault = (page, fault) =>
  page.evaluate((item) => window.lilikanSample.faults.push(item), fault);
const heldCount = (page) =>
  page.evaluate(() => window.lilikanSample.held.length);
const releaseHeld = (page) =>
  page.evaluate(() => window.lilikanSample.held.shift()());
const calls = async (page, command) => {
  const sent = await page.evaluate(
    (name) =>
      window.lilikanSample.calls
        .filter((call) => call.command === name)
        .map((call) => call.req),
    command,
  );
  return command === "edDocOpen"
    ? sent.filter((req) => !isWorkingProbe(req))
    : sent;
};
const pageTitle = (page) => page.getByRole("heading", { level: 1 });

const sampleState = (page) =>
  page.evaluate((key) => JSON.parse(sessionStorage.getItem(key)), SAMPLE_KEY);
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const saveStatus = (page) => page.locator("[data-status-save]");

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
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Truyện chưa đặt tên",
  );
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Chương chưa đặt tên",
  );
  await expect(editor(page)).toBeFocused();
}

// Nghiệm thu P-B16, ca 7: ép Chromium sập khi lượt lưu đang bị giữ trước lõi.
test("B16-7 a new page opens the durable revision without sending the held text", async ({
  page,
}) => {
  await createChapter(page);
  await freezePageClock(page);
  const ipc = sampleIpc(page.evaluate.bind(page));
  const durableText = "Bản đã ghi bền";
  const heldText = " Bản đang gửi";
  await page.keyboard.type(durableText);
  await page.clock.runFor(PARAMS.luu.tu_luu_lang);
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await expect
    .poll(async () => (await sampleState(page)).space_point)
    .not.toBeNull();
  const { space_point: durable } = await sampleState(page);

  const nextSave = (await calls(page, "edDocSave")).length + 1;
  await ipc.hold("edDocSave", nextSave);
  await page.keyboard.type(heldText);
  await page.clock.runFor(PARAMS.luu.tu_luu_lang);
  await expect
    .poll(() => ipc.held())
    .toEqual([{ command: "edDocSave", callNumber: nextSave }]);
  const [heldSave] = (await calls(page, "edDocSave")).slice(-1);
  expect(JSON.stringify(heldSave.content)).toContain(heldText);
  expect(
    (await sampleState(page)).docs[durable.target.doc_id].revision_id,
  ).toBe(durable.revision_id);

  const url = page.url();
  const stored = await page.evaluate(
    (key) => sessionStorage.getItem(key),
    SAMPLE_KEY,
  );
  const renderer = await page.context().newCDPSession(page);
  // Mở renderer thay thế từ tín hiệu sập. Chỉ mang theo kho mẫu đã ghi vào Storage.
  const recovery = page.waitForEvent("crash").then(async () => {
    const replacement = await page.context().newPage();
    await replacement.addInitScript(
      ({ key, stored }) => {
        sessionStorage.setItem(key, stored);
        window.lilikanSample = { faults: [], held: [], calls: [] };
      },
      { key: SAMPLE_KEY, stored },
    );
    await replacement.goto(url);
    return replacement;
  });
  void renderer.send("Page.crash").catch(() => undefined);
  const replacement = await recovery;
  // Đồng hồ P-B19 dùng chung cho context. Bỏ trang đã sập trước khi tiến giờ.
  await page.close();
  await expect(editor(replacement)).toHaveText(durableText);
  await expect.poll(() => calls(replacement, "edDocOpen")).toHaveLength(1);
  await replacement.clock.runFor(
    PARAMS.luu.cho_ket_qua_toi_da * (1 + PARAMS.luu.gui_lai_toi_da),
  );
  expect(
    (await calls(replacement, "edDocSave")).filter(
      (request) =>
        request.op_id === heldSave.op_id ||
        JSON.stringify(request.content).includes(heldText),
    ),
  ).toEqual([]);
  expect(
    (await sampleState(replacement)).docs[durable.target.doc_id].revision_id,
  ).toBe(durable.revision_id);
});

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
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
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
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Chương chưa đặt tên",
  );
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
  await expect(saveStatus(page)).toHaveText("Đang sửa");
  // Rời Studio ngay: cổng kết phiên chốt chữ dù chưa tới `[luu] tu_luu_lang`.
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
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

// Nghiệm thu P-C10: mốc HP-01 dành cho Thư viện lúc khởi động.
test("P-C10 does not mark Library readiness when startup resumed writing", async ({
  page,
}) => {
  await createChapter(page);
  await page.keyboard.type("Viết tiếp");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await expect
    .poll(async () => (await sampleState(page)).space_point)
    .not.toBeNull();

  await page.goto("/");
  await expect(editor(page)).toHaveText("Viết tiếp");
  await page
    .getByRole("navigation", { name: "Điều hướng chính" })
    .getByRole("link", { name: "Thư viện" })
    .click();
  await expect(
    page.getByRole("link", { name: /^Truyện chưa đặt tên/ }),
  ).toBeVisible();
  expect(
    (await calls(page, "cfgDiagMark")).filter(
      ({ observation }) => observation.mark === "library_ready",
    ),
  ).toHaveLength(0);
});

test("B10-4 changing chapters waits for the closing save and locks the editor meanwhile", async ({
  page,
}) => {
  await createChapter(page);
  const destinationHash = new URL(page.url()).hash;
  const [destinationOpen] = await calls(page, "edDocOpen");
  // Ghi nội dung ở B để lượt Thêm tiếp theo tạo Doc khác theo P-A29.
  await page.keyboard.type("Chương B");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(editor(page)).toBeFocused();
  const initialOpens = await calls(page, "edDocOpen");
  expect(initialOpens).toHaveLength(2);
  expect(initialOpens[1].doc_id).not.toBe(destinationOpen.doc_id);

  const ipc = sampleIpc(page.evaluate.bind(page));
  await freezePageClock(page);
  await page.keyboard.type("Chương A");
  const closeSave = (await calls(page, "edDocSave")).length + 1;
  await ipc.hold("edDocSave", closeSave);
  await page.evaluate((hash) => {
    location.hash = hash;
  }, destinationHash);
  await expect
    .poll(() => ipc.held())
    .toEqual([{ command: "edDocSave", callNumber: closeSave }]);

  // Đã yêu cầu mở Doc B nhưng cổng kết phiên vẫn đang chờ lượt lưu của A.
  expect(await calls(page, "edDocOpen")).toHaveLength(2);
  await expect(pageTitle(page)).toHaveText("Chương chưa đặt tên");
  await expect(editor(page)).toHaveAttribute("contenteditable", "false");
  await editor(page).focus();
  await page.keyboard.type(" gõ lúc chốt");
  await expect(editor(page)).toHaveText("Chương A");
  expect(await calls(page, "edDocOpen")).toHaveLength(2);

  await ipc.release("edDocSave", closeSave);
  await expect
    .poll(async () => (await calls(page, "edDocOpen")).length)
    .toBe(3);
  const opens = await calls(page, "edDocOpen");
  expect(opens[2].doc_id).toBe(destinationOpen.doc_id);

  const state = await sampleState(page);
  const texts = Object.values(state.docs).map((doc) =>
    JSON.stringify(doc.content),
  );
  expect(texts.some((text) => text.includes("Chương A"))).toBe(true);
  expect(texts.some((text) => text.includes("gõ lúc chốt"))).toBe(false);
});

test("B10-5 a retryable save error keeps the author in the doc with the text", async ({
  page,
}) => {
  await createChapter(page);
  await page.keyboard.type("Giữ lại");
  await addFault(page, {
    command: "edDocSave",
    match: { save_kind: "auto" },
    code: "db.busy",
  });
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(page.getByText("Kho đang bận")).toBeVisible();
  await expect(pageTitle(page)).toHaveText("Chương chưa đặt tên");
  await expect(editor(page)).toHaveAttribute("contenteditable", "true");
  await editor(page).click();
  await page.keyboard.press("End");
  await page.keyboard.type(" nữa");

  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(pageTitle(page)).toHaveText("Thư viện");
  // Lượt lỗi được gửi lại nguyên văn, cùng `op_id`, trước lượt mới (MHT-06).
  const saves = await calls(page, "edDocSave");
  expect(saves.map((req) => req.save_kind)).toEqual([
    "auto",
    "auto",
    "session_end",
  ]);
  expect(saves[1].op_id).toBe(saves[0].op_id);
  await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
  await page.getByRole("link", { name: "Chương chưa đặt tên" }).click();
  await expect(editor(page)).toHaveText("Giữ lại nữa");
});

test("B10-6 a chapter only viewed does not take over the space resume point", async ({
  page,
}) => {
  await createChapter(page);
  const chapterA = page.url();
  await page.keyboard.type("Đã viết ở A");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(editor(page)).toBeFocused();
  expect(page.url()).not.toBe(chapterA);
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(pageTitle(page)).toHaveText("Thư viện");
  // Khôi phục tab (P-E68) mở lại Chương đang mở lúc đóng; tắt đi để chỉ còn điểm Viết tiếp quyết định nơi mở.
  await page.evaluate(() =>
    sessionStorage.setItem(
      JSON.stringify([
        "lilikan.sample",
        "D:\\Viết\\Kho Lilikan",
        "ed.restore_tabs",
      ]),
      "false",
    ),
  );

  await page.goto("/");
  await expect(editor(page)).toHaveText("Đã viết ở A");
  expect(page.url()).toBe(chapterA);
});

test("B10-7 the resume caret belongs to the saved revision", async ({
  page,
}) => {
  await createChapter(page);
  for (let index = 0; index < 2; index += 1) {
    await addFault(page, {
      command: "edDocSave",
      match: { save_kind: "auto" },
      hold: true,
    });
  }
  await page.keyboard.type("Đoạn đầu");
  await expect.poll(() => heldCount(page)).toBe(1);
  await page.keyboard.press("Enter");
  await page.keyboard.type("Đoạn chưa lưu");
  await releaseHeld(page);
  await expect
    .poll(async () => (await sampleState(page)).space_point)
    .not.toBeNull();
  const state = await sampleState(page);
  const point = state.space_point;
  const doc = state.docs[point.target.doc_id];
  expect(doc.revision_id).toBe(point.revision_id);
  const ids = doc.content.content.map((block) => block.attrs?.id);
  expect(ids).toContain(point.caret.paragraph_id);
});

test("B10-8 a failed startup read shows the error with retry", async ({
  page,
}) => {
  await createChapter(page);
  const studioUrl = page.url();
  await page.keyboard.type("Có điểm");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await expect
    .poll(async () => (await sampleState(page)).space_point)
    .not.toBeNull();

  await page.evaluate(
    ([key, faults]) => sessionStorage.setItem(key, JSON.stringify(faults)),
    // Lỗi IPC chuẩn hóa thành `internal.bug` (`retry = false`): đọc lại vẫn được, vì đọc không phải mutation (R2-04).
    [FAULTS_KEY, [{ command: "edResumeGet", code: "internal.bug" }]],
  );
  await page.goto("/");
  await expect(page.getByRole("button", { name: "Thử lại" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Thư viện" })).toHaveCount(0);
  await page.getByRole("button", { name: "Thử lại" }).click();
  await expect(editor(page)).toHaveText("Có điểm");
  expect(page.url()).toBe(studioUrl);
});

// Nghiệm thu P-G40: đọc điểm Viết tiếp lỗi thì vẫn vào được Thư viện, điểm cũ không mất.
test.describe("P-G40 resume read keeps failing", () => {
  const readFault = { command: "edResumeGet", code: "db.integrity" };
  const readAgain = (page) => page.getByRole("button", { name: "Thử lại" });
  const openLibrary = (page) =>
    page.getByRole("button", { name: "Mở Thư viện" });

  async function restartWith(page, faults, url = "/") {
    await page.evaluate(
      ([key, items]) => sessionStorage.setItem(key, JSON.stringify(items)),
      [FAULTS_KEY, faults],
    );
    await page.goto(url);
    await expect(readAgain(page)).toBeVisible();
  }

  async function writeOneChapter(page) {
    await createChapter(page);
    await page.keyboard.type("Có điểm");
    await expect(saveStatus(page)).toHaveText(/đã lưu/i);
    await expect
      .poll(async () => (await sampleState(page)).space_point)
      .not.toBeNull();
    return (await sampleState(page)).space_point;
  }

  test("cases 3, 4, 6: the library, stories and settings stay usable and the point is kept", async ({
    page,
  }) => {
    const point = await writeOneChapter(page);
    // Màn khởi động, bấm Đọc lại, rồi thẻ Viết tiếp ở Thư viện: lượt đọc nào cũng lỗi.
    await restartWith(page, Array(3).fill(readFault));
    const alert = page.getByRole("alert");
    await expect(alert).toBeVisible();
    const message = await alert.innerText();
    await readAgain(page).click();
    await expect(readAgain(page)).toBeVisible();
    await openLibrary(page).click();
    await expect(pageTitle(page)).toHaveText("Thư viện");
    await expect(page.getByRole("alert")).toContainText(message.split("\n")[0]);
    expect((await sampleState(page)).space_point).toEqual(point);

    await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
    await page.getByRole("button", { name: "Chương mới" }).click();
    await expect(editor(page)).toBeFocused();
    await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
    await expect(pageTitle(page)).toHaveText("Cài đặt");
  });

  test("case 7: a read-only vault opens the library the same way", async ({
    page,
  }) => {
    const point = await writeOneChapter(page);
    await restartWith(page, Array(2).fill(readFault), "/?vault=read-only");
    const alert = page.getByRole("alert");
    const message = await alert.innerText();
    await openLibrary(page).click();
    await expect(pageTitle(page)).toHaveText("Thư viện");
    await expect(alert).toContainText(message.split("\n")[0]);
    expect((await sampleState(page)).space_point).toEqual(point);

    await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
    await expect(pageTitle(page)).toHaveText("Truyện chưa đặt tên");
    await expect(
      page.getByRole("button", { name: "Chương mới" }),
    ).toBeDisabled();
    await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
    await expect(pageTitle(page)).toHaveText("Cài đặt");
  });

  test("case 6: the next start reads the same point again", async ({
    page,
  }) => {
    const point = await writeOneChapter(page);
    const studioUrl = page.url();
    await restartWith(page, Array(2).fill(readFault));
    await openLibrary(page).click();
    await expect(pageTitle(page)).toHaveText("Thư viện");
    await restartWith(page, [readFault]);
    expect((await sampleState(page)).space_point).toEqual(point);
    await readAgain(page).click();
    await expect(editor(page)).toHaveText("Có điểm");
    expect(page.url()).toBe(studioUrl);
  });

  // P-F28: tải lại ở Cài đặt thì ở yên đó, không đọc điểm; chỉ thẻ Viết tiếp ở Thư viện mới báo lỗi.
  test("case 4: settings reloads in place and the library still opens", async ({
    page,
  }) => {
    await writeOneChapter(page);
    await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
    await expect(pageTitle(page)).toHaveText("Cài đặt");
    await page.evaluate(
      ([key, items]) => sessionStorage.setItem(key, JSON.stringify(items)),
      [
        FAULTS_KEY,
        [
          { command: "cfgIncidentGet", patch: { reloaded: 1 } },
          readFault,
          readFault,
        ],
      ],
    );
    await page.reload();
    await expect(pageTitle(page)).toHaveText("Cài đặt");
    await expect(openLibrary(page)).toHaveCount(0);
    await page.getByRole("link", { name: "Thư viện", exact: true }).click();
    await expect(pageTitle(page)).toHaveText("Thư viện");
    await expect(page.getByRole("alert")).toBeVisible();
  });

  test("case 5: a busy vault only needs another read", async ({ page }) => {
    await writeOneChapter(page);
    await restartWith(page, [{ command: "edResumeGet", code: "db.busy" }]);
    await readAgain(page).click();
    await expect(editor(page)).toHaveText("Có điểm");
  });

  for (const width of [1100, 1440])
    test(
      `case 3: both buttons fit and answer the keyboard at ${width} px`,
      { tag: width === 1100 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 800 });
        await writeOneChapter(page);
        await restartWith(page, Array(2).fill(readFault));
        const [library, again] = [
          await openLibrary(page).boundingBox(),
          await readAgain(page).boundingBox(),
        ];
        // Cùng một hàng, nút chính đứng sau, không chồng nhau, không tràn cửa sổ.
        expect(library.y).toBe(again.y);
        expect(library.x + library.width).toBeLessThan(again.x);
        expect(again.x + again.width).toBeLessThanOrEqual(width);
        expect(
          await page.evaluate(
            () =>
              document.documentElement.scrollWidth <=
              document.documentElement.clientWidth,
          ),
        ).toBe(true);

        await openLibrary(page).focus();
        await page.keyboard.press("Tab");
        await expect(readAgain(page)).toBeFocused();
        await page.keyboard.press("Shift+Tab");
        await page.keyboard.press("Enter");
        await expect(pageTitle(page)).toHaveText("Thư viện");
      },
    );
});

test("B10-9 a retryable resume write is resent with the same op_id", async ({
  page,
}) => {
  await createChapter(page);
  await page.keyboard.type("Chương A");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(editor(page)).toBeFocused();
  const chapterB = page.url();
  await page.keyboard.type("Chương B");
  await addFault(page, {
    command: "edResumeSet",
    match: { scope: { kind: "space" } },
    code: "db.busy",
  });
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(pageTitle(page)).toHaveText("Thư viện");
  const spaces = (await calls(page, "edResumeSet")).filter(
    (req) => req.scope.kind === "space",
  );
  expect(spaces.at(-1).op_id).toBe(spaces.at(-2).op_id);

  await page.goto("/");
  await expect(editor(page)).toHaveText("Chương B");
  expect(page.url()).toBe(chapterB);
});

test("B10-10 while the window is closing, the author cannot open another chapter", async ({
  page,
}) => {
  await createChapter(page);
  const chapterA = page.url();
  await page.keyboard.type("Chương A");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await expect
    .poll(async () => (await sampleState(page)).space_point)
    .not.toBeNull();
  // Mở lại app: Viết tiếp vào A, mẫu SD-02 chờ hành động có ích đầu.
  await page.goto("/");
  await expect(editor(page)).toBeFocused();
  await expect
    .poll(async () =>
      (await sampleState(page)).diagnostics.map((req) => req.observation.mark),
    )
    .toContain("resume_editable");
  await addFault(page, { command: "cfgDiagMark", hold: true });
  await page.keyboard.type("!");
  await expect.poll(() => heldCount(page)).toBe(1);

  await page.evaluate(() => {
    window.lilikanClosed = null;
    void window.lilikanSample.requestClose().then((value) => {
      window.lilikanClosed = value;
    });
  });
  // Phiên A đã chốt và ghi điểm; cửa sổ còn chờ phản hồi mẫu SD-02.
  await expect
    .poll(() =>
      page.evaluate(() =>
        window.lilikanSample.calls.some(
          (call) =>
            call.command === "edResumeSet" &&
            call.req.scope.kind === "space" &&
            call.done,
        ),
      ),
    )
    .toBe(true);
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  // Địa chỉ đổi khi bấm rồi được trả lại: chờ trình xử lý hashchange.
  await expect(page).toHaveURL(chapterA);
  await expect(pageTitle(page)).toHaveText("Chương chưa đặt tên");
  await expect(editor(page)).toHaveAttribute("contenteditable", "false");
  expect(await calls(page, "edDocOpen")).toHaveLength(1);
  expect(await page.evaluate(() => window.lilikanClosed)).toBeNull();

  await releaseHeld(page);
  await expect.poll(() => page.evaluate(() => window.lilikanClosed)).toBe(true);
});

// Gọi đường đóng cửa sổ qua móc dev; kết quả lần thứ `index` ghi vào `window.lilikanCloses`.
const requestClose = (page, index) =>
  page.evaluate((slot) => {
    window.lilikanCloses ??= [];
    window.lilikanCloses[slot] = null;
    void window.lilikanSample.requestClose().then((value) => {
      window.lilikanCloses[slot] = value;
    });
  }, index);
const closeResult = (page, index) =>
  page.evaluate((slot) => window.lilikanCloses[slot], index);
// Focus đang nằm trong hộp xác nhận đóng.
const focusInDialog = (page) =>
  page.evaluate(() => Boolean(document.activeElement?.closest("dialog[open]")));
// Trạng thái lưu ở thanh Studio; hộp báo lỗi lưu cũng có vai `status`.
const studioSaved = (page) =>
  page.locator("[data-status-save]").filter({ hasText: /đã lưu/i });
const closeDialog = (page) =>
  page.getByRole("dialog", {
    name: /^(Chưa lưu được|Đã lưu xong) phần đang viết$/,
  });

// Mở lại app vào A bằng Viết tiếp, gõ để phát mẫu SD-02 và giữ phản hồi mẫu; lần đóng đầu nhận `db.busy`
// khi lưu, lần đóng thứ hai mở hộp xác nhận.
async function openCloseQuestion(page) {
  await createChapter(page);
  await page.keyboard.type("Chương A");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await expect
    .poll(async () => (await sampleState(page)).space_point)
    .not.toBeNull();
  await page.goto("/");
  await expect(editor(page)).toBeFocused();
  await expect
    .poll(async () =>
      (await sampleState(page)).diagnostics.map((req) => req.observation.mark),
    )
    .toContain("resume_editable");
  await addFault(page, { command: "cfgDiagMark", hold: true });
  await addFault(page, {
    command: "edDocSave",
    match: { save_kind: "auto" },
    code: "db.busy",
  });
  await page.keyboard.type("!");
  await expect.poll(() => heldCount(page)).toBe(1);

  await requestClose(page, 0);
  await expect.poll(() => closeResult(page, 0)).toBe(false);
  await expect(page.getByText("Kho đang bận")).toBeVisible();
  await requestClose(page, 1);
  await expect.poll(() => closeResult(page, 1)).toBe(false);
  await expect(closeDialog(page)).toBeVisible();
}

// Nghiệm thu P-B13: đúng chuỗi R4-01 (duyệt vòng 4 #81).
test("B13-1 keeping writing cancels a pending close; doc B is still saved", async ({
  page,
}) => {
  await openCloseQuestion(page);
  // Tự lưu gửi lại và thành công trong lúc hộp xác nhận còn mở (hẹn sau `thu_lai_khi_loi_dau`, P-E93).
  await expect(studioSaved(page)).toBeVisible({
    timeout: PARAMS.luu.thu_lai_khi_loi_dau + 5000,
  });
  await expect(closeDialog(page)).toBeVisible();
  // Lần đóng thứ ba khi hộp đang mở.
  await requestClose(page, 2);
  await page.getByRole("button", { name: "Tiếp tục viết" }).click();
  await expect(closeDialog(page)).toBeHidden();

  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect(pageTitle(page)).toHaveText("Thư viện");
  await page.getByRole("link", { name: /^Truyện chưa đặt tên/ }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(pageTitle(page)).toHaveText("Chương chưa đặt tên");
  await expect(editor(page)).toBeFocused();
  await page.keyboard.type("Chương B");
  // Phản hồi SD-02 về trước nhịp tự lưu của B.
  await releaseHeld(page);

  // Yêu cầu đóng thứ ba không hủy cửa sổ; B được tự lưu theo nhịp.
  await expect.poll(() => closeResult(page, 2)).toBe(false);
  await expect(studioSaved(page)).toBeVisible();
  await expect(editor(page)).toHaveAttribute("contenteditable", "true");
  const state = await sampleState(page);
  const texts = Object.values(state.docs).map((doc) =>
    JSON.stringify(doc.content),
  );
  expect(texts.some((text) => text.includes("Chương B"))).toBe(true);
});

// Nghiệm thu P-B13: yêu cầu đóng khi hộp xác nhận đang mở chỉ đưa focus về hộp.
test("B13-2 a close request while the close question is open only focuses the question", async ({
  page,
}) => {
  await openCloseQuestion(page);
  const saves = (await calls(page, "edDocSave")).length;
  const marks = (await calls(page, "cfgDiagMark")).length;
  await page.evaluate(() => {
    if (document.activeElement instanceof HTMLElement) {
      document.activeElement.blur();
    }
  });
  expect(await focusInDialog(page)).toBe(false);

  await requestClose(page, 2);
  await expect.poll(() => closeResult(page, 2)).toBe(false);
  expect(await focusInDialog(page)).toBe(true);
  // Không có lượt chờ mới: không chốt, không gửi mẫu; mẫu đang giữ vẫn là mẫu cũ.
  expect(await calls(page, "edDocSave")).toHaveLength(saves);
  expect(await calls(page, "cfgDiagMark")).toHaveLength(marks);
  expect(await heldCount(page)).toBe(1);
  await expect(editor(page)).toHaveAttribute("contenteditable", "false");
});

// Nghiệm thu P-B17, ca 3: tín hiệu từ adapter chỉ đưa focus về hộp đóng đang mở.
test("B17-3 reopening focuses the existing close question without restarting close", async ({
  page,
}) => {
  await openCloseQuestion(page);
  const saves = await calls(page, "edDocSave");
  await page.evaluate(() => document.activeElement?.blur());
  expect(await focusInDialog(page)).toBe(false);

  await page.evaluate(() =>
    window.dispatchEvent(new Event("lilikan://window-activation")),
  );
  await expect.poll(() => focusInDialog(page)).toBe(true);
  await expect(closeDialog(page)).toBeVisible();
  expect(await calls(page, "edDocSave")).toEqual(saves);
  expect(await heldCount(page)).toBe(1);
});

// Nghiệm thu P-B17, ca 5: cùng mã lỗi từ adapter vẫn hiện câu đã chốt.
// Hồi quy, xanh trên mã cũ.
test("B17-5 a vault locked by another program keeps the catalog message", async ({
  page,
}) => {
  await page.goto("/");
  await page.evaluate(
    (key) =>
      sessionStorage.setItem(
        key,
        JSON.stringify([{ command: "vaultOpen", code: "vault.locked" }]),
      ),
    FAULTS_KEY,
  );
  await page.reload();
  await expect(
    page.getByText("Kho đang bị một chương trình khác giữ."),
  ).toBeVisible();
});

// Phiếu P-B18: một từ đang soạn qua IME (chưa báo cho phiên) mà nhịp tự lưu rơi vào. Bản lưu chưa có từ đó, nên
// điểm Viết tiếp phải mang vị trí chụp cùng bản lưu, không phải vị trí sau từ đang soạn. Mở lại app thay cho ngắt
// tiến trình: bộ lệnh mẫu giữ dữ liệu trong sessionStorage như kho trên máy (chủ dự án, xác nhận kế hoạch).
async function composeAcrossAutosave(page, { place, typed, composing }) {
  await createChapter(page);
  await page.keyboard.type("Mưa đầu mùa.");
  await page.keyboard.press("Enter");
  await page.keyboard.type("Gió chướng về.");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await expect
    .poll(async () => (await sampleState(page)).space_point?.caret ?? null)
    .not.toBeNull();
  const before = (await sampleState(page)).space_point.revision_id;

  await place(page);
  // Chữ gõ thường hẹn nhịp tự lưu; từ đang soạn giữ qua nhịp đó.
  await page.keyboard.type(typed);
  const expected = await caretInPage(page);
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.imeSetComposition", {
    text: composing,
    selectionStart: composing.length,
    selectionEnd: composing.length,
  });
  await expect
    .poll(async () => (await sampleState(page)).space_point.revision_id)
    .not.toBe(before);

  const state = await sampleState(page);
  const point = state.space_point;
  const doc = state.docs[point.target.doc_id];
  expect(doc.revision_id).toBe(point.revision_id);
  const block = doc.content.content.find(
    (node) => node.attrs?.id === point.caret.paragraph_id,
  );
  const text = (block.content ?? []).map((node) => node.text).join("");
  expect(text).toBe(expected.text);
  expect(point.caret.offset).toBe(expected.offset);

  // Ngắt giữa lúc soạn rồi mở lại app: từ đang soạn mất, con trỏ ở đúng chỗ đã lưu.
  await page.goto("/");
  await expect(pageTitle(page)).toHaveText("Chương chưa đặt tên");
  await expect(editor(page)).toBeFocused();
  expect(await caretInPage(page)).toEqual(expected);
  await page.keyboard.type("!");
  await expect
    .poll(async () =>
      (await sampleState(page)).diagnostics
        .map((req) => req.observation)
        .filter(
          (item) => item.kind === "resume" && item.result !== "missing_context",
        )
        .map((item) => `${item.entry}.${item.result}`),
    )
    .toEqual(["automatic.right_doc_right_position"]);
}

test("B18-1 a word composed in the middle of a paragraph above across the autosave tick is not in the resume caret", async ({
  page,
}) => {
  await composeAcrossAutosave(page, {
    place: async (target) => {
      await target.keyboard.press("ArrowUp");
      await target.keyboard.press("Home");
      for (let step = 0; step < 4; step += 1) {
        await target.keyboard.press("ArrowRight");
      }
    },
    typed: "x ",
    composing: "rào",
  });
});

test("B18-2 a word composed at the end of a paragraph across the autosave tick is not in the resume caret", async ({
  page,
}) => {
  await composeAcrossAutosave(page, {
    place: async () => undefined,
    typed: " Trời",
    composing: "người",
  });
});

// Duyệt vòng 1 #106 (P-B18). Điểm đã ghi bền (cấp Doc và không gian) đọc thẳng từ kho mẫu.
const storedPoints = async (page) => {
  const state = await sampleState(page);
  return {
    doc: Object.values(state.doc_points).map((point) => point.caret),
    space: state.space_point?.caret ?? null,
  };
};
const resumeResults = async (page) =>
  (await sampleState(page)).diagnostics
    .map((req) => req.observation)
    .filter(
      (item) => item.kind === "resume" && item.result !== "missing_context",
    )
    .map((item) => `${item.entry}.${item.result}`);

// Mở lại app thay cho ngắt tiến trình, rồi kiểm con trỏ và kết quả SD-02 sau hành động có ích đầu.
async function reopenAt(page, expected, result = "right_doc_right_position") {
  await page.goto("/");
  await expect(pageTitle(page)).toHaveText("Chương chưa đặt tên");
  await expect(editor(page)).toBeFocused();
  expect(await caretInPage(page)).toEqual(expected);
  await page.keyboard.type("!");
  await expect.poll(() => resumeResults(page)).toEqual([`automatic.${result}`]);
}

// Phiếu P-G63, Phần 2, ca 9: điểm Viết tiếp giữ nguyên đoạn khi chừa một dòng trống phía trên.
test("P-G63 case 9: the resume point stays on the sentence after Enter before it", async ({
  page,
}) => {
  await createChapter(page);
  await page.keyboard.type("Hạnh bước lên cầu.");
  const point = async () => (await sampleState(page)).space_point ?? null;
  await expect.poll(async () => (await point())?.caret?.offset).toBe(18);
  const before = await point();
  await page.keyboard.press("Home");
  await expect.poll(async () => (await caretInPage(page)).offset).toBe(0);
  await page.keyboard.press("Enter");
  await expect
    .poll(async () => (await point()).revision_id)
    .not.toBe(before.revision_id);
  expect((await point()).caret).toMatchObject({
    paragraph_id: before.caret.paragraph_id,
    offset: 0,
  });
  await reopenAt(page, { text: "Hạnh bước lên cầu.", offset: 0 });
});

// C1: xóa đoạn trống làm vị trí tuyệt đối giữ nguyên (không có `selectionUpdate`), rồi soạn IME qua nhịp lưu.
test("B18-3 deleting an empty paragraph then composing records the caret in the paragraph that remains", async ({
  page,
}) => {
  await createChapter(page);
  await page.keyboard.press("Enter");
  await page.keyboard.type("Second");
  await expect(saveStatus(page)).toHaveText(/đã lưu/i);
  await expect
    .poll(async () => (await sampleState(page)).space_point?.caret ?? null)
    .not.toBeNull();
  const before = (await sampleState(page)).space_point.revision_id;

  await page.keyboard.press("Control+Home");
  await page.keyboard.press("Delete");
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.imeSetComposition", {
    text: "a",
    selectionStart: 1,
    selectionEnd: 1,
  });
  await page.keyboard.press("ArrowLeft");
  await expect
    .poll(async () => (await sampleState(page)).space_point.revision_id)
    .not.toBe(before);

  const state = await sampleState(page);
  const doc = state.docs[state.space_point.target.doc_id];
  expect(doc.revision_id).toBe(state.space_point.revision_id);
  const ids = doc.content.content.map((block) => block.attrs.id);
  expect(ids).toHaveLength(1);
  const caret = { paragraph_id: ids[0], offset: 0 };
  expect(await storedPoints(page)).toEqual({ doc: [caret], space: caret });
  await reopenAt(page, { text: "Second", offset: 0 });
});

// C2: bấm vào vùng viết đã khóa khi lượt chốt đang chờ; vị trí của lượt chốt giữ nguyên.
test("B18-4 a click while the closing save is in flight does not move the resume caret", async ({
  page,
}) => {
  await createChapter(page);
  await page.keyboard.type("Mua dau mua.");
  await addFault(page, {
    command: "edDocSave",
    match: { save_kind: "auto" },
    hold: true,
  });
  await page.getByRole("link", { name: "Thư viện", exact: true }).click();
  await expect.poll(() => heldCount(page)).toBe(1);
  await expect(editor(page)).toHaveAttribute("contenteditable", "false");
  const box = await page.evaluate(() => {
    const text = document.querySelector(".ProseMirror p").firstChild;
    const range = document.createRange();
    range.setStart(text, 3);
    range.setEnd(text, 3);
    const rect = range.getBoundingClientRect();
    return { x: rect.left, y: rect.top + rect.height / 2 };
  });
  await page.mouse.click(box.x, box.y);
  await releaseHeld(page);
  await expect(pageTitle(page)).toHaveText("Thư viện");

  const points = await storedPoints(page);
  expect(points.doc.map((caret) => caret.offset)).toEqual([12]);
  expect(points.space.offset).toBe(12);
  await reopenAt(page, { text: "Mua dau mua.", offset: 12 });
});

// C3: cột cuối của Bảng ca. Sau lần lưu bền r5 (X), sửa theo hàng, soạn IME qua nhịp r6; lượt ghi điểm Doc của
// r6 bị `db.busy`, lượt gửi lại bị giữ; ngắt lúc đó. Điểm đã ghi bền vẫn là X, mở lại đúng X.
const lastColumnRows = [
  {
    name: "typing at the end of a paragraph",
    edit: async (page) => {
      await page.keyboard.type(" Gió");
    },
  },
  {
    name: "editing in the middle of a paragraph above",
    edit: async (page) => {
      await page.keyboard.press("Control+Home");
      await page.keyboard.press("End");
      await page.keyboard.press("ArrowLeft");
      await page.keyboard.type(" thu");
    },
  },
  {
    name: "Enter then typing in the new paragraph",
    edit: async (page) => {
      await page.keyboard.press("Enter");
      await page.keyboard.type("Gió");
    },
  },
];

for (const [index, row] of lastColumnRows.entries()) {
  test(`B18-${5 + index} ${row.name}, interrupted while the r6 point write is being resent`, async ({
    page,
  }) => {
    await createChapter(page);
    await page.keyboard.type("Mưa đầu mùa.");
    await page.keyboard.press("Enter");
    await page.keyboard.type("Gió chướng về.");
    await expect(saveStatus(page)).toHaveText(/đã lưu/i);
    await expect
      .poll(async () => (await sampleState(page)).space_point?.caret ?? null)
      .not.toBeNull();
    const x = (await sampleState(page)).space_point;
    const expected = await caretInPage(page);

    await addFault(page, { command: "edResumeSet", code: "db.busy" });
    await addFault(page, { command: "edResumeSet", hold: true });
    await row.edit(page);
    // Vị trí đi cùng bản r6 (chữ đã gõ, chưa có từ đang soạn).
    const paired = await caretInPage(page);
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Input.imeSetComposition", {
      text: "người",
      selectionStart: 5,
      selectionEnd: 5,
    });
    await expect.poll(() => heldCount(page)).toBe(1);

    const resent = await calls(page, "edResumeSet");
    const r6 = resent.slice(-2);
    expect(r6.map((req) => req.op_id)).toEqual([r6[0].op_id, r6[0].op_id]);
    expect(r6[0].point.revision_id).not.toBe(x.revision_id);
    expect(r6[1].point.caret).toEqual(r6[0].point.caret);
    expect(r6[0].point.caret.offset).toBe(paired.offset);
    const points = await storedPoints(page);
    expect(points.space).toEqual(x.caret);
    expect(points.doc).toEqual([x.caret]);
    // Mở lại: r6 đã lưu bền (từ đang soạn thì mất), con trỏ ở X trong đoạn của X theo r6.
    const state = await sampleState(page);
    const block = state.docs[x.target.doc_id].content.content.find(
      (node) => node.attrs.id === x.caret.paragraph_id,
    );
    const text = block.content.map((node) => node.text).join("");
    await reopenAt(page, { text, offset: expected.offset });
  });
}
