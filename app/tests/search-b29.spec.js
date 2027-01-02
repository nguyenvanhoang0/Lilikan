// nhóm: search, versions
import { expect, test } from "@playwright/test";
import { isWorkingProbe } from "./support/sample-ipc.js";

const id = (number) =>
  `00000000-0000-0000-0000-${String(number).padStart(12, "0")}`;
const storyId = id(1);
const contextId = id(2);
const volumeId = id(3);
const docId = id(4);
const revisionId = id(5);
const paragraphId = id(6);
const libraryContext = id(7);
const movedRevision = id(8);
const otherDraftId = id(9);
const status = { updating: false, generation: 1, analyzer_version: 1 };
const text = "🧑‍🚀 ông Sáu";
const hit = {
  source_part: "n3",
  source_kind: "doc",
  source_id: docId,
  context_id: contextId,
  revision_id: revisionId,
  segment_key: "/content/0",
  excerpt: text,
  match_utf16: [6, 13],
  title: "Doc gốc",
  volume_title: "Quyển 1",
  chapter_title: "Chương 1",
};
const counts = {
  segments: 120,
  chapters_matched: 7,
  chapters_in_scope: 40,
  drafts_matched: 0,
};

// `beside`: Chương 2 có Doc, để mở được ở khung bên (P-B95, ca 21).
async function start(page, scenario = "khop", beside = false) {
  await page.addInitScript(
    ({
      storyId,
      contextId,
      volumeId,
      docId,
      revisionId,
      paragraphId,
      libraryContext,
      movedRevision,
      otherDraftId,
      hit,
      counts,
      status,
      scenario,
      beside,
    }) => {
      window.isTauri = true;
      window.searchIpc = [];
      // Lõi trả đủ số liệu của thẻ; Ý tưởng, Wiki nay mở trong Thư viện nên Kệ cũng được vẽ (phiếu P-F97).
      window.shelfStory = (story) => ({
        description: null,
        cover_asset_id: null,
        created_utc_ms: 0,
        updated_utc_ms: 0,
        volume_count: 1,
        chapter_count: 1,
        last_edited: { utc_ms: 0, chapter: null },
        ...story,
      });
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "main" } },
        transformCallback: () => 1,
        async invoke(command, args) {
          window.searchIpc.push({ command, req: args?.req });
          const replaced = window.searchReply?.(command, args?.req);
          if (replaced) return replaced;
          const story = {
            story_id: storyId,
            context_id: contextId,
            title: "Truyện thử",
          };
          const volume = { volume_id: volumeId, title: "Quyển 1" };
          switch (command) {
            case "plugin:event|listen":
              return 1;
            case "plugin:window|is_maximized":
              return false;
            case "vault_open":
              return {
                status: "opened",
                vault_status: {
                  vault_folder: "D:\\Kho thử",
                  folder_exists: true,
                  folder_state: "ok",
                },
              };
            case "cfg_incident_get":
              return { reloaded: 0, previous_outcome: "clean" };
            case "lib_shelf_list": {
              const stories =
                scenario === "late-story"
                  ? [
                      ...Array.from({ length: 24 }, (_, i) => ({
                        story_id: `shelf-${i}`,
                        context_id: `shelf-context-${i}`,
                        title: "Truyện khác",
                      })),
                      story,
                    ]
                  : [story];
              const offset = args.req.offset ?? 0;
              const limit = args.req.limit ?? 24;
              return {
                stories: stories
                  .slice(offset, offset + limit)
                  .map(window.shelfStory),
                total_stories: stories.length,
                library_context_id: libraryContext,
                library_id: "library",
              };
            }
            case "lib_story_get":
              return {
                story: { ...story, story_id: args.req.story_id },
                context_id:
                  args.req.story_id === storyId ? contextId : args.req.story_id,
                volumes: [volume],
                chapter_count: 40,
              };
            case "lib_chapter_list":
              return {
                chapters: Array.from({ length: 40 }, (_, index) => ({
                  doc_id:
                    index === 0
                      ? docId
                      : index === 1 && beside
                        ? otherDraftId
                        : null,
                  title: `Chương ${index + 1}`,
                  chapter_no: index + 1,
                  position_no: index + 1,
                  volume_id: volumeId,
                })),
              };
            case "lib_doc_place_get":
              if (!beside) return undefined;
              return {
                kind: "chapter",
                story_id: storyId,
                story_title: story.title,
                volume_id: volumeId,
                volume_title: volume.title,
                chapter_id: args.req.doc_id,
                title: args.req.doc_id === docId ? "Mốc cũ" : "Bên cạnh",
              };
            case "cfg_scope_get":
              return {
                features: {
                  m01_idea: { value: true },
                  m02_wiki: { value: window.wikiOff !== true },
                },
              };
            case "wiki_profile_list":
              return {
                items: [],
                total: 0,
                types: [
                  { code: "character", name: "Nhân vật", hidden: false },
                  { code: "u_guild", name: "Bang hội", hidden: false },
                  { code: "term", name: "Thuật ngữ", hidden: true },
                ],
              };
            case "wiki_profile_search":
              if (window.wikiFails) throw new Error("wiki search failed");
              return window.wikiFound ?? { items: [], total: 0 };
            case "search_status":
              return scenario === "updating" && !window.searchIndexReady
                ? { ...status, updating: true }
                : status;
            case "search_query": {
              const scope = args.req.scope;
              if (scope.context_id === libraryContext) {
                const draft = {
                  ...hit,
                  context_id: libraryContext,
                  title: "Nháp Thư viện",
                  chapter_title: null,
                  volume_title: null,
                };
                const drafts =
                  scenario === "library-drafts"
                    ? [
                        draft,
                        {
                          ...draft,
                          source_id: otherDraftId,
                          title: "Nháp thứ hai",
                        },
                      ]
                    : [draft];
                const hits =
                  scope.kind === "doc"
                    ? drafts.filter(
                        ({ source_id }) => source_id === scope.doc_id,
                      )
                    : drafts;
                return {
                  hits,
                  counts: {
                    segments: hits.length,
                    chapters_matched: 0,
                    chapters_in_scope: 0,
                    drafts_matched: hits.length,
                  },
                };
              }
              return args.req.doc_kinds?.includes("draft") &&
                !args.req.doc_kinds.includes("chapter")
                ? {
                    hits: [],
                    counts: { ...counts, segments: 0, chapters_matched: 0 },
                  }
                : {
                    hits: Array.from(
                      { length: args.req.limit },
                      (_, index) => ({
                        ...hit,
                        segment_key: `/content/${index}`,
                      }),
                    ),
                    counts:
                      scenario === "capped"
                        ? {
                            ...counts,
                            segments: 1000,
                            chapters_matched: 0,
                          }
                        : counts,
                    counts_capped: scenario === "capped",
                  };
            }
            case "search_target_resolve": {
              const openingTip = args.req.version === "main_tip";
              if (scenario === "moved" && !openingTip) {
                throw {
                  code: "notfound.object",
                  retry: false,
                  detail: null,
                  fields: null,
                };
              }
              const changed =
                openingTip &&
                ["changed-start", "changed-segment", "old", "moved"].includes(
                  scenario,
                );
              const status = changed
                ? "da_doi"
                : ["bi_xoa", "ban_cu_da_don"].includes(scenario)
                  ? scenario
                  : "khop";
              const usable = status === "khop" || status === "da_doi";
              const resolution = {
                snapshot:
                  scenario === "old" && !openingTip
                    ? {
                        revision_id: revisionId,
                        version_id: revisionId,
                        can_edit: false,
                        resume: null,
                        resume_relocated: false,
                        content: {
                          type: "doc",
                          content: [
                            {
                              type: "paragraph",
                              attrs: { id: paragraphId },
                              content: [{ type: "text", text: hit.excerpt }],
                            },
                          ],
                        },
                      }
                    : null,
                status,
                doc_id: docId,
                revision_id: usable
                  ? changed
                    ? movedRevision
                    : revisionId
                  : null,
                position: !usable
                  ? null
                  : ["changed-start", "moved"].includes(scenario)
                    ? { kind: "start" }
                    : {
                        kind: "segment",
                        segment_key: "/content/0",
                        offset_utf16: changed ? 4 : 6,
                      },
              };
              if (scenario === "held") {
                return new Promise((resolve) => {
                  window.releaseSearchResolve = () => resolve(resolution);
                });
              }
              return resolution;
            }
            case "ed_doc_save":
              if (window.searchSaveFails) {
                throw {
                  code: "io.disk_full",
                  retry: false,
                  detail: null,
                  fields: null,
                };
              }
              return { revision_id: revisionId };
            case "ed_doc_open":
              return {
                revision_id:
                  args.req.is_main_pane && scenario === "stale"
                    ? contextId
                    : [
                          "old",
                          "moved",
                          "changed-start",
                          "changed-segment",
                        ].includes(scenario)
                      ? movedRevision
                      : revisionId,
                version_id: revisionId,
                can_edit: true,
                resume: null,
                resume_relocated: false,
                content: {
                  type: "doc",
                  content: [
                    {
                      type: "paragraph",
                      attrs: { id: paragraphId },
                      content: [
                        {
                          type: "text",
                          text: ["old", "changed-segment"].includes(scenario)
                            ? "ABC ông Sáu"
                            : scenario === "changed-start"
                              ? "Chữ đã đổi"
                              : hit.excerpt,
                        },
                      ],
                    },
                  ],
                },
              };
          }
        },
      };
    },
    {
      storyId,
      contextId,
      volumeId,
      docId,
      revisionId,
      paragraphId,
      libraryContext,
      movedRevision,
      otherDraftId,
      hit,
      counts,
      status,
      scenario,
      beside,
    },
  );
  await page.goto(
    scenario === "late-story" ? `/#/studio/${contextId}/${docId}` : "/#/search",
  );
}

