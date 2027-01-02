// nhóm: journey, library
import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

// Nghiệm thu P-F49, ca 9, 9b, 10, 11: ghi chú lúc dừng và cột mốc đã ghim dưới chỗ viết tiếp ở Thư viện.
const w = JSON.parse(
  readFileSync(
    new URL("../src/lib/samples/workspace.json", import.meta.url),
    "utf8",
  ),
);
const DOC = "00000000-0000-0000-0000-000000000014";
const [early] = w.act_sessions;
const late = w.act_sessions.find((item) => item.local_day === "2026-12-05");
const story = w.stories[0];
const TEXT = "mai cho Hạnh phát hiện lá thư";
const SAMPLE_KEY = "lilikan.sample";
const PATCH_KEY = "lilikan.sample.patch";

const ipc = (page) => sampleIpc((run, arg) => page.evaluate(run, arg));
const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const note = (page) => page.locator("[data-resume-note]");
const pin = (page) => page.locator("[data-resume-pin]");
const line = (page) => page.locator("[data-resume-line]");
const faults = (page, items) =>
  page.addInitScript((list) => {
    globalThis.lilikanSample.faults.push(...list);
  }, items);

// Đặt ghi chú và cột mốc như tác giả đã ghi từ trước, rồi mở Thư viện. Trang cũ còn ghi bộ mẫu sau khi đầu trang hiện
// nên không sửa bộ mẫu ngay: gửi qua khóa riêng, lần tải kế gộp vào trước khi app đọc.
async function seed(page, { notes = {}, milestones = [] }) {
  await library(page);
  const sessionNotes = Object.fromEntries(
    Object.entries(notes).map(([id, list]) => [
      id,
      {
        last: list.length,
        notes: list.map(([body, created_utc_ms], index) => ({
          note_no: index + 1,
          body,
          created_utc_ms,
        })),
      },
    ]),
  );
  const patch = {
    sessionNotes,
    milestones,
    pins: milestones.map((item) => item.milestone_id),
  };
  await page.evaluate(
    ([key, value]) => sessionStorage.setItem(key, value),
    [PATCH_KEY, JSON.stringify(patch)],
  );
  await page.reload();
  await expect(line(page)).toContainText("Cầu Bến Gió");
}

const applySeed = ([sampleKey, patchKey]) => {
  const patch = sessionStorage.getItem(patchKey);
  if (patch === null) return;
  sessionStorage.removeItem(patchKey);
  sessionStorage.setItem(
    sampleKey,
    JSON.stringify({
      ...JSON.parse(sessionStorage.getItem(sampleKey)),
      ...JSON.parse(patch),
    }),
  );
};

async function library(page) {
  await page.goto("/#/library");
  await page.reload();
  await expect(line(page)).toContainText("Cầu Bến Gió");
}

const milestone = (no, name, scope, extra = {}) => ({
  milestone_id: `60a10000-0000-4000-8000-00000000000${no}`,
  name,
  scope,
  hidden: false,
  reached_day: null,
  created_utc_ms: new Date(2026, 11, 1, 9).getTime(),
  ...extra,
});

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installSampleHook);
  await page.addInitScript(applySeed, [SAMPLE_KEY, PATCH_KEY]);
  await page.clock.setFixedTime(new Date(2026, 11, 26, 9));
  // Mở Chương một lần để Thư viện có chỗ viết tiếp.
  await page.goto(`/#/studio/${story.context_id}/${DOC}`);
  await expect(page.locator('[contenteditable="true"]').first()).toBeVisible();
  await page.locator('[contenteditable="true"]').last().click();
  await page.keyboard.type("x");
  await expect(page.getByText("Đã lưu trên máy").first()).toBeVisible();
});

