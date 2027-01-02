import { expect, test } from "@playwright/test";
import { pageTop } from "./support/page-scroll.js";

// Tab Mệnh đề trên dữ liệu mẫu (phiếu P-E21); điểm kết thúc và mẫu câu hỏi (phiếu P-E50).

const POT = "sample-proposition-pot";
const FENCE = "sample-proposition-fence";
const READ_ONLY = "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.";
const NO_MATCH = "Không có mệnh đề khớp câu lọc.";
const PENDING = "Bản mẫu chưa tính lượt này";
const LETTER = "Ai đang giữ lá thư cha Hạnh để lại?";
const VERDICTS = [
  "Biết",
  "Biết một phần",
  "Đúng, căn cứ sai",
  "Nghi, đúng",
  "Nghi, sai",
  "Nghi, chưa xác định",
  "Tin, chưa xác định",
  "Tin sai",
  "Tin sai, tin cứng",
  "Chưa rõ",
  "Không biết có câu hỏi",
];

const screen = (page) => page.locator("[data-propositions]");
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const rows = (page) => page.locator("[data-proposition]");
const row = (page, id) => page.locator(`[data-proposition="${id}"]`);
const questions = (page) => rows(page).locator("button.question");
const detail = (page) => page.locator("[data-proposition-detail]");
const board = (page) => page.locator("[data-answer-board]");
const person = (page, name) =>
  board(page).getByRole("rowheader").filter({ hasText: name });
const personButton = (page, name) => person(page, name).getByRole("button");
const line = (page, name) =>
  board(page)
    .getByRole("row")
    .filter({ has: page.getByRole("rowheader").filter({ hasText: name }) });
const cell = (page, name, turn) =>
  line(page, name).locator(`[data-cell="${turn}"]`);
const now = (page, name) => line(page, name).locator("[data-now]");
const turns = (page) => page.locator("[data-turn]");
const turnSwitch = (page, no) =>
  page.getByRole("switch", { name: `Tính lượt ${no} vào bảng`, exact: true });
const history = (page) => page.locator("[data-history]");
const dialog = (page) => page.getByRole("dialog", { name: /^Thêm/ });
const toast = (page) => page.locator("[data-toast]");
const finalChoice = (page, name) =>
  detail(page).getByRole("checkbox", {
    name: `Đáp án cuối: ${name}`,
    exact: true,
  });
// Chỉ còn một đáp án cuối: chọn đáp án này rồi bỏ các đáp án khác.
async function onlyFinal(page, name) {
  await finalChoice(page, name).check();
  for (const other of ["Anh thợ", "Dũng", "Lan", "Mẹ Dũng", "Minh"])
    if (other !== name && (await finalChoice(page, other).count()) > 0)
      await finalChoice(page, other).uncheck();
}

async function open(page, query = "") {
  await page.goto(`/#/p/propositions-sample${query ? `?${query}` : ""}`);
  await expect(screen(page)).toBeVisible();
}

const openPot = (page, query = "") =>
  open(page, `proposition=${POT}${query && `&${query}`}`);

async function choose(page, scope, name, option) {
  await scope.getByRole("combobox", { name, exact: true }).click();
  await page.getByRole("option", { name: option }).first().click();
}

async function pick(page, label, names) {
  const trigger = dialog(page).getByRole("button", {
    name: new RegExp(`^${label}:`),
  });
  await trigger.click();
  const panel = page.locator(`[data-picker-panel][aria-label="${label}"]`);
  for (const name of names) {
    await panel.getByRole("option", { name }).first().click();
  }
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(dialog(page)).toBeVisible();
}

async function addPrefilledTurn(page) {
  await button(detail(page), "Thêm lượt").click();
  await button(dialog(page), "Thêm lượt").click();
  await expect(dialog(page)).toBeHidden();
}

async function addPrefilledTurnAgain(page) {
  await button(detail(page), "Thêm lượt").click();
  await choose(page, dialog(page), "Cảnh", "22.3");
  await pick(page, "Người nói", ["Lan"]);
  // Độc giả đã chọn sẵn cùng phản ứng (P-F34).
  await pick(page, "Người nhận", ["Dũng"]);
  await dialog(page)
    .getByRole("radio", { name: "Tin", exact: true })
    .last()
    .check();
  await choose(page, dialog(page), "Đáp án", "Dũng");
  await button(dialog(page), "Thêm lượt").click();
  await expect(dialog(page)).toBeHidden();
}

async function create(page, question, answer) {
  await button(screen(page), "Thêm mệnh đề").click();
  await dialog(page).getByRole("textbox", { name: "Câu hỏi" }).fill(question);
  const field = dialog(page).getByRole("textbox", { name: "Thêm đáp án" });
  await field.fill(answer);
  await field.press("Enter");
  await button(dialog(page), "Tạo mệnh đề").click();
}

const closing = (page) => page.locator("[data-closing]");
const suggestion = (page) => closing(page).locator("[data-suggestion]");
const notice = (page) => closing(page).locator("[data-reopen-notice]");
const closeAs = (page, kind) => button(closing(page), `Đóng · ${kind}`);
const undo = (page) => button(toast(page), "Hoàn tác").click();
const placeAt = (page, scene) =>
  choose(page, closing(page), "Đóng tại cảnh", scene);
const openClosing = (page, id, query = "") =>
  open(page, `case=closing&proposition=sample-proposition-${id}${query}`);
const AFTER = "Sau điểm kết thúc, không tính";
const CHANGED = "Cần mở lại: đáp án cuối đã đổi sau khi đóng.";
const LOST =
  "Cần mở lại: chỗ đóng không còn trong truyện, nên mọi lượt lại được tính.";

const subjectPicker = (page) =>
  dialog(page).getByRole("button", { name: /^Gắn hồ sơ:/ });
const template = (page) =>
  dialog(page).getByRole("combobox", { name: "Mẫu câu hỏi", exact: true });
const questionBox = (page) =>
  dialog(page).getByRole("textbox", { name: "Câu hỏi" });
const answerTexts = (page) =>
  page.locator("[data-answers] li:not(.unknown) > span");

const composingEnter = (locator) =>
  locator.evaluate((element) =>
    element.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "Enter",
        keyCode: 229,
        isComposing: true,
        bubbles: true,
        cancelable: true,
      }),
    ),
  );