const queryBox = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const preview = (page) =>
  page.getByRole("region", { name: "Xem nhanh", exact: true });
const calls = (page, command) =>
  page.evaluate(
    (name) => window.searchIpc.filter((call) => call.command === name),
    command,
  );
// Các lượt mở Doc, bỏ lượt chỉ hỏi bản đang viết: khung Chính hỏi thêm nó khi nhận quyền sửa (P-F46, ca 12c).
const opens = async (page) =>
  (await calls(page, "ed_doc_open")).filter(({ req }) => !isWorkingProbe(req));
const search = async (page) => {
  await queryBox(page).fill("ông Sáu");
};

// Ô «Trong» là Dropdown từ P-E13: mở bằng nút, chọn theo phần đầu của tên mục.
async function pickScope(page, name) {
  await page.getByRole("combobox", { name: "Trong", exact: true }).click();
  await page
    .getByRole("listbox", { name: "Trong" })
    .getByRole("option", { name })
    .click();
}

test("P-B29 reads the real index status through Tauri", async ({ page }) => {
  await start(page);
  await expect
    .poll(() => calls(page, "search_status"))
    .toEqual([{ command: "search_status", req: {} }]);
  await expect(page.locator("[data-index-status]")).toContainText(
    "Chỉ mục đã cập nhật",
  );
});

test("P-B29 uses full counts over the limit and sends the draft filter over Tauri", async ({
  page,
}) => {
  await start(page);
  await search(page);
  await expect(
    page.getByText(/120 đoạn trong 7 Chương \(trên 40\)/),
  ).toBeVisible();
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await page.getByRole("radio", { name: "Đoạn", exact: true }).check();
  await page.getByRole("radio", { name: "50", exact: true }).check();
  await expect
    .poll(() => calls(page, "search_query"))
    .toContainEqual({
      command: "search_query",
      req: expect.objectContaining({ query: "ông Sáu", limit: 100 }),
    });
  await expect(page.locator("[data-search-result]")).toHaveCount(50);
  await page.getByRole("button", { name: /Thêm điều kiện/ }).click();
  await page.getByRole("menuitem", { name: "Loại bản thảo" }).click();
  await page.getByRole("checkbox", { name: "Chương", exact: true }).click();
  await expect
    .poll(() => calls(page, "search_query"))
    .toContainEqual({
      command: "search_query",
      req: expect.objectContaining({ doc_kinds: ["draft"] }),
    });
  // Nghiệm thu P-B87 ca 4: lõi chỉ lọc nguồn khi màn gửi mã bản văn, ở mọi lượt tìm.
  const queries = await calls(page, "search_query");
  expect(queries.map(({ req }) => req.source_parts)).toEqual(
    queries.map(() => ["n3"]),
  );
});

// Bảng ca 7 của P-C35: chạm trần thì chỉ nói «hơn», không ghi số Chương khớp ở đâu cả.
test("P-C35 says more than the cap and hides unfinished counts", async ({
  page,
}) => {
  await start(page, "capped");
  await search(page);
  const counts = page.locator("[data-search-column] .counts");
  await expect(counts).toContainText(
    "Chương và bản thảo · hơn 1.000 đoạn (trong 40 Chương của phạm vi)",
  );
  await expect(counts.locator("strong")).toHaveText(["1.000"]);
  await expect(page.locator("[data-search-column] .partial")).toContainText(
    "Đang hiện 100 trên hơn 1.000 đoạn.",
  );
  const group = page.locator("button.group-title", { hasText: "Bản thảo" });
  await expect(group).toContainText("hơn 1.000 đoạn");
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  const density = page.locator("[data-search-density] .density-head");
  await expect(density).toBeVisible();
  await expect(density).not.toContainText("Chương có khớp");
});

test("P-B29 opens the resolved revision at its UTF-16 caret", async ({
  page,
}) => {
  await start(page);
  await search(page);
  await preview(page)
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
  await expect
    .poll(() => calls(page, "search_target_resolve"))
    .toEqual([
      {
        command: "search_target_resolve",
        req: { hit, version: "hit_revision" },
      },
    ]);
  await expect(page).toHaveURL(new RegExp(`#/studio/${contextId}/${docId}$`));
  const editor = page.locator(".tiptap");
  await expect(editor).toBeFocused();
  await expect
    .poll(() => page.evaluate(() => getSelection()?.anchorOffset))
    .toBe(6);
  await page.keyboard.insertText("X");
  await expect(editor).toHaveText("🧑‍🚀 Xông Sáu");
});

