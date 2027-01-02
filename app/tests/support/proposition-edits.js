// Dựng dữ liệu và thao tác chung cho bộ thử sửa mệnh đề trên cầu lệnh (phiếu P-F34).
import { expect } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const CONTEXT = "00000000-0000-0000-0000-000000000011";
// Trang không chạy app: app đang chạy giữ bản kho của nó và sẽ ghi đè điều vừa dựng.
const OUTSIDE = "/src/lib/features/propositions/vi.json";

export const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
export const combo = (scope, name) =>
  scope.getByRole("combobox", { name, exact: true });
export const view = (page) => page.locator("[data-propositions]");
export const rows = (page) => view(page).locator("[data-proposition]");
export const dialog = (page) => page.getByRole("dialog");
export const toast = (page) => page.locator("[data-toast]");
export const undo = (page) => button(toast(page), "Hoàn tác").click();
export const columns = (page) => view(page).locator("[data-column]");
export const turns = (page) => view(page).locator("[data-turn]");
export const save = (page) => dialog(page).locator("footer .primary").click();

export const calls = async (page, name) =>
  (await sampleIpc((run, arg) => page.evaluate(run, arg)).calls())
    .filter(({ command }) => command === name)
    .map(({ req }) => req);

export const addFaults = (page, faults) =>
  page.evaluate(
    (list) => globalThis.lilikanSample.faults.push(...list),
    faults,
  );

const evaluate = (page, query, run, arg = {}) =>
  page.evaluate(
    async ({ source, arg, search }) => {
      const { sampleCommands, sampleOptionsFor } =
        await import("/src/lib/bridge/sample-commands.ts");
      const app = sampleCommands(sessionStorage, sampleOptionsFor(search));
      const op_id = () => crypto.randomUUID();
      return await new Function(`return (${source})`)()(app, op_id, arg);
    },
    {
      source: run.toString(),
      arg: { story: STORY, context: CONTEXT, ...arg },
      search: query,
    },
  );

// Mở trang dựng dữ liệu với đúng địa chỉ mà app sẽ dùng. Truyện mẫu có một Chương; thêm ba Chương có hai đoạn đứng sau.
export async function outside(page, query = "") {
  await page.addInitScript(installSampleHook);
  await page.goto(OUTSIDE);
  const run = (source, arg) => evaluate(page, query, source, arg);
  await run(async (app, op_id, { story, context }) => {
    for (let count = 0; count < 3; count += 1) {
      const { doc_id } = await app.libChapterCreate({
        op_id: op_id(),
        story_id: story,
        context_id: null,
        volume_id: null,
      });
      const target = { context_id: context, doc_id, pane_id: "main" };
      const { revision_id } = await app.edDocOpen({
        ...target,
        is_main_pane: true,
        workspace_key: null,
        continue_writing: false,
      });
      // Chương trống thì lượt tạo kế dùng lại chính nó.
      await app.edDocSave({
        ...target,
        op_id: op_id(),
        expected_rev: revision_id,
        save_kind: "auto",
        content: {
          type: "doc",
          content: ["Lan xuống bến.", "Cầu đã gãy."].map((text) => ({
            type: "paragraph",
            attrs: { id: op_id() },
            content: [{ type: "text", text }],
          })),
        },
      });
    }
  });
  return run;
}

// Các Chương có số theo thứ tự kể, cùng bài của chúng.
export const readChapters = (run) =>
  run(async (app, op_id, { story, context }) => {
    const { chapters } = await app.tlNarrativeList({ story_id: story });
    const { chapters: docs } = await app.libChapterList({
      story_id: story,
      scope: "story",
      context_id: context,
      volume_id: null,
    });
    return chapters
      .filter(({ number }) => number !== null)
      .map((chapter) => ({
        ...chapter,
        doc_id: docs.find(({ chapter_id }) => chapter_id === chapter.chapter_id)
          ?.doc_id,
      }));
  });