test.describe("reading", () => {
  test("filters, opens, explains one person and adds a proposition", async ({
    page,
  }) => {
    await open(page);
    await choose(page, screen(page), "Trạng thái", "đang mở");
    await choose(page, screen(page), "Người", "Lan");
    await expect(questions(page)).toHaveText([
      "Ai làm vỡ chậu cây?",
      "Ai làm đổ hàng rào công trình?",
      "Dũng có đá bóng trước hiên lúc chậu vỡ?",
      "Ai phải đền chậu?",
    ]);
    await questions(page).first().click();
    await expect(cell(page, "Ông lão", "sample-turn-pot-2")).toContainText(
      "Tin sai",
    );
    await personButton(page, "Ông lão").click();
    await expect(history(page).getByRole("listitem").first()).toHaveText(
      /20\.4\s*Tin sai: Dũng\s*nghe lời không thật của Anh thợ/,
    );
    await button(screen(page), "Danh sách mệnh đề").click();
    await create(page, "Ai cất chìa khóa cổng?", "Mẹ Dũng");
    await expect(detail(page).getByRole("heading", { level: 1 })).toHaveText(
      "Ai cất chìa khóa cổng?",
    );
  });

  test("the same path works with the keyboard alone", async ({ page }) => {
    await open(page);
    const filter = page.getByRole("combobox", { name: "Người", exact: true });
    await filter.focus();
    await page.keyboard.press("Enter");
    await page.keyboard.type("lan");
    await page.keyboard.press("Enter");
    await expect(filter).toContainText("Lan");
    await questions(page).first().focus();
    await page.keyboard.press("Enter");
    await expect(detail(page).getByRole("heading", { level: 1 })).toBeFocused();
    await personButton(page, "Dũng").first().focus();
    for (let step = 0; step < 4; step += 1) {
      await page.keyboard.press("ArrowDown");
    }
    await expect(personButton(page, "Ông lão")).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(history(page).getByRole("heading")).toBeFocused();
    await expect(history(page)).toContainText("nghe lời không thật");
    await page.keyboard.press("Escape");
    await expect(history(page)).toHaveCount(0);
    await expect(personButton(page, "Ông lão")).toBeFocused();
    await button(screen(page), "Danh sách mệnh đề").focus();
    await page.keyboard.press("Enter");
    await expect(questions(page).first()).toBeFocused();
    await button(screen(page), "Thêm mệnh đề").focus();
    await page.keyboard.press("Enter");
    await expect(
      dialog(page).getByRole("textbox", { name: "Câu hỏi" }),
    ).toBeFocused();
    await page.keyboard.type("Ai khóa cổng?");
    await dialog(page).getByRole("textbox", { name: "Thêm đáp án" }).focus();
    await page.keyboard.type("Lan");
    await page.keyboard.press("Enter");
    await expect(page.locator("[data-answers] li")).toHaveCount(2);
    await page.keyboard.press("Enter");
    await expect(detail(page).getByRole("heading", { level: 1 })).toHaveText(
      "Ai khóa cổng?",
    );
    await expect(detail(page).getByRole("heading", { level: 1 })).toBeFocused();
  });

  test("eleven labels differ by text and by sign", async ({ page }) => {
    const seen = new Map();
    const ids = [
      POT,
      FENCE,
      "sample-proposition-crush",
      "00000000-0000-0000-0000-00000000002a",
    ];
    for (const id of ids) {
      await open(page, `proposition=${id}`);
      const cells = board(page).locator("td[data-cell]");
      for (const [sign, label] of await cells.evaluateAll((items) =>
        items.map((item) => [
          item.querySelector(".sign").textContent.trim(),
          item.querySelector(".verdict").textContent.trim(),
        ]),
      )) {
        seen.set(label, sign);
      }
    }
    expect([...seen.keys()].sort()).toEqual([...VERDICTS].sort());
    expect(new Set(seen.values()).size).toBe(VERDICTS.length);
  });

  test("compact cells keep the sign and still read out in full", async ({
    page,
  }) => {
    await openPot(page);
    await detail(page).getByRole("radio", { name: "Gọn", exact: true }).check();
    const told = cell(page, "Ông lão", "sample-turn-pot-6");
    await expect(told.locator(".sign")).toHaveText(["✗", "≠"]);
    await expect(told.locator(".verdict")).toHaveCount(0);
    await expect(
      line(page, "Ông lão").getByRole("cell", {
        name: "Tin sai: Dũng. Ngoài mặt: Minh",
      }),
    ).toHaveCount(1);
    const box = await told.locator(".hidden").boundingBox();
    expect(box.width).toBeLessThanOrEqual(1);
  });

  test("turns of one scene share a heading, implied step has its own column", async ({
    page,
  }) => {
    await openPot(page);
    const scene = board(page).locator('[data-scene="22.2"]');
    await expect(scene).toHaveAttribute("colspan", "2");
    await expect(board(page).locator("[data-column]")).toHaveCount(7);
    await expect(cell(page, "Ông lão", "sample-turn-pot-6")).toContainText(
      "Ngoài mặt: Minh",
    );
    await expect(cell(page, "Ông lão", "sample-turn-pot-7")).toContainText(
      "Anh thợ",
    );
    await open(page, "proposition=sample-proposition-ball");
    await expect(board(page).locator('[data-scene="implied"]')).toHaveText(
      "Ngụ ý từ mệnh đề khác",
    );
    await expect(cell(page, "Mẹ Dũng", "implied")).toContainText("Tin sai");
  });

  test("picking a column shows everyone at that point", async ({ page }) => {
    await openPot(page);
    await expect(now(page, "Ông lão")).toContainText("Biết");
    await button(board(page), "Xem tại 20.4, Lượt 2 · Nói").click();
    await expect(now(page, "Ông lão")).toContainText("Tin sai");
    await expect(now(page, "Ông lão")).toContainText("từ 20.4");
    await page.keyboard.press("ArrowRight");
    await expect(
      button(board(page), "Xem tại 20.5, Lượt 3 · Phản bác"),
    ).toBeFocused();
    await expect(now(page, "Mẹ Dũng")).toContainText("Chưa rõ");
  });

  test("closed the old way shows as closed only", async ({ page }) => {
    await open(page);
    await choose(page, screen(page), "Trạng thái", "đã đóng");
    await expect(questions(page)).toHaveText([
      "Ai đã thắp chiếc đèn bão ở cầu bến?",
    ]);
    await questions(page).click();
    await expect(detail(page).locator("header").first()).toContainText(
      "Đã đóng",
    );
    await expect(detail(page)).not.toContainText("mở lại");
  });

  test("an unknown proposition is reported and leads back to the list", async ({
    page,
  }) => {
    await open(page, "proposition=nope");
    await expect(screen(page)).toContainText("Không có mệnh đề này");
    await button(screen(page), "Danh sách mệnh đề").click();
    await expect(rows(page)).toHaveCount(8);
  });
});

