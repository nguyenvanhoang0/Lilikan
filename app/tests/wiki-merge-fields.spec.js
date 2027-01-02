import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Hộp Gộp chọn trường khi hai bên khác nhau, trên cầu mẫu (phiếu P-K22). «Ca N» theo Bảng ca của Phần 2.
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
const picker = (page) =>
  dialog(page).getByRole("combobox", { name: /^Hồ sơ sẽ gộp với/ });
const submit = (page, kept) => button(dialog(page), `Gộp vào «${kept}»`);
const choice = (page, field) =>
  dialog(page).getByRole("radiogroup", { name: `${field} · Tổng quan` });

const field = (code, name, text, i) => ({
  attribute_id: uuid(900 + i),
  code,
  name,
  kind: "text",
  unit: null,
  position: i,
  hidden: false,
  unreadable: false,
  updated_utc_ms: 0,
  value: { kind: "text", text },
});
const overview = (...fields) => [
  {
    code: "overview",
    name: "Tổng quan",
    parent_code: null,
    position: 0,
    collapsed: false,
    hidden: false,
    on_page: true,
    fields: fields.map((item, i) => field(...item, i)),
  },
];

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

// «Ông Sáu» nhiều chỗ dùng hơn nên là bên giữ lại.
const USES = { counts: { [SAU]: { text_places: 30 } } };
const PAIR = [
  profile(FERRY, "Ông lái đò", {
    sections: overview(["age", "Tuổi", "61"], ["job", "Nghề", "Lái đò"]),
  }),
  profile(SAU, "Ông Sáu", { sections: overview(["age", "Tuổi", "58"]) }),
];

