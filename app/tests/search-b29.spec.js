import { expect, test } from "@playwright/test";

const id = (number) =>
  `00000000-0000-0000-0000-${String(number).padStart(12, "0")}`;
const storyId = id(1);
const contextId = id(2);
const volumeId = id(3);
const docId = id(4);
const revisionId = id(5);
const paragraphId = id(6);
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
  title: "Chương 1",
  volume_title: "Quyển 1",
  chapter_title: "Chương 1",
};
const counts = {
  segments: 120,
  chapters_matched: 7,
  chapters_in_scope: 40,
  drafts_matched: 0,
};

async function start(page, scenario = "khop") {
  await page.addInitScript(
    ({
      storyId,
      contextId,
      volumeId,
      docId,
      revisionId,
      paragraphId,
      hit,
      counts,
      status,
      scenario,
    }) => {
      window.isTauri = true;
      window.searchIpc = [];
      window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
      window.__TAURI_INTERNALS__ = {
        metadata: { currentWindow: { label: "main" } },
        transformCallback: () => 1,
        async invoke(command, args) {
          window.searchIpc.push({ command, req: args?.req });
          const story = { story_id: storyId, title: "Truyện thử" };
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
            case "lib_shelf_list":
              return { stories: [story], total_stories: 1 };
            case "lib_story_get":
              return {
                story,
                context_id: contextId,
                volumes: [volume],
                chapter_count: 40,
              };
            case "lib_chapter_list":
              return {
                chapters: Array.from({ length: 40 }, (_, index) => ({
                  doc_id: index === 0 ? docId : null,
                  title: `Chương ${index + 1}`,
                  chapter_no: index + 1,
                  position_no: index + 1,
                  volume_id: volumeId,
                })),
              };
            case "search_status":
              return status;
            case "search_query":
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
                    counts,
                  };
            case "search_target_resolve": {
              const status = ["da_doi", "bi_xoa", "ban_cu_da_don"].includes(
                scenario,
              )
                ? scenario
                : "khop";
              const usable = status === "khop" || status === "da_doi";
              const resolution = {
                snapshot:
                  scenario === "old"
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
                revision_id: usable ? revisionId : null,
                position: usable
                  ? {
                      kind: "segment",
                      segment_key: "/content/0",
                      offset_utf16: 6,
                    }
                  : null,
              };
              if (scenario === "held") {
                return new Promise((resolve) => {
                  window.releaseSearchResolve = () => resolve(resolution);
                });
              }
              return resolution;
            }
            case "ed_doc_save":
              return { revision_id: revisionId };
            case "ed_doc_open":
              return {
                revision_id:
                  scenario === "old" ||
                  (scenario === "stale" && args.req.is_main_pane)
                    ? contextId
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
                          text: scenario === "old" ? "Mốc mới" : hit.excerpt,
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
      hit,
      counts,
      status,
      scenario,
    },
  );
  await page.goto("/#/search");
}

const queryBox = (page) => page.getByRole("searchbox", { name: "Truy vấn" });
const preview = (page) =>
  page.getByRole("region", { name: "Xem nhanh", exact: true });
const calls = (page, command) =>
  page.evaluate(
    (name) => window.searchIpc.filter((call) => call.command === name),
    command,
  );
const search = async (page) => {
  await queryBox(page).fill("ông Sáu");
};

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
      req: expect.objectContaining({ query: "ông Sáu", limit: 50 }),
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
  ["da_doi", "Đoạn này đã đổi trong bản chính"],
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
  await expect(preview(page)).toContainText(/Đoạn 2 \/ 25/);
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
  await expect(editor).toHaveText("Mốc mới");
  expect(await calls(page, "ed_doc_open")).toEqual([
    {
      command: "ed_doc_open",
      req: expect.objectContaining({ is_main_pane: true }),
    },
  ]);
});