for (const [state, message] of [
  ["bi_xoa", "Chương đã bị xóa"],
  ["ban_cu_da_don", "Mốc trong kết quả đã được dọn"],
]) {
  test(`P-B29 reports ${state} without opening an unverified location`, async ({
    page,
  }) => {
    await start(page, state);
    await search(page);
    await preview(page)
      .getByRole("button", { name: "Mở bản chính hiện tại", exact: true })
      .click();
    await expect(preview(page).getByRole("status")).toContainText(message);
    await expect(page).toHaveURL(/#\/search$/);
    expect(await calls(page, "ed_doc_open")).toEqual([]);
  });
}

test("P-B29 rejects a different revision at the Studio open boundary", async ({
  page,
}) => {
  await start(page, "stale");
  await search(page);
  await preview(page)
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
  await expect(page).toHaveURL(/#\/studio\//);
  await expect(
    page.getByText("Không tìm thấy mục này", { exact: false }),
  ).toBeVisible();
  await expect(page.locator(".tiptap")).toHaveCount(0);
});

test("P-B29 discards a resolver response after selecting another segment", async ({
  page,
}) => {
  await start(page, "held");
  await search(page);
  await preview(page)
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
  await expect.poll(() => calls(page, "search_target_resolve")).toHaveLength(1);
  await preview(page).getByRole("button", { name: "Đoạn khớp sau" }).click();
  // Mới đọc 100 trên 120 đoạn nên xem nhanh không ghi k / N (P-F32).
  await expect(preview(page)).toContainText("Đoạn 2");
  await expect(preview(page)).not.toContainText(/\/ 100/);
  await page.evaluate(async () => {
    window.releaseSearchResolve();
    await new Promise(requestAnimationFrame);
    await new Promise(requestAnimationFrame);
  });
  expect(await calls(page, "ed_doc_open")).toEqual([]);
  await expect(page).toHaveURL(/#\/search$/);
});

test("P-B29 opens the actual older revision read-only", async ({ page }) => {
  await start(page, "old");
  await search(page);
  await preview(page)
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
  await expect(page).toHaveURL(/#\/studio\//);
  await expect(page.getByText("Đang mở mốc cũ")).toBeVisible();
  const editor = page.locator(".tiptap");
  await expect(editor).toHaveAttribute("contenteditable", "false");
  await expect(editor).toHaveText(text);
  expect(await calls(page, "ed_doc_open")).toEqual([]);
  expect(await calls(page, "ed_doc_save")).toEqual([]);

  await page
    .getByRole("button", { name: "Mở bản chính hiện tại", exact: true })
    .click();
  await expect(editor).toHaveAttribute("contenteditable", "true");
  await expect(editor).toHaveText("ABC ông Sáu");
  await expect(
    page.getByText("Đoạn này đã đổi trong bản chính", { exact: true }),
  ).toBeVisible();
  await expect
    .poll(() => page.evaluate(() => getSelection()?.anchorOffset))
    .toBe(4);
  expect(
    (await calls(page, "search_target_resolve")).map(({ req }) => req),
  ).toEqual([
    { hit, version: "hit_revision" },
    { hit, version: "main_tip" },
  ]);
  expect(await opens(page)).toEqual([
    {
      command: "ed_doc_open",
      req: expect.objectContaining({ is_main_pane: true }),
    },
  ]);
});

for (const [name, stops] of [
  ["the chapter itself", ["1"]],
  ["another chapter and back", ["2", "1"]],
])
  test(`P-B96 quick open of ${name} leaves the old search revision`, async ({
    page,
  }) => {
    await start(page, "old", true);
    await search(page);
    await preview(page)
      .getByRole("button", { name: "Mở ở đoạn này", exact: true })
      .click();
    await expect(page.getByText("Đang mở mốc cũ")).toBeVisible();
    for (const chapter of stops) {
      await page.keyboard.press("Control+p");
      await page.keyboard.type(chapter);
      const first = page.locator("dialog[open] [role=option]").first();
      await expect(first).toContainText(`Chương ${chapter}`);
      await page.keyboard.press("Enter");
      await expect(page.locator(".tiptap")).toHaveAttribute(
        "contenteditable",
        "true",
      );
    }
    await expect(page).toHaveURL(new RegExp(`#/studio/${contextId}/${docId}$`));
    await expect(page.getByText("Đang mở mốc cũ")).toHaveCount(0);
  });

// Phiếu P-F46, ca 12c từ kết quả Tìm kiếm: lõi giả có v1 là bản chính đặt tay, v2 chép từ v1 rồi viết thêm. `working`:
// số của bản đang viết. Bản mở theo luật của lõi: không gian `main` ra bản chính, `null` hay Viết tiếp ra bản đang viết.
async function twoVersions(page, working) {
  await page.evaluate(
    ({ ids, text, working }) => {
      const point = (no) => ({ no, id: ids[no].version, tip: ids[no].tip });
      const book = {
        main: 1,
        working,
        rows: [point(1), point(2)],
        texts: { 1: text, 2: `${text} Hai.` },
      };
      window.versionBook = book;
      const list = () => ({
        main_version_id: book.rows.find(({ no }) => no === book.main).id,
        main_auto: false,
        working_revision_id: book.rows.find(({ no }) => no === book.working)
          .tip,
        versions: book.rows.map(({ no, id, tip }) => ({
          version_id: id,
          version_no: no,
          label: null,
          source_revision_id: null,
          tip_revision_id: tip,
          created_utc_ms: 0,
        })),
        revisions: book.rows.map(({ id, tip }) => ({
          revision_id: tip,
          version_id: id,
          parent_revision_id: null,
          save_kind: "manual",
          is_content_write: true,
          saved_utc_ms: 0,
        })),
        checkpoints: [],
        last_day: { day_points: [], latest_saves: [] },
        next_version_no: book.rows.length + 1,
      });
      window.searchReply = (command, req) => {
        if (command === "pub_story_progress_get")
          return { chapters: [], records: [], targets: [], readiness: [] };
        if (req?.doc_id !== ids.doc) return undefined;
        switch (command) {
          case "ver_list":
            return list();
          case "ver_create": {
            const from = book.rows.find(
              ({ tip }) =>
                tip === (req.source_revision_id ?? list().working_revision_id),
            );
            const no = book.rows.length + 1;
            book.rows.push({ no, id: req.op_id, tip: ids[no].tip });
            book.texts[no] = book.texts[from.no];
            book.working = no;
            return {
              version_id: req.op_id,
              version_no: no,
              revision_id: ids[no].tip,
            };
          }
          case "ver_set_main": {
            const row = book.rows.find(({ id }) => id === req.version_id);
            book.main = row.no;
            return { main_version_id: row.id, main_auto: false };
          }
          case "ver_set_working": {
            const row = book.rows.find(({ id }) => id === req.version_id);
            book.working = row.no;
            return { version_id: row.id, working_revision_id: row.tip };
          }
          case "ed_resume_set":
            return {};
          case "ed_doc_open": {
            const no =
              req.workspace_key === null || req.continue_writing
                ? book.working
                : book.main;
            const { id, tip } = book.rows.find((row) => row.no === no);
            return {
              revision_id: tip,
              version_id: id,
              can_edit: req.is_main_pane,
              resume: null,
              resume_relocated: false,
              content: {
                type: "doc",
                content: [
                  {
                    type: "paragraph",
                    attrs: { id: ids.paragraph },
                    content: [{ type: "text", text: book.texts[no] }],
                  },
                ],
              },
            };
          }
        }
        return undefined;
      };
    },
    {
      ids: {
        doc: docId,
        paragraph: paragraphId,
        1: { version: id(21), tip: revisionId },
        2: { version: id(22), tip: id(32) },
        3: { tip: id(33) },
      },
      text,
      working,
    },
  );
}

const mainText = (page) =>
  page.locator("[data-frame]").first().locator(".tiptap");
const openHit = (page) =>
  preview(page)
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
const workingNotice = (page) => page.locator("[data-working-notice]");

async function openBehind(page) {
  await start(page);
  await twoVersions(page, 2);
  await search(page);
  await openHit(page);
  await expect(workingNotice(page)).toContainText(
    "Bạn đang viết v2. Khung này đang mở v1.",
  );
  await expect(mainText(page)).toHaveText(text);
  await expect(mainText(page)).toHaveAttribute("contenteditable", "false");
}

test("P-F46 case 12c: «Mở v2» leaves a search result for the written version, and the result still opens again", async ({
  page,
}) => {
  await openBehind(page);
  for (let round = 0; round < 2; round += 1) {
    await workingNotice(page)
      .getByRole("button", { name: "Mở v2", exact: true })
      .click();
    await expect(mainText(page)).toHaveText(`${text} Hai.`);
    await expect(mainText(page)).toHaveAttribute("contenteditable", "true");
    await expect(mainText(page)).toBeFocused();
    await expect(workingNotice(page)).toHaveCount(0);
    await expect(page.getByRole("alert")).toHaveCount(0);
    if (round > 0) break;
    // Mở lại chính kết quả đó: về v1, đúng chỗ khớp.
    await page.goBack();
    await openHit(page);
    await expect(workingNotice(page)).toBeVisible();
    await expect(mainText(page)).toHaveText(text);
  }
});

test("P-F46 case 12c: «Viết bản này» on a search result makes the shown version writable", async ({
  page,
}) => {
  await openBehind(page);
  await workingNotice(page)
    .getByRole("button", { name: "Viết bản này", exact: true })
    .click();
  await expect(workingNotice(page)).toHaveCount(0);
  await expect(mainText(page)).toHaveText(text);
  await expect(mainText(page)).toHaveAttribute("contenteditable", "true");
});

// Chép từ bản chính đang mở chỉ đọc (đang viết v2), và từ bản chính đang viết.
for (const working of [2, 1]) {
  test(`P-F46 case 12c: creating from a search result while v${working} is written opens the new version ready to type`, async ({
    page,
  }) => {
    if (working === 2) await openBehind(page);
    else {
      await start(page);
      await twoVersions(page, 1);
      await search(page);
      await openHit(page);
      await expect(mainText(page)).toHaveAttribute("contenteditable", "true");
    }
    await page.locator('[data-tool-button="versions"]').click();
    await page
      .getByRole("button", { name: "Tạo phiên bản…", exact: true })
      .click();
    await page
      .getByRole("dialog")
      .getByRole("button", { name: "Tạo phiên bản", exact: true })
      .click();
    await expect
      .poll(() => page.evaluate(() => window.versionBook.working))
      .toBe(3);
    await expect(mainText(page)).toHaveAttribute("contenteditable", "true");
    await expect(mainText(page)).toHaveText(text);
    await expect(workingNotice(page)).toHaveCount(0);
  });
}

// Đặt bản chính không dời chỗ viết, nên khung rời đi rồi nhận lại quyền sửa vẫn phải ở bản đang viết.
test("P-F46 case 12: after choosing another main version, a search result that takes the right back stays at the written version", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1900, height: 900 });
  await start(page, "khop", true);
  await twoVersions(page, 1);
  await search(page);
  await openHit(page);
  await expect(mainText(page)).toHaveAttribute("contenteditable", "true");
  await page.locator('[data-tool-button="versions"]').click();
  await page
    .getByRole("button", { name: "Đặt làm bản chính…", exact: true })
    .click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Đặt làm bản chính", exact: true })
    .click();
  await expect.poll(() => page.evaluate(() => window.versionBook.main)).toBe(2);
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page.getByRole("button", { name: /^Mở Chương 2/ }).click();
  const [main, side] = [0, 1].map((at) => page.locator("[data-frame]").nth(at));
  for (const [frame, other] of [
    [side, main],
    [main, side],
  ]) {
    await frame.getByRole("button", { name: "Sửa ở đây", exact: true }).click();
    await expect(frame.locator(".tiptap")).toHaveAttribute(
      "contenteditable",
      "true",
    );
    await expect(other.locator(".tiptap")).toHaveAttribute(
      "contenteditable",
      "false",
    );
  }
  await expect(mainText(page)).toHaveText(text);
  await expect(workingNotice(page)).toHaveCount(0);
});

// Mốc cũ của Chương 1 ở khung Chính, Chương 2 ở khung Phụ. Mở nhanh không được để chữ cũ mất dòng báo (duyệt vòng 1).
async function oldBeside(page) {
  await page.setViewportSize({ width: 1440, height: 800 });
  await start(page, "old", true);
  await search(page);
  await preview(page)
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
  await expect(page.getByText("Đang mở mốc cũ")).toBeVisible();
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page.getByRole("button", { name: /^Mở Chương 2/ }).click();
  const first = page.locator("[data-frame]").first();
  const second = page.locator("[data-frame]").nth(1);
  await expect(second.locator(".tiptap")).toBeVisible();
  return { first, second };
}

async function quickOpenChapter(page, number) {
  await page.keyboard.press("Control+p");
  await page.keyboard.type(String(number));
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText(`Chương ${number}`);
  await page.keyboard.press("Enter");
  await expect(page.locator("dialog[open]")).toHaveCount(0);
}

async function showsOldRevision(frame) {
  await expect(frame.locator(".tiptap")).toHaveText(text);
  await expect(frame.getByText("Đang mở mốc cũ")).toBeVisible();
  await expect(
    frame.getByRole("button", { name: "Mở bản chính hiện tại", exact: true }),
  ).toBeVisible();
}

test("P-E84 Ctrl+Enter on the chapter of an old revision only goes to its frame", async ({
  page,
}) => {
  const { first, second } = await oldBeside(page);
  await second.locator("[data-frame-body]").focus();
  await page.keyboard.press("Control+p");
  await page.keyboard.type("1");
  await expect(
    page.locator("dialog[open] [role=option]").first(),
  ).toContainText("Chương 1");
  await page.keyboard.press("Control+Enter");
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await expect(first.locator("[data-frame-body]")).toBeFocused();
  await showsOldRevision(first);
  await expect(page.locator("[data-frame]")).toHaveCount(2);
});

for (const sideEdits of [true, false])
  test(`P-B96 quick open of an old revision beside ${sideEdits ? "an edited" : "a read-only"} frame reads the current text`, async ({
    page,
  }) => {
    const { first, second } = await oldBeside(page);
    if (sideEdits) {
      await second
        .getByRole("button", { name: "Sửa ở đây", exact: true })
        .click();
      await expect(second.locator(".tiptap")).toHaveAttribute(
        "contenteditable",
        "true",
      );
    }
    await showsOldRevision(first);
    await quickOpenChapter(page, 1);
    await expect(first.locator(".tiptap")).toHaveText("ABC ông Sáu");
    await expect(page.getByText("Đang mở mốc cũ")).toHaveCount(0);
    await expect(first.locator(".tiptap")).toHaveAttribute(
      "contenteditable",
      String(!sideEdits),
    );
    expect((await opens(page)).at(-1)?.req).toMatchObject({
      doc_id: docId,
      is_main_pane: !sideEdits,
    });
  });

test("P-B96 quick open of the other frame leaves the old revision as it is, until its own chapter is chosen", async ({
  page,
}) => {
  const { first, second } = await oldBeside(page);
  await quickOpenChapter(page, 2);
  await expect(second.locator(".tiptap")).toHaveAttribute(
    "contenteditable",
    "true",
  );
  await expect(page).toHaveURL(
    new RegExp(`#/studio/${contextId}/${otherDraftId}$`),
  );
  await showsOldRevision(first);

  await quickOpenChapter(page, 1);
  await expect(first.locator(".tiptap")).toHaveText("ABC ông Sáu");
  await expect(first.locator(".tiptap")).toHaveAttribute(
    "contenteditable",
    "true",
  );
  await expect(page.getByText("Đang mở mốc cũ")).toHaveCount(0);
});

test("P-B96 a failed save keeps the old revision with its notice", async ({
  page,
}) => {
  const { first, second } = await oldBeside(page);
  await quickOpenChapter(page, 2);
  await expect(second.locator(".tiptap")).toBeFocused();
  await page.evaluate(() => {
    window.searchSaveFails = true;
  });
  await page.keyboard.type("Chưa lưu");
  await quickOpenChapter(page, 1);
  await expect(second.getByRole("alert")).toBeVisible();
  await expect(second.locator(".tiptap")).toContainText("Chưa lưu");
  await showsOldRevision(first);
});

test("P-B96 leaving an old revision through the address never keeps its text without the notice", async ({
  page,
}) => {
  const { first } = await oldBeside(page);
  await page.evaluate((hash) => {
    location.hash = hash;
  }, `#/studio/${contextId}/${otherDraftId}`);
  await expect(page.getByText("Đang mở mốc cũ")).toHaveCount(0);
  await expect(first.locator(".tiptap")).toHaveText("ABC ông Sáu");
});

test("P-B95 case 21: a side frame takes the right from an old revision, and opening the tip changes only the main frame", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await start(page, "old", true);
  await search(page);
  await preview(page)
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
  await expect(page.getByText("Đang mở mốc cũ")).toBeVisible();
  await page.getByRole("button", { name: /^Bố cục của tab/ }).click();
  await page
    .getByRole("menuitemradio", { name: "Hai cột", exact: true })
    .click();
  await page.getByRole("button", { name: /^Mở Chương 2/ }).click();
  const main = page.locator("[data-frame]").first();
  const side = page.locator("[data-frame]").nth(1);
  // Mốc cũ không giữ quyền sửa.
  await expect(page.getByText("Đang sửa")).toHaveCount(0);
  await side.getByRole("button", { name: "Sửa ở đây", exact: true }).click();
  await expect(side.locator(".tiptap")).toHaveAttribute(
    "contenteditable",
    "true",
  );
  await expect(main.getByText("Đang mở mốc cũ")).toBeVisible();

  await page
    .getByRole("button", { name: "Mở bản chính hiện tại", exact: true })
    .click();
  await expect(main.locator(".tiptap")).toHaveText("ABC ông Sáu");
  await expect(main.locator(".tiptap")).toHaveAttribute(
    "contenteditable",
    "false",
  );
  await expect(side.locator(".tiptap")).toHaveAttribute(
    "contenteditable",
    "true",
  );
  expect(
    (await opens(page)).map(({ req }) => [req.doc_id, req.is_main_pane]),
  ).toEqual([
    [otherDraftId, false],
    [otherDraftId, true],
    [docId, false],
  ]);
});

