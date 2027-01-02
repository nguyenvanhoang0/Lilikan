import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Hồ sơ Dùng chung đưa vào Truyện, thôi dùng, sao chép sang Truyện khác trên cầu mẫu (phiếu P-F16).
const uuid = (i) => "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
const LIBRARY = uuid(1);
const [GIO, BEN, GA] = [uuid(10), uuid(11), uuid(12)];
const STORIES = [
  { id: GIO, title: "Mùa gió chướng" },
  { id: BEN, title: "Bến cũ" },
  { id: GA, title: "Nhà ga cuối tuyến" },
];
const [SAU, HANH, TU] = [uuid(21), uuid(22), uuid(23)];

function profile(id, title, scope_id, extra = {}) {
  return {
    id,
    scope_id,
    title,
    summary: null,
    type_codes: [],
    types: [{ code: "place", name: "Địa điểm", hidden: false, builtin: true }],
    archived: false,
    shared: scope_id === LIBRARY,
    updated_utc_ms: 0,
    redirected_from: null,
    sections: [],
    suggestions: [],
    aliases: [],
    other_names: [],
    tags: [],
    used_in: [],
    copied_from: null,
    ...extra,
  };
}

// Mục Tổng quan có một trường trỏ tới các hồ sơ `ids`.
const pointing = (...targets) => [
  {
    code: "overview",
    name: "Tổng quan",
    parent_code: null,
    hidden: false,
    fields: [
      {
        code: "friends",
        name: "Người quen",
        value: {
          kind: "ref",
          targets: targets.map(([id, title]) => ({
            id,
            title,
            archived: false,
            purged: false,
          })),
        },
      },
    ],
  },
];