test("case 9, 9b: the newest note of the doc leads to its session", async ({
  page,
}) => {
  await seed(page, {
    notes: {
      [early.session_id]: [["cũ hơn", 1_000]],
      [late.session_id]: [[TEXT, 5_000]],
    },
  });
  await expect(pin(page)).toHaveCount(0);
  await button(note(page), TEXT).click();
  await expect(page).toHaveURL(/#\/p\/journey\?/);
  await expect(
    page.getByRole("tab", { name: "Phiên", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  const row = page.locator(`[data-session="${late.session_id}"]`);
  await expect(row).toBeFocused();
  await expect(row).toBeInViewport();
  await expect(row).toContainText(TEXT);
  await expect(page.getByRole("group", { name: "Kỳ" })).toContainText(
    "29/11–05/12",
  );

  // «×» ẩn dòng; xóa ghi chú rồi Hoàn tác vẫn ẩn.
  await library(page);
  await button(note(page), "Ẩn ghi chú này").focus();
  await page.keyboard.press("Enter");
  await expect(note(page)).toHaveCount(0);
  await expect(button(page, "Viết tiếp")).toBeFocused();
  await page.goto("/#/p/journey?story=" + story.story_id);
  await button(page, "Xem 29/11–05/12").click();
  await row.getByRole("button", { name: /^Xóa ghi chú/ }).click();
  await button(page, "Hoàn tác").click();
  await expect(row.locator("[data-note]")).toContainText(TEXT);
  await library(page);
  await expect(note(page)).toHaveCount(0);

  // Ghi chú mới hơn thì dòng hiện lại.
  await page.goto("/#/p/journey?story=" + story.story_id);
  await button(page, "Xem 29/11–05/12").click();
  await row.getByRole("button", { name: /^Thêm ghi chú/ }).click();
  await page
    .getByLabel("Ghi chú của phiên", { exact: true })
    .last()
    .fill("xem lại đoạn cầu");
  await page.keyboard.press("Enter");
  await expect(row.locator("[data-note]")).toHaveCount(2);
  await library(page);
  await expect(note(page)).toContainText("xem lại đoạn cầu");
});

test("case 9: a session outside the story is found in every scope", async ({
  page,
}) => {
  await seed(page, { notes: { [late.session_id]: [[TEXT, 5_000]] } });
  await ipc(page).fail("jourSessionList", 1, undefined, {
    patch: { sessions: [], nearest_before_day: "2026-11-01" },
  });
  await button(note(page), TEXT).click();
  await expect(
    page.locator(`[data-session="${late.session_id}"]`),
  ).toBeFocused();
  await expect(page.getByRole("combobox", { name: "Phạm vi" })).toContainText(
    "Tất cả",
  );
});

test("case 10: the first pinned milestone opens the milestones", async ({
  page,
}) => {
  await seed(page, {
    milestones: [
      milestone(1, "Xong cảnh chậu mai", { story: story.story_id }),
      milestone(2, "Viết đủ một tháng", "personal"),
    ],
  });
  await expect(note(page)).toHaveCount(0);
  await expect(pin(page)).toHaveCount(1);
  await button(pin(page), "Xong cảnh chậu mai · 01/12").click();
  const tab = page.getByRole("tab", { name: "Cột mốc", exact: true });
  await expect(tab).toHaveAttribute("aria-selected", "true");
  await expect(page.locator("[data-milestone]")).toHaveCount(1);

  // Cột mốc «Cá nhân» mở cùng Truyện của chỗ viết tiếp, ở phạm vi thấy được nó.
  await seed(page, {
    milestones: [milestone(2, "Viết đủ một tháng", "personal")],
  });
  await button(pin(page), "Viết đủ một tháng · 01/12").click();
  await expect(page).toHaveURL(new RegExp("story=" + story.story_id));
  await expect(page.locator("[data-milestone]")).toContainText("Cá nhân");
});

test("case 11: both lines follow the tool, and a failed read hides only them", async ({
  page,
}) => {
  const all = {
    notes: { [late.session_id]: [[TEXT, 5_000]] },
    milestones: [milestone(1, "Xong", { story: story.story_id })],
  };
  await seed(page, all);
  await expect(note(page)).toBeVisible();
  await expect(pin(page)).toBeVisible();
  // Chữ dài vẫn ở một dòng, không đẩy trang sang ngang.
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth - innerWidth,
    ),
  ).toBe(0);

  await faults(page, [{ command: "jourPinList", code: "db.busy" }]);
  await library(page);
  await expect(button(page, "Viết tiếp")).toBeVisible();
  await expect(note(page)).toHaveCount(0);

  await faults(
    page,
    Array.from({ length: 6 }, () => ({
      command: "cfgScopeGet",
      patch: { features: { "jour.goal": { value: false } } },
    })),
  );
  await library(page);
  await expect(note(page)).toHaveCount(0);
  await expect(pin(page)).toHaveCount(0);
  const asked = (await ipc(page).calls()).map((call) => call.command);
  expect(asked).not.toContain("jourNoteLatestGet");
});