test.describe("changing turns and the final answer", () => {
  // Mốc đối chiếu: mục 4 của mô phỏng vòng 2. Tắt 6 là lượt giả vờ, 7 là bằng chứng.
  const OLD_MAN = {
    "Anh thợ": { "": "Biết", 7: "Tin sai*", 6: "Biết", 67: "Tin sai" },
    Dũng: { "": "Biết", 7: "Biết*", 6: "Biết", 67: "Biết" },
  };
  const MOTHER = {
    "Anh thợ": { false: "Biết một phần", true: "Nghi, đúng" },
    Dũng: { false: "Tin sai", true: "Nghi, sai" },
  };

  for (const extra of [false, true]) {
    test(`all switches and final answers combine${extra ? " with the added turn" : ""}`, async ({
      page,
    }) => {
      await openPot(page);
      if (extra) await addPrefilledTurn(page);
      const last = (name) => line(page, name).locator("td[data-cell]");
      for (const final of ["Anh thợ", "Dũng"]) {
        await onlyFinal(page, final);
        for (const off of ["", "7", "67", "6"]) {
          await turnSwitch(page, 6).setChecked(!off.includes("6"));
          await turnSwitch(page, 7).setChecked(!off.includes("7"));
          const ready = (name) =>
            last(name)
              .filter({ has: page.locator(".verdict") })
              .last();
          const expected = OLD_MAN[final][off];
          await expect(ready("Ông lão").locator(".verdict")).toHaveText(
            expected.replace("*", ""),
          );
          await expect(ready("Ông lão").locator(".shown")).toHaveCount(
            expected.endsWith("*") ? 1 : 0,
          );
          await expect(ready("Mẹ Dũng").locator(".verdict")).toHaveText(
            MOTHER[final][extra],
          );
        }
      }
    });
  }

  test("switching off one turn dims only its column", async ({ page }) => {
    await openPot(page);
    await turnSwitch(page, 6).uncheck();
    await expect(
      cell(page, "Ông lão", "sample-turn-pot-6").locator(".verdict"),
    ).toHaveCount(0);
    await expect(cell(page, "Ông lão", "sample-turn-pot-6")).toHaveText(
      "Đang tắt",
    );
    await expect(cell(page, "Ông lão", "sample-turn-pot-7")).toContainText(
      "Biết",
    );
    await expect(turnSwitch(page, 6)).toBeFocused();
    await turnSwitch(page, 6).check();
    await expect(cell(page, "Ông lão", "sample-turn-pot-6")).toContainText(
      "Tin sai",
    );
  });

  test("off, added turn and new final answer all stay together", async ({
    page,
  }) => {
    await openPot(page);
    await turnSwitch(page, 7).uncheck();
    await addPrefilledTurn(page);
    await expect(now(page, "Mẹ Dũng")).toContainText("Nghi, đúng");
    await onlyFinal(page, "Dũng");
    await expect(turns(page)).toHaveCount(8);
    await expect(turnSwitch(page, 7)).not.toBeChecked();
    await expect(now(page, "Mẹ Dũng")).toContainText("Nghi, sai");
    await expect(now(page, "Ông lão")).toContainText("Ngoài mặt: Minh");
    await expect(page.locator("[data-truth] b")).toHaveText("Dũng");
    // Rời màn rồi quay lại vẫn còn; Hoàn tác chỉ gỡ việc sau cùng.
    await button(toast(page), "Hoàn tác").click();
    await expect(page.locator("[data-truth] b")).toHaveText("Anh thợ, Dũng");
    await button(screen(page), "Danh sách mệnh đề").click();
    await questions(page).first().click();
    await expect(turns(page)).toHaveCount(8);
  });

  test("the other switches are locked and say why", async ({ page }) => {
    await openPot(page);
    for (const no of [1, 2, 3, 4, 5]) {
      await expect(turnSwitch(page, no)).toBeDisabled();
    }
    await expect(page.locator("[data-fixed-reason]")).toHaveText(
      "Bản mẫu chưa có bảng cho việc tắt các lượt có nút mờ.",
    );
  });

  test("another turn is placed in story order and never guessed", async ({
    page,
  }) => {
    await openPot(page);
    await button(detail(page), "Thêm lượt").click();
    await choose(page, dialog(page), "Cảnh", "20.10");
    await button(dialog(page), "Thêm lượt").click();
    const added = turns(page).nth(4);
    await expect(added).toContainText("20.10 · Lượt 5 · Nói");
    await expect(added).toContainText(PENDING);
    await expect(cell(page, "Mẹ Dũng", "sample-turn-pot-4")).toContainText(
      "Biết một phần",
    );
    // Cột mới và các cột sau nó phụ thuộc vào nó nên cũng chưa tính.
    await expect(cell(page, "Mẹ Dũng", "sample-turn-pot-5")).toHaveText(
      PENDING,
    );
    await expect(now(page, "Mẹ Dũng")).toHaveText(PENDING);
    await button(added, "Xóa lượt 5").click();
    await expect(button(detail(page), "Thêm lượt")).toBeFocused();
    await expect(turns(page)).toHaveCount(7);
    await expect(now(page, "Ông lão")).toContainText("Biết");
  });

  test("each kind asks for what the core requires", async ({ page }) => {
    await open(page, "proposition=sample-proposition-secret");
    await button(detail(page), "Thêm lượt").click();
    const save = button(dialog(page), "Thêm lượt");
    const missing = dialog(page).locator("[data-missing]");
    await expect(missing).toHaveText("Còn thiếu: người nói, đáp án.");
    await pick(page, "Người nhận", ["Dũng"]);
    await expect(missing).toHaveText(
      "Còn thiếu: người nói, đáp án, phản ứng của từng người nhận.",
    );
    await dialog(page).getByRole("radio", { name: "Giả vờ" }).check();
    await expect(missing).toHaveText("Còn thiếu: người nói, đáp án.");
    await expect(dialog(page).locator("[data-reactions]")).toHaveCount(0);
    await dialog(page).getByRole("radio", { name: "Chứng kiến" }).check();
    await expect(save).toBeEnabled();
    await pick(page, "Người chứng kiến", ["Dũng", "Độc giả"]);
    await expect(missing).toHaveText("Còn thiếu: người nhận.");
    await expect(save).toBeDisabled();
  });

  test("an implied answer is optional but complete", async ({ page }) => {
    await openPot(page);
    await button(detail(page), "Thêm lượt").click();
    await button(dialog(page), "Ngụ ý (tùy chọn)").click();
    await choose(page, dialog(page), "Mệnh đề", "Ai phải đền chậu?");
    await expect(button(dialog(page), "Thêm lượt")).toBeDisabled();
    await choose(page, dialog(page), "Đáp án được ngụ ý", "Nhà Dũng");
    await button(dialog(page), "Thêm lượt").click();
    await expect(turns(page).last()).toContainText(
      "Ngụ ý «Ai phải đền chậu?»: Nhà Dũng",
    );
    await expect(turns(page).last()).toContainText(PENDING);
  });

  test("scenes stay in story order in the turn dialog", async ({ page }) => {
    await openPot(page);
    await button(detail(page), "Thêm lượt").click();
    await dialog(page).getByRole("combobox", { name: "Cảnh" }).click();
    const labels = await page.getByRole("option").allInnerTexts();
    const at = (label) => labels.findIndex((text) => text.includes(label));
    expect(at("20.4 ·")).toBeLessThan(at("20.10 ·"));
    expect(at("20.10 ·")).toBeLessThan(at("21.2 ·"));
  });
});