async function open(
  page,
  url,
  { profiles, shares = [], archive = [], faults = [], fields = {} },
) {
  await page.addInitScript(
    ({ stories, profiles, shares, archive, faults, fields }) => {
      if (!sessionStorage.getItem("lilikan.sample"))
        sessionStorage.setItem(
          "lilikan.sample",
          JSON.stringify({
            stories: stories.map(({ id, title }, i) => ({
              story: { story_id: id, title },
              context_id: "00000000-0000-0000-0004-00000000000" + i,
              volumes: [],
            })),
            chapters: [],
            docs: {},
            ops: {},
            diagnostics: [],
            doc_points: {},
            space_point: null,
            wiki: profiles,
            wikiShares: shares,
            wikiFields: fields,
            archive: { rows: archive, restored: {} },
          }),
        );
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    { stories: STORIES, profiles, shares, archive, faults, fields },
  );
  await page.goto(url);
  return sampleIpc(page.evaluate.bind(page));
}

const profileUrl = (id, query = "") => `/${query}#/p/wiki-profile?id=${id}`;
const share = (story_id, profile_id = SAU) => ({ profile_id, story_id });
const button = (root, name) => root.getByRole("button", { name, exact: true });
const box = (page, name) => page.getByRole("dialog", { name });
const option = (root, name) => root.getByRole("option", { name });
const toast = (page) => page.locator("[data-toast]");
const scope = (page) => page.locator("[data-profile-scope]");
const title = (page, name) =>
  page.getByRole("heading", { level: 1, name, exact: true });
const sent = async (ipc, command) =>
  (await ipc.calls()).filter((c) => c.command === command).map((c) => c.req);
const item = (page, name) => page.getByRole("menuitem", { name });

async function menu(page, name) {
  await button(page, "Lệnh của hồ sơ").click();
  await item(page, name).click();
}
async function copyTo(page, story) {
  await menu(page, "Sao chép sang Truyện…");
  const dialog = box(page, "Sao chép sang Truyện");
  await option(dialog, story).click();
  await button(dialog, "Sao chép").click();
}

const SHARED = () => [profile(SAU, "Ông Sáu", LIBRARY)];
const LEFT =
  "Quan hệ, dữ kiện, mệnh đề, cấp bậc và liên kết trong bài vẫn ở bản cũ.";

// Ca 1, 4, 5: dùng trong Truyện, đầu hồ sơ đếm và liệt kê, chọn lại thì mờ, hoàn tác.
test("shares a profile with a story and undoes it", async ({ page }) => {
  const ipc = await open(page, profileUrl(SAU), {
    profiles: SHARED(),
    shares: [share(GA)],
  });
  await expect(button(scope(page), "Đang dùng ở 1 Truyện")).toBeVisible();
  await menu(page, "Dùng trong Truyện…");
  const dialog = box(page, "Dùng trong Truyện");
  await expect(dialog).toContainText("vẫn một hồ sơ");
  await expect(dialog).toContainText(
    "Hồ sơ Dùng chung chưa ghi được quan hệ, cấp bậc và mệnh đề.",
  );
  const taken = option(dialog, "Nhà ga cuối tuyến");
  await expect(taken).toHaveAttribute("aria-disabled", "true");
  await expect(taken).toContainText("Đã dùng ở Truyện này");
  await option(dialog, "Bến cũ").click();
  await button(dialog, "Dùng").click();
  await expect(toast(page)).toContainText("«Ông Sáu» hiện ở Wiki của Bến cũ");
  expect(await sent(ipc, "wikiProfileShare")).toMatchObject([
    { profile_id: SAU, story_id: BEN },
  ]);

  const toggle = button(scope(page), "Đang dùng ở 2 Truyện");
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await toggle.press("Enter");
  await expect(scope(page).getByRole("listitem")).toHaveCount(2);
  await expect(scope(page)).toContainText("Bến cũ");
  await button(toast(page), "Hoàn tác").click();
  await expect(button(scope(page), "Đang dùng ở 1 Truyện")).toBeVisible();
  await expect(toast(page)).toContainText(
    "Đã thôi dùng «Ông Sáu» trong Bến cũ.",
  );
});

// Ca 2: hộp nêu số chỗ còn trỏ tới trước khi bấm; hết chỗ thì thôi dùng được.
test("says how many places point at it before stopping", async ({ page }) => {
  const ipc = await open(page, profileUrl(SAU), {
    profiles: [
      ...SHARED(),
      profile(HANH, "Hạnh", GIO, { sections: pointing([SAU, "Ông Sáu"]) }),
    ],
    shares: [share(GIO), share(BEN)],
  });
  await button(scope(page), "Đang dùng ở 2 Truyện").click();
  await expect(scope(page)).toContainText("1 chỗ đang trỏ tới");
  await button(scope(page), "Thôi dùng trong Mùa gió chướng…").click();
  const blocked = box(page, "Thôi dùng trong Mùa gió chướng?");
  await expect(blocked).toContainText(
    "Truyện này còn 1 chỗ trỏ tới hồ sơ. Gỡ hết các chỗ đó rồi mới thôi dùng được.",
  );
  await expect(button(blocked, "Thôi dùng")).toBeDisabled();
  await button(blocked, "Hủy").click();

  await button(scope(page), "Thôi dùng trong Bến cũ…").click();
  const dialog = box(page, "Thôi dùng trong Bến cũ?");
  await expect(dialog).toContainText("Không còn chỗ nào trong Truyện này");
  await button(dialog, "Thôi dùng").click();
  const toggle = button(scope(page), "Đang dùng ở 1 Truyện");
  await expect(toggle).toBeFocused();
  expect(await sent(ipc, "wikiProfileUnshare")).toMatchObject([
    { profile_id: SAU, story_id: BEN },
  ]);
});

// Ca 2: chỗ trỏ tới vừa có thêm nên lõi từ chối; hộp ở lại và nói vì sao.
test("explains a refusal to stop sharing", async ({ page }) => {
  const ipc = await open(page, profileUrl(SAU), {
    profiles: SHARED(),
    shares: [share(BEN)],
  });
  await ipc.fail("wikiProfileUnshare", 1, "conflict.state");
  await button(scope(page), "Đang dùng ở 1 Truyện").click();
  await button(scope(page), "Thôi dùng trong Bến cũ…").click();
  const dialog = box(page, "Thôi dùng trong Bến cũ?");
  await button(dialog, "Thôi dùng").click();
  await expect(dialog.getByRole("alert")).toContainText(
    "Truyện vừa có thêm chỗ trỏ tới hồ sơ nên chưa thôi dùng được.",
  );
  await expect(button(scope(page), "Đang dùng ở 1 Truyện")).toBeAttached();
});

// Ca 3, 3b: nêu tên phần bị bỏ trước câu hỏi, chọn sẵn giữ; bản mới ghi nguồn.
test("copies to another story, names what was left out and keeps the old one", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), {
    profiles: [
      profile(SAU, "Ông Sáu", GIO, {
        sections: pointing([TU, "Bà Tư"], [HANH, "Hạnh"]),
      }),
      profile(TU, "Bà Tư", GIO),
      profile(HANH, "Hạnh", LIBRARY),
    ],
    shares: [share(BEN, HANH)],
  });
  await menu(page, "Sao chép sang Truyện…");
  const picker = box(page, "Sao chép sang Truyện");
  await expect(picker).toContainText(LEFT);
  await expect(option(picker, "Mùa gió chướng")).toContainText(
    "Hồ sơ đang ở Truyện này",
  );
  await option(picker, "Bến cũ").click();
  await button(picker, "Sao chép").click();

  const done = box(page, "Đã sao chép «Ông Sáu» sang Bến cũ");
  await expect(done.getByRole("listitem")).toHaveText(["Bà Tư"]);
  await expect(done).toContainText(LEFT);
  const text = await done.innerText();
  expect(text.indexOf("Bà Tư")).toBeLessThan(
    text.indexOf("Có Lưu trữ bản cũ không?"),
  );
  await expect(button(done, "Giữ bản cũ")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(done).toBeHidden();
  await expect(page.getByText("Đang ở Lưu trữ")).toHaveCount(0);
  await button(toast(page), "Mở bản mới").click();
  const origin = page.locator("[data-profile-origin]");
  await expect(origin).toHaveText("Sao chép từ Ông Sáu");
  await origin.getByRole("link", { name: "Ông Sáu" }).click();
  await expect(origin).toHaveCount(0);
  await expect(title(page, "Ông Sáu")).toBeVisible();
});

