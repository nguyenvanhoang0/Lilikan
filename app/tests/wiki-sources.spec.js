// nhóm: wiki-browse
// Dòng «Nguồn» ở đầu hồ sơ (P-K20 ca 1, 3, 4, 5, 6c).
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";
import {
  DOC,
  id,
  profile,
  PROFILE,
  source,
  STORY,
} from "./support/wiki-source-rows.js";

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

// Chương mới có tên trống, ở Lưu trữ lại không có số.
test("an untitled chapter in the archive is still called a chapter", async ({
  page,
}) => {
  const untitled = { doc_title: "", archived: true };
  await open(page, {
    texts: [
      source(1, {
        ...untitled,
        chapter: { chapter_id: id(13), number: null },
      }),
      source(2, { ...untitled, chapter: null }),
    ],
  });
  await expect(line(page)).toHaveText(
    "Nguồn: Chương chưa đặt tên, đoạn 8, đang ở Lưu trữ · Bản thảo chưa đặt tên, đoạn 8, đang ở Lưu trữ",
  );
});

// Dòng ở mục Tổng quan nói hồ sơ dùng ở đâu; chữ «Nguồn» chỉ dành cho đoạn được dẫn.
test("the overview calls where the profile belongs its scope", async ({
  page,
}) => {
  await open(page, { texts: [source(1)] });
  await expect(page.getByRole("term")).toHaveText(["Phạm vi"]);
  await expect(line(page)).toHaveText("Nguồn: Chương 12, đoạn 8");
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