// Mỗi tên trong `titles` là một cảnh ở một đoạn có chữ của Chương.
export const addScenes = (run, doc_id, titles) =>
  run(
    async (app, op_id, { context, story, doc_id, titles }) => {
      const open = () =>
        app.edDocOpen({
          pane_id: "main",
          is_main_pane: true,
          workspace_key: null,
          continue_writing: false,
          context_id: context,
          doc_id,
        });
      const textOf = (node) =>
        node.text ?? (node.content ?? []).map(textOf).join("");
      const { content } = await open();
      const nodes = content.content.filter((item) => textOf(item) !== "");
      for (const [index, title] of titles.entries()) {
        const { revision_id } = await open();
        const node = nodes[index];
        const at = (offset) => ({ paragraph_id: node.attrs.id, offset });
        await app.tlSceneCreateFromText({
          op_id: op_id(),
          context_id: context,
          doc_id,
          revision_id,
          start: at(0),
          end: at([...textOf(node)].length),
          timeline_name: "Chính",
          fields: { title },
        });
      }
      const { chapters } = await app.tlNarrativeList({ story_id: story });
      return chapters.flatMap(({ scenes }) =>
        scenes.filter((scene) => titles.includes(scene.title)),
      );
    },
    { doc_id, titles },
  );

// Mệnh đề «Ai giết ông Bảy?» có Lan và Dì Tư. `list` là các lượt: chỗ, và phần khác với lượt mặc định (Lan nói với Độc
// giả đáp án thứ hai).
export const addQuestion = (run, { start, list = [], finals = [0] }) =>
  run(
    async (app, op_id, { story, context, start, list, finals }) => {
      const at = { context_id: context };
      const person = async (title) =>
        (
          await app.wikiProfileCreate({
            op_id: op_id(),
            scope_id: story,
            title,
            type_codes: ["character"],
          })
        ).profile_id;
      const [lan, tu] = [await person("Lan Mẫu"), await person("Dì Tư")];
      const whole = { before_story: false, scene_id: null };
      const { proposition_id } = await app.propCreate({
        ...at,
        op_id: op_id(),
        question: "Ai giết ông Bảy?",
        note: "",
        start: { ...whole, ...start },
        answers: ["Dũng", "Mèo"].map((text, index) => ({
          text,
          is_final: finals.includes(index),
        })),
        participants: [{ profile_id: lan, role: "witness" }],
        first_turn: null,
      });
      const { proposition } = await app.propGet({ ...at, proposition_id });
      const ids = [];
      for (const { place, ...rest } of list) {
        const { answer = 1, ...fields } = rest;
        const { turn_id } = await app.propTurnCreate({
          ...at,
          op_id: op_id(),
          proposition_id,
          turn: {
            kind: "say",
            place: { ...whole, ...place },
            from: [{ profile_id: lan }],
            to: [{ subject: { profile_id: null }, reaction: "believe" }],
            answer:
              answer === null
                ? null
                : {
                    answer_id: proposition.answers[answer].answer_id,
                    negated: false,
                  },
            implication: null,
            quote: "",
            ...fields,
          },
        });
        ids.push(turn_id);
      }
      return { proposition_id, lan, tu, ids, answers: proposition.answers };
    },
    { start, list, finals },
  );

// Vào app ở Chương `doc_id`, mở tab Mệnh đề rồi mở câu hỏi.
export async function openQuestion(
  page,
  query,
  doc_id,
  { detail = true } = {},
) {
  await page.goto(`/${query}#/studio/${CONTEXT}/${doc_id}`);
  await expect(page.locator(".ProseMirror").first()).toBeVisible();
  await button(page.locator("[data-tab-strip]"), "Tab mới").click();
  await page.getByRole("menuitem", { name: "Mệnh đề", exact: true }).click();
  await expect(rows(page).first()).toBeVisible();
  if (!detail) return;
  await button(rows(page), "Ai giết ông Bảy?").first().click();
  await expect(view(page).locator("[data-answer-board]")).toBeVisible();
}

// Chọn hay bỏ chọn một mục của ô chọn nhiều, rồi đóng ô.
export async function toggle(page, name, option) {
  await dialog(page).getByRole("button", { name }).click();
  await page
    .locator(".floating:popover-open [data-picker-option]")
    .filter({ hasText: option })
    .click();
  await page.keyboard.press("Escape");
}

export async function pick(page, scope, name, option) {
  await combo(scope, name).click();
  await page.getByRole("option", { name: option }).first().click();
}

export const menu = async (page, index, item) => {
  await turns(page).nth(index).locator("[data-turn-menu] button").click();
  await page.getByRole("menuitem", { name: item }).click();
};
