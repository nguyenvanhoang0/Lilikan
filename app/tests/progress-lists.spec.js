// nhóm: progress
// Ba danh sách của Tiến độ nói đúng tình trạng, giữ chỗ và giữ focus trên đường lệnh của app (phiếu P-F57 phần 2).
import { expect, test } from "@playwright/test";
import { composite, contrast } from "./support/contrast.js";
import {
  choices,
  groupHeads,
  pick,
  reader,
  row,
  rows,
} from "./support/progress-list.js";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const STORY = "00000000-0000-0000-0000-000000000010";
const ROUTE = `/#/story/${STORY}?tab=progress`;
const NOW = new Date(2026, 11, 5, 15, 0);

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const dialog = (page) => page.getByRole("dialog");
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
  await expect(rows(page).first()).toBeVisible();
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
  await expect
    .poll(() => groupHeads(page))
    .toEqual([
      ["Chưa đăng", 1],
      ["Bản cập nhật", 1],
    ]);
  const updates = page.getByRole("group", { name: "Bản cập nhật" });
  await expect(updates.getByRole("option")).toHaveCount(1);
  await expect(updates).toContainText("Đã có bản mới");
});

test("P-F57 part 2 case 2: grouped by label, each head counts its own rows", async ({
  page,
}) => {
  await open(page, ({ state, chapters, save, publish }) => {
    const plan = [["edited"], ["draft_done"], ["edited"], [], ["draft_done"]];
    while (chapters.length < plan.length) {
      const last = chapters.at(-1);
      const extra = {
        ...last,
        chapter_id: crypto.randomUUID(),
        sort_key: `${last.sort_key}z`,
      };
      state.chapters.push(extra);
      chapters.push(extra);
    }
    state.marks = [];
    for (const [index, stages] of plan.entries()) {
      const chapter = chapters[index];
      chapter.title = `Mục ${index}`;
      chapter.doc_id = crypto.randomUUID();
      state.docs[chapter.doc_id] = {
        title: chapter.title,
        revision_id: crypto.randomUUID(),
      };
      for (const stage_code of stages)
        state.marks.push({
          progress_id: crypto.randomUUID(),
          chapter_id: chapter.chapter_id,
          stage_code,
          doc_id: null,
          revision_id: null,
          revision_saved_utc_ms: null,
          confirmed_utc_ms: 1000,
          revoked_utc_ms: null,
        });
    }
    // Đã đăng mà vẫn mang nhãn đang viết thì đứng ở nhóm của nhãn đó.
    publish(chapters[1].chapter_id, save(chapters[1], 1));
  });
  await page.getByRole("radio", { name: "Nhãn", exact: true }).click();
  const expected = [
    ["Đang viết", 1],
    ["Xong nháp", 2],
    ["Đã biên tập", 2],
  ];
  const total = await rows(page).count();
  await expect
    .poll(async () => {
      const heads = await groupHeads(page);
      return heads.filter(([name]) => expected.some((e) => e[0] === name));
    })
    .toEqual(expected);
  for (const [name, count] of await groupHeads(page))
    await expect(
      page.getByRole("group", { name, exact: true }).getByRole("option"),
    ).toHaveCount(count);
  const heads = await groupHeads(page);
  expect(heads.reduce((sum, [, count]) => sum + count, 0)).toBe(total);
  // Lọc thì số ở đầu nhóm đi theo.
  await page.getByRole("searchbox").fill("muc 2");
  await expect.poll(() => groupHeads(page)).toEqual([["Đã biên tập", 1]]);
  // Nhớ cách nhóm khi rời tab rồi về.
  await tab(page, "Lần đăng").click();
  await tab(page, "Theo Chương").click();
  await expect(
    page.getByRole("radio", { name: "Nhãn", exact: true }),
  ).toBeChecked();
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
  const detail = await pick(page, archived);
  await expect(detail).toContainText("Chương 13 · Chương đã cất");
  await expect(detail).toContainText("Bản v4");
  await expect(
    detail.getByRole("link", { name: "https://example.com/13" }),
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
    chapters[0].volume_id = story.volumes[2].volume_id;
    chapters[1].title = "";
    chapters[1].volume_id = story.volumes[1].volume_id;
  });
  const untitled = row(page, "· chưa đặt tên").first();
  await expect(untitled).toContainText(/Chương \d+ · chưa đặt tên/);
  await expect(
    page
      .getByRole("group", { name: "Quyển 2 · chưa đặt tên" })
      .getByRole("option"),
  ).toContainText([/chưa đặt tên/]);
  await expect(
    page
      .getByRole("group", { name: "Quyển 3 · Gió chướng" })
      .getByRole("option"),
  ).toHaveCount(1);
  // Ô tìm và «Nhóm theo» thay hai ô lọc Quyển, Nhãn (quyết định TL 1/1).
  await expect(page.getByRole("combobox")).toHaveCount(0);
  await button(page, "Ghi lần đăng…").click();
  await dialog(page)
    .getByRole("combobox", { name: /Chương/ })
    .click();
  await expect(choices(page, /^Chương \d+ · chưa đặt tên$/)).toBeVisible();
});

