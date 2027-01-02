// Lượt «Trước truyện» trên màn Mệnh đề, và việc «Dời Chương làm đổi N mệnh đề» mở đúng cột (phiếu P-E51).
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const CONTEXT = "00000000-0000-0000-0000-000000000011";
const OUTSIDE = "/src/lib/features/propositions/vi.json";
const BEFORE = { before_story: true, chapter_id: null, scene_id: null };
const whole = (chapter_id) => ({
  before_story: false,
  chapter_id,
  scene_id: null,
});

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const combo = (scope, name) =>
  scope.getByRole("combobox", { name, exact: true });
const view = (page) => page.locator("[data-propositions]");
const dialog = (page) => page.getByRole("dialog");
const save = (page) => dialog(page).locator("footer .primary");
const scenes = (page) => view(page).locator("[data-answer-board] th.scene");
const undo = (page) => button(page.locator("[data-toast]"), "Hoàn tác").click();
const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const WRITES = [
  "propCreate",
  "propStartSet",
  "propTurnCreate",
  "propTurnRemove",
  "propTurnUpdate",
];
const writes = async (page) =>
  (await ipc(page).calls()).filter(({ command }) => WRITES.includes(command));

// Chạy lệnh mẫu ở một trang không có app, để sổ trong bộ nhớ của app không ghi đè.
async function prepare(page, run, arg = {}) {
  if (!page.url().endsWith(OUTSIDE)) await page.goto(OUTSIDE);
  return await page.evaluate(
    async ({ source, arg }) => {
      const { sampleCommands, sampleOptionsFor } =
        await import("/src/lib/bridge/sample-commands.ts");
      const app = sampleCommands(sessionStorage, sampleOptionsFor(""));
      const op_id = () => crypto.randomUUID();
      return await new Function(`return (${source})`)()(app, op_id, arg);
    },
    {
      source: run.toString(),
      arg: { story: STORY, context: CONTEXT, ...arg },
    },
  );
}

const chaptersOf = (page) =>
  prepare(page, async (app, op_id, { story }) =>
    (await app.tlNarrativeList({ story_id: story })).chapters.map(
      ({ chapter_id }) => chapter_id,
    ),
  );

// «Lá thư ở đâu?» với Cụ Tám, mỗi chỗ trong `places` một lượt Cụ Tám nói «Gác xép» với Độc giả.
const seed = (page, start, places = []) =>
  prepare(
    page,
    async (app, op_id, { story, context: context_id, start, places }) => {
      const { profile_id } = await app.wikiProfileCreate({
        op_id: op_id(),
        scope_id: story,
        title: "Cụ Tám",
        type_codes: ["character"],
      });
      const { proposition_id } = await app.propCreate({
        context_id,
        op_id: op_id(),
        question: "Lá thư ở đâu?",
        note: "",
        start,
        answers: [
          { text: "Gác xép", is_final: true },
          { text: "Đáy giếng", is_final: false },
        ],
        participants: [{ profile_id, role: "witness" }],
        first_turn: null,
      });
      const { proposition } = await app.propGet({ context_id, proposition_id });
      const turns = [];
      for (const place of places) {
        const { turn_id } = await app.propTurnCreate({
          context_id,
          op_id: op_id(),
          proposition_id,
          turn: {
            kind: "say",
            place,
            from: [{ profile_id }],
            to: [{ subject: { profile_id: null }, reaction: "believe" }],
            answer: {
              answer_id: proposition.answers[1].answer_id,
              negated: false,
            },
            implication: null,
            quote: "",
          },
        });
        turns.push(turn_id);
      }
      return { proposition_id, profile_id, turns };
    },
    { start, places },
  );

async function show(page, { proposition_id }, query = "") {
  await page.goto(
    `/${query}#/p/propositions?story=${STORY}&proposition=${proposition_id}`,
  );
  await expect(
    view(page).getByRole("heading", { name: "Lá thư ở đâu?", level: 1 }),
  ).toBeVisible();
}

async function pickPlace(page, name) {
  await combo(dialog(page), "Cảnh").click();
  await page.getByRole("option", { name }).first().click();
}