for (const [scenario, offset] of [
  ["changed-start", 0],
  ["changed-segment", 4],
]) {
  test(`R1 opens ${scenario} at the verified position with a note`, async ({
    page,
  }) => {
    await start(page, scenario);
    await search(page);
    await preview(page)
      .getByRole("button", { name: "Mở bản chính hiện tại", exact: true })
      .click();
    await expect(page).toHaveURL(/#\/studio\//);
    await expect(
      page.getByText("Đoạn này đã đổi trong bản chính", { exact: true }),
    ).toBeVisible();
    await expect
      .poll(() => page.evaluate(() => getSelection()?.anchorOffset))
      .toBe(offset);
  });
}

test("R1 moved Doc with a broken old revision still opens the tip", async ({
  page,
}) => {
  await start(page, "moved");
  await search(page);
  const panel = preview(page);
  await panel
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
  const notice = panel.getByRole("status");
  await expect(notice).toContainText("Không mở được mốc của đoạn này");
  await notice
    .getByRole("button", { name: "Mở bản chính hiện tại", exact: true })
    .click();
  await expect(page).toHaveURL(/#\/studio\//);
  await expect(
    page.getByText("Đoạn này đã đổi trong bản chính", { exact: true }),
  ).toBeVisible();
});

test("R1 finds independent Library drafts without a Chapter denominator", async ({
  page,
}) => {
  await start(page);
  await search(page);
  await pickScope(page, /^Thư viện ·/);
  await expect(
    page.getByText("Chương và bản thảo · 1 đoạn trong 1 nháp", { exact: true }),
  ).toBeVisible();
  await expect(
    page.getByText("Nháp Thư viện", { exact: true }).first(),
  ).toBeVisible();
  expect((await calls(page, "search_query")).at(-1)?.req.scope).toEqual({
    kind: "context",
    context_id: libraryContext,
  });
  await expect(
    page.getByText("Hồ sơ Wiki · không áp ở Thư viện"),
  ).toBeVisible();
  expect(
    (await calls(page, "wiki_profile_search")).map(({ req }) => req.scope_id),
  ).not.toContain("library");
});

// Nghiệm thu P-K19 ca 8: nhóm «Hồ sơ Wiki» trên dữ liệu của lõi.
const wikiMatch = (rest) => ({
  profile_id: id(70),
  title: "Ông Sáu",
  types: ["u_guild"],
  summary: "Người giữ bến",
  other_names: [{ text: "chú Sáu", merged: false }],
  place: { kind: "title" },
  hidden: false,
  excerpt: "Ông Sáu",
  match_utf16: [0, 7],
  ...rest,
});

test("P-K19 lists the profiles of the core and opens one", async ({ page }) => {
  await start(page);
  await page.evaluate(
    (items) => (window.wikiFound = { items, total: 23 }),
    [
      wikiMatch({}),
      wikiMatch({
        profile_id: id(71),
        title: "Hạnh",
        types: ["character"],
        place: { kind: "field", name: "Người thân" },
        hidden: true,
        excerpt: "Cháu ông Sáu.",
        match_utf16: [5, 12],
      }),
    ],
  );
  await search(page);
  const list = page.getByRole("region", { name: "Kết quả tìm", exact: true });
  const wiki = list
    .locator("[data-search-result]")
    .filter({ hasText: "Hồ sơ Wiki" });
  await expect(wiki).toHaveCount(2);
  await expect(wiki.first()).toContainText("khớp tên");
  await expect(wiki.first()).toContainText("Bang hội");
  await expect(wiki.first().locator("strong mark")).toHaveText("Ông Sáu");
  await expect(wiki.last()).toContainText("khớp nội dung");
  await expect(wiki.last()).toContainText("mục ẩn");
  await expect(wiki.last()).toContainText("Người thân:");
  await expect(wiki.last().locator(".excerpt mark")).toHaveText("ông Sáu");
  await expect(
    list.getByRole("button", { name: "Hồ sơ Wiki", exact: true }),
  ).toContainText("2 trong 23 hồ sơ");
  expect((await calls(page, "wiki_profile_search")).at(-1).req).toEqual({
    scope_id: storyId,
    text: "ông Sáu",
    types: [],
    limit: 20,
  });
  await page.getByRole("button", { name: "Tìm không dấu «ong Sau»" }).click();
  await expect
    .poll(
      async () => (await calls(page, "wiki_profile_search")).at(-1).req.text,
    )
    .toBe("ong Sau");

  await wiki.last().click();
  // Chờ P-G08: lõi chưa tìm theo bí danh nên chưa mời.
  await expect(
    preview(page).getByRole("button", { name: /Tìm chỗ nhắc/ }),
  ).toHaveCount(0);
  await expect(preview(page)).toContainText("Cháu ông Sáu.");
  await preview(page).getByRole("button", { name: "Mở hồ sơ" }).click();
  await expect(page).toHaveURL(new RegExp(`#/p/wiki-profile\\?id=${id(71)}$`));
});

test("P-K19 keeps the chapters when Wiki is off or fails", async ({ page }) => {
  await start(page);
  await page.evaluate(() => (window.wikiOff = true));
  await search(page);
  const segments = page.getByText(/Chương và bản thảo|120 đoạn/).first();
  await expect(segments).toBeVisible();
  await expect(page.getByText(/^\s*Hồ sơ Wiki ·/)).toHaveCount(0);
  expect(await calls(page, "wiki_profile_search")).toEqual([]);

  await page.evaluate(() => {
    window.wikiOff = false;
    window.wikiFails = true;
  });
  await queryBox(page).fill("bến Gió");
  await expect(page.getByText("Hồ sơ Wiki · chưa tìm được")).toBeVisible();
  await expect(segments).toBeVisible();
});

test("R2 searches the current independent draft before offering the Library scope", async ({
  page,
}) => {
  await start(page, "library-drafts");
  await search(page);
  const scope = page.getByRole("combobox", { name: "Trong" });
  const drafts = page.locator("[data-search-result]");
  await pickScope(page, /^Thư viện ·/);
  await expect(drafts).toHaveText([/Nháp Thư viện/, /Nháp thứ hai/]);
  await preview(page)
    .getByRole("button", { name: "Mở ở đoạn này", exact: true })
    .click();
  await expect(page).toHaveURL(
    new RegExp(`#/studio/${libraryContext}/${docId}$`),
  );
  await expect(page.locator(".tiptap")).toBeFocused();
  const queryCount = (await calls(page, "search_query")).length;
  const storyCalls = (await calls(page, "lib_story_get")).length;
  const chapterCalls = (await calls(page, "lib_chapter_list")).length;
  await page.getByRole("link", { name: "Tìm kiếm", exact: true }).click();
  const currentScope = {
    kind: "doc",
    context_id: libraryContext,
    doc_id: docId,
  };
  await expect
    .poll(
      async () =>
        (await calls(page, "search_query")).slice(queryCount)[0]?.req.scope,
    )
    .toEqual(currentScope);
  await expect(scope).toHaveText("Nháp");
  await expect(drafts).toHaveText([/Nháp Thư viện/]);
  await expect(
    page.getByText("Chương và bản thảo · 1 đoạn trong 1 nháp", { exact: true }),
  ).toBeVisible();
  expect(await calls(page, "lib_story_get")).toHaveLength(storyCalls);
  expect(await calls(page, "lib_chapter_list")).toHaveLength(chapterCalls);

  await pickScope(page, /^Thư viện ·/);
  await expect(drafts).toHaveText([/Nháp Thư viện/, /Nháp thứ hai/]);
  expect((await calls(page, "search_query")).at(-1)?.req.scope).toEqual({
    kind: "context",
    context_id: libraryContext,
  });
  await pickScope(page, /^Nháp$/);
  await expect(drafts).toHaveText([/Nháp Thư viện/]);
  expect((await calls(page, "search_query")).at(-1)?.req.scope).toEqual(
    currentScope,
  );
});

test("R1 finds the active Story, Volume and Chapter beyond the first shelf page", async ({
  page,
}) => {
  await start(page, "late-story");
  await expect(page.locator(".tiptap")).toBeVisible();
  await page.getByRole("link", { name: "Tìm kiếm", exact: true }).click();
  await search(page);
  const scope = page.getByRole("combobox", { name: "Trong", exact: true });
  await expect(scope).toHaveText("Truyện · Truyện thử");
  await scope.click();
  await expect(
    page.getByRole("listbox", { name: "Trong" }).getByRole("option"),
  ).toHaveText([
    ...Array(24).fill(/^\s*Truyện · Truyện khác/),
    /^\s*Truyện · Truyện thử/,
    /^\s*Quyển · Quyển 1/,
    /^\s*Chương · Chương 1/,
    /^\s*Thư viện · Bản thảo độc lập/,
  ]);
  await scope.press("Escape");
  await pickScope(page, /^Chương ·/);
  await expect
    .poll(() => calls(page, "search_query"))
    .toContainEqual({
      command: "search_query",
      req: expect.objectContaining({
        scope: { kind: "doc", context_id: contextId, doc_id: docId },
      }),
    });
});

test("R1 paginates available hits independently of the N5 limit", async ({
  page,
}) => {
  await start(page);
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  await page.getByRole("radio", { name: "Đoạn", exact: true }).check();
  const next = page.getByRole("button", { name: "Trang sau" });
  await next.click();
  await expect(page.locator("[data-search-result]").first()).toContainText(
    "Đoạn 26",
  );
  await page.getByRole("radio", { name: "50", exact: true }).check();
  await expect(page.locator("[data-search-result]")).toHaveCount(50);
  await next.click();
  await expect(page.locator("[data-search-result]").first()).toContainText(
    "Đoạn 51",
  );
  expect(
    new Set((await calls(page, "search_query")).map(({ req }) => req.limit)),
  ).toEqual(new Set([100]));
});

test("R1 keeps the N5 automatic choice for accentless queries", async ({
  page,
}) => {
  await start(page);
  await queryBox(page).fill("ong sau");
  await expect(
    page.getByText("Khớp không dấu · vì truy vấn không dấu", { exact: true }),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Tìm có dấu", exact: true }),
  ).toHaveCount(0);
  await expect
    .poll(() => calls(page, "search_query"))
    .toContainEqual({
      command: "search_query",
      req: expect.objectContaining({ query: "ong sau" }),
    });
});

// Hồi quy đã xanh trên mã cũ: trạng thái IPC hiển thị từ lúc mở màn.
test("P-B29 shows the updating index status before typing a query", async ({
  page,
}) => {
  await start(page, "updating");
  const badge = page.locator("[data-index-status]");
  await expect(badge).toHaveAttribute("data-state", "updating");
  await expect(badge).toHaveText("Đang cập nhật chỉ mục");
  await expect(queryBox(page)).toHaveValue("");
  expect(await calls(page, "search_query")).toEqual([]);
});

test("R1 searches the published index while updating and refreshes when caught up", async ({
  page,
}) => {
  await start(page, "updating");
  await search(page);
  const badge = page.locator("[data-index-status]");
  await expect(badge).toContainText("Đang cập nhật chỉ mục");
  await expect(page.getByText(/120 đoạn trong 7 Chương/)).toBeVisible();
  const before = (await calls(page, "search_query")).length;

  await page.evaluate(() => {
    window.searchIndexReady = true;
  });
  await expect(badge).toContainText("Chỉ mục đã cập nhật");
  await expect
    .poll(async () => (await calls(page, "search_query")).length)
    .toBeGreaterThan(before);
});

// Kết quả nhiều Quyển, tên tùy ý; Quyển không có tên là Chương ngoài Quyển (phiếu P-E13).
async function startVolumes(
  page,
  titles,
  storyTitle = "Truyện thử",
  drafts = 0,
) {
  await page.addInitScript(
    ({
      hit,
      titles,
      storyTitle,
      storyId,
      contextId,
      libraryContext,
      drafts,
    }) => {
      const chapters = titles.flatMap((title, volume) =>
        [0, 1, 2].map((offset) => ({
          doc_id: `10000000-0000-0000-0000-${String(volume * 3 + offset).padStart(12, "0")}`,
          title: `Chương ${volume * 3 + offset + 1}`,
          chapter_no: volume * 3 + offset + 1,
          position_no: volume * 3 + offset + 1,
          volume_id: title === null ? null : `volume-${volume}`,
          volume_title: title,
        })),
      );
      window.searchReply = (command) => {
        const story = { story_id: storyId, title: storyTitle };
        if (command === "lib_shelf_list")
          return {
            stories: [window.shelfStory(story)],
            total_stories: 1,
            library_context_id: libraryContext,
          };
        if (command === "lib_story_get")
          return {
            story,
            context_id: contextId,
            volumes: titles.flatMap((title, volume) =>
              title === null ? [] : [{ volume_id: `volume-${volume}`, title }],
            ),
            chapter_count: chapters.length,
          };
        if (command === "lib_chapter_list") return { chapters };
        if (command === "search_query")
          return {
            hits: [
              ...chapters.map((chapter) => ({
                ...hit,
                source_id: chapter.doc_id,
                chapter_title: chapter.title,
                volume_title: chapter.volume_title,
              })),
              ...Array.from({ length: drafts }, (_, index) => ({
                ...hit,
                source_id: `20000000-0000-0000-0000-${String(index).padStart(12, "0")}`,
                title: `Nháp ${index + 1}`,
                chapter_title: null,
                volume_title: null,
              })),
            ],
            counts: {
              segments: chapters.length + drafts,
              chapters_matched: chapters.length,
              chapters_in_scope: chapters.length,
              drafts_matched: drafts,
            },
          };
        return undefined;
      };
    },
    {
      hit,
      titles,
      storyTitle,
      storyId,
      contextId,
      libraryContext,
      drafts,
    },
  );
  await start(page);
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
}

const longTitle = "Quyển rất dài ".repeat(15).slice(0, 200);
for (const [name, titles, storyTitle] of [
  ["one volume", ["Quyển 1"]],
  ["twelve volumes", Array.from({ length: 12 }, (_, i) => `Quyển ${i + 1}`)],
  ["chapters outside volumes", [null, "Quyển 1", null]],
  ["200 character names", [longTitle, `${longTitle}2`], longTitle],
]) {
  for (const width of [1440, 840, 360])
    test(
      `P-E13 density strip fits ${name} at ${width} pixels`,
      { tag: width === 360 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 900 });
        await startVolumes(page, titles, storyTitle);
        const density = page.locator("[data-search-density]");
        const labels = density.locator(".volume-label");
        await expect(labels).toHaveText(
          titles.map((title) => (title ?? "Ngoài Quyển").trim()),
        );
        await expect(labels.last()).toHaveAttribute(
          "title",
          titles.at(-1) ?? "Ngoài Quyển",
        );
        const outer = await density.boundingBox();
        const groups = density.locator(".density-volume");
        const boxes = await groups.evaluateAll((nodes) =>
          nodes.map((node) => {
            const { left, right } = node.getBoundingClientRect();
            return { left, right };
          }),
        );
        expect(boxes[0].left).toBeGreaterThanOrEqual(outer.x);
        expect(boxes.at(-1).right).toBeLessThanOrEqual(outer.x + outer.width);
        // Khe 4 px giữa hai Quyển; mọi nhãn nằm gọn dưới các cột của Quyển mình.
        for (let index = 1; index < boxes.length; index += 1)
          expect(boxes[index].left - boxes[index - 1].right).toBeCloseTo(4, 1);
        expect(
          await labels.evaluateAll((nodes) =>
            nodes.every(
              (node) =>
                node.getBoundingClientRect().right <=
                  node.parentElement.getBoundingClientRect().right + 0.1 &&
                getComputedStyle(node).textOverflow === "ellipsis",
            ),
          ),
        ).toBe(true);
        expect(
          await page.locator("html").evaluate((node) => node.scrollWidth),
        ).toBe(width);
        expect(
          await page
            .locator("[data-search-page]")
            .evaluate((node) => node.scrollWidth - node.clientWidth),
        ).toBe(0);
      },
    );
}