// Nghiệm thu P-F77 ca 8q: nêu cả hồ sơ đã xóa vĩnh viễn lẫn trường mà Truyện nhận đã dùng cho kiểu khác.
test("names the fields of another kind and the deleted profiles it left out", async ({
  page,
}) => {
  const sections = pointing([TU, ""]);
  sections[0].fields.push({
    code: "height",
    name: "Chiều cao",
    kind: "text",
    value: { kind: "text", text: "Một mét bảy" },
  });
  await open(page, profileUrl(SAU), {
    profiles: [profile(SAU, "Ông Sáu", GIO, { sections })],
    fields: {
      [BEN]: {
        definitions: [{ code: "height", name: "Chiều cao", kind: "number" }],
        options: {},
      },
    },
  });
  await copyTo(page, "Bến cũ");
  const done = box(page, "Đã sao chép «Ông Sáu» sang Bến cũ");
  await expect(done.getByRole("list")).toHaveCount(2);
  await expect(done.getByRole("list").first()).toHaveText("Hồ sơ đã xóa");
  await expect(done.getByRole("list").last()).toHaveText("Chiều cao");
});

// Ca 3b: lõi không bỏ phần nào thì câu ấy vẫn có; Lưu trữ bản cũ rồi hoàn tác được.
test("archives the old profile when asked to", async ({ page }) => {
  await open(page, profileUrl(SAU), {
    profiles: [profile(SAU, "Ông Sáu", GIO)],
  });
  await copyTo(page, "Bến cũ");
  const done = box(page, "Đã sao chép «Ông Sáu» sang Bến cũ");
  await expect(done).toContainText(LEFT);
  await expect(done.getByRole("listitem")).toHaveCount(0);
  await button(done, "Lưu trữ bản cũ").click();
  await expect(toast(page)).toContainText("Đã lưu trữ «Ông Sáu».");
  await expect(page.getByText("Đang ở Lưu trữ")).toBeVisible();
  await button(toast(page), "Hoàn tác").click();
  await expect(page.getByText("Đang ở Lưu trữ")).toHaveCount(0);
});

