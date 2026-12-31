// Dòng «Nguồn» ở đầu hồ sơ (P-K20 ca 1, 3, 4, 5, 6c).
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const id = (i) => "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
const STORY = id(10);
const PROFILE = id(21);
const DOC = { context_id: id(11), doc_id: id(12) };

const profile = (extra = {}) => ({
  id: PROFILE,
  scope_id: STORY,
  title: "Ông Sáu",
  summary: "Lái đò",
  type_codes: ["character"],
  types: [
    { code: "character", name: "Nhân vật", hidden: false, builtin: true },
  ],
  archived: false,
  shared: false,
  aliases: [],
  other_names: [],
  updated_utc_ms: 0,
  redirected_from: null,
  sections: [],
  suggestions: [],
  ...extra,
});
const boundary = (offset) => ({ paragraph_id: "p8", offset });
const source = (i, extra = {}) => ({
  citation_id: id(100 + i),
  target: { kind: "profile", profile_id: PROFILE },
  anchor_id: id(200 + i),
  doc: DOC,
  doc_title: "Cầu Bến Gió",
  story_id: STORY,
  story_title: "Mùa gió chướng",
  chapter: { chapter_id: id(13), number: 12 },
  archived: false,
  excerpt: "mất ngón út bàn tay trái",
  place: { paragraph_no: 8, span: { start: boundary(0), end: boundary(24) } },
  ...extra,
});

async function open(page, { texts = [], ideas = [], shared, faults = [] }) {
  await page.addInitScript(
    ({ wiki, wikiSources, story, faults }) => {
      sessionStorage.setItem(
        "lilikan.sample",
        JSON.stringify({
          stories: [{ story, volumes: [] }],
          chapters: [],
          docs: {},
          ops: {},
          diagnostics: [],
          doc_points: {},
          space_point: null,
          wiki,
          wikiSources,
        }),
      );
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    {
      wiki: [profile({ shared: shared === true })],
      wikiSources: { [PROFILE]: { texts, ideas } },
      story: { story_id: STORY, title: "Mùa gió chướng" },
      faults,
    },
  );
  await page.goto("/#/p/wiki-profile?id=" + PROFILE);
  await expect(page.getByRole("heading", { name: "Ông Sáu" })).toBeVisible();
  return sampleIpc(page.evaluate.bind(page));
}
const line = (page) => page.locator(".sources");

test("the head names the chapter and paragraph, and opens that chapter", async ({
  page,
}) => {
  await open(page, {
    texts: [
      source(1),
      // Nguồn của trường đứng cạnh trường, không ở dòng này.
      source(2, {
        target: {
          kind: "attribute",
          profile_id: PROFILE,
          attribute_id: id(30),
        },
      }),
    ],
  });
  await expect(line(page)).toHaveText("Nguồn: Chương 12, đoạn 8");
  const link = page.getByRole("button", { name: "Chương 12, đoạn 8" });
  await expect(link).toHaveAttribute("title", "mất ngón út bàn tay trái");
  await link.focus();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(DOC.doc_id));
});

test("a changed or archived source says so and keeps its words", async ({
  page,
}) => {
  await open(page, {
    texts: [
      source(1, { place: null }),
      source(2, {
        archived: true,
        chapter: { chapter_id: id(13), number: null },
      }),
    ],
    ideas: [
      {
        adoption_id: id(40),
        idea_id: id(41),
        adopted_utc_ms: 1,
        excerpt: "Ông Sáu giấu thư",
      },
    ],
  });
  await expect(line(page)).toHaveText(
    "Nguồn: Chương 12, đoạn này đã đổi · Cầu Bến Gió, đoạn 8, đang ở Lưu trữ · một ý tưởng",
  );
  await expect(line(page).getByRole("button")).toHaveCount(1);
  await expect(line(page).getByText("đang ở Lưu trữ")).toHaveAttribute(
    "title",
    "mất ngón út bàn tay trái",
  );
});

test("a shared profile names the story of each source", async ({ page }) => {
  await open(page, { texts: [source(1)], shared: true });
  await expect(line(page)).toHaveText(
    "Nguồn: Chương 12, đoạn 8 (Mùa gió chướng)",
  );
});

test("a profile without sources has no line", async ({ page }) => {
  await open(page, {});
  await expect(page.getByText("Lái đò")).toBeVisible();
  await expect(line(page)).toHaveCount(0);
});

test("a failed read keeps the profile and can be retried", async ({ page }) => {
  await open(page, {
    texts: [source(1)],
    faults: [{ command: "wikiCitationList", code: "db.busy", callNumber: 1 }],
  });
  await expect(page.getByText("Lái đò")).toBeVisible();
  await expect(line(page)).toContainText("Chưa đọc được nguồn của hồ sơ.");
  await line(page).getByRole("button", { name: "Thử lại" }).click();
  await expect(line(page)).toHaveText("Nguồn: Chương 12, đoạn 8");
});

test("forty sources wrap inside a narrow window", async ({ page }) => {
  await page.setViewportSize({ width: 840, height: 800 });
  await open(page, {
    texts: Array.from({ length: 40 }, (_, i) => source(i)),
  });
  const box = await line(page).boundingBox();
  const parent = await page.locator(".profile").boundingBox();
  expect(box.x + box.width).toBeLessThanOrEqual(parent.x + parent.width + 0.5);
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    ),
  ).toBe(true);
});
