// Ba danh sách của Tiến độ nói đúng tình trạng, giữ chỗ và giữ focus trên đường lệnh của app (phiếu P-F57 phần 2).
import { expect, test } from "@playwright/test";
import { composite, contrast } from "./support/contrast.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const ROUTE = `/#/story/${STORY}?tab=progress`;
const NOW = new Date(2026, 11, 5, 15, 0);

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
const row = (page, name) =>
  page.getByRole("listitem").filter({ hasText: name });
const tab = (page, name) => page.getByRole("tab", { name, exact: true });
const ipc = (page) => sampleIpc((fn, arg) => page.evaluate(fn, arg));

test.beforeEach(async ({ page }) => {
  await page.clock.setFixedTime(NOW);
  await page.addInitScript(installSampleHook);
});

async function addTarget(page, name = "Blog") {
  await button(page, "Thêm nơi đăng").click();
  await dialog(page).getByRole("textbox").fill(name);
  await button(dialog(page), "Thêm").click();
  await expect(dialog(page)).toHaveCount(0);
}

// `seed` chạy trong trang với trạng thái mẫu, trang đăng, các Chương của Truyện theo thứ tự và ID nơi đăng.
async function open(page, seed) {
  await page.goto(ROUTE);
  await addTarget(page);
  await page.evaluate(
    ({ source, story }) => {
      const state = JSON.parse(sessionStorage.getItem("lilikan.sample"));
      const pub = Object.values(state.publications)[0];
      const chapters = state.chapters
        .filter((c) => c.story_id === story && !c.archived)
        .sort((a, b) => a.sort_key.localeCompare(b.sort_key));
      const target_id = pub.targets[0].target_id;
      const save = (chapter, version_no) => {
        const revision_id = crypto.randomUUID();
        ((pub.saves ??= {})[chapter.chapter_id] ??= []).push({
          revision_id,
          version_no,
          saved_utc_ms: new Date(2026, 11, version_no, 12).getTime(),
        });
        return revision_id;
      };
      const publish = (chapter_id, revision_id, more = {}) =>
        pub.records.push({
          publication_id: crypto.randomUUID(),
          chapter_id,
          target_id,
          language_tag: "vi",
          record_kind: "publish",
          replaces_publication_id: null,
          published_utc_ms: new Date(2026, 11, 1, 12).getTime(),
          local_day: Math.floor(Date.UTC(2026, 11, 1) / 86400000),
          published_link: null,
          revision_id,
          ...more,
        });
      const ready = (chapter_id, revision_id) =>
        pub.readiness.push({
          progress_id: crypto.randomUUID(),
          chapter_id,
          target_id,
          revision_id,
        });
      const run = new Function("tools", `(${source})(tools)`);
      run({ state, pub, chapters, save, publish, ready });
      sessionStorage.setItem("lilikan.sample", JSON.stringify(state));
    },
    { source: String(seed), story: STORY },
  );
  await page.reload();
  await expect(page.getByRole("listitem").first()).toBeVisible();
}

const focused = (page) =>
  page.evaluate(() => document.activeElement?.textContent?.trim() ?? "");

test("P-F57 part 2 case 3: a waiting update is not a new chapter", async ({
  page,
}) => {
  await open(page, ({ chapters, save, publish, ready }) => {
    chapters[0].title = "Đã có bản mới";
    chapters[1].title = "Chưa đăng lần nào";
    const first = save(chapters[0], 1);
    publish(chapters[0].chapter_id, first);
    ready(chapters[0].chapter_id, save(chapters[0], 2));
    ready(chapters[1].chapter_id, save(chapters[1], 1));
  });
  await expect(row(page, "Đã có bản mới")).toContainText(
    "Đã đăng v1 · v2 chờ đăng",
  );
  await tab(page, "Kho sẵn sàng").click();
  await expect(page.getByRole("heading", { level: 3 })).toHaveText([
    "Chưa đăng · 1",
    "Bản cập nhật · 1",
  ]);
  const updates = page.getByRole("list", { name: "Bản cập nhật · 1" });
  await expect(updates.getByRole("listitem")).toHaveCount(1);
  await expect(updates).toContainText("Đã có bản mới");
});