// Cấp Đoạn: dải vẫn cho biết Chương đang xem (duyệt vòng 1 #1178).
test("P-E13 density strip follows the chapter of the selected segment", async ({
  page,
}) => {
  await startVolumes(page, ["Quyển 1", "Quyển 2"], "Truyện thử", 1);
  await page.getByRole("radio", { name: "Đoạn", exact: true }).check();
  const density = page.locator("[data-search-density]");
  const pressed = density.locator(".viewed-bar");
  const strip = density.getByRole("slider");
  const results = page.locator("[data-search-result]");
  await expect(results).toHaveCount(7);
  for (const chapter of [1, 5, 6]) {
    await results.filter({ hasText: `Chương ${chapter}` }).click();
    await expect(
      preview(page).getByRole("heading", { name: `Chương ${chapter}` }),
    ).toBeVisible();
    await expect(density.locator(".viewed")).toHaveText(
      `Đang xem: Chương ${chapter}`,
    );
    await expect(pressed).toHaveCount(1);
    await expect(strip).toHaveAttribute(
      "aria-valuetext",
      new RegExp(`^Chương ${chapter} `),
    );
  }
  // Nháp không có cột trên dải.
  await results.filter({ hasText: "Nháp 1" }).click();
  await expect(density.locator(".viewed")).toHaveText(/^Bấm vào cột/);
  await expect(pressed).toHaveCount(0);
  // Từ Chương 5, mũi tên phải sang Chương 6 chứ không về đầu dải.
  await results.filter({ hasText: "Chương 5" }).click();
  await strip.focus();
  await page.keyboard.press("ArrowRight");
  await expect(density.locator(".viewed")).toHaveText("Đang xem: Chương 6");
  await expect(strip).toBeFocused();
});