test.describe("adding a proposition", () => {
  test("a new one shows everyone as unknown under one column", async ({
    page,
  }) => {
    await open(page);
    await create(page, "Ai cất chìa khóa cổng?", "Mẹ Dũng");
    await expect(board(page).getByRole("rowheader")).toHaveText([
      /Minh/,
      /Ông lão/,
      /Lan/,
      /Độc giả/,
    ]);
    await expect(board(page).getByRole("columnheader")).toHaveText([
      "Người",
      "Hiện tại",
    ]);
    await expect(board(page).locator("[data-now]")).toHaveText(
      Array(4).fill(/\?\s*Chưa rõ/),
    );
    await expect(page.locator("[data-turns]")).toContainText("Chưa có lượt");
    await button(toast(page), "Hoàn tác").click();
    await expect(screen(page)).toContainText("Không có mệnh đề này");
  });

  test("a repeated question is blocked and opens the first one", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    const question = dialog(page).getByRole("textbox", { name: "Câu hỏi" });
    await dialog(page)
      .getByRole("textbox", { name: "Thêm đáp án" })
      .fill("Gió");
    for (const same of ["ai làm  vỡ chậu cây", "AI LÀM VỠ CHẬU CÂY ?!"]) {
      await question.fill(same);
      await expect(dialog(page)).toContainText("Trùng «Ai làm vỡ chậu cây?».");
      await expect(button(dialog(page), "Tạo mệnh đề")).toBeDisabled();
    }
    await question.fill("Ai làm vỡ chậu cây kiểng?");
    await expect(button(dialog(page), "Tạo mệnh đề")).toBeEnabled();
    await question.fill("ai làm vỡ chậu cây");
    await button(dialog(page), "Mở cái đã có").click();
    await expect(detail(page).getByRole("heading", { level: 1 })).toHaveText(
      "Ai làm vỡ chậu cây?",
    );
  });

  test("answers can be final, repeated ones and the reserved one are refused", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    await dialog(page)
      .getByRole("textbox", { name: "Câu hỏi" })
      .fill("Ai lấy cây sắt?");
    await expect(dialog(page).locator("[data-missing]")).toHaveText(
      "Còn thiếu: ít nhất một đáp án.",
    );
    const field = dialog(page).getByRole("textbox", { name: "Thêm đáp án" });
    await field.fill("Lan");
    await field.press("Enter");
    await field.fill("lan");
    await expect(dialog(page)).toContainText("Đáp án này đã có.");
    await expect(button(dialog(page), "Tạo mệnh đề")).toBeDisabled();
    await field.fill("chua ro");
    await expect(dialog(page)).toContainText("«Chưa rõ» luôn có sẵn");
    // Đáp án gõ dở chưa Enter không bị bỏ.
    await field.fill("Minh");
    await dialog(page)
      .getByRole("checkbox", { name: "Đáp án cuối: Lan" })
      .check();
    await button(dialog(page), "Tạo mệnh đề").click();
    await expect(page.locator("[data-truth] b")).toHaveText("Lan");
    await expect(detail(page).locator(".answers li")).toHaveText([
      "✓ Lan",
      "Minh",
      "Chưa rõ",
    ]);
  });

  test("people follow the start scene until the author picks them", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    const people = dialog(page).getByRole("button", { name: /^Người có mặt:/ });
    await expect(people).toHaveAccessibleName(/Minh, Ông lão \+ 1/);
    await expect(page.locator("[data-strip] li")).toHaveCount(3);
    await choose(page, dialog(page), "Cảnh bắt đầu", "20.6");
    await expect(people).toHaveAccessibleName(/Dũng, Mẹ Dũng$/);
    await expect(page.locator("[data-strip] li").first()).toContainText("20.6");
    await pick(page, "Người có mặt", ["Lan"]);
    await choose(page, dialog(page), "Cảnh bắt đầu", "20.10");
    await expect(people).toHaveAccessibleName(/Dũng, Mẹ Dũng \+ 1/);
  });

  test("Enter while composing neither adds an answer nor sends", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    const question = dialog(page).getByRole("textbox", { name: "Câu hỏi" });
    const field = dialog(page).getByRole("textbox", { name: "Thêm đáp án" });
    await question.fill("Ai khóa cổng?");
    await field.fill("Mẹ Dũn");
    expect(await composingEnter(field)).toBe(false);
    expect(await composingEnter(question)).toBe(false);
    await expect(page.locator("[data-answers] li")).toHaveCount(1);
    await expect(dialog(page)).toBeVisible();
    await expect(field).toHaveValue("Mẹ Dũn");
  });

  test("Escape returns focus to the button that opened the dialog", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toBeHidden();
    await expect(button(screen(page), "Thêm mệnh đề")).toBeFocused();
    await questions(page).first().click();
    await button(detail(page), "Thêm lượt").click();
    await page.keyboard.press("Escape");
    await expect(button(detail(page), "Thêm lượt")).toBeFocused();
  });
});