test("does not offer to archive a shared profile after copying it", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), { profiles: SHARED() });
  await copyTo(page, "Bến cũ");
  const done = box(page, "Đã sao chép «Ông Sáu» sang Bến cũ");
  await expect(done).toContainText(LEFT);
  await expect(button(done, "Lưu trữ bản cũ")).toHaveCount(0);
  await button(done, "Xong").click();
  await expect(done).toBeHidden();
});

// Ca 6: mất phản hồi, đóng hộp rồi mở lại vẫn gửi đúng lượt cũ; một bản sao, không đoán phần đã bỏ.
test("resends the same copy after a lost reply", async ({ page }) => {
  const ipc = await open(page, profileUrl(SAU), {
    profiles: [
      profile(SAU, "Ông Sáu", GIO, { sections: pointing([TU, "Bà Tư"]) }),
      profile(TU, "Bà Tư", GIO),
    ],
    faults: [{ command: "wikiProfileCopy", code: "op.timeout", after: true }],
  });
  await copyTo(page, "Bến cũ");
  const picker = box(page, "Sao chép sang Truyện");
  await expect(picker.getByRole("alert")).toBeVisible();
  await button(picker, "Hủy").click();
  await copyTo(page, "Bến cũ");
  const done = box(page, "Đã sao chép «Ông Sáu» sang Bến cũ");
  await expect(done).toContainText("chưa rõ có phần nào không chép được");
  await expect(done).not.toContainText("Bà Tư");
  await expect(button(done, "Giữ bản cũ")).toBeFocused();
  const [first, second, ...rest] = await sent(ipc, "wikiProfileCopy");
  expect(second).toEqual(first);
  expect(rest).toHaveLength(0);
  await button(done, "Giữ bản cũ").click();
  await page.goto("/#/p/wiki");
  await expect(page.locator("[data-profile-id]")).toHaveCount(3);
});

// Ca 5, 7: mục mờ kèm lý do.
for (const [name, query, extra, reason] of [
  ["a read-only vault", "?vault=read-only", {}, "Kho đang mở chỉ đọc"],
  ["an archived profile", "", { archived: true }, "Đang ở Lưu trữ"],
])
  test(`dims sharing and copying for ${name}`, async ({ page }) => {
    await open(page, profileUrl(SAU, query), {
      profiles: [profile(SAU, "Ông Sáu", LIBRARY, extra)],
      shares: [share(BEN)],
    });
    await button(scope(page), "Đang dùng ở 1 Truyện").click();
    await expect(button(scope(page), "Thôi dùng trong Bến cũ…")).toBeDisabled();
    await button(page, "Lệnh của hồ sơ").click();
    for (const command of ["Dùng trong Truyện…", "Sao chép sang Truyện…"]) {
      await expect(item(page, command)).toHaveAttribute(
        "aria-disabled",
        "true",
      );
      await expect(item(page, command)).toContainText(reason);
    }
  });

// Ca 5: Wiki tắt ở mọi Truyện.
test("dims stories whose Wiki is off", async ({ page }) => {
  await open(page, profileUrl(SAU, "?wiki=off"), { profiles: SHARED() });
  await menu(page, "Dùng trong Truyện…");
  const row = option(box(page, "Dùng trong Truyện"), "Bến cũ");
  await expect(row).toHaveAttribute("aria-disabled", "true");
  await expect(row).toContainText("Wiki đang tắt ở Truyện này");
});

const nameBox = (page) => page.getByRole("textbox", { name: "Tên hồ sơ" });

// Ca 8: Dùng chung đã có tên này mà Truyện chưa dùng.
test("offers the shared profile of the same name instead of a new one", async ({
  page,
}) => {
  const ipc = await open(page, "/#/p/wiki-new", { profiles: SHARED() });
  await nameBox(page).fill("Ông Sáu");
  await nameBox(page).press("Enter");
  await expect(page.getByText("Dùng chung đã có «Ông Sáu».")).toBeVisible();
  await expect(button(page, "Vẫn tạo hồ sơ mới")).toBeVisible();
  await button(page, "Dùng hồ sơ đó trong Truyện này").click();
  await expect(title(page, "Ông Sáu")).toBeVisible();
  await expect(button(scope(page), "Đang dùng ở 1 Truyện")).toBeVisible();
  expect(await sent(ipc, "wikiProfileShare")).toMatchObject([
    { profile_id: SAU, story_id: GIO },
  ]);
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
});