test("P-E13 omits totals that only cover the hits read so far", async ({
  page,
}) => {
  await start(page);
  await search(page);
  await page.getByRole("radio", { name: "Nâng cao" }).check();
  const density = page.locator("[data-search-density]");
  await expect(density).toContainText("7 / 40 Chương có khớp");
  await expect(density).not.toContainText("nhiều nhất");
  const list = page.getByRole("region", { name: "Kết quả tìm", exact: true });
  await expect(
    list.getByRole("button", { name: "Bản thảo", exact: true }),
  ).toContainText("120 đoạn");
  await expect(
    list.getByRole("button", { name: "Quyển 1", exact: true }),
  ).not.toContainText("mục");
  // Xem nhanh của Quyển cũng không ghi số tính từ phần đã đọc.
  await page.getByRole("radio", { name: "Quyển", exact: true }).check();
  await page
    .locator("[data-search-result]")
    .filter({ hasText: "Quyển 1" })
    .click();
  await expect(
    preview(page).getByRole("heading", { name: "Quyển 1" }),
  ).toBeVisible();
  await expect(
    preview(page).getByRole("button", { name: "Xem các Chương" }),
  ).toBeVisible();
  await expect(preview(page).locator("dt")).toHaveCount(0);
});

test("P-E13 counts drafts apart from chapters outside volumes", async ({
  page,
}) => {
  await startVolumes(page, [null], "Truyện thử", 2);
  const list = page.getByRole("region", { name: "Kết quả tìm", exact: true });
  await expect(
    list.getByRole("button", { name: "Ngoài Quyển", exact: true }),
  ).toContainText("3 mục · 3 đoạn");
  await page.getByRole("radio", { name: "Quyển", exact: true }).check();
  await list
    .locator("[data-search-result]")
    .filter({ hasText: "Ngoài Quyển" })
    .click();
  const facts = preview(page);
  await expect(facts.locator("dt")).toHaveText([
    "Chương có khớp",
    "Đoạn khớp",
    "Nhiều nhất",
    "Nháp",
  ]);
  await expect(facts.locator("dd").first()).toHaveText("3 / 3");
  await expect(facts.locator("dd").last()).toHaveText("2");
});