test.describe("closing", () => {
  test("closes the pot at 22.1, drops later turns, reopens and undoes", async ({
    page,
  }) => {
    await openPot(page);
    await placeAt(page, "22.1");
    await expect(suggestion(page)).toContainText(
      "Còn 1 người chưa biết đáp án cuối:",
    );
    await expect(suggestion(page).getByRole("listitem")).toHaveText([
      "Ông lão: tin sai",
    ]);
    await expect(closeAs(page, "Sáng tỏ")).toBeDisabled();
    await expect(closeAs(page, "Sáng tỏ một phần")).toBeDisabled();
    await expect(closeAs(page, "Hết liên quan")).toBeEnabled();
    await closeAs(page, "Bỏ ngỏ").click();
    await expect(toast(page)).toContainText("Đã đóng ở 22.1 · Bỏ ngỏ");
    await expect(button(closing(page), "Mở lại")).toBeFocused();
    await expect(closing(page).locator("[data-still-wrong]")).toHaveText(
      "Còn tin sai đến hết: Ông lão",
    );
    await expect(detail(page).locator(".badge")).toHaveText("Đã đóng");
    for (const turn of ["sample-turn-pot-6", "sample-turn-pot-7"]) {
      await expect(cell(page, "Ông lão", turn)).toHaveText(AFTER);
      await expect(page.locator(`[data-turn="${turn}"]`)).toContainText(AFTER);
      await expect(page.locator(`[data-column="${turn}"]`)).toBeDisabled();
    }
    await expect(cell(page, "Ông lão", "sample-turn-pot-5")).toContainText(
      "Tin sai",
    );
    await expect(now(page, "Ông lão")).toContainText("Tin sai");
    await expect(page.locator("[data-turns]")).toContainText(
      "5 trong 7 lượt đang tính",
    );
    await button(closing(page), "Mở lại").click();
    await expect(
      closing(page).getByRole("combobox", { name: "Đóng tại cảnh" }),
    ).toBeFocused();
    await expect(now(page, "Ông lão")).toContainText("Biết");
    // Hoàn tác Mở lại trả đúng bản ghi đóng trước đó.
    await undo(page);
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng ở 22.1 · Bỏ ngỏ",
    );
    await expect(cell(page, "Ông lão", "sample-turn-pot-6")).toHaveText(AFTER);
  });

  test("the same path works with the keyboard alone", async ({ page }) => {
    await openPot(page);
    const place = closing(page).getByRole("combobox", {
      name: "Đóng tại cảnh",
    });
    await place.focus();
    await page.keyboard.press("Enter");
    await page.keyboard.type("22.1");
    await page.keyboard.press("Enter");
    await expect(place).toContainText("22.1");
    await expect(place).toBeFocused();
    await expect(suggestion(page)).toContainText("Ông lão: tin sai");
    // Escape đóng menu, focus ở lại nút đã mở.
    await page.keyboard.press("Enter");
    await page.keyboard.press("Escape");
    await expect(place).toBeFocused();
    // Hai nhóm lựa chọn, rồi nút đóng đầu tiên còn bấm được là «Bỏ ngỏ».
    for (let step = 0; step < 3; step += 1) await page.keyboard.press("Tab");
    await expect(closeAs(page, "Bỏ ngỏ")).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(button(closing(page), "Mở lại")).toBeFocused();
    await expect(cell(page, "Ông lão", "sample-turn-pot-6")).toHaveText(AFTER);
    await page.keyboard.press("Enter");
    await expect(place).toBeFocused();
    await expect(cell(page, "Ông lão", "sample-turn-pot-6")).toContainText(
      "Tin sai",
    );
    await button(toast(page), "Hoàn tác").focus();
    await page.keyboard.press("Enter");
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng ở 22.1 · Bỏ ngỏ",
    );
  });

  test("turns in the closing scene still count, off stays off", async ({
    page,
  }) => {
    await openPot(page);
    await placeAt(page, "22.2");
    await expect(suggestion(page)).toContainText("«Sáng tỏ một phần»");
    await expect(closeAs(page, "Sáng tỏ")).toBeDisabled();
    await closeAs(page, "Sáng tỏ một phần").click();
    await expect(closing(page).locator("[data-ignored]")).toHaveCount(0);
    await expect(now(page, "Ông lão")).toContainText("Biết");
    await button(closing(page), "Mở lại").click();
    await turnSwitch(page, 6).uncheck();
    await placeAt(page, "20.6");
    await closeAs(page, "Bỏ ngỏ").click();
    // Lượt đang tắt giữ nhãn riêng, không nằm trong số lượt bị bỏ.
    await expect(cell(page, "Ông lão", "sample-turn-pot-6")).toHaveText(
      "Đang tắt",
    );
    await expect(cell(page, "Ông lão", "sample-turn-pot-7")).toHaveText(AFTER);
    await expect(closing(page).locator("[data-ignored]")).toContainText(
      "2 lượt",
    );
  });

  test("the reader option turns on resolved when only the reader lacks", async ({
    page,
  }) => {
    await openClosing(page, "bike");
    await placeAt(page, "20.5");
    await expect(suggestion(page).getByRole("listitem")).toHaveText([
      "Lan: chưa rõ",
      "Độc giả: chưa rõ",
    ]);
    await placeAt(page, "21.2");
    await expect(suggestion(page).getByRole("listitem")).toHaveText([
      "Độc giả: chưa rõ",
    ]);
    await expect(closeAs(page, "Sáng tỏ")).toBeDisabled();
    await closing(page)
      .getByRole("radiogroup", { name: "Tính Độc giả" })
      .getByRole("radio", { name: "Không tính" })
      .check();
    await expect(suggestion(page)).toContainText("Có thể đóng «Sáng tỏ»");
    await expect(closeAs(page, "Sáng tỏ")).toBeEnabled();
    await expect(closeAs(page, "Sáng tỏ một phần")).toBeDisabled();
    await closeAs(page, "Sáng tỏ").click();
    await expect(closing(page).locator("[data-ignored]")).toContainText(
      "2 lượt",
    );
  });

  test("right for the wrong reason counts or not, and partial is its own", async ({
    page,
  }) => {
    await openClosing(page, "umbrella");
    await placeAt(page, "22.1");
    await expect(closeAs(page, "Sáng tỏ")).toBeEnabled();
    await closing(page).getByRole("radio", { name: "Chưa tính" }).check();
    await expect(suggestion(page).getByRole("listitem")).toHaveText([
      "Ông lão: chưa rõ",
    ]);
    await expect(closeAs(page, "Sáng tỏ")).toBeDisabled();
    await openClosing(page, "sapling");
    await placeAt(page, "22.1");
    await expect(closeAs(page, "Sáng tỏ một phần")).toBeEnabled();
    await expect(closeAs(page, "Sáng tỏ")).toBeDisabled();
    await placeAt(page, "22.2");
    await expect(closeAs(page, "Sáng tỏ")).toBeEnabled();
  });

  test("a changed final answer offers reopen and keep, each with one undo", async ({
    page,
  }) => {
    await openPot(page);
    await placeAt(page, "22.1");
    await closeAs(page, "Bỏ ngỏ").click();
    await expect(notice(page)).toHaveCount(0);
    await finalChoice(page, "Dũng").check();
    await expect(notice(page)).toHaveText(CHANGED);
    // Hoàn tác lần đổi đáp án không gỡ lần đóng.
    await undo(page);
    await expect(notice(page)).toHaveCount(0);
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng ở 22.1 · Bỏ ngỏ",
    );
    await onlyFinal(page, "Dũng");
    await expect(button(closing(page), "Chọn chỗ đóng khác")).toHaveCount(0);
    await button(closing(page), "Giữ đóng").click();
    await expect(notice(page)).toHaveCount(0);
    await expect(button(closing(page), "Mở lại")).toBeFocused();
    await undo(page);
    await expect(notice(page)).toHaveText(CHANGED);
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng ở 22.1 · Bỏ ngỏ",
    );
    await button(closing(page), "Mở lại").click();
    await undo(page);
    await expect(notice(page)).toHaveText(CHANGED);
  });

  test("a sample closed as resolved asks to reopen after the answer changed", async ({
    page,
  }) => {
    await openClosing(page, "football");
    await expect(notice(page)).toHaveText(CHANGED);
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng ở 21.2 · Sáng tỏ",
    );
    await expect(closing(page).locator("[data-still-wrong]")).toContainText(
      "Minh",
    );
    // Đổi về đáp án lúc đóng thì hết báo.
    await onlyFinal(page, "Dũng");
    await expect(notice(page)).toHaveCount(0);
    await expect(now(page, "Minh")).toContainText("Biết");
  });

  test("a lost place counts every turn and can move elsewhere", async ({
    page,
  }) => {
    await openClosing(page, "watering");
    await expect(notice(page)).toHaveText(LOST);
    await expect(board(page)).not.toContainText(AFTER);
    await expect(button(closing(page), "Giữ đóng")).toHaveCount(0);
    // Có cả hai lý do thì vẫn không có Giữ đóng.
    await onlyFinal(page, "Dũng");
    await expect(notice(page).locator("p")).toHaveText([CHANGED, LOST]);
    await expect(button(closing(page), "Giữ đóng")).toHaveCount(0);
    await onlyFinal(page, "Mẹ Dũng");
    await button(closing(page), "Chọn chỗ đóng khác").click();
    await expect(
      closing(page).getByRole("combobox", { name: "Đóng tại cảnh" }),
    ).toBeFocused();
    // Kiểu cũ không hợp ở 20.5, hợp lại ở 21.2.
    await placeAt(page, "20.5");
    await expect(closing(page).locator("[data-old-kind]")).toContainText(
      "Chọn kiểu khác",
    );
    await expect(closeAs(page, "Sáng tỏ")).toBeDisabled();
    await button(closing(page), "Hủy").click();
    await expect(button(closing(page), "Chọn chỗ đóng khác")).toBeFocused();
    await button(closing(page), "Chọn chỗ đóng khác").click();
    await placeAt(page, "21.2");
    await expect(closing(page).locator("[data-old-kind]")).toContainText(
      "vẫn dùng được",
    );
    await closeAs(page, "Sáng tỏ").click();
    await expect(notice(page)).toHaveCount(0);
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng ở 21.2 · Sáng tỏ",
    );
    await expect(cell(page, "Lan", "sample-turn-watering-3")).toHaveText(AFTER);
    await undo(page);
    await expect(notice(page)).toHaveText(LOST);
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng · Sáng tỏ",
    );
  });

  test("closed without a place counts every turn and never asks to reopen", async ({
    page,
  }) => {
    await openClosing(page, "knock");
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng, không ghi chỗ đóng. Mọi lượt vẫn được tính.",
    );
    await expect(notice(page)).toHaveCount(0);
    await expect(board(page)).not.toContainText(AFTER);
    await button(closing(page), "Mở lại").click();
    await expect(closeAs(page, "Bỏ ngỏ")).toBeEnabled();
    await undo(page);
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng, không ghi chỗ đóng. Mọi lượt vẫn được tính.",
    );
  });

  test("without Timeline a whole chapter closes, its scenes still count", async ({
    page,
  }) => {
    await openPot(page, "case=no_timeline");
    const place = closing(page).getByRole("combobox", {
      name: "Đóng ở hết Chương",
    });
    await place.click();
    // Chỗ trước điểm bắt đầu không đóng được.
    await expect(page.getByRole("option")).toHaveText([
      "Chương 20",
      "Chương 21",
      "Chương 22",
    ]);
    await page.getByRole("option", { name: "Chương 22" }).click();
    await closeAs(page, "Sáng tỏ một phần").click();
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng ở Chương 22 · Sáng tỏ một phần",
    );
    await expect(board(page)).not.toContainText(AFTER);
    await expect(now(page, "Ông lão")).toContainText("Biết");
    await button(closing(page), "Mở lại").click();
    await choose(page, closing(page), "Đóng ở hết Chương", "Chương 20");
    await closeAs(page, "Hết liên quan").click();
    await expect(cell(page, "Ông lão", "sample-turn-pot-4")).toContainText(
      "Tin sai",
    );
    await expect(cell(page, "Ông lão", "sample-turn-pot-5")).toHaveText(AFTER);
  });

  test("a scene closing reads by its chapter once Timeline is off", async ({
    page,
  }) => {
    await openPot(page);
    await placeAt(page, "22.1");
    await closeAs(page, "Bỏ ngỏ").click();
    await expect(board(page)).toContainText(AFTER);
    await page.evaluate((id) => {
      window.location.hash = `#/p/propositions-sample?proposition=${id}&case=no_timeline`;
    }, POT);
    await expect(closing(page).locator("[data-closed]")).toHaveText(
      "Đã đóng ở Chương 22 · Bỏ ngỏ",
    );
    await expect(board(page)).not.toContainText(AFTER);
  });

  test("states without a stored result only allow the two free kinds", async ({
    page,
  }) => {
    await openPot(page);
    await button(detail(page), "Thêm lượt").click();
    await choose(page, dialog(page), "Cảnh", "20.10");
    await button(dialog(page), "Thêm lượt").click();
    await placeAt(page, "22.2");
    await expect(suggestion(page)).toHaveText("Bản mẫu chưa tính phần này.");
    await expect(closeAs(page, "Sáng tỏ")).toBeDisabled();
    await expect(closeAs(page, "Sáng tỏ một phần")).toBeDisabled();
    // Chỗ đứng trước lượt chưa tính thì vẫn có gợi ý.
    await placeAt(page, "20.6");
    await expect(suggestion(page)).toContainText("Ông lão: tin sai");
    await closeAs(page, "Hết liên quan").click();
    await expect(board(page)).not.toContainText(PENDING);
    await expect(closing(page).locator("[data-ignored]")).toContainText(
      "4 lượt",
    );
  });

  test("other samples show a dimmed frame that says why", async ({ page }) => {
    for (const id of [
      FENCE,
      "sample-proposition-pay",
      "00000000-0000-0000-0000-00000000002a",
    ]) {
      await open(page, `proposition=${id}`);
      await expect(closing(page)).toHaveClass(/dim/);
      await expect(closing(page)).toContainText("Bản mẫu chưa tính phần này.");
      await expect(closing(page).getByRole("button")).toHaveCount(0);
    }
  });

  test("the closing samples stay out of the normal list", async ({ page }) => {
    await open(page);
    await expect(rows(page)).toHaveCount(8);
    await open(page, "case=closing");
    await expect(rows(page)).toHaveCount(14);
    // Hai mệnh đề đóng mà cần mở lại đứng riêng (P-E42, HD-196).
    await choose(page, screen(page), "Trạng thái", "đã đóng");
    await expect(rows(page)).toHaveCount(2);
    await choose(page, screen(page), "Trạng thái", "cần mở lại");
    await expect(rows(page)).toHaveCount(2);
    await expect(rows(page).first()).toContainText("Cần mở lại");
  });

  test("read only shows the suggestion but writes nothing", async ({
    page,
  }) => {
    await openClosing(page, "sapling", "&state=read_only");
    await placeAt(page, "22.2");
    await expect(suggestion(page)).toContainText("Có thể đóng «Sáng tỏ»");
    for (const kind of [
      "Sáng tỏ",
      "Sáng tỏ một phần",
      "Bỏ ngỏ",
      "Hết liên quan",
    ]) {
      await expect(closeAs(page, kind)).toBeDisabled();
    }
    await openClosing(page, "football", "&state=read_only");
    await expect(button(closing(page), "Mở lại")).toBeDisabled();
    await expect(button(closing(page), "Giữ đóng")).toBeDisabled();
    await openClosing(page, "watering", "&state=read_only");
    await expect(button(closing(page), "Chọn chỗ đóng khác")).toBeDisabled();
    await expect(notice(page)).toHaveText(LOST);
  });
});

