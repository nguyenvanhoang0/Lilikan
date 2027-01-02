// nhóm: wiki-browse
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Xem trước, gộp và hoàn tác gộp hồ sơ ở trang hồ sơ thật, trên cầu mẫu (phiếu P-E30). Số và chữ «ca N» theo Bảng ca.
const uuid = (i) => "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
const LIBRARY = uuid(1);
const STORY = uuid(10);
const FERRY = uuid(21);
const SAU = uuid(22);
const HANH = uuid(23);
const TYPES = [
  ["character", "Nhân vật"],
  ["place", "Địa điểm"],
].map(([code, name]) => ({ code, name, hidden: false, builtin: true }));

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const title = (page, name) =>
  page.getByRole("heading", { level: 1, name, exact: true });
const toast = (page) => page.locator("[data-toast]");
const dialog = (page) => page.getByRole("dialog");
const log = (page) => page.getByRole("list", { name: "Hồ sơ đã gộp vào đây" });
const profileUrl = (id, query = "") => `/${query}#/p/wiki-profile?id=${id}`;
const field = (i, value) => ({
  attribute_id: uuid(900 + i),
  code: `f${i}`,
  name: `Trường ${i}`,
  kind: "text",
  unit: null,
  position: i,
  hidden: false,
  unreadable: false,
  value: { kind: "text", text: value },
});
const section = (code, name, extra = {}) => ({
  code,
  name,
  parent_code: null,
  position: 1,
  collapsed: false,
  hidden: false,
  on_page: true,
  fields: [],
  ...extra,
});

function profile(id, name, extra = {}) {
  return {
    id,
    scope_id: STORY,
    title: name,
    summary: null,
    type_codes: ["character"],
    types: TYPES,
    archived: false,
    shared: false,
    updated_utc_ms: 0,
    redirected_from: null,
    sections: [],
    suggestions: [],
    aliases: [],
    other_names: [],
    tags: [],
    ...extra,
  };
}

const PAIR = [
  profile(FERRY, "Ông lái đò", {
    sections: [
      section("overview", "Tổng quan", {
        fields: [field(1, "61"), field(2, "Lái đò"), field(3, "Bến Gió")],
      }),
    ],
  }),
  profile(SAU, "Ông Sáu"),
  profile(HANH, "Hạnh"),
];
// Ca 10: chín chỗ dùng ở «Ông lái đò», ba mươi ở «Ông Sáu».
const USES = {
  counts: {
    [FERRY]: { active_relations: 2, propositions: 2, text_places: 5 },
    [SAU]: { active_relations: 6, propositions: 8, text_places: 16 },
  },
};