// Hộp Thêm lượt: Cụ Tám chứng kiến ở «Trước truyện».
async function witness(page) {
  await button(view(page), "Thêm lượt").click();
  await dialog(page).getByRole("radio", { name: "Chứng kiến" }).click();
  await dialog(page)
    .getByRole("button", { name: /^Người chứng kiến/ })
    .click();
  await page
    .locator(".floating:popover-open [data-picker-option]")
    .filter({ hasText: "Cụ Tám" })
    .click();
  await page.keyboard.press("Escape");
  await pickPlace(page, "Trước truyện");
}

test.describe.configure({ mode: "parallel" });
test.beforeEach(({ page }) => page.addInitScript(installSampleHook));

test("a turn before the story moves the start there first, and one undo takes both back", async ({
  page,
}) => {
  const [first] = await chaptersOf(page);
  const seeded = await seed(page, whole(first), [whole(first)]);
  await show(page, seeded);
  await witness(page);
  await expect(dialog(page)).toContainText(
    "Chuyển điểm bắt đầu về trước truyện?",
  );
  await expect(save(page)).toBeDisabled();
  await button(dialog(page), "Chuyển").click();
  await expect(combo(dialog(page), "Cảnh")).toBeFocused();
  await expect(dialog(page)).toContainText(
    "Lưu thì câu hỏi này bắt đầu từ trước truyện.",
  );
  await save(page).click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(scenes(page).first()).toHaveText(/Trước truyện/);
  const cell = view(page)
    .locator(`[data-person="${seeded.profile_id}"] td`)
    .first();
  await expect(cell).toContainText("Biết");
  const sent = await writes(page);
  expect(sent.map(({ command }) => command)).toEqual([
    "propStartSet",
    "propTurnCreate",
  ]);
  expect(sent[0].req).toMatchObject({ seen: whole(first), place: BEFORE });
  expect(sent[1].req.turn.place).toEqual(BEFORE);
  await page.reload();
  await expect(scenes(page).first()).toHaveText(/Trước truyện/);
  await expect(view(page)).toContainText("Bắt đầu ở Trước truyện");

  // Câu hỏi đã bắt đầu ở đó thì không hỏi nữa.
  await witness(page);
  await expect(dialog(page).locator("[data-start-ask]")).toHaveCount(0);
  await expect(save(page)).toBeEnabled();
});

test("undo removes the turn before it gives the start back", async ({
  page,
}) => {
  const [first] = await chaptersOf(page);
  await show(page, await seed(page, whole(first), [whole(first)]));
  await witness(page);
  await button(dialog(page), "Chuyển").click();
  await save(page).click();
  await expect(scenes(page)).toHaveCount(2);
  await undo(page);
  await expect(scenes(page)).toHaveCount(1);
  await expect(view(page)).not.toContainText("Bắt đầu ở Trước truyện");
  const sent = (await writes(page)).slice(2);
  expect(sent.map(({ command }) => command)).toEqual([
    "propTurnRemove",
    "propStartSet",
  ]);
  expect(sent[1].req).toMatchObject({ seen: BEFORE, place: whole(first) });
});

test("saying no goes back to the place chosen before", async ({ page }) => {
  const [first, second] = await chaptersOf(page);
  await show(page, await seed(page, whole(first), [whole(second)]));
  await witness(page);
  await button(dialog(page), "Không").click();
  await expect(combo(dialog(page), "Cảnh")).toHaveText(/Chương 1/);
  await expect(dialog(page).locator("[data-start-ask]")).toHaveCount(0);
  await save(page).click();
  await expect(dialog(page)).toHaveCount(0);
  const [sent, ...rest] = await writes(page);
  expect(rest).toHaveLength(0);
  expect(sent.req.turn.place).toEqual(whole(second));
});