test.describe("undo", () => {
  test("only takes back what the toast names", async ({ page }) => {
    await openPot(page);
    await addPrefilledTurn(page);
    await turnSwitch(page, 7).uncheck();
    await undo(page);
    await expect(turns(page)).toHaveCount(7);
    await expect(turnSwitch(page, 7)).not.toBeChecked();
    // Đáp án cuối: việc tắt lượt sau đó cũng ở lại.
    await finalChoice(page, "Dũng").check();
    await turnSwitch(page, 6).uncheck();
    await undo(page);
    await expect(page.locator("[data-truth] b")).toHaveText("Anh thợ");
    await expect(turnSwitch(page, 6)).not.toBeChecked();
  });

  test("a removed turn returns to its own place", async ({ page }) => {
    await openPot(page);
    await addPrefilledTurn(page);
    await addPrefilledTurnAgain(page);
    await expect(turns(page)).toHaveCount(9);
    const texts = await turns(page).allInnerTexts();
    await button(turns(page).nth(7), "Xóa lượt 8").click();
    await expect(turns(page)).toHaveCount(8);
    await turnSwitch(page, 7).uncheck();
    await undo(page);
    await turnSwitch(page, 7).check();
    expect(await turns(page).allInnerTexts()).toEqual(texts);
  });

  test("a created proposition goes away without touching another one", async ({
    page,
  }) => {
    await open(page);
    await create(page, "Ai cất chìa khóa cổng?", "Mẹ Dũng");
    await button(screen(page), "Danh sách mệnh đề").click();
    await questions(page).filter({ hasText: "chậu cây?" }).first().click();
    await turnSwitch(page, 7).uncheck();
    await undo(page);
    await expect(turnSwitch(page, 7)).not.toBeChecked();
    await button(screen(page), "Danh sách mệnh đề").click();
    await expect(rows(page)).toHaveCount(8);
  });
});