async function open(
  page,
  url,
  { profiles = PAIR, uses = USES, faults = [], shares = [] } = {},
) {
  await page.addInitScript(
    ({ story, profiles, uses, faults, shares }) => {
      if (!sessionStorage.getItem("lilikan.sample"))
        sessionStorage.setItem(
          "lilikan.sample",
          JSON.stringify({
            stories: [
              {
                story: {
                  story_id: story,
                  title: "Mùa gió chướng",
                  description: null,
                  cover_asset_id: null,
                  created_utc_ms: 0,
                  updated_utc_ms: 0,
                },
                context_id: "00000000-0000-0000-0004-000000000000",
                volumes: [],
              },
            ],
            chapters: [],
            docs: {},
            ops: {},
            diagnostics: [],
            doc_points: {},
            space_point: null,
            wiki: profiles,
            wikiShares: shares.map((profile_id) => ({
              profile_id,
              story_id: story,
            })),
            wikiUses: uses,
            archive: { rows: [], restored: {} },
          }),
        );
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    { story: STORY, profiles, uses, faults, shares },
  );
  await page.goto(url);
  return sampleIpc(page.evaluate.bind(page));
}

const sent = async (ipc, command) =>
  (await ipc.calls())
    .filter((call) => call.command === command)
    .map(({ req }) => req);

async function openMerge(page) {
  await button(page, "Lệnh của hồ sơ").click();
  await page.getByRole("menuitem", { name: "Gộp với hồ sơ khác…" }).click();
}

async function pick(page, name) {
  await dialog(page)
    .getByRole("combobox", { name: /^Hồ sơ sẽ gộp với/ })
    .click();
  await page
    .getByRole("option", { name: new RegExp(`^${name} (Nhân vật|Địa điểm)`) })
    .click();
}

const submit = (page, kept) => button(dialog(page), `Gộp vào «${kept}»`);

test("case 1: previews the uses, merges, reopens the vault and undoes everything", async ({
  page,
}) => {
  const ferryman = profile(FERRY, "Sáu lái đò");
  const ipc = await open(page, profileUrl(SAU), {
    profiles: [ferryman, profile(SAU, "Ông Sáu")],
    uses: {
      counts: {
        [FERRY]: { active_relations: 4, propositions: 2, text_places: 7 },
        [SAU]: { active_relations: 9, text_places: 9 },
      },
      related: [[FERRY, SAU]],
    },
  });
  await openMerge(page);
  await pick(page, "Sáu lái đò");
  await expect(dialog(page)).toContainText(
    "Sẽ chuyển 4 quan hệ, 2 mệnh đề, 7 chỗ trong bản văn.",
  );
  await expect(dialog(page)).toContainText(
    "1 quan hệ giữa hai hồ sơ thành tự trỏ và vào Lưu trữ.",
  );
  await submit(page, "Ông Sáu").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(toast(page)).toContainText("Đã gộp «Sáu lái đò» vào «Ông Sáu».");
  await expect(page.locator("dl")).toContainText("Sáu lái đò (đã gộp)");
  await expect(log(page)).toContainText("Đã gộp «Sáu lái đò»");

  await page.reload();
  await button(log(page), "Hoàn tác gộp «Sáu lái đò»").click();
  await expect(toast(page)).toContainText(
    "Đã tách lại «Sáu lái đò» và mọi chỗ trỏ tới.",
  );
  await expect(log(page)).toHaveCount(0);
  await expect(title(page, "Ông Sáu")).toBeFocused();
  await expect(page.locator("dl")).not.toContainText("Sáu lái đò");
  expect(await sent(ipc, "wikiMergeUndo")).toHaveLength(1);
  const uses = await page.evaluate(
    () => JSON.parse(sessionStorage.getItem("lilikan.sample")).wikiUses.counts,
  );
  expect(uses[FERRY]).toEqual({
    active_relations: 4,
    propositions: 2,
    text_places: 7,
  });
  expect(uses[SAU]).toMatchObject({ active_relations: 9, text_places: 9 });
  await page.goto(profileUrl(FERRY));
  await expect(title(page, "Sáu lái đò")).toBeVisible();
});

test("case 2: a use added after the preview stops the merge until it is reviewed", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(SAU), {
    faults: [
      {
        command: "wikiMergePreview",
        callNumber: 1,
        patch: { stamp: "before the new relation" },
      },
    ],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await submit(page, "Ông Sáu").click();
  const band = dialog(page).getByRole("alert");
  await expect(band).toContainText(
    "Hai hồ sơ hoặc chỗ dùng đã đổi. Xem lại ảnh hưởng trước khi gộp.",
  );
  await expect(band).toBeInViewport({ ratio: 1 });
  await expect(submit(page, "Ông Sáu")).toBeDisabled();
  await button(dialog(page), "Xem trước lại").click();
  await expect(band).toHaveCount(0);
  await submit(page, "Ông Sáu").click();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò»");
  const merges = await sent(ipc, "wikiProfileMerge");
  expect(merges).toHaveLength(2);
  // Lượt bị từ chối đã rõ kết quả nên lần sau là ý định mới.
  expect(merges[1].op_id).not.toBe(merges[0].op_id);
});

test("case 3: names the merge to undo first, in the list and from an old notice", async ({
  page,
}) => {
  await open(page, profileUrl(FERRY), {
    profiles: [
      profile(FERRY, "Ông lái đò"),
      profile(SAU, "Ông Sáu"),
      profile(HANH, "Ông Sáu Bến Gió"),
    ],
    uses: {
      counts: { [SAU]: { text_places: 3 }, [HANH]: { text_places: 30 } },
    },
  });
  await openMerge(page);
  await pick(page, "Ông Sáu");
  await submit(page, "Ông Sáu").click();
  await expect(title(page, "Ông Sáu")).toBeVisible();
  await openMerge(page);
  await pick(page, "Ông Sáu Bến Gió");
  await submit(page, "Ông Sáu Bến Gió").click();
  await expect(title(page, "Ông Sáu Bến Gió")).toBeVisible();
  const rows = log(page).getByRole("listitem");
  await expect(rows).toHaveCount(2);
  await expect(rows.nth(1)).toContainText("Hoàn tác lượt gộp «Ông Sáu» trước.");
  await expect(button(rows.nth(1), "Hoàn tác gộp «Ông lái đò»")).toBeDisabled();
  await button(rows.nth(0), "Hoàn tác gộp «Ông Sáu»").click();
  await expect(rows).toHaveCount(0);
  await page.goto(profileUrl(SAU));
  await button(log(page), "Hoàn tác gộp «Ông lái đò»").click();
  await expect(log(page)).toHaveCount(0);
});

test("case 3: an undo refused by a newer merge says which one", async ({
  page,
}) => {
  await open(page, profileUrl(SAU));
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await submit(page, "Ông Sáu").click();
  await expect(log(page)).toBeVisible();
  // Lượt mới hơn đến từ nơi khác nên hàng trên trang còn cho bấm.
  await page.evaluate((id) => {
    window.lilikanSample.faults.push(
      { command: "wikiMergeUndo", code: "conflict.state", detail: id },
      {
        command: "wikiMergeList",
        replace: {
          items: [
            {
              merge_id: id,
              source_id: id,
              source_title: "Hạnh",
              merged_utc_ms: 2,
              can_undo: true,
              blocked_by_merge_id: null,
            },
          ],
        },
      },
    );
  }, uuid(77));
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Hoàn tác lượt gộp «Hạnh» trước.");
});

test("case 4: an undo after a moved field was edited changes nothing", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), {
    faults: [
      {
        command: "wikiMergeUndo",
        code: "conflict.state",
        detail: "Moved Wiki reference changed after merge",
      },
    ],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await submit(page, "Ông Sáu").click();
  await button(log(page), "Hoàn tác gộp «Ông lái đò»").click();
  await expect(page.getByRole("alert")).toContainText(
    "Không hoàn tác được vì đã sửa chỗ dùng sau khi gộp. Hai hồ sơ giữ như sau khi gộp.",
  );
  await expect(log(page)).toContainText("Đã gộp «Ông lái đò»");
});