test("a refused turn gives the start back and keeps the dialog filled in", async ({
  page,
}) => {
  const [first] = await chaptersOf(page);
  await show(page, await seed(page, whole(first)));
  await page.evaluate(() =>
    globalThis.lilikanSample.faults.push({
      command: "propTurnCreate",
      code: "db.busy",
    }),
  );
  await witness(page);
  await button(dialog(page), "Chuyển").click();
  await save(page).click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expect(dialog(page)).toContainText("Cụ Tám");
  expect((await writes(page)).map(({ command }) => command)).toEqual([
    "propStartSet",
    "propTurnCreate",
    "propStartSet",
  ]);
  await expect(combo(dialog(page), "Cảnh")).toHaveText(/Trước truyện/);
  await save(page).click();
  await expect(dialog(page)).toHaveCount(0);
  await undo(page);
  await expect(scenes(page)).toHaveCount(0);
  await expect(view(page)).not.toContainText("Bắt đầu ở Trước truyện");
});

test("an unclear answer keeps the new start until the same turn is sent again", async ({
  page,
}) => {
  const [first] = await chaptersOf(page);
  await show(page, await seed(page, whole(first)));
  await page.evaluate(() =>
    globalThis.lilikanSample.faults.push({
      command: "propTurnCreate",
      code: "op.timeout",
      after: true,
    }),
  );
  await witness(page);
  await button(dialog(page), "Chuyển").click();
  await save(page).click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await save(page).click();
  await expect(dialog(page)).toHaveCount(0);
  const sent = await writes(page);
  const made = sent.filter(({ command }) => command === "propTurnCreate");
  expect(new Set(made.map(({ req }) => req.op_id)).size).toBe(1);
  await expect(scenes(page)).toHaveCount(1);
  // Hoàn tác vẫn trả được chỗ bắt đầu của trước lần gửi đầu.
  await undo(page);
  await expect(scenes(page)).toHaveCount(0);
  await expect(view(page)).not.toContainText("Bắt đầu ở Trước truyện");
});

test("moving an existing turn before the story asks the same and undoes in order", async ({
  page,
}) => {
  const [first] = await chaptersOf(page);
  const { turns } = await (async () => {
    const seeded = await seed(page, whole(first), [whole(first)]);
    await show(page, seeded);
    return seeded;
  })();
  await view(page)
    .getByRole("button", { name: /^Đổi chỗ/ })
    .first()
    .click();
  await pickPlace(page, "Trước truyện");
  await button(dialog(page), "Chuyển").click();
  await save(page).click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(scenes(page)).toHaveText([/Trước truyện/]);
  await undo(page);
  await expect(scenes(page)).not.toHaveText([/Trước truyện/]);
  const sent = await writes(page);
  expect(sent.map(({ command }) => command)).toEqual([
    "propStartSet",
    "propTurnUpdate",
    "propTurnUpdate",
    "propStartSet",
  ]);
  expect(sent[1].req.turn_id).toBe(turns[0]);
});

test("a question is created before the story with the keyboard alone", async ({
  page,
}) => {
  await page.goto(`/#/p/propositions?story=${STORY}`);
  await button(view(page), "Thêm mệnh đề").focus();
  await page.keyboard.press("Enter");
  const question = dialog(page).getByRole("textbox", { name: "Câu hỏi" });
  await expect(question).toBeFocused();
  await page.keyboard.type("Ai giữ chìa khóa?");
  await dialog(page).locator("[data-answer-input]").focus();
  await page.keyboard.type("Lan");
  await combo(dialog(page), "Cảnh bắt đầu").focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  await expect(combo(dialog(page), "Cảnh bắt đầu")).toHaveText(/Trước truyện/);
  await question.focus();
  await page.keyboard.press("Enter");
  await expect(
    view(page).getByRole("heading", { name: "Ai giữ chìa khóa?", level: 1 }),
  ).toBeVisible();
  const [sent] = await writes(page);
  expect(sent.req.start).toEqual(BEFORE);
});