test("P-E13 volume preview leaves out the chapter ratio when only drafts match", async ({
  page,
}) => {
  await startVolumes(page, [], "Truyện thử", 2);
  await page.getByRole("radio", { name: "Quyển", exact: true }).check();
  await page.locator("[data-search-result]").click();
  await expect(preview(page).locator("dt")).toHaveText([
    "Đoạn khớp",
    "Nhiều nhất",
    "Nháp",
  ]);
});

test("P-E13 volume note stays on one line beside a 200 character name", async ({
  page,
}) => {
  await startVolumes(page, [longTitle]);
  const note = page
    .getByRole("region", { name: "Kết quả tìm", exact: true })
    .locator(".volume small");
  await expect(note).toHaveText("3 mục · 3 đoạn");
  expect(
    await note.evaluate((node) => {
      const range = document.createRange();
      range.selectNodeContents(node);
      return new Set(
        Array.from(range.getClientRects(), ({ top }) => Math.round(top)),
      ).size;
    }),
  ).toBe(1);
});

// Phiếu P-F43, hàng 1 đến 4: hai Truyện trên bộ lệnh thật giả lập.
const otherStory = id(41);
const otherContext = id(42);
async function twoStories(page, total = 2) {
  await page.addInitScript(
    ({
      storyId,
      contextId,
      otherStory,
      otherContext,
      libraryContext,
      total,
    }) => {
      const shelf = [
        { story_id: otherStory, context_id: otherContext, title: "Vừa viết" },
        ...Array.from({ length: total - 2 }, (_, index) => ({
          story_id: `more-${index}`,
          context_id: `more-context-${index}`,
          title: `Truyện ${index + 3}`,
        })),
        { story_id: storyId, context_id: contextId, title: "Truyện thử" },
      ];
      window.searchReply = (command, req) => {
        if (command === "lib_shelf_list") {
          const offset = req.offset ?? 0;
          // Kệ không xin xếp theo lần viết thì Truyện vừa viết không đứng đầu.
          const ordered =
            req.sort === "edited_utc_ms" ? shelf : [...shelf].reverse();
          return Promise.resolve({
            stories: ordered.slice(offset, offset + 24).map(window.shelfStory),
            total_stories: shelf.length,
            library_context_id: libraryContext,
            library_id: "library",
          });
        }
        if (command === "lib_story_get" && req.story_id === otherStory)
          return Promise.resolve({
            story: shelf[0],
            context_id: otherContext,
            volumes: [
              { volume_id: "other-1", title: "Quyển A" },
              { volume_id: "other-2", title: "Quyển B" },
            ],
            chapter_count: 1,
          });
        return undefined;
      };
    },
    { storyId, contextId, otherStory, otherContext, libraryContext, total },
  );
}
const scopeOptions = (page) =>
  page.getByRole("listbox", { name: "Trong" }).getByRole("option");