test("case 5: counts the uses of tools that are off and says so", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), {
    uses: { ...USES, off: ["wiki.rel", "wiki.prop"] },
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await expect(dialog(page)).toContainText("Sẽ chuyển 2 quan hệ, 2 mệnh đề");
  await expect(dialog(page)).toContainText(
    "Đang tắt: Quan hệ, Mệnh đề. Chỗ dùng ở đó vẫn được tính và vẫn chuyển.",
  );
});

test("case 6: a lost reply, then a busy vault, still make one merge", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(SAU), {
    faults: [
      {
        command: "wikiProfileMerge",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
      { command: "wikiProfileMerge", callNumber: 2, code: "db.busy" },
    ],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await submit(page, "Ông Sáu").click();
  await expect(dialog(page).getByRole("alert")).toBeInViewport({ ratio: 1 });
  await button(dialog(page), "Thử lại").click();
  await expect(dialog(page).getByRole("alert")).toContainText(
    "Kho đang bận. Thử lại sau giây lát.",
  );
  await button(dialog(page), "Thử lại").click();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò»");
  const merges = await sent(ipc, "wikiProfileMerge");
  expect(merges).toHaveLength(3);
  expect(new Set(merges.map(({ op_id }) => op_id)).size).toBe(1);
  await expect(log(page).getByRole("listitem")).toHaveCount(1);
});

test("case 9: cannot merge while the uses are still being counted", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(SAU), {
    faults: [{ command: "wikiMergePreview", callNumber: 1, hold: true }],
  });
  await openMerge(page);
  await expect(button(dialog(page), "Gộp hai hồ sơ")).toBeDisabled();
  await pick(page, "Ông lái đò");
  await expect(dialog(page).getByRole("status")).toContainText(
    "Đang kiểm tra các chỗ dùng hồ sơ…",
  );
  await expect(button(dialog(page), "Gộp hai hồ sơ")).toBeDisabled();
  await ipc.release("wikiMergePreview", 1);
  await expect(submit(page, "Ông Sáu")).toBeEnabled();
  expect(await sent(ipc, "wikiProfileMerge")).toHaveLength(0);
});