test("a turn before the story is added with the keyboard alone", async ({
  page,
}) => {
  const [first] = await chaptersOf(page);
  const seeded = await seed(page, whole(first));
  await show(page, seeded);
  const press = (key) => page.keyboard.press(key);
  await button(view(page), "Thêm lượt").focus();
  await press("Enter");
  await dialog(page).getByRole("radio", { name: "Nói" }).focus();
  await press("ArrowLeft");
  await expect(
    dialog(page).getByRole("radio", { name: "Chứng kiến" }),
  ).toBeChecked();
  await press("Tab");
  await expect(combo(dialog(page), "Cảnh")).toBeFocused();
  await press("Enter");
  await press("Home");
  await press("Enter");
  await expect(combo(dialog(page), "Cảnh")).toBeFocused();
  await press("Tab");
  await expect(button(dialog(page), "Chuyển")).toBeFocused();
  await press("Enter");
  await expect(combo(dialog(page), "Cảnh")).toBeFocused();
  await press("Tab");
  await press("Enter");
  await page.keyboard.type("Cụ Tám");
  await press("ArrowDown");
  await press("Enter");
  await press("Escape");
  await expect(save(page)).toBeEnabled();
  await save(page).focus();
  await press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  await expect(scenes(page)).toHaveText([/Trước truyện/]);
  await page.reload();
  await expect(scenes(page)).toHaveText([/Trước truyện/]);
});

test("with the timeline off a start held by a scene cannot be moved", async ({
  page,
}) => {
  const scene = await prepare(
    page,
    async (app, op_id, { story, context: context_id }) => {
      const list = await app.libChapterList({
        story_id: story,
        scope: "story",
        context_id,
        volume_id: null,
      });
      const { doc_id, chapter_id } = list.chapters.find(
        ({ title }) => title === "Cầu Bến Gió",
      );
      const { revision_id, content } = await app.edDocOpen({
        pane_id: "main",
        is_main_pane: true,
        workspace_key: null,
        continue_writing: false,
        context_id,
        doc_id,
      });
      const textOf = (node) =>
        node.text ?? (node.content ?? []).map(textOf).join("");
      const node = content.content.find((item) => textOf(item) !== "");
      const at = (offset) => ({ paragraph_id: node.attrs.id, offset });
      const { scene_id } = await app.tlSceneCreateFromText({
        op_id: op_id(),
        context_id,
        doc_id,
        revision_id,
        start: at(0),
        end: at([...textOf(node)].length),
        timeline_name: "Chính",
        fields: { title: "Bến đò" },
      });
      return { before_story: false, chapter_id, scene_id };
    },
  );
  await show(page, await seed(page, scene), "?timeline=hidden");
  await button(view(page), "Thêm lượt").click();
  await combo(dialog(page), "Chương").click();
  await page.getByRole("option", { name: /^Trước truyện/ }).click();
  await expect(dialog(page).locator("[data-start-held]")).toHaveText(
    "Bật Timeline để ghi trước chỗ bắt đầu.",
  );
  await expect(dialog(page).locator("[data-start-ask]")).toHaveCount(0);
  await expect(save(page)).toBeDisabled();
});

test("a story with no chapter starts before the story in both dialogs", async ({
  page,
}) => {
  const story = await prepare(page, async (app, op_id) => {
    const { story_id } = await app.libStoryCreate({ op_id: op_id() });
    return story_id;
  });
  await page.goto(`/#/p/propositions?story=${story}`);
  await button(view(page), "Thêm mệnh đề").click();
  await expect(combo(dialog(page), "Cảnh bắt đầu")).toHaveText(/Trước truyện/);
  await dialog(page).getByRole("textbox", { name: "Câu hỏi" }).fill("Ai?");
  await dialog(page).locator("[data-answer-input]").fill("Lan");
  await save(page).click();
  await expect(
    view(page).getByRole("heading", { name: "Ai?", level: 1 }),
  ).toBeVisible();
  // Chưa có Chương thì chưa có chỗ nào để đóng.
  await expect(view(page).locator("[data-no-chapter]")).toBeVisible();
  await button(view(page), "Thêm lượt").click();
  await expect(combo(dialog(page), "Cảnh")).toHaveText(/Trước truyện/);
});

test("the closing place never offers the time before the story", async ({
  page,
}) => {
  await show(page, await seed(page, BEFORE, [BEFORE]));
  await view(page).locator("[data-closing-place] button").click();
  await expect(page.getByRole("option").first()).toBeVisible();
  await expect(page.getByRole("option", { name: "Trước truyện" })).toHaveCount(
    0,
  );
});