test("P-F57 part 2 case 9: focus stays in the page when its button goes away", async ({
  page,
}) => {
  await page.goto(ROUTE);
  await addTarget(page);
  await expect(button(page, "Ghi lần đăng…")).toBeFocused();
  await page.getByRole("radio", { name: "Đã sửa sau khi đăng" }).click();
  await button(page, "Bỏ lọc").click();
  await expect(rows(page).first()).toBeVisible();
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
  const text = "Đã đăng 01/12 · chưa gắn bản";
  await pick(page, rows(page).first());
  const places = [
    rows(page).first().locator(".fact"),
    reader(page).getByText(text),
  ];
  for (const place of places) await expect(place).toHaveText(text);
  for (const theme of ["giay_am", "nga", "dong_co", "sang", "dark"])
    for (const place of places) {
      // Màu chữ, rồi các lớp nền từ trong ra ngoài.
      const [color, ...layers] = await place.evaluate((node, theme) => {
        document.documentElement.dataset.chuDe = theme;
        const canvas = new OffscreenCanvas(1, 1).getContext("2d");
        const plain = (value) => {
          canvas.clearRect(0, 0, 1, 1);
          canvas.fillStyle = value;
          canvas.fillRect(0, 0, 1, 1);
          const [r, g, b, a] = canvas.getImageData(0, 0, 1, 1).data;
          return a === 0 ? null : `rgb(${r} ${g} ${b})`;
        };
        const found = [];
        for (let at = node; at; at = at.parentElement)
          found.push(plain(getComputedStyle(at).backgroundColor));
        return [plain(getComputedStyle(node).color), ...found.filter(Boolean)];
      }, theme);
      expect(
        contrast(color, composite(layers[0], [255, 255, 255])),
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
  // Danh sách chỉ vẽ các hàng đang thấy, nên đi tới hàng cuối bằng phím.
  await rows(page).first().click();
  await page.keyboard.press("End");
  const last = row(page, "Chương thêm 19");
  const detail = await pick(page, last);
  await button(detail, "Ghi lần đăng…").click();
  await button(dialog(page), "Ghi lần đăng").click();
  await page.evaluate(async () =>
    (
      await import("/src/lib/workspace/writing-session.ts")
    ).requestWindowClose(),
  );
  await expect(last).toContainText("Chưa ghi được");
  await expect(page.getByRole("alert")).toBeInViewport({ ratio: 1 });
  await expect(detail).toContainText("Chưa ghi được");
  await button(detail, "Tiếp tục").click();
  await expect(last).not.toContainText("Chưa ghi được");
  await expect(page.getByRole("alert")).toHaveCount(0);
  expect(await focused(page)).not.toBe("");
});

test("P-F57 HD-425: leaving the tab keeps the list and its filter", async ({
  page,
}) => {
  await open(page, () => {});
  await page.getByRole("radio", { name: "Đã sửa sau khi đăng" }).click();
  await tab(page, "Lần đăng").click();
  await page.evaluate((story) => {
    location.hash = `#/story/${story}`;
  }, STORY);
  await expect(tab(page, "Lần đăng")).toHaveCount(0);
  await page.goBack();
  await expect(tab(page, "Lần đăng")).toHaveAttribute("aria-selected", "true");
  await tab(page, "Theo Chương").click();
  await expect(
    page.getByRole("radio", { name: "Đã sửa sau khi đăng" }),
  ).toBeChecked();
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
    const places = await button(page, "Nơi đăng…").boundingBox();
    const lastTab = await tab(page, "Lần đăng").boundingBox();
    const middle = (box) => box.y + box.height / 2;
    expect(Math.abs(middle(record) - middle(lastTab))).toBeLessThan(8);
    expect(places.x).toBeGreaterThan(lastTab.x + lastTab.width);
    expect(record.x + record.width).toBeCloseTo(after.x + after.width, 0);
  });

// A26 bản 30/12: hàng chỉ để chọn, nút và ⋯ chỉ ở trang đọc; Enter và bấm đúp làm việc chính của mục.
test("P-F57 A26: rows only select, commands sit on the reading page", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 800 });
  await open(page, ({ chapters, save, publish }) => {
    chapters[0].title = "Chưa đăng";
    chapters[1].title = "Đã có lần đăng";
    save(chapters[0], 1);
    publish(chapters[1].chapter_id, save(chapters[1], 1));
  });
  await expect(rows(page).getByRole("button")).toHaveCount(0);
  await expect(reader(page)).toContainText("Chưa chọn mục nào");
  const detail = await pick(page, "Chưa đăng");
  await expect(button(detail, "Ghi lần đăng…")).toBeEnabled();
  await expect(
    detail.getByRole("button", { name: /^Thêm lệnh của .*Chưa đăng$/ }),
  ).toBeVisible();

  // ↑ ↓ chỉ đổi mục đang đọc, Enter mở hộp của đúng mục đó, Esc trả về hàng.
  await page.keyboard.press("ArrowDown");
  await expect(detail).toContainText("Đã có lần đăng");
  await page.keyboard.press("Enter");
  await expect(
    dialog(page).getByRole("combobox", { name: /^Chương/ }),
  ).toContainText("Đã có lần đăng");
  await page.keyboard.press("Escape");
  await expect(row(page, "Đã có lần đăng")).toBeFocused();
  await row(page, "Chưa đăng").dblclick();
  await expect(
    dialog(page).getByRole("combobox", { name: /^Chương/ }),
  ).toContainText("Chưa đăng");
  await button(dialog(page), "Hủy").click();

  // Hai nửa đứng cạnh nhau, không tràn khung.
  const [list, paper, frame] = await Promise.all(
    [
      page.getByRole("listbox", { name: "Theo Chương" }),
      reader(page),
      page.locator("[data-list-reader]"),
    ].map((part) => part.boundingBox()),
  );
  expect(list.x + list.width).toBeLessThanOrEqual(paper.x);
  expect(paper.x + paper.width).toBeLessThanOrEqual(frame.x + frame.width);

  // Vùng hẹp: bấm là sang trang đọc, «Danh sách» quay về đúng hàng.
  await page.setViewportSize({ width: 840, height: 800 });
  await row(page, "Chưa đăng").click();
  await expect(rows(page)).toHaveCount(0);
  await expect(button(reader(page), "Ghi lần đăng…")).toBeInViewport();
  await button(page, "Danh sách").click();
  await expect(row(page, "Chưa đăng")).toBeFocused();
});