test("case 9: cannot merge on the old numbers while a swap is recounted", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(SAU), {
    faults: [{ command: "wikiMergePreview", callNumber: 2, hold: true }],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await expect(submit(page, "Ông Sáu")).toBeEnabled();
  await button(dialog(page), "Đổi bên giữ lại").click();
  await expect(dialog(page).getByRole("status")).toContainText(
    "Đang kiểm tra các chỗ dùng hồ sơ…",
  );
  await expect(submit(page, "Ông Sáu")).toBeDisabled();
  await ipc.release("wikiMergePreview", 2);
  await expect(submit(page, "Ông lái đò")).toBeEnabled();
  expect(await sent(ipc, "wikiProfileMerge")).toHaveLength(0);
});

test("drops the preview of a profile that is no longer chosen", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(SAU), {
    faults: [{ command: "wikiMergePreview", callNumber: 1, hold: true }],
  });
  await openMerge(page);
  await pick(page, "Hạnh");
  await pick(page, "Ông lái đò");
  await expect(dialog(page)).toContainText("2 mệnh đề");
  await ipc.release("wikiMergePreview", 1);
  await submit(page, "Ông Sáu").click();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò» vào «Ông Sáu».");
});

test("case 10, 11: keeps the fuller profile, names both sides and lets the author swap", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(FERRY));
  await openMerge(page);
  await expect(
    dialog(page).getByRole("combobox", {
      name: "Hồ sơ sẽ gộp với «Ông lái đò»",
    }),
  ).toBeVisible();
  await pick(page, "Ông Sáu");
  await expect(dialog(page)).toContainText(
    "Giữ «Ông Sáu». «Ông lái đò» thành bí danh.",
  );
  await expect(dialog(page)).toContainText("3 trường ở lại hồ sơ cũ.");
  await expect(submit(page, "Ông Sáu")).toBeEnabled();

  await button(dialog(page), "Đổi bên giữ lại").click();
  await expect(dialog(page)).toContainText(
    "Giữ «Ông lái đò». «Ông Sáu» thành bí danh.",
  );
  await expect(dialog(page)).toContainText(
    "Sẽ chuyển 6 quan hệ, 8 mệnh đề, 16 chỗ trong bản văn.",
  );
  await expect(submit(page, "Ông lái đò")).toBeEnabled();
  await button(dialog(page), "Đổi bên giữ lại").click();
  await submit(page, "Ông Sáu").click();

  // Hồ sơ đang mở là bên bị gộp thì trang chuyển sang bên giữ lại, đường về bỏ qua trang cũ.
  await expect(title(page, "Ông Sáu")).toBeFocused();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò» vào «Ông Sáu».");
  const [merge] = await sent(ipc, "wikiProfileMerge");
  expect(merge).toMatchObject({ source_id: FERRY, destination_id: SAU });
});

test("case 12: opens each group of uses of the profile being merged away", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), {
    uses: {
      counts: {
        [FERRY]: {
          active_relations: 4,
          archived_relations: 1,
          text_places: 7,
          facts: 3,
          rank_holdings: 1,
          referring_fields: 2,
        },
        [SAU]: { text_places: 30 },
      },
      related: [[FERRY, SAU]],
    },
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await expect(dialog(page)).toContainText("«Ông lái đò» đang được dùng ở");
  const group = (name) => dialog(page).getByRole("button", { name });
  await expect(group("Mệnh đề 0")).toBeDisabled();
  await group("Quan hệ 4").click();
  await expect(group("Quan hệ 4")).toHaveAttribute("aria-expanded", "true");
  await expect(dialog(page)).toContainText(
    "3 quan hệ chuyển sang «Ông Sáu», trùng thì vào Lưu trữ.",
  );
  await expect(dialog(page)).toContainText(
    "1 quan hệ đang ở Lưu trữ cũng chuyển.",
  );
  await group("Liên kết trong chữ 7").click();
  await expect(dialog(page)).toContainText(
    "Trỏ sang «Ông Sáu», chữ trong bản văn giữ nguyên.",
  );
  await group("Bản ghi theo mốc 4").click();
  await expect(dialog(page)).toContainText("3 dữ kiện");
  await expect(group("Trường của hồ sơ khác 2")).toBeEnabled();
});