async function open(
  page,
  { profiles = PAIR, uses = USES, faults = [], id = SAU } = {},
) {
  await page.addInitScript(
    ({ story, profiles, uses, faults }) => {
      if (!sessionStorage.getItem("lilikan.sample"))
        sessionStorage.setItem(
          "lilikan.sample",
          JSON.stringify({
            stories: [
              {
                story: { story_id: story, title: "Mùa gió chướng" },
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
            wikiShares: [],
            wikiUses: uses,
            archive: { rows: [], restored: {} },
          }),
        );
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    { story: STORY, profiles, uses, faults },
  );
  await page.goto(`/#/p/wiki-profile?id=${id}`);
  const ipc = sampleIpc(page.evaluate.bind(page));
  await button(page, "Lệnh của hồ sơ").click();
  await page.getByRole("menuitem", { name: "Gộp với hồ sơ khác…" }).click();
  return ipc;
}

async function pick(page, name) {
  await picker(page).click();
  await page.getByRole("option", { name: new RegExp(`^${name} `) }).click();
}

const merges = async (ipc) =>
  (await ipc.calls())
    .filter((call) => call.command === "wikiProfileMerge")
    .map(({ req }) => req);

test("case 1, 2: lists what is added, waits for a choice, then merges and undoes", async ({
  page,
}) => {
  const ipc = await open(page);
  await pick(page, "Ông lái đò");
  const added = dialog(page).getByRole("region", {
    name: "Bổ sung cho «Ông Sáu»",
  });
  await expect(added).toContainText("Nghề · Tổng quan");
  await expect(added).toContainText("Lái đò");
  await expect(added.getByRole("radio")).toHaveCount(0);
  const age = choice(page, "Tuổi");
  await expect(age.getByRole("radio")).toHaveCount(3);
  await expect(age).toContainText("58");
  await expect(age).toContainText("61");

  await expect(submit(page, "Ông Sáu")).toHaveCount(0);
  await button(dialog(page), "Còn 1 trường chưa chọn").click();
  await expect(age.getByRole("radio").first()).toBeFocused();
  expect(await merges(ipc)).toHaveLength(0);

  await age.getByRole("radio", { name: "Ông lái đò" }).check();
  await submit(page, "Ông Sáu").click();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò» vào «Ông Sáu».");
  await expect(page.getByText("61", { exact: true })).toBeVisible();
  await expect(page.getByText("Lái đò", { exact: true })).toBeVisible();
  expect((await merges(ipc))[0].choices).toEqual([
    {
      field: {
        kind: "attribute",
        section_code: "overview",
        attribute_code: "age",
      },
      pick: "source",
    },
  ]);
  await button(toast(page), "Hoàn tác").click();
  await expect(page.getByText("58", { exact: true })).toBeVisible();
  await expect(page.getByText("61", { exact: true })).toHaveCount(0);
});

test("case 1: the summary has two choices, a field can keep both", async ({
  page,
}) => {
  await open(page, {
    profiles: [
      { ...PAIR[0], summary: "Người chèo đò" },
      { ...PAIR[1], summary: "Ông già ven sông" },
    ],
  });
  await pick(page, "Ông lái đò");
  const summary = dialog(page).getByRole("radiogroup", { name: "Tóm tắt" });
  await expect(summary.getByRole("radio")).toHaveCount(2);
  await summary.getByRole("radio", { name: "Ông Sáu" }).check();
  const age = choice(page, "Tuổi");
  await expect(age).toContainText(
    "Giá trị của «Ông lái đò» thành trường «Tuổi (từ Ông lái đò)».",
  );
  await age.getByRole("radio", { name: "Giữ cả hai" }).check();
  await submit(page, "Ông Sáu").click();
  await expect(
    page.getByText("Tuổi (từ Ông lái đò)", { exact: true }),
  ).toBeVisible();
});

test("case 3, 6: choices follow the value through a swap and a new preview", async ({
  page,
}) => {
  const attribute = (...item) => ({
    kind: "attribute",
    items: [field(...item)],
  });
  const conflict = (code, name, source, destination) => ({
    field: {
      kind: "attribute",
      section_code: "overview",
      attribute_code: code,
    },
    name,
    section_name: "Tổng quan",
    source,
    destination,
    can_keep_both: true,
  });
  const ipc = await open(page, {
    profiles: [
      profile(FERRY, "Ông lái đò", {
        sections: overview(["age", "Tuổi", "61"], ["home", "Quê", "Bến Lở"]),
      }),
      profile(SAU, "Ông Sáu", {
        sections: overview(["age", "Tuổi", "58"], ["home", "Quê", "Bến Gió"]),
      }),
    ],
    faults: [
      { command: "wikiProfileMerge", callNumber: 1, code: "conflict.stale" },
      {
        // Lượt xem trước lại: Quê của «Ông lái đò» vừa đổi ở nơi khác, Tuổi thì không.
        command: "wikiMergePreview",
        callNumber: 3,
        patch: {
          conflicts: [
            conflict(
              "age",
              "Tuổi",
              attribute("age", "Tuổi", "58", 0),
              attribute("age", "Tuổi", "61", 0),
            ),
            conflict(
              "home",
              "Quê",
              attribute("home", "Quê", "Bến Gió", 1),
              attribute("home", "Quê", "Bến Tre", 1),
            ),
          ],
        },
      },
    ],
  });
  await pick(page, "Ông lái đò");
  const age = choice(page, "Tuổi").getByRole("radio", { name: "Ông lái đò" });
  const home = choice(page, "Quê").getByRole("radio", { name: "Ông Sáu" });
  await age.check();
  await home.check();
  await button(dialog(page), "Đổi bên giữ lại").click();
  await expect(submit(page, "Ông lái đò")).toBeEnabled();
  await expect(age).toBeChecked();
  await expect(home).toBeChecked();

  await submit(page, "Ông lái đò").click();
  await expect(button(dialog(page), "Xem trước lại")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(picker(page)).toBeFocused();
  await expect(age).toBeChecked();
  await expect(home).not.toBeChecked();
  await button(dialog(page), "Còn 1 trường chưa chọn").click();
  await home.check();
  await submit(page, "Ông lái đò").click();
  await expect(toast(page)).toContainText("Đã gộp «Ông Sáu» vào «Ông lái đò».");
  // Nay giữ «Ông lái đò»: Tuổi lấy của bên giữ lại, Quê lấy của bên bị gộp.
  const sent = (await merges(ipc)).at(-1).choices;
  expect(sent.map(({ pick }) => pick)).toEqual(["destination", "source"]);
});

test("case 4: nothing differs, nothing to choose", async ({ page }) => {
  await open(page, {
    profiles: [PAIR[0], profile(SAU, "Ông Sáu")],
  });
  await pick(page, "Ông lái đò");
  await expect(submit(page, "Ông Sáu")).toBeEnabled();
  await expect(dialog(page).getByRole("radiogroup")).toHaveCount(0);
});

test("case 5: forty fields scroll on their own, can be taken at once, and long values open", async ({
  page,
}) => {
  const many = (prefix) =>
    overview(
      ["bio", "Tiểu sử", `${prefix} ${"rất dài ".repeat(120)}hết`],
      ...Array.from({ length: 39 }, (_, i) => [
        `f${i}`,
        `Trường ${i}`,
        `${prefix} ${i}`,
      ]),
    );
  const ipc = await open(page, {
    profiles: [
      profile(FERRY, "Ông lái đò", { sections: many("lái") }),
      profile(SAU, "Ông Sáu", { sections: many("sáu") }),
    ],
  });
  await pick(page, "Ông lái đò");
  await expect(
    button(dialog(page), "Còn 40 trường chưa chọn"),
  ).toBeInViewport();
  const first = choice(page, "Tiểu sử");
  const scroller = first.locator("..");
  const size = await scroller.evaluate((node) => [
    node.clientHeight,
    node.scrollHeight,
    node.scrollWidth - node.clientWidth,
  ]);
  expect(size[1]).toBeGreaterThan(size[0] * 2);
  expect(size[2]).toBe(0);
  const value = first.getByText(/^sáu rất dài/);
  const short = (await value.boundingBox()).height;
  await button(first, "Xem đủ Tiểu sử · Tổng quan của «Ông Sáu»").click();
  await expect
    .poll(async () => (await value.boundingBox()).height)
    .toBeGreaterThan(short * 2);
  await button(dialog(page), "Lấy hết của «Ông Sáu»").click();
  await submit(page, "Ông Sáu").click();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò»");
  const [{ choices }] = await merges(ipc);
  expect(choices).toHaveLength(40);
  expect(new Set(choices.map(({ pick }) => pick))).toEqual(
    new Set(["destination"]),
  );
});

test("case 7: a profile without a shared label is dimmed with the reason", async ({
  page,
}) => {
  const ipc = await open(page, {
    profiles: [...PAIR, profile(HANH, "Bến Gió", { type_codes: ["place"] })],
  });
  await picker(page).click();
  const option = page.getByRole("option", { name: /^Bến Gió/ });
  await expect(option).toHaveAttribute("aria-disabled", "true");
  await expect(option).toContainText("Không có nhãn nào chung");
  await option.click({ force: true });
  await expect(page.getByRole("listbox")).toBeVisible();
  expect(
    (await ipc.calls()).filter((c) => c.command === "wikiMergePreview"),
  ).toHaveLength(0);
});

test("case 8: focus stays on the swap while counting, returns to the picker after a retry, and ends on the name", async ({
  page,
}) => {
  const ipc = await open(page, {
    profiles: [PAIR[0], profile(SAU, "Ông Sáu")],
    faults: [
      { command: "wikiMergePreview", callNumber: 1, code: "db.busy" },
      { command: "wikiMergePreview", callNumber: 3, hold: true },
    ],
  });
  await pick(page, "Ông lái đò");
  await button(dialog(page), "Thử lại").click();
  await expect(submit(page, "Ông Sáu")).toBeEnabled();
  await expect(picker(page)).toBeFocused();
  const swap = button(dialog(page), "Đổi bên giữ lại");
  await swap.focus();
  await page.keyboard.press("Enter");
  await expect(dialog(page).getByRole("status")).toBeVisible();
  await expect(swap).toBeFocused();
  await ipc.release("wikiMergePreview", 3);
  await expect(submit(page, "Ông lái đò")).toBeEnabled();
  await expect(swap).toBeFocused();
  await swap.click();
  await submit(page, "Ông Sáu").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(title(page, "Ông Sáu")).toBeFocused();
});

test("case 9: two profiles of one name are told apart", async ({ page }) => {
  await open(page, {
    profiles: [
      profile(FERRY, "Ông Sáu", { summary: "Người chèo đò" }),
      profile(SAU, "Ông Sáu", { sections: overview(["age", "Tuổi", "58"]) }),
    ],
  });
  await picker(page).click();
  await expect(page.getByRole("option")).toContainText("Người chèo đò");
  await page.getByRole("option").click();
  const sides = dialog(page).locator("dd");
  await expect(sides.nth(0)).toContainText(
    "hồ sơ đang mở · 1 trường · 30 chỗ dùng",
  );
  await expect(sides.nth(1)).toContainText("Người chèo đò");
});

for (const [name, labels, line] of [
  ["one relation", ["anh em"], "là anh em nên có thể là hai người."],
  [
    "three relations",
    ["anh em", "thù địch", "đồng hương"],
    "là anh em và 2 quan hệ khác nên có thể là hai người.",
  ],
  ["an unnamed relation", [], "có quan hệ với nhau nên có thể là hai người."],
])
  test(`case 10: warns at once about ${name} and asks twice`, async ({
    page,
  }) => {
    const ipc = await open(page, {
      profiles: [profile(HANH, "Sáu Bé"), profile(SAU, "Ông Sáu")],
      uses: { ...USES, related: [[HANH, SAU, ...labels]] },
    });
    await pick(page, "Sáu Bé");
    await expect(dialog(page)).toContainText(`«Ông Sáu» và «Sáu Bé» ${line}`);
    await submit(page, "Ông Sáu").click();
    await expect(dialog(page)).toContainText("Bấm lần nữa để gộp.");
    expect(await merges(ipc)).toHaveLength(0);
    await submit(page, "Ông Sáu").click();
    await expect(toast(page)).toContainText("Đã gộp «Sáu Bé»");
  });

test("case 10: a shared profile is not asked about by relation name", async ({
  page,
}) => {
  const shared = { scope_id: LIBRARY, shared: true };
  const ipc = await open(page, {
    profiles: [
      profile(HANH, "Sáu Bé", shared),
      profile(SAU, "Ông Sáu", shared),
    ],
    uses: { ...USES, related: [[HANH, SAU, "anh em"]] },
  });
  await pick(page, "Sáu Bé");
  await expect(submit(page, "Ông Sáu")).toBeEnabled();
  expect((await ipc.calls()).filter((c) => c.command === "relList")).toEqual(
    [],
  );
});

test("case 11: says that relations between the two come back on undo", async ({
  page,
}) => {
  await open(page, {
    profiles: [profile(HANH, "Sáu Bé"), profile(SAU, "Ông Sáu")],
    uses: {
      counts: { ...USES.counts, [HANH]: { active_relations: 1 } },
      related: [[HANH, SAU, "anh em"]],
    },
  });
  await pick(page, "Sáu Bé");
  await expect(dialog(page)).toContainText(
    "1 quan hệ giữa hai hồ sơ không còn hiện; Hoàn tác gộp thì trở lại.",
  );
  await expect(dialog(page)).not.toContainText("Lưu trữ");
});

test("a body under two hidden levels opens both", async ({ page }) => {
  const nested = (hidden, body) => [
    { ...overview()[0], hidden },
    {
      ...overview()[0],
      code: "secret",
      name: "Bí mật",
      parent_code: "overview",
      hidden,
      ...body,
    },
  ];
  const ipc = await open(page, {
    profiles: [
      profile(FERRY, "Ông lái đò", {
        sections: nested(false, {
          body: { context_id: uuid(5), doc_id: uuid(6) },
        }),
      }),
      profile(SAU, "Ông Sáu", { sections: nested(true) }),
    ],
  });
  await pick(page, "Ông lái đò");
  await expect(dialog(page)).toContainText(
    "1 bài sẽ nằm trong mục đang ẩn «Tổng quan», «Bí mật».",
  );
  await submit(page, "Ông Sáu").click();
  await button(toast(page), "Hiện mục").click();
  await expect
    .poll(async () =>
      (await ipc.calls())
        .filter((call) => call.command === "wikiSectionHiddenSet")
        .map(({ req }) => req.section_code),
    )
    .toEqual(["overview", "secret"]);
});

for (const width of [1100, 1440])
  test(`stays inside the dialog at ${width}, by keyboard only`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 700 });
    await open(page, {
      profiles: [
        profile(FERRY, "Ông lái đò", {
          sections: overview(["age", "Tuổi", "x".repeat(300)]),
        }),
        PAIR[1],
      ],
    });
    await pick(page, "Ông lái đò");
    const wait = button(dialog(page), "Còn 1 trường chưa chọn");
    await expect(wait).toBeInViewport({ ratio: 1 });
    expect(
      await dialog(page).evaluate(
        (node) => node.scrollWidth - node.clientWidth,
      ),
    ).toBeLessThanOrEqual(0);
    await wait.focus();
    await page.keyboard.press("Enter");
    await page.keyboard.press("Space");
    await expect(submit(page, "Ông Sáu")).toBeEnabled();
    await submit(page, "Ông Sáu").focus();
    await page.keyboard.press("Enter");
    await expect(toast(page)).toContainText("Đã gộp «Ông lái đò»");
  });