test("P-F57 part 2 case 7: a published chapter in the archive keeps its row", async ({
  page,
}) => {
  await open(page, ({ chapters, save, publish }) => {
    publish(chapters[0].chapter_id, save(chapters[0], 1));
    publish("00000000-0000-4000-8000-0000000000bb", "gone", {
      published_link: "https://example.com/13",
      archived_chapter: {
        title: "Chương đã cất",
        chapter_no: 13,
        version_no: 4,
      },
    });
  });
  await expect(page.getByText("2 đã đăng, 1 ở Lưu trữ")).toBeVisible();
  await tab(page, "Lần đăng").click();
  const archived = row(page, "Chương 13 · Chương đã cất");
  await expect(archived).toContainText("Đang ở Lưu trữ");
  await expect(archived).toContainText("Bản v4");
  await archived.getByRole("button").first().click();
  await expect(
    archived.getByRole("link", { name: "https://example.com/13" }),
  ).toBeVisible();
});

test("P-F57 part 2 case 8: untitled volumes and chapters still have a name", async ({
  page,
}) => {
  await open(page, ({ state, chapters }) => {
    const story = state.stories.find(
      (s) => s.story.story_id === chapters[0].story_id,
    );
    story.volumes = [
      { ...story.volumes[0], title: "" },
      { volume_id: "00000000-0000-4000-8000-0000000000c2", title: "" },
      {
        volume_id: "00000000-0000-4000-8000-0000000000c3",
        title: "Gió chướng",
      },
    ];
    chapters[1].title = "";
    chapters[1].volume_id = story.volumes[1].volume_id;
  });
  const untitled = row(page, "· chưa đặt tên").first();
  await expect(untitled).toContainText(/Chương \d+ · chưa đặt tên/);
  await expect(untitled).toContainText("Quyển 2 · chưa đặt tên");
  await page.getByRole("combobox", { name: /^Quyển/ }).click();
  await expect(page.getByRole("option")).toContainText([
    "Mọi Quyển",
    "Quyển 1 · chưa đặt tên",
    "Quyển 2 · chưa đặt tên",
    "Quyển 3 · Gió chướng",
  ]);
  await page.keyboard.press("Escape");
  await button(page, "Ghi lần đăng…").click();
  await dialog(page)
    .getByRole("combobox", { name: /Chương/ })
    .click();
  await expect(
    page.getByRole("option", { name: /^Chương \d+ · chưa đặt tên$/ }),
  ).toBeVisible();
});

test("P-F57 part 2 case 9: focus stays in the page when its button goes away", async ({
  page,
}) => {
  await page.goto(ROUTE);
  await addTarget(page);
  await expect(button(page, "Ghi lần đăng…")).toBeFocused();
  await page.getByRole("combobox", { name: /^Nhãn/ }).click();
  await page.getByRole("option", { name: "Đã đăng", exact: true }).click();
  await button(page, "Bỏ lọc").click();
  await expect(page.getByRole("listitem").first()).toBeVisible();
  expect(await focused(page)).toBe("Tiến độ");
});

test("P-F57 part 2 case 10: Enter adds the place, a failure sits on the field", async ({
  page,
}) => {
  await page.goto(ROUTE);
  await ipc(page).fail("pubTargetCreate", 1, "input.invalid");
  await button(page, "Thêm nơi đăng").click();
  const field = dialog(page).getByRole("textbox");
  await field.fill("Blog");
  // Đang ghép chữ thì Enter thuộc về bộ gõ.
  await field.evaluate((node) =>
    node.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "Enter",
        isComposing: true,
        bubbles: true,
        cancelable: true,
      }),
    ),
  );
  await expect
    .poll(async () =>
      (await ipc(page).calls()).some((c) => c.command === "pubTargetCreate"),
    )
    .toBe(false);
  await field.press("Enter");
  await expect(field).toHaveAttribute("aria-invalid", "true");
  await expect(field).toBeFocused();
  await field.press("Enter");
  await expect(dialog(page)).toHaveCount(0);
  await expect(button(page, "Ghi lần đăng…")).toBeEnabled();
});

test("P-F57 part 2 case 11: a single place is text, not a choice", async ({
  page,
}) => {
  await open(page, () => {});
  await expect(page.getByText("Đích", { exact: true })).toHaveCount(0);
  await button(page, "Ghi lần đăng…").click();
  await expect(dialog(page).getByText("Blog", { exact: true })).toBeVisible();
  await expect(dialog(page).getByRole("radio", { name: "Blog" })).toHaveCount(
    0,
  );
  await expect(button(dialog(page), "Blog")).toHaveCount(0);
});