test("case 13: asks a second time about two profiles that share nothing", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(SAU));
  await openMerge(page);
  await pick(page, "Hạnh");
  await submit(page, "Ông Sáu").click();
  const band = dialog(page).getByRole("alert");
  await expect(band).toContainText(
    "«Hạnh» và «Ông Sáu» không có quan hệ với nhau, và tên, bí danh không chung từ nào. Bấm lần nữa để gộp.",
  );
  await expect(band).toBeInViewport({ ratio: 1 });
  await expect(button(dialog(page), "Hủy")).toBeFocused();
  expect(await sent(ipc, "wikiProfileMerge")).toHaveLength(0);
  await submit(page, "Ông Sáu").click();
  await expect(toast(page)).toContainText("Đã gộp «Hạnh» vào «Ông Sáu».");
});

for (const [name, change] of [
  ["a relation", { uses: { ...USES, related: [[HANH, SAU]] } }],
  [
    "a word without its accents",
    {
      profiles: [
        PAIR[0],
        PAIR[1],
        profile(HANH, "Hạnh", {
          other_names: [{ text: "Sau", merged: false }],
        }),
      ],
    },
  ],
])
  test(`case 13: does not ask twice when they share ${name}`, async ({
    page,
  }) => {
    await open(page, profileUrl(SAU), change);
    await openMerge(page);
    await pick(page, "Hạnh");
    await submit(page, "Ông Sáu").click();
    await expect(toast(page)).toContainText("Đã gộp «Hạnh» vào «Ông Sáu».");
  });

test("case 14: an archived profile cannot be merged, only restored", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), {
    profiles: [PAIR[0], profile(SAU, "Ông Sáu", { archived: true })],
  });
  await button(page, "Lệnh của hồ sơ").click();
  await expect(page.getByRole("menuitem", { name: "Khôi phục" })).toBeEnabled();
  await expect(page.getByRole("menuitem", { name: /^Gộp/ })).toHaveCount(0);
});

for (const [name, other, reason] of [
  [
    "another type",
    { type_codes: ["place"] },
    "Hai hồ sơ không có nhãn nào chung nên không gộp được.",
  ],
  [
    "another scope",
    { scope_id: LIBRARY, shared: true },
    "Một hồ sơ Riêng, một hồ sơ Dùng chung nên không gộp được.",
  ],
])
  test(`dims Merge from the preview for ${name}`, async ({ page }) => {
    const ipc = await open(page, profileUrl(SAU), {
      profiles: [PAIR[1], profile(HANH, "Bến Gió", other)],
      shares: other.shared ? [HANH] : [],
    });
    await openMerge(page);
    await pick(page, "Bến Gió");
    await expect(dialog(page)).toContainText(reason);
    await expect(submit(page, "Ông Sáu")).toBeDisabled();
    expect(await sent(ipc, "wikiProfileMerge")).toHaveLength(0);
  });

const body = (i) => ({ body: { context_id: uuid(5), doc_id: uuid(i) } });
const bodiesOf = (page, id) =>
  page.evaluate(
    (id) =>
      JSON.parse(sessionStorage.getItem("lilikan.sample"))
        .wiki.find((item) => item.id === id)
        .sections.filter((item) => item.body)
        .map(({ code, name, parent_code, body }) => ({
          code,
          name,
          parent_code,
          doc: body.doc_id,
        })),
    id,
  );