const lastScope = async (page) =>
  (await calls(page, "search_query")).at(-1)?.req.scope;

test("P-F43 rows 1 to 3: the last written story comes first and any of 60 can be chosen", async ({
  page,
}) => {
  await start(page);
  await twoStories(page, 60);
  await page.goto("/#/search");
  await page.reload();
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill("ông Sáu");
  const scope = page.getByRole("combobox", { name: "Trong", exact: true });
  await expect(scope).toHaveText("Truyện · Vừa viết");
  await expect
    .poll(() => lastScope(page))
    .toEqual({ kind: "context", context_id: otherContext });
  await scope.click();
  await expect(
    scopeOptions(page).filter({ hasText: /^\s*Truyện ·/ }),
  ).toHaveCount(60);
  await expect(scopeOptions(page).nth(1)).toHaveText(/^\s*Quyển · Quyển A/);
  await expect(scopeOptions(page).nth(2)).toHaveText(/^\s*Quyển · Quyển B/);
  // Chưa mở Truyện nào thì không Truyện nào là «đang mở».
  await expect(scopeOptions(page).getByText("Truyện đang mở")).toHaveCount(0);
  await scope.press("Escape");

  await pickScope(page, /Quyển B/);
  await expect
    .poll(() => lastScope(page))
    .toEqual({
      kind: "volume",
      context_id: otherContext,
      volume_id: "other-2",
    });
  await pickScope(page, /Truyện thử/);
  await expect
    .poll(() => lastScope(page))
    .toEqual({ kind: "context", context_id: contextId });
  // Mục lục đọc lại theo Truyện vừa chọn.
  expect((await calls(page, "lib_chapter_list")).at(-1)?.req.story_id).toBe(
    storyId,
  );
  await scope.click();
  await expect(scopeOptions(page).filter({ hasText: "Quyển A" })).toHaveCount(
    0,
  );
  await expect(scopeOptions(page).filter({ hasText: "Quyển 1" })).toHaveCount(
    1,
  );
});

test("P-F43 row 3: only the story open for writing is called the open one", async ({
  page,
}) => {
  await start(page);
  await twoStories(page);
  await page.goto(`/#/studio/${contextId}/${docId}`);
  await page.reload();
  await expect(page.locator(".tiptap")).toBeVisible();
  await page.getByRole("link", { name: "Tìm kiếm", exact: true }).click();
  const scope = page.getByRole("combobox", { name: "Trong", exact: true });
  await expect(scope).toHaveText("Truyện · Truyện thử");
  await scope.click();
  await expect(
    scopeOptions(page).filter({ hasText: "Truyện đang mở" }),
  ).toHaveText([/Truyện thử/]);
  await expect(scopeOptions(page).first()).toHaveText(/^\s*Truyện · Vừa viết/);
});

test("P-F43 row 12: a long chapter name is cut inside the header", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await start(page);
  const title = "Đêm dài bên bến ".repeat(12).trim();
  await page.addInitScript(
    ({ storyId, volumeId, docId, title }) => {
      window.searchReply = (command) =>
        command === "lib_doc_place_get"
          ? Promise.resolve({
              kind: "chapter",
              story_id: storyId,
              story_title: "Truyện thử",
              volume_id: volumeId,
              volume_title: "Quyển 1",
              chapter_id: docId,
              title,
            })
          : undefined;
    },
    { storyId, volumeId, docId, title },
  );
  await page.goto(`/#/studio/${contextId}/${docId}`);
  await page.reload();
  await expect(page.locator(".tiptap")).toBeVisible();
  await page.getByRole("link", { name: "Tìm kiếm", exact: true }).click();
  const header = page.locator("[data-search-header]");
  const back = header.getByRole("button");
  await expect(back).toContainText(title);
  await expect(back).toHaveAttribute("title", "Esc · câu tìm vẫn được giữ");
  const shape = await back.evaluate((node) => ({
    cut: node.scrollWidth > node.clientWidth,
    overflow: getComputedStyle(node).textOverflow,
  }));
  expect(shape).toEqual({ cut: true, overflow: "ellipsis" });
  // Tên dài không đẩy tiêu đề hay ô Mức xuống dòng khác.
  const middle = async (item) => {
    const { y, height } = await item.boundingBox();
    return Math.round(y + height / 2);
  };
  expect(await middle(back)).toBe(
    await middle(header.getByRole("radiogroup", { name: "Mức" })),
  );
});

test("P-F43 row 4: an independent draft still offers every story", async ({
  page,
}) => {
  await start(page, "library-drafts");
  await twoStories(page);
  await page.goto(`/#/studio/${libraryContext}/${docId}`);
  await page.reload();
  await expect(page.locator(".tiptap")).toBeVisible();
  await page.getByRole("link", { name: "Tìm kiếm", exact: true }).click();
  await page.getByRole("combobox", { name: "Trong", exact: true }).click();
  await expect(scopeOptions(page)).toHaveText([
    /^\s*Nháp/,
    /^\s*Truyện · Vừa viết/,
    /^\s*Truyện · Truyện thử/,
    /^\s*Thư viện/,
  ]);
});

test("P-F43 row 9: the words go to the tools that are on for the chosen story", async ({
  page,
}) => {
  await start(page);
  await twoStories(page);
  await page.addInitScript((otherStory) => {
    const reply = window.searchReply;
    window.searchReply = (command, req) => {
      if (command === "search_query")
        return Promise.resolve({
          hits: [],
          counts: {
            segments: 0,
            chapters_matched: 0,
            chapters_in_scope: 1,
            drafts_matched: 0,
          },
          counts_capped: false,
        });
      if (command === "cfg_scope_get") {
        // Truyện vừa viết bật cả hai; phạm vi khác tắt Wiki.
        const wiki = req.target.id === otherStory;
        return Promise.resolve({
          features: {
            m01_idea: { value: true },
            m02_wiki: { value: wiki },
            "tl.lin": { value: true },
          },
        });
      }
      return reply(command, req);
    };
  }, otherStory);
  await page.goto("/#/search");
  await page.reload();
  await page.getByRole("searchbox", { name: "Truy vấn" }).fill("hải đăng xa");
  const found = page.getByRole("region", { name: "Kết quả tìm", exact: true });
  const ideas = found.getByRole("button", { name: "Tìm trong Ý tưởng" });
  const wiki = found.getByRole("button", { name: "Tìm trong Wiki" });
  const timeline = found.getByRole("button", { name: "Tìm trong Timeline" });
  await expect(ideas).toBeVisible();
  await expect(wiki).toBeVisible();
  await pickScope(page, /^Truyện · Truyện thử/);
  await expect(wiki).toHaveCount(0);
  await expect(ideas).toBeVisible();
  // Timeline của chính Truyện đó, mang theo câu đang gõ (phiếu P-F82).
  await expect(timeline).toBeVisible();
  await pickScope(page, /^Thư viện/);
  await expect(timeline).toHaveCount(0);
  await expect
    .poll(async () => (await calls(page, "cfg_scope_get")).at(-1)?.req.target)
    .toEqual({ kind: "library", id: "library" });
  await ideas.click();
  await expect(page.locator("[data-search] input").first()).toHaveValue(
    "hải đăng xa",
  );
});