test("P-F57 part 2 case 12: the unbound label is readable in every theme", async ({
  page,
}) => {
  await open(page, ({ chapters, publish }) => {
    publish(chapters[0].chapter_id, null);
  });
  await tab(page, "Lần đăng").click();
  const pill = page.getByText("Đã đăng 01/12 · chưa gắn bản");
  await expect(pill).toBeVisible();
  for (const theme of ["giay_am", "nga", "dong_co", "sang", "dark"]) {
    const [color, background] = await pill.evaluate((node, theme) => {
      document.documentElement.dataset.chuDe = theme;
      const canvas = new OffscreenCanvas(1, 1).getContext("2d");
      const style = getComputedStyle(node);
      return [style.color, style.backgroundColor].map((value) => {
        canvas.fillStyle = value;
        canvas.fillRect(0, 0, 1, 1);
        return `rgb(${[...canvas.getImageData(0, 0, 1, 1).data.slice(0, 3)].join(" ")})`;
      });
    }, theme);
    expect(
      contrast(color, composite(background, [255, 255, 255])),
      theme,
    ).toBeGreaterThanOrEqual(4.5);
  }
});

test("P-F57 HD-424: a failed record stays marked on its row, the notice stays in view", async ({
  page,
}) => {
  await open(page, ({ state, chapters, save }) => {
    save(chapters[0], 1);
    // Đủ hàng để trang cuộn được.
    for (let n = 0; n < 20; n += 1)
      state.chapters.push({
        ...chapters[1],
        chapter_id: crypto.randomUUID(),
        doc_id: null,
        title: `Chương thêm ${n}`,
        sort_key: `${chapters.at(-1).sort_key}${String(n).padStart(2, "0")}`,
      });
  });
  await ipc(page).fail("pubRecordAdd", 1, "input.invalid");
  const last = page.getByRole("listitem").last();
  await last.scrollIntoViewIfNeeded();
  await last.getByRole("button", { name: "Mở tiến độ" }).click();
  await last.getByRole("button", { name: "Ghi lần đăng…" }).click();
  await button(dialog(page), "Ghi lần đăng").click();
  await page.evaluate(async () =>
    (
      await import("/src/lib/workspace/writing-session.ts")
    ).requestWindowClose(),
  );
  await expect(last).toContainText("Chưa ghi được");
  await expect(page.getByRole("alert")).toBeInViewport({ ratio: 1 });
  await last.getByRole("button", { name: "Tiếp tục" }).click();
  await expect(last).not.toContainText("Chưa ghi được");
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(await focused(page)).not.toBe("");
});

test("P-F57 HD-425: leaving the tab keeps the list and its filter", async ({
  page,
}) => {
  await open(page, () => {});
  await page.getByRole("combobox", { name: /^Nhãn/ }).click();
  await page.getByRole("option", { name: "Đang viết", exact: true }).click();
  await tab(page, "Lần đăng").click();
  await page.evaluate((story) => {
    location.hash = `#/story/${story}`;
  }, STORY);
  await expect(tab(page, "Lần đăng")).toHaveCount(0);
  await page.goBack();
  await expect(tab(page, "Lần đăng")).toHaveAttribute("aria-selected", "true");
  await tab(page, "Theo Chương").click();
  await expect(page.getByRole("combobox", { name: /^Nhãn/ })).toContainText(
    "Đang viết",
  );
});

for (const width of [1100, 1440])
  test(`P-F57 HD-426: commands share the row of the lists at ${width} px`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.goto(ROUTE);
    const lists = page.getByRole("tablist", { name: "Xem" });
    const before = await lists.boundingBox();
    await addTarget(page);
    const after = await lists.boundingBox();
    expect(after.y).toBeCloseTo(before.y, 0);
    expect(after.height).toBeCloseTo(before.height, 0);
    const record = await button(page, "Ghi lần đăng…").boundingBox();
    const many = await button(page, "Ghi nhiều Chương đã đăng…").boundingBox();
    const lastTab = await tab(page, "Lần đăng").boundingBox();
    const middle = (box) => box.y + box.height / 2;
    expect(Math.abs(middle(record) - middle(lastTab))).toBeLessThan(8);
    expect(many.x).toBeGreaterThan(lastTab.x + lastTab.width);
    expect(record.x + record.width).toBeCloseTo(after.x + after.width, 0);
  });