test("moves the bodies of the profile merged away, and undo returns them", async ({
  page,
}) => {
  const overview = (i) => section("overview", "Tổng quan", body(i));
  const story = section("story", "Tiểu sử", body(7));
  await open(page, profileUrl(SAU), {
    profiles: [
      profile(FERRY, "Ông lái đò", { sections: [overview(6), story] }),
      profile(SAU, "Ông Sáu", { sections: [overview(8)] }),
    ],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await expect(dialog(page)).toContainText(
    "Sẽ chuyển 2 quan hệ, 2 mệnh đề, 5 chỗ trong bản văn, 2 bài viết.",
  );
  await expect(dialog(page)).not.toContainText("mục đang ẩn");
  await submit(page, "Ông Sáu").click();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò» vào «Ông Sáu».");
  await expect(button(toast(page), "Hiện mục")).toHaveCount(0);
  expect(await bodiesOf(page, FERRY)).toEqual([]);
  expect(await bodiesOf(page, SAU)).toEqual([
    { code: "overview", name: "Tổng quan", parent_code: null, doc: uuid(8) },
    {
      code: expect.any(String),
      name: "Từ hồ sơ Ông lái đò",
      parent_code: "overview",
      doc: uuid(6),
    },
    { code: "story", name: "Tiểu sử", parent_code: null, doc: uuid(7) },
  ]);

  await button(log(page), "Hoàn tác gộp «Ông lái đò»").click();
  await expect(log(page)).toHaveCount(0);
  expect((await bodiesOf(page, FERRY)).map(({ doc }) => doc)).toEqual([
    uuid(6),
    uuid(7),
  ]);
  expect((await bodiesOf(page, SAU)).map(({ doc }) => doc)).toEqual([uuid(8)]);
});

test("a story using the shared profile merged away uses the one kept", async ({
  page,
}) => {
  const shared = { scope_id: LIBRARY, shared: true };
  await open(page, profileUrl(SAU), {
    profiles: [
      profile(FERRY, "Ông lái đò", shared),
      profile(SAU, "Ông Sáu", shared),
    ],
    shares: [FERRY],
  });
  const stories = page.locator("[data-profile-scope]");
  await expect(stories).not.toContainText("1 Truyện");
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await submit(page, "Ông Sáu").click();
  await expect(log(page)).toBeVisible();
  await expect(stories).toContainText("1 Truyện");
});

const child = (code, name, extra) =>
  section(code, name, { parent_code: "look", ...extra });
for (const [name, from, into, line, codes] of [
  [
    "the hidden section itself",
    [section("look", "Ngoại hình", body(6))],
    [section("look", "Ngoại hình", { hidden: true })],
    "1 bài sẽ nằm trong mục đang ẩn «Ngoại hình».",
    ["look"],
  ],
  [
    "a hidden section that already has a body",
    [section("look", "Ngoại hình", body(6))],
    [section("look", "Ngoại hình", { hidden: true, ...body(8) })],
    "1 bài sẽ nằm trong mục đang ẩn «Ngoại hình».",
    ["look"],
  ],
  [
    "the hidden parent, named once for two bodies",
    [
      section("look", "Ngoại hình"),
      child("scar", "Vết sẹo", body(6)),
      child("gait", "Dáng đi", body(7)),
    ],
    [section("look", "Ngoại hình", { hidden: true }), child("scar", "Vết sẹo")],
    "2 bài sẽ nằm trong mục đang ẩn «Ngoại hình».",
    ["look"],
  ],
  [
    "both levels when both are hidden",
    [section("look", "Ngoại hình"), child("scar", "Vết sẹo", body(6))],
    [
      section("look", "Ngoại hình", { hidden: true }),
      child("scar", "Vết sẹo", { hidden: true }),
    ],
    "1 bài sẽ nằm trong mục đang ẩn «Ngoại hình», «Vết sẹo».",
    ["look", "scar"],
  ],
])
  test(`names and then shows ${name}`, async ({ page }) => {
    const ipc = await open(page, profileUrl(SAU), {
      profiles: [
        profile(FERRY, "Ông lái đò", { sections: from }),
        profile(SAU, "Ông Sáu", { sections: into }),
      ],
    });
    await openMerge(page);
    await pick(page, "Ông lái đò");
    await expect(dialog(page)).toContainText(line);
    await submit(page, "Ông Sáu").click();
    await button(toast(page), "Hiện mục").click();
    await expect
      .poll(async () =>
        (await sent(ipc, "wikiSectionHiddenSet")).map(
          ({ profile_id, section_code, hidden }) => [
            profile_id,
            section_code,
            hidden,
          ],
        ),
      )
      .toEqual(codes.map((code) => [SAU, code, false]));
  });

test("a body already hidden in the profile merged away is not announced", async ({
  page,
}) => {
  const look = (extra) =>
    section("look", "Ngoại hình", { hidden: true, ...extra });
  await open(page, profileUrl(SAU), {
    profiles: [
      profile(FERRY, "Ông lái đò", { sections: [look(body(6))] }),
      profile(SAU, "Ông Sáu", { sections: [look()] }),
    ],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await expect(dialog(page)).toContainText("1 bài viết.");
  await expect(dialog(page)).not.toContainText("mục đang ẩn");
});

test("gives only the number when the vault counts other bodies than the page sees", async ({
  page,
}) => {
  // Bài chưa có chữ: trang thấy hai mục có bài, lõi chỉ chuyển một.
  const pair = (hidden, a, b) => [
    section("look", "Ngoại hình", { hidden, ...a }),
    section("story", "Tiểu sử", { hidden, ...b }),
  ];
  await open(page, profileUrl(SAU), {
    profiles: [
      profile(FERRY, "Ông lái đò", { sections: pair(false, body(6), body(7)) }),
      profile(SAU, "Ông Sáu", { sections: pair(true) }),
    ],
    faults: [
      {
        command: "wikiMergePreview",
        patch: {
          counts: {
            active_relations: 0,
            archived_relations: 0,
            self_relations: 0,
            rank_holdings: 0,
            learned_skills: 0,
            propositions: 0,
            facts: 0,
            text_places: 0,
            referring_fields: 0,
            bodies: 1,
            bodies_into_hidden: 1,
          },
        },
      },
    ],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await expect(dialog(page)).toContainText("1 bài sẽ nằm trong mục đang ẩn.");
  await submit(page, "Ông Sáu").click();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò»");
  await expect(button(toast(page), "Hiện mục")).toHaveCount(0);
});

test("counts what needs another look by kind, without IDs", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), {
    faults: [
      {
        command: "wikiProfileMerge",
        patch: {
          needs_review: [
            { kind: "relation", id: uuid(71) },
            { kind: "relation", id: uuid(72) },
            { kind: "rank_holding", id: uuid(73) },
          ],
        },
      },
    ],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await submit(page, "Ông Sáu").click();
  await expect(toast(page)).toContainText(
    "Đã gộp «Ông lái đò» vào «Ông Sáu». Cần xem lại: 2 quan hệ, 1 bậc.",
  );
  await expect(toast(page)).not.toContainText(uuid(71));
});

for (const [name, fault, message] of [
  ["done", {}, "Đã gộp «Ông lái đò» vào «Ông Sáu»."],
  ["failed", { code: "db.disk_full" }, "Chưa gộp được «Ông lái đò»."],
  ["outdated", { code: "conflict.stale" }, "Chưa gộp được «Ông lái đò»."],
])
  test(`reports a merge once when the author left before it was ${name}`, async ({
    page,
  }) => {
    const ipc = await open(page, profileUrl(SAU), {
      faults: [{ command: "wikiProfileMerge", hold: true, ...fault }],
    });
    await page.evaluate(() => {
      window.toasts = [];
      new MutationObserver(() => {
        const text = document.querySelector("[data-toast]")?.textContent;
        if (text && window.toasts.at(-1) !== text) window.toasts.push(text);
      }).observe(document.body, { childList: true, subtree: true });
    });
    await openMerge(page);
    await pick(page, "Ông lái đò");
    await submit(page, "Ông Sáu").click();
    await page.evaluate(() => (location.hash = "#/p/wiki"));
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toHaveCount(0);
    await ipc.release("wikiProfileMerge", 1);
    await expect(toast(page)).toContainText(message);
    await expect(page).toHaveURL(/#\/library\?tab=wiki$/);
    expect(await page.evaluate(() => window.toasts)).toHaveLength(1);
  });

test("reports a failed undo once when the author left before the reply", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(SAU), {
    faults: [{ command: "wikiMergeUndo", hold: true, code: "db.disk_full" }],
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  await submit(page, "Ông Sáu").click();
  await button(log(page), "Hoàn tác gộp «Ông lái đò»").click();
  await page.evaluate(() => (location.hash = "#/p/wiki"));
  await expect(log(page)).toHaveCount(0);
  await ipc.release("wikiMergeUndo", 1);
  await expect(toast(page)).toContainText("Ổ đĩa đã đầy");
});

test("cancelling after a lost reply shows that the open profile was merged", async ({
  page,
}) => {
  await open(page, profileUrl(FERRY), {
    faults: [{ command: "wikiProfileMerge", code: "op.timeout", after: true }],
  });
  await openMerge(page);
  await pick(page, "Ông Sáu");
  await submit(page, "Ông Sáu").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await button(dialog(page), "Hủy").click();
  await expect(page.getByText("Đã gộp vào Ông Sáu")).toBeVisible();
});

test("retries reading the profiles, the preview and the merged list", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), {
    faults: [
      { command: "wikiMergeList", callNumber: 1, code: "db.busy" },
      {
        command: "wikiProfileList",
        match: { scope_id: STORY },
        code: "db.busy",
      },
      { command: "wikiMergePreview", callNumber: 1, code: "db.busy" },
    ],
  });
  await expect(page.getByRole("alert")).toContainText("Kho đang bận.");
  await button(page, "Thử lại").click();
  await expect(page.getByRole("alert")).toHaveCount(0);
  await openMerge(page);
  await expect(dialog(page).getByRole("alert")).toContainText("Kho đang bận.");
  await button(dialog(page), "Thử lại").click();
  await pick(page, "Ông lái đò");
  await expect(submit(page, "Ông Sáu")).toHaveCount(0);
  await button(dialog(page), "Thử lại").click();
  await expect(submit(page, "Ông Sáu")).toBeEnabled();
});

test("says there is nothing to merge with when the profile is alone", async ({
  page,
}) => {
  await open(page, profileUrl(SAU), { profiles: [PAIR[1]] });
  await openMerge(page);
  await expect(dialog(page)).toContainText(
    "Chưa có hồ sơ nào khác ở đây để gộp.",
  );
});

for (const query of ["?vault=read-only", "?wiki=off"])
  test(`offers neither merge nor undo with ${query}`, async ({ page }) => {
    await open(page, profileUrl(SAU));
    await openMerge(page);
    await pick(page, "Ông lái đò");
    await submit(page, "Ông Sáu").click();
    await expect(log(page)).toBeVisible();
    await page.goto(profileUrl(SAU, query));
    await expect(button(log(page), "Hoàn tác gộp «Ông lái đò»")).toBeDisabled();
    await button(page, "Lệnh của hồ sơ").click();
    await expect(
      page.getByRole("menuitem", { name: "Gộp với hồ sơ khác…" }),
    ).toBeDisabled();
  });

test("Esc closes the dialog, returns focus and writes nothing", async ({
  page,
}) => {
  const ipc = await open(page, profileUrl(SAU));
  await openMerge(page);
  await expect(button(dialog(page), "Hủy")).toBeFocused();
  await pick(page, "Ông lái đò");
  await expect(submit(page, "Ông Sáu")).toBeEnabled();
  await button(dialog(page), "Hủy").focus();
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await expect(button(page, "Lệnh của hồ sơ")).toBeFocused();
  expect(await sent(ipc, "wikiProfileMerge")).toHaveLength(0);
});

test("keeps the buttons in view at 1100 by 700 with every line shown", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  await open(page, profileUrl(SAU), {
    uses: {
      counts: {
        ...USES.counts,
        [FERRY]: {
          active_relations: 4,
          archived_relations: 2,
          propositions: 2,
          text_places: 7,
          facts: 3,
          learned_skills: 1,
          referring_fields: 2,
        },
      },
      related: [[FERRY, SAU]],
      off: ["wiki.rel", "wiki.stat", "wiki.prop", "wiki.time"],
    },
  });
  await openMerge(page);
  await pick(page, "Ông lái đò");
  for (const name of ["Quan hệ 4", "Bản ghi theo mốc 4"])
    await dialog(page).getByRole("button", { name }).click();
  await expect(submit(page, "Ông Sáu")).toBeInViewport({ ratio: 1 });
  const overflow = await dialog(page).evaluate(
    (node) =>
      [node, ...node.querySelectorAll(".body, .body *")].filter(
        (item) =>
          item.scrollWidth > item.clientWidth + 1 && item.clientWidth > 0,
      ).length,
  );
  expect(overflow).toBe(0);
});