test.describe("question templates and Wiki answers", () => {
  test("typing a name in lower case and picking it is one answer", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    const field = dialog(page).getByRole("textbox", { name: "Thêm đáp án" });
    // Gõ xong rồi Enter: hồ sơ Lan đã được đánh dấu, bỏ dấu thì gỡ đáp án.
    await field.fill("lan");
    await field.press("Enter");
    await expect(
      dialog(page).getByRole("button", { name: /^Từ Wiki:.*Lan/ }),
    ).toBeVisible();
    await pick(page, "Từ Wiki", ["Lan"]);
    await expect(answerTexts(page)).toHaveCount(0);
    // Gõ dở rồi chọn từ Wiki, sau đó bỏ chọn.
    await field.fill("lan");
    await pick(page, "Từ Wiki", ["Lan"]);
    await expect(answerTexts(page)).toHaveText(["Lan"]);
    await expect(field).toHaveValue("");
    await pick(page, "Từ Wiki", ["Lan"]);
    await expect(answerTexts(page)).toHaveCount(0);
  });

  test("a template needs a profile, then fills the question and answers", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    await expect(template(page)).toBeDisabled();
    await expect(dialog(page).locator("[data-template-hint]")).toContainText(
      "Chọn hồ sơ",
    );
    await pick(page, "Gắn hồ sơ", ["Hàng rào công trình"]);
    await choose(page, dialog(page), "Mẫu câu hỏi", "Ai gây ra");
    await expect(questionBox(page)).toHaveValue(
      "Ai gây ra: Hàng rào công trình?",
    );
    await expect(answerTexts(page)).toHaveText(["Lan", "Minh", "Ông lão"]);
    // Chưa ai sửa phần mẫu đã điền thì đổi mẫu, đổi người có mặt đều theo.
    await pick(page, "Người có mặt", ["Minh"]);
    await expect(answerTexts(page)).toHaveText(["Lan", "Ông lão"]);
    await choose(page, dialog(page), "Mẫu câu hỏi", "có xảy ra không");
    await expect(questionBox(page)).toHaveValue(
      "Hàng rào công trình có xảy ra không?",
    );
    await expect(answerTexts(page)).toHaveText(["Có", "Không"]);
    await button(dialog(page), "Tạo mệnh đề").click();
    await expect(detail(page).getByRole("heading", { level: 1 })).toHaveText(
      "Hàng rào công trình có xảy ra không?",
    );
  });

  test("who someone really is leaves that person out, free only asks to type", async ({
    page,
  }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    await pick(page, "Gắn hồ sơ", ["Lan"]);
    await choose(page, dialog(page), "Mẫu câu hỏi", "thật ra là ai");
    await expect(questionBox(page)).toHaveValue("Lan thật ra là ai?");
    await expect(answerTexts(page)).toHaveText(["Minh", "Ông lão"]);
    await choose(page, dialog(page), "Mẫu câu hỏi", "Khác");
    await expect(questionBox(page)).toHaveValue("");
    await expect(answerTexts(page)).toHaveCount(0);
    await expect(questionBox(page)).toBeFocused();
    // Bỏ hồ sơ thì mẫu lại mờ.
    await pick(page, "Gắn hồ sơ", ["Lan"]);
    await expect(template(page)).toBeDisabled();
    await expect(subjectPicker(page)).toBeVisible();
  });

  test("typed text is never replaced without asking", async ({ page }) => {
    await open(page);
    await button(screen(page), "Thêm mệnh đề").click();
    await questionBox(page).fill("Ai xô hàng rào?");
    await pick(page, "Gắn hồ sơ", ["Hàng rào công trình"]);
    await choose(page, dialog(page), "Mẫu câu hỏi", "có xảy ra không");
    await expect(questionBox(page)).toHaveValue("Ai xô hàng rào?");
    await expect(answerTexts(page)).toHaveCount(0);
    await button(dialog(page), "Giữ chữ đã gõ").click();
    await expect(template(page)).toBeFocused();
    await expect(questionBox(page)).toHaveValue("Ai xô hàng rào?");
    await expect(answerTexts(page)).toHaveText(["Có", "Không"]);
    await choose(page, dialog(page), "Mẫu câu hỏi", "Ai gây ra");
    await button(dialog(page), "Thay bằng mẫu").click();
    await expect(questionBox(page)).toHaveValue(
      "Ai gây ra: Hàng rào công trình?",
    );
    await expect(answerTexts(page)).toHaveText(["Lan", "Minh", "Ông lão"]);
    // Đánh dấu đáp án cuối cũng là việc của tác giả.
    await dialog(page)
      .getByRole("checkbox", { name: "Đáp án cuối: Lan" })
      .check();
    await choose(page, dialog(page), "Mẫu câu hỏi", "thật ra là ai");
    await expect(button(dialog(page), "Thay bằng mẫu")).toBeVisible();
    await expect(
      dialog(page).getByRole("checkbox", { name: "Đáp án cuối: Lan" }),
    ).toBeChecked();
  });
});

test.describe("list", () => {
  test("the conflict strip opens the right row and comes back", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 600 });
    await open(page);
    await choose(page, screen(page), "Trạng thái", "đang mở");
    await screen(page).getByRole("radio", { name: "Người" }).check();
    const group = page.locator('[data-group="sample-mother"]');
    const strip = group.getByRole("button", {
      name: "Có đáp án xung đột · Xem lượt 20.4",
    });
    await strip.scrollIntoViewIfNeeded();
    const scroll = await pageTop(page);
    expect(scroll).toBeGreaterThan(200);
    await strip.click();
    await expect(personButton(page, "Ông lão")).toBeFocused();
    await expect(line(page, "Ông lão")).toHaveClass(/marked/);
    // Đi sang người khác thì hàng được tô vẫn là hàng cũ.
    await page.keyboard.press("ArrowDown");
    await expect(personButton(page, "Mẹ Dũng")).toBeFocused();
    await expect(line(page, "Ông lão")).toHaveClass(/marked/);
    await expect(line(page, "Mẹ Dũng")).not.toHaveClass(/marked/);
    await expect(now(page, "Ông lão")).toContainText("Tin sai");
    await expect(page.locator("[data-conflict-here]")).toContainText("20.4");
    await button(screen(page), "Danh sách mệnh đề").click();
    await expect(strip).toBeFocused();
    expect(await pageTop(page)).toBe(scroll);
    await expect(
      page.getByRole("combobox", { name: "Trạng thái", exact: true }),
    ).toContainText("đang mở");
    await expect(
      screen(page).getByRole("radio", { name: "Người" }),
    ).toBeChecked();
  });

  test("role and chapter narrow the list", async ({ page }) => {
    await open(page);
    await choose(page, screen(page), "Người", "Mẹ Dũng");
    await choose(page, screen(page), "Vai", "tin sai");
    await expect(questions(page)).toHaveText([
      "Ai làm đổ hàng rào công trình?",
      "Dũng có đá bóng trước hiên lúc chậu vỡ?",
    ]);
    await choose(page, screen(page), "Vai", /^người nói/);
    await expect(screen(page)).toContainText(NO_MATCH);
    await button(screen(page), "Xóa lọc").click();
    await expect(rows(page)).toHaveCount(8);
    await expect(
      page.getByRole("combobox", { name: "Trạng thái", exact: true }),
    ).toBeFocused();
    await choose(page, screen(page), "Từ Chương", "Chương 21");
    await expect(questions(page)).toHaveText([
      "Ai làm vỡ chậu cây?",
      "Ai làm đổ hàng rào công trình?",
      "Dũng có thích Lan không?",
    ]);
    await choose(page, screen(page), "Đến Chương", "Chương 1");
    await expect(
      page.getByRole("combobox", { name: "Từ Chương", exact: true }),
    ).toContainText("Chương 1");
    await expect(rows(page)).toHaveCount(2);
  });

  test("sorts by creation or latest turn and groups by status", async ({
    page,
  }) => {
    await open(page);
    await expect(questions(page).nth(2)).toHaveText(
      "Dũng có đá bóng trước hiên lúc chậu vỡ?",
    );
    await screen(page).getByRole("radio", { name: "Lượt gần nhất" }).check();
    await expect(questions(page).nth(2)).toHaveText("Dũng có thích Lan không?");
    await expect(questions(page).last()).toHaveText(
      "Vì sao ông lão quý chậu cây đến vậy?",
    );
    await screen(page).getByRole("radio", { name: "Trạng thái" }).check();
    await expect(page.locator("[data-group] h2")).toHaveText([
      /Đang mở\s*7/,
      /Đã đóng\s*1/,
    ]);
  });
});