test("a chapter added at the top stays behind the column before the story", async ({
  page,
}) => {
  const [first] = await chaptersOf(page);
  const seeded = await seed(page, BEFORE, [BEFORE, whole(first)]);
  const added = await prepare(page, async (app, op_id, { story }) => {
    const { chapter_id } = await app.libChapterCreate({
      op_id: op_id(),
      story_id: story,
      context_id: null,
      volume_id: null,
    });
    await app.libChapterUpdate({
      op_id: op_id(),
      story_id: story,
      chapter_id,
      title: "Mở màn",
    });
    return chapter_id;
  });
  await prepare(
    page,
    async (app, op_id, { context: context_id, id, place }) => {
      const { proposition } = await app.propGet({
        context_id,
        proposition_id: id,
      });
      await app.propTurnCreate({
        op_id: op_id(),
        context_id,
        proposition_id: id,
        turn: {
          kind: "witness",
          place,
          from: [],
          to: [{ subject: { profile_id: null }, reaction: null }],
          answer: null,
          implication: null,
          quote: proposition.note,
        },
      });
    },
    { id: seeded.proposition_id, place: whole(added) },
  );
  await show(page, seeded);
  await expect(scenes(page)).toHaveCount(3);
  await expect(scenes(page).first()).toHaveText(/Trước truyện/);
});

test("the column before the story scrolls away while the names stay", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 800 });
  const chapters = await chaptersOf(page);
  const places = Array.from({ length: 14 }, (_, i) =>
    whole(chapters[i % chapters.length]),
  );
  await show(page, await seed(page, BEFORE, [BEFORE, ...places]));
  const board = view(page).locator("[data-answer-board]");
  const edges = async () => {
    const left = async (locator) => (await locator.boundingBox()).x;
    return {
      name: await left(board.locator("thead .name")),
      before: await left(scenes(page).first()),
    };
  };
  await board.evaluate((box) => (box.scrollLeft = 0));
  const start = await edges();
  expect(start.before).toBeGreaterThan(start.name);
  await board.evaluate((box) => (box.scrollLeft = 200));
  const moved = await edges();
  expect(moved.name).toBeCloseTo(start.name, 0);
  expect(moved.before).toBeCloseTo(start.before - 200, 0);
});

test("the review of moved chapters names the count and opens the changed column", async ({
  page,
}) => {
  const chapters = await chaptersOf(page);
  const seeded = await seed(page, BEFORE, [
    whole(chapters[0]),
    whole(chapters[1]),
    whole(chapters[1]),
  ]);
  const turn = seeded.turns[1];
  await page.evaluate(
    ({ story, context, seeded, turn }) => {
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const labels = { people: {}, turns: {} };
      state.reviews = [
        {
          item_id: "moved",
          item_kind: "prop_shift_impact",
          scope_id: story,
          context_id: context,
          story_title: "Truyện",
          source_part: "m06_prop",
          state: "open",
          target_id: seeded.proposition_id,
          target_title: "Lá thư ở đâu?",
          target_kind: "prop_proposition",
          target_presence: "active",
          payload: {
            propositions: [seeded.proposition_id, "other"].map((id, i) => ({
              proposition_id: id,
              turn_id: i === 0 ? turn : null,
              before: labels,
              now: labels,
            })),
          },
          created_utc_ms: 1700000000000,
          resolved_utc_ms: null,
        },
      ];
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { story: STORY, context: CONTEXT, seeded, turn },
  );
  await page.goto(`/#/story/${STORY}?tab=review-queue`);
  const row = page.locator('[data-item-id="moved"]');
  await expect(row).toContainText("Dời Chương làm đổi 2 mệnh đề");
  await expect(row).toContainText("Lá thư ở đâu?");
  await row.getByRole("button", { name: /Mở mệnh đề/ }).click();
  await expect(view(page).locator(`[data-column="${turn}"]`)).toHaveAttribute(
    "aria-pressed",
    "true",
  );
});