test("creates a separate profile when the shared one is declined", async ({
  page,
}) => {
  const ipc = await open(page, "/#/p/wiki-new", { profiles: SHARED() });
  await nameBox(page).fill("Ông Sáu");
  await button(page, "Vẫn tạo hồ sơ mới").click();
  await expect(title(page, "Ông Sáu")).toBeVisible();
  expect(await sent(ipc, "wikiProfileCreate")).toMatchObject([
    { scope_id: GIO, title: "Ông Sáu" },
  ]);
});

// Ca 8: chỉ báo khi trùng đúng tên, và hồ sơ Truyện đang dùng thì báo như hồ sơ của Truyện.
test("only an exact shared name counts, and a used one is the story's own", async ({
  page,
}) => {
  await open(page, "/#/p/wiki-new", {
    profiles: [...SHARED(), profile(HANH, "Hạnh", LIBRARY)],
    shares: [share(GIO, HANH)],
  });
  await nameBox(page).fill("Hạnh");
  await expect(page.getByText("Đã có hồ sơ tên «Hạnh».")).toBeVisible();
  await expect(button(page, "Mở hồ sơ đó")).toBeVisible();
  await nameBox(page).fill("Ong Sau");
  await nameBox(page).press("Enter");
  await expect(title(page, "Ong Sau")).toBeVisible();
});

// Ca 9: danh sách đang lọc «Dùng chung».
test("creates where the list is looking and says where when it is not", async ({
  page,
}) => {
  await open(page, "/#/p/wiki", { profiles: SHARED() });
  await page.getByRole("combobox", { name: "Nguồn" }).click();
  await option(page, "Dùng chung").click();
  await button(page, "+ Tạo hồ sơ").click();
  const where = page.getByRole("combobox", { name: /^Thuộc về/ });
  await expect(where).toContainText("Dùng chung");
  await nameBox(page).fill("Triều");
  await nameBox(page).press("Enter");
  await expect(toast(page)).toHaveText(/^Đã tạo hồ sơ «Triều»\./);

  await button(page, "Quay lại").click();
  await button(page, "+ Tạo hồ sơ").click();
  await where.click();
  await option(page, "Bến cũ").click();
  await nameBox(page).fill("Bến Gió");
  await nameBox(page).press("Enter");
  await expect(toast(page)).toContainText("Đã tạo hồ sơ «Bến Gió» ở Bến cũ.");
});

// Hình học: ở 1.100 và 1.440 px hộp và danh sách Truyện không tràn.
for (const width of [1100, 1440])
  test(`fits at ${width}px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 700 });
    await open(page, profileUrl(SAU), {
      profiles: [
        profile(SAU, "Ông Sáu", GIO, {
          sections: pointing(
            ...Array.from({ length: 30 }, (_, i) => [
              uuid(100 + i),
              "Người quen ở bến thứ " + i,
            ]),
          ),
        }),
        ...Array.from({ length: 30 }, (_, i) =>
          profile(uuid(100 + i), "Người quen ở bến thứ " + i, GIO),
        ),
      ],
    });
    await copyTo(page, "Bến cũ");
    const done = box(page, "Đã sao chép «Ông Sáu» sang Bến cũ");
    await expect(done.getByRole("listitem")).toHaveCount(30);
    await expect(button(done, "Lưu trữ bản cũ")).toBeInViewport({ ratio: 1 });
    await expect(done.getByText("Có Lưu trữ bản cũ không?")).toBeInViewport({
      ratio: 1,
    });
    expect(
      await page.evaluate(
        () =>
          document.documentElement.scrollWidth <=
          document.documentElement.clientWidth,
      ),
    ).toBe(true);
  });