test.describe("situations", () => {
  test("without Timeline every place reads as a chapter", async ({ page }) => {
    await openPot(page, "case=no_timeline");
    await expect(board(page).locator("th.scene")).toHaveText([
      "Chương 20",
      "Chương 22",
    ]);
    await expect(detail(page)).not.toContainText(/\b2[0-2]\.\d/);
    await button(detail(page), "Thêm lượt").click();
    await dialog(page).getByRole("combobox", { name: "Chương" }).click();
    await expect(page.getByRole("option")).toHaveText([
      // Trước chỗ câu hỏi bắt đầu (P-E42).
      "Chương 1 Câu hỏi này bắt đầu ở Chương 20.",
      "Chương 20",
      "Chương 21",
      "Chương 22",
    ]);
    await page.keyboard.press("Escape");
    await button(dialog(page), "Thêm lượt").click();
    await expect(now(page, "Mẹ Dũng")).toContainText("Nghi, đúng");
  });

  test("first, loading, off and no match say what happened", async ({
    page,
  }) => {
    await open(page, "state=first");
    await expect(screen(page)).toContainText("Chưa có mệnh đề nào");
    await expect(button(screen(page), "Thêm mệnh đề")).toBeEnabled();
    await open(page, "state=loading");
    await expect(page.locator('[aria-busy="true"]')).toBeVisible();
    await expect(button(screen(page), "Thêm mệnh đề")).toBeDisabled();
    await open(page, "state=off");
    await expect(screen(page)).toContainText("Mệnh đề đang tắt");
    await expect(screen(page).getByRole("button")).toHaveCount(0);
    await open(page, "state=no_match");
    await expect(screen(page)).toContainText(NO_MATCH);
    await button(screen(page), "Xóa lọc").click();
    await expect(rows(page)).toHaveCount(8);
  });

  test("read only blocks every write but still opens and reads", async ({
    page,
  }) => {
    await open(page, "state=read_only");
    await expect(screen(page)).toContainText(READ_ONLY);
    await expect(button(screen(page), "Thêm mệnh đề")).toBeDisabled();
    await questions(page).first().click();
    await expect(screen(page)).toContainText(READ_ONLY);
    await expect(button(detail(page), "Thêm lượt")).toBeDisabled();
    for (const item of await detail(page).getByRole("switch").all()) {
      await expect(item).toBeDisabled();
    }
    await expect(finalChoice(page, "Dũng")).toBeDisabled();
    await personButton(page, "Ông lão").click();
    await expect(history(page)).toContainText("Tin sai: Dũng");
  });

  test("40 people by 60 turns scroll inside the frame", async ({ page }) => {
    await open(page, "state=many");
    await expect(rows(page)).toHaveCount(300);
    await questions(page).first().click();
    await expect(board(page).getByRole("rowheader")).toHaveCount(41);
    await expect(board(page).locator("[data-column]")).toHaveCount(60);
    const name = person(page, "Người làng 21");
    await personButton(page, "Người làng 1").first().focus();
    const place = () =>
      board(page).evaluate((frame) => {
        const box = (selector) =>
          frame.querySelector(selector).getBoundingClientRect();
        const outer = frame.getBoundingClientRect();
        return {
          head: box("thead").top - outer.top,
          name: box("tbody th").left - outer.left,
          left: frame.scrollLeft,
          top: frame.scrollTop,
        };
      });
    const before = await place();
    await board(page).evaluate((frame) => frame.scrollTo(2000, 900));
    const after = await place();
    expect(after.left).toBe(2000);
    expect(after.top).toBe(900);
    expect(Math.abs(after.head - before.head)).toBeLessThan(1);
    expect(Math.abs(after.name - before.name)).toBeLessThan(1);
    await expect(name).toBeInViewport();
    expect(
      await page.evaluate(
        () =>
          document.querySelector("[data-scroll-pane]").scrollWidth <=
          document.querySelector("[data-scroll-pane]").clientWidth,
      ),
    ).toBe(true);
    // Hàng nhận focus bằng phím không nằm khuất dưới hàng đầu.
    await personButton(page, "Người làng 30").focus();
    for (let step = 0; step < 15; step += 1) {
      await page.keyboard.press("ArrowUp");
    }
    const row = await personButton(page, "Người làng 15").boundingBox();
    const head = await board(page).locator("thead").boundingBox();
    expect(row.y).toBeGreaterThanOrEqual(head.y + head.height - 1);
  });

  test("the board can be dragged both ways", async ({ page }) => {
    await open(page, "state=many");
    await questions(page).first().click();
    // Mở ra thì bảng đã cuộn tới cột đang xem (P-E42, HD-197).
    await expect
      .poll(() => board(page).evaluate(({ scrollLeft }) => scrollLeft))
      .toBeGreaterThan(0);
    await board(page).evaluate((node) => (node.scrollLeft = 0));
    const box = await board(page).boundingBox();
    const x = box.x + box.width - 60;
    const y = box.y + 300;
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x - 200, y - 120, { steps: 4 });
    await page.mouse.up();
    expect(
      await board(page).evaluate(({ scrollLeft, scrollTop }) => [
        scrollLeft,
        scrollTop,
      ]),
    ).toEqual([200, 120]);
  });
});

test.describe("geometry", () => {
  for (const width of [1440, 1100]) {
    test(`fits ${width} px with targets of 24 px or more`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      const measure = async () => {
        const result = await page.evaluate(() => ({
          wide:
            document.querySelector("[data-scroll-pane]").scrollWidth -
            document.querySelector("[data-scroll-pane]").clientWidth,
          small: [
            ...document.querySelectorAll(
              "[data-propositions] button, dialog[open] button, dialog[open] input[type=text]",
            ),
          ]
            .map((item) => [item, item.getBoundingClientRect()])
            .filter(([, { width, height }]) => width > 0 && height > 0)
            .filter(([, { width, height }]) => width < 24 || height < 24)
            .map(([item]) => item.ariaLabel || item.textContent.trim()),
        }));
        expect(result).toEqual({ wide: 0, small: [] });
      };
      await open(page);
      await measure();
      await button(screen(page), "Thêm mệnh đề").click();
      await measure();
      const overflow = await dialog(page).evaluate((node) =>
        [node, ...node.querySelectorAll(".body, .form")].some(
          ({ scrollWidth, clientWidth }) => scrollWidth > clientWidth,
        ),
      );
      expect(overflow).toBe(false);
      await pick(page, "Gắn hồ sơ", ["Lan"]);
      await questionBox(page).fill("Ai?");
      await choose(page, dialog(page), "Mẫu câu hỏi", "thật ra là ai");
      await measure();
      await page.keyboard.press("Escape");
      for (const id of ["watering", "football", "sapling"]) {
        await openClosing(page, id);
        await measure();
      }
      await open(page);
      await questions(page).first().click();
      await measure();
      await detail(page).getByRole("radio", { name: "Gọn" }).check();
      await addPrefilledTurn(page);
      await measure();
    });
  }

  test("no-turn letter sample keeps its own people", async ({ page }) => {
    await open(page);
    await page.getByRole("button", { name: LETTER, exact: true }).click();
    await expect(board(page).getByRole("rowheader")).toHaveText([
      /Hạnh/,
      /Ông Sáu/,
      /Độc giả/,
    ]);
    await expect(page.locator("[data-truth]")).toContainText(
      "Tác giả chưa chọn",
    );
  });
});
