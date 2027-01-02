import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params.ts";
import { sampleIpc } from "./support/sample-ipc.js";

const DEADLINE = PARAMS.luu.cho_ket_qua_toi_da;

// Trang soạn hồ sơ Wiki trên cầu mẫu có cùng hình dạng IPC với kho thật (phiếu P-E31).
const uuid = (i) => "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
const STORY = uuid(10);
const HANH = uuid(21);
const SAU = uuid(22);
const TYPES = [
  ["character", "Nhân vật"],
  ["place", "Địa điểm"],
].map(([code, name]) => ({ code, name, hidden: false, builtin: true }));
const SUGGESTED = [
  ["overview", "Tổng quan"],
  ["sources", "Nguồn và ghi chú"],
  ["status", "Tình trạng"],
].map(([code, name]) => ({ code, name }));

const text = (attribute_id, code, name, value) => ({
  attribute_id,
  code,
  name,
  kind: "text",
  unit: null,
  hidden: false,
  position: 0,
  updated_utc_ms: 0,
  unreadable: false,
  value: { kind: "text", text: value },
});
const section = (code, name, position, extra = {}) => ({
  code,
  name,
  parent_code: null,
  position,
  collapsed: false,
  hidden: false,
  on_page: true,
  fields: [],
  ...extra,
});
const profile = (id, title, extra = {}) => ({
  id,
  scope_id: STORY,
  title,
  summary: null,
  type_codes: ["character"],
  types: TYPES,
  archived: false,
  shared: false,
  updated_utc_ms: 0,
  redirected_from: null,
  aliases: [],
  other_names: [],
  tags: [],
  sections: [],
  suggestions: SUGGESTED,
  ...extra,
});
const ROLE = uuid(901);
const ROOTS = [
  section("overview", "Tổng quan", 0, {
    fields: [text(ROLE, "role", "Vai trong dàn", "Người lái đò")],
  }),
  section("status", "Tình trạng", 1),
  section("sources", "Nguồn và ghi chú", 2),
];
const sau = (extra = {}) =>
  profile(SAU, "Ông Sáu", { sections: ROOTS, ...extra });

async function open(
  page,
  { profiles = [sau()], faults = [], query = "", route, wikiFields } = {},
) {
  await page.addInitScript(
    ({ story, profiles, faults, wikiFields }) => {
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
            wikiFields,
            archive: { rows: [], restored: {} },
          }),
        );
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    { story: STORY, profiles, faults, wikiFields },
  );
  await page.goto(`/${query}#/p/${route ?? `wiki-edit?id=${SAU}`}`);
  return sampleIpc(page.evaluate.bind(page));
}

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const box = (page, name) => page.getByRole("textbox", { name, exact: true });
const card = (page, code) => page.locator(`[data-section="${code}"]`);
const child = (page, name) =>
  page.locator("[data-child]").filter({
    has: page.getByRole("heading", { level: 3, name, exact: true }),
  });
const headings = (page) => page.locator("[data-section] h2").allTextContents();
const toast = (page) => page.locator("[data-toast]");
const dialog = (page) => page.getByRole("dialog");
const sent = async (ipc, command) =>
  (await ipc.calls()).filter((call) => call.command === command);
const stored = (page, id = SAU) =>
  page.evaluate(
    (id) =>
      JSON.parse(sessionStorage.getItem("lilikan.sample")).wiki.find(
        (item) => item.id === id,
      ),
    id,
  );
const fieldsOf = async (page, code) =>
  (await stored(page)).sections
    .find((item) => item.code === code)
    .fields.map(({ name, value }) => [
      name,
      value.text ?? value.number ?? value.date ?? value.name ?? value.targets,
    ]);

async function menu(page, name, item) {
  await button(page, name).click();
  await page.getByRole("menuitem", { name: item }).first().click();
}
// Mục chưa có gì thu thành một dòng: bấm «+ thêm» trước (A15 §3 «Mục trống»).
async function expand(page, name) {
  const add = button(page, `Thêm nội dung cho ${name}`);
  if (await add.isVisible()) await add.click();
}
async function addField(page, where, item) {
  await expect(page.locator("[data-section]").first()).toBeVisible();
  await expand(page, where);
  await menu(page, `Thêm trường vào ${where}`, item);
}

async function newField(page, where, name, kind) {
  await addField(page, where, "Tạo trường mới…");
  await dialog(page).getByRole("textbox", { name: "Tên trường" }).fill(name);
  if (kind) {
    await dialog(page).getByRole("combobox", { name: /^Kiểu/ }).click();
    await page.getByRole("option", { name: kind, exact: true }).click();
  }
  await button(dialog(page), "Tạo trường").click();
  await expect(dialog(page)).toHaveCount(0);
  // Hộp mất trước, focus vào ô mới sau: gõ hay mở menu sớm hơn thì phím lạc, menu đóng.
  await expect(page.locator("[data-field] :focus")).toHaveCount(1);
}

async function newChild(page, code, name) {
  const add = card(page, code).getByRole("button", { name: /^Thêm nội dung/ });
  await expect(card(page, code)).toBeVisible();
  if (await add.isVisible()) await add.click();
  await button(card(page, code), "+ Mục nhỏ").click();
  await dialog(page).getByRole("textbox", { name: "Tên mục nhỏ" }).fill(name);
  await button(dialog(page), "Thêm").click();
}

test("walks the goal from the profile page and keeps it after reopening", async ({
  page,
}) => {
  await open(page, { route: `wiki-profile?id=${SAU}` });
  await page.getByRole("link", { name: "Soạn", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`wiki-edit\\?id=${SAU}$`));

  await newChild(page, "overview", "Bí mật");
  await expect(child(page, "Bí mật").getByRole("heading")).toBeFocused();

  await addField(page, "Tổng quan", "Giới tính");
  const gender = page.getByRole("combobox", { name: /^Giới tính/ });
  await expect(gender).toBeFocused();
  await gender.click();
  await page.getByRole("option", { name: "Nam", exact: true }).click();

  await newField(page, "Bí mật", "Tên con đò");
  await expect(box(page, "Tên con đò")).toBeFocused();
  await page.keyboard.type("Mùa Nước");
  await page.keyboard.press("Tab");

  await addField(page, "Tình trạng", "Ngoại hình");
  await box(page, "Ngoại hình").fill("Gầy");
  await menu(page, "Lệnh của mục Tình trạng", "Bỏ mục");
  await expect(card(page, "status")).toHaveCount(0);
  await expect(page.locator('[data-dropped="status"] button')).toBeFocused();
  await expect
    .poll(
      async () =>
        (await stored(page)).sections.find(({ code }) => code === "status")
          .hidden,
    )
    .toBe(true);
  await button(page, "Hiện lại Tình trạng").click();
  await expect(box(page, "Ngoại hình")).toHaveValue("Gầy");

  await button(page, "Về trang hồ sơ").click();
  await expect(page).toHaveURL(/wiki-profile/);
  await page.reload();
  await page.getByRole("link", { name: "Soạn", exact: true }).click();
  await expect(gender).toContainText("Nam");
  await expect(child(page, "Bí mật").getByRole("textbox")).toHaveValue(
    "Mùa Nước",
  );
  await expect(box(page, "Ngoại hình")).toHaveValue("Gầy");
  expect(await headings(page)).toEqual([
    "Tổng quan",
    "Tình trạng",
    "Nguồn và ghi chú",
  ]);
});

test("one failed field keeps its words, the other is saved, and a retry reuses the operation", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      {
        command: "wikiAttributeSet",
        callNumber: 1,
        code: "op.timeout",
      },
    ],
  });
  await addField(page, "Tình trạng", "Sức khỏe");
  await box(page, "Vai trong dàn").fill("Người giữ đò");
  await box(page, "Sức khỏe").fill("Yếu");
  await page.keyboard.press("Tab");
  await expect
    .poll(() => fieldsOf(page, "status"))
    .toEqual([["Sức khỏe", "Yếu"]]);
  await expect(box(page, "Vai trong dàn")).toHaveValue("Người giữ đò");
  await expect(box(page, "Vai trong dàn")).toHaveAttribute(
    "aria-invalid",
    "true",
  );

  await button(page, "Thử lại").click();
  await expect(button(page, "Thử lại")).toHaveCount(0);
  const roles = (await sent(ipc, "wikiAttributeSet")).filter(
    ({ req }) => req.attribute_code === "role",
  );
  expect(roles).toHaveLength(2);
  expect(roles[1].req).toEqual(roles[0].req);
  expect(roles[0].req.attribute_id).toBe(ROLE);
  expect(await fieldsOf(page, "overview")).toEqual([
    ["Vai trong dàn", "Người giữ đò"],
  ]);
});

const FIELDS = [
  ["Vai trong dàn", {}],
  ["Biệt hiệu cũ", { hidden: true }],
  ["Tuổi", {}],
  ["Dấu vết", { unreadable: true, value: null }],
  ["Nghề", {}],
  ["Quê", {}],
].map(([name, extra], i) => ({
  ...text(uuid(950 + i), "p" + i, name, "x"),
  position: i,
  ...extra,
}));
const NAMES = FIELDS.map(({ name }) => name);
const placed = () => ({
  profiles: [
    sau({
      sections: [
        section("overview", "Tổng quan", 0, { fields: FIELDS }),
        ...ROOTS.slice(1),
      ],
    }),
  ],
  wikiFields: {
    [STORY]: {
      definitions: FIELDS.map(({ code, name, kind, unit, hidden }, sort) => ({
        code,
        name,
        kind,
        unit,
        ref_kind: null,
        time_varying: false,
        hidden,
        builtin: false,
        sort,
        suggested_section: null,
      })),
      options: {},
    },
  },
});
const storedNames = async (page) =>
  (await stored(page)).sections
    .find(({ code }) => code === "overview")
    .fields.map(({ name }) => name);
const without = (name) => NAMES.filter((other) => other !== name);
async function type(page, name, value) {
  await box(page, name).fill(value);
  await box(page, name).blur();
}
const storedText = async (page, name) =>
  (await stored(page)).sections[0].fields.find((field) => field.name === name)
    ?.value.text;

test("saving a field keeps its place among hidden and unreadable ones", async ({
  page,
}) => {
  const ipc = await open(page, placed());
  for (const name of ["Vai trong dàn", "Tuổi", "Quê"]) {
    await type(page, name, "Mới");
    await expect.poll(() => storedText(page, name)).toBe("Mới");
    expect(await storedNames(page)).toEqual(NAMES);
  }
  expect(
    (await sent(ipc, "wikiAttributeSet")).map(({ req }) => req.position),
  ).toEqual([0, 2, 5]);
  await page.reload();
  await expect(page.locator("[data-field] label")).toHaveText([
    "Vai trong dàn",
    "Tuổi",
    "Nghề",
    "Quê",
  ]);
});

for (const [name, fault] of [
  ["is still being written", { hold: true }],
  ["lost its reply", { code: "op.timeout", after: true }],
])
  test(`a field keeps its place when clearing an earlier one ${name}`, async ({
    page,
  }) => {
    const ipc = await open(page, {
      ...placed(),
      faults: [{ command: "wikiAttributeSet", callNumber: 1, ...fault }],
    });
    await type(page, "Vai trong dàn", "");
    if (fault.hold)
      await expect.poll(async () => (await ipc.held()).length).toBe(1);
    else await expect(button(page, "Thử lại")).toBeVisible();
    await type(page, "Tuổi", "Mới");
    if (fault.hold) await ipc.release("wikiAttributeSet", 1);
    await expect.poll(() => storedText(page, "Tuổi")).toBe("Mới");
    expect(await storedNames(page)).toEqual(without("Vai trong dàn"));
  });

test("P-F77 row 8c: a silent core stops holding the other fields", async ({
  page,
}) => {
  await page.clock.install();
  const ipc = await open(page, {
    ...placed(),
    faults: [{ command: "wikiAttributeSet", callNumber: 1, hold: true }],
  });
  await type(page, "Nghề", "Chài lưới");
  await expect.poll(async () => (await ipc.held()).length).toBe(1);
  await type(page, "Tuổi", "63");
  expect(await sent(ipc, "wikiAttributeSet")).toHaveLength(1);
  await page.clock.fastForward(DEADLINE);
  await expect.poll(() => storedText(page, "Tuổi")).toBe("63");
  await expect(page.locator("main")).toContainText("mất quá nhiều thời gian");
  await button(page, "Thử lại").click();
  await expect.poll(() => storedText(page, "Nghề")).toBe("Chài lưới");
  const writes = (await sent(ipc, "wikiAttributeSet")).map(({ req }) => req);
  expect(writes.map(({ value }) => value.text)).toEqual([
    "Chài lưới",
    "63",
    "Chài lưới",
  ]);
  expect(writes[2].op_id).toBe(writes[0].op_id);
});

test("a cleared field filled again, or fields filled out of order, follow the page", async ({
  page,
}) => {
  await open(page, placed());
  await type(page, "Tuổi", "");
  await expect.poll(() => storedNames(page)).toEqual(without("Tuổi"));
  await type(page, "Tuổi", "62");
  await expect.poll(() => storedNames(page)).toEqual(NAMES);

  await newField(page, "Tổng quan", "Tên con đò");
  await newField(page, "Tổng quan", "Bến đậu");
  await type(page, "Bến đậu", "Bến Cũ");
  await type(page, "Tên con đò", "Mùa Nước");
  await expect
    .poll(() => storedNames(page))
    .toEqual([...NAMES, "Tên con đò", "Bến đậu"]);
});

const lost = (command) => ({
  faults: [{ command, callNumber: 1, code: "op.timeout", after: true }],
});

test("a field created without a reply can be picked after closing the box", async ({
  page,
}) => {
  await open(page, lost("wikiDefinitionCreate"));
  await addField(page, "Tình trạng", "Tạo trường mới…");
  await dialog(page)
    .getByRole("textbox", { name: "Tên trường" })
    .fill("Tên con đò");
  await button(dialog(page), "Tạo trường").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await button(dialog(page), "Hủy").click();
  await addField(page, "Tình trạng", "Tên con đò");
  await expect(box(page, "Tên con đò")).toBeFocused();
});

test("a choice added without a reply can be picked after closing the box", async ({
  page,
}) => {
  await open(page, lost("wikiOptionAdd"));
  await addField(page, "Tổng quan", "Giới tính");
  const gender = page.getByRole("combobox", { name: /^Giới tính/ });
  await gender.click();
  await page.getByRole("option", { name: "+ Thêm lựa chọn…" }).click();
  await dialog(page).getByRole("textbox").fill("Không rõ");
  await button(dialog(page), "Thêm").click();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await button(dialog(page), "Hủy").click();
  await gender.click();
  await page.getByRole("option", { name: "Không rõ", exact: true }).click();
  await expect(gender).toContainText("Không rõ");
});

test("choices that differ only by accents are named, not blamed on the field", async ({
  page,
}) => {
  await open(page);
  await addField(page, "Tình trạng", "Tạo trường mới…");
  await dialog(page).getByRole("textbox", { name: "Tên trường" }).fill("Vai");
  await dialog(page).getByRole("combobox", { name: /^Kiểu/ }).click();
  await page.getByRole("option", { name: "Lựa chọn", exact: true }).click();
  const choices = dialog(page).getByRole("textbox", { name: "Các lựa chọn" });
  await choices.fill("Chính, Phụ, phu");
  await button(dialog(page), "Tạo trường").click();
  await expect(dialog(page).getByRole("alert")).toContainText("«Phụ» và «phu»");
  await choices.fill("Chính, Phụ, Phụ");
  await button(dialog(page), "Tạo trường").click();
  await expect(dialog(page)).toHaveCount(0);
});

test("a dropped section that only has a body stays on the dropped line", async ({
  page,
}) => {
  const body = { context_id: uuid(1), doc_id: uuid(2) };
  await open(page, {
    profiles: [
      sau({
        sections: [
          ...ROOTS.slice(0, 2),
          section("sources", "Nguồn và ghi chú", 2, { body }),
        ],
      }),
    ],
  });
  await menu(page, "Lệnh của mục Nguồn và ghi chú", "Bỏ mục");
  const back = button(page, "Hiện lại Nguồn và ghi chú");
  await expect(back).toBeVisible();
  await page.reload();
  await expect(back).toBeVisible();
});

test("a new field that times out is sent again as the same row", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      {
        command: "wikiAttributeSet",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
    ],
  });
  await addField(page, "Tình trạng", "Sức khỏe");
  await box(page, "Sức khỏe").fill("Yếu");
  await page.keyboard.press("Tab");
  await button(page, "Thử lại").click();
  await expect(button(page, "Thử lại")).toHaveCount(0);
  const [first, second] = await sent(ipc, "wikiAttributeSet");
  // Hàng đã tới kho nên lượt gửi lại giữ đúng chỗ của nó, không dời xuống cuối.
  expect(second.req).toEqual({ ...first.req, position: 0 });
  expect(await fieldsOf(page, "status")).toEqual([["Sức khỏe", "Yếu"]]);
});

test("a lost reply stops being an error once the vault shows the value", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      {
        command: "wikiAttributeSet",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
    ],
  });
  await box(page, "Vai trong dàn").fill("Người giữ đò");
  await page.keyboard.press("Tab");
  await expect(button(page, "Thử lại")).toBeVisible();
  await box(page, "Tóm tắt").fill("Một dòng");
  await page.keyboard.press("Tab");
  await expect(button(page, "Thử lại")).toHaveCount(0);
  await expect(box(page, "Vai trong dàn")).toHaveValue("Người giữ đò");
  expect(await sent(ipc, "wikiAttributeSet")).toHaveLength(1);
});

test("a subsection that times out is created once", async ({ page }) => {
  const ipc = await open(page, {
    faults: [
      {
        command: "wikiSectionCreate",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
    ],
  });
  await newChild(page, "status", "Bí mật");
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await button(dialog(page), "Thêm").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(page.locator("[data-child]")).toHaveCount(1);
  await expect(child(page, "Bí mật").getByRole("heading")).toBeFocused();
  const [first, second] = await sent(ipc, "wikiSectionCreate");
  expect(second.req).toEqual(first.req);
  await newChild(page, "status", "bi mat");
  await expect(dialog(page).getByRole("alert")).toHaveText(
    "Đã có tên này. Chọn tên khác.",
  );
});

test("a number field refuses words without losing them", async ({ page }) => {
  const ipc = await open(page);
  await newField(page, "Tình trạng", "Tuổi đời", "Số");
  const age = box(page, "Tuổi đời");
  for (const typed of ["sáu mươi", "1.500", "1234567890123456"]) {
    await age.fill(typed);
    await age.blur();
    await expect(age).toHaveAttribute("aria-invalid", "true");
    await expect(age).toHaveValue(typed);
  }
  expect(await sent(ipc, "wikiAttributeSet")).toHaveLength(0);
  await age.fill("62,5");
  await age.blur();
  await expect
    .poll(() => fieldsOf(page, "status"))
    .toEqual([["Tuổi đời", 62.5]]);
  await expect(age).not.toHaveAttribute("aria-invalid");
  await expect(age).toHaveValue("62,5");
  await age.fill("  ");
  await age.blur();
  await expect.poll(() => fieldsOf(page, "status")).toEqual([]);
  await expect(age).toHaveValue("");
});

test("dates are free text; references are searched, linked and unlinked", async ({
  page,
}) => {
  await open(page, { profiles: [sau(), profile(HANH, "Hạnh")] });
  await newField(page, "Tình trạng", "Ngày mất", "Ngày");
  await page.keyboard.type("mồng 3 Trăng Lá, năm 12");
  await newField(page, "Tình trạng", "Con gái", "Hồ sơ khác");
  await button(page, "+ Hồ sơ").click();
  await dialog(page).getByRole("textbox").fill("hanh");
  await dialog(page).getByRole("button", { name: "Hạnh" }).click();
  await expect
    .poll(async () => (await fieldsOf(page, "status")).length)
    .toBe(2);
  const [date, ref] = await fieldsOf(page, "status");
  expect(date).toEqual(["Ngày mất", "mồng 3 Trăng Lá, năm 12"]);
  expect(ref[1].map(({ id }) => id)).toEqual([HANH]);
  await button(page, "Bỏ Hạnh").click();
  await expect
    .poll(async () => (await fieldsOf(page, "status")).length)
    .toBe(1);
  await expect(button(page, "+ Hồ sơ")).toBeFocused();
});

test("adds a choice while choosing", async ({ page }) => {
  await open(page);
  await addField(page, "Tổng quan", "Giới tính");
  const gender = page.getByRole("combobox", { name: /^Giới tính/ });
  await gender.click();
  await page.getByRole("option", { name: "+ Thêm lựa chọn…" }).click();
  await dialog(page).getByRole("textbox").fill("Không rõ");
  await button(dialog(page), "Thêm").click();
  await expect(gender).toContainText("Không rõ");
  await expect
    .poll(() => fieldsOf(page, "overview"))
    .toContainEqual(["Giới tính", "Không rõ"]);
});

test("moves, drops and restores a section with a subsection inside", async ({
  page,
}) => {
  const ipc = await open(page, {
    profiles: [
      sau({
        sections: [
          ...ROOTS,
          section("aa", "Bí mật", 0, { parent_code: "status" }),
          section("bb", "Vết sẹo", 1, { parent_code: "status" }),
        ],
      }),
    ],
    faults: [
      {
        command: "wikiSectionMove",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
    ],
  });
  await menu(page, "Lệnh của mục Tình trạng", "Lên trên");
  await expect(toast(page)).toBeVisible();
  // Lượt mất phản hồi đã tới kho; ô khác lưu xong thì trang đọc lại và thấy mục đã dời. Gửi lại không dời thêm bậc.
  await box(page, "Tóm tắt").fill("Một dòng");
  await page.keyboard.press("Tab");
  await expect
    .poll(() => headings(page))
    .toEqual(["Tình trạng", "Tổng quan", "Nguồn và ghi chú"]);
  await button(toast(page), "Thử lại").click();
  await expect
    .poll(async () => (await sent(ipc, "wikiSectionMove")).length)
    .toBe(2);
  await expect
    .poll(async () => (await sent(ipc, "wikiProfileGet")).length)
    .toBe(3);
  expect(await headings(page)).toEqual([
    "Tình trạng",
    "Tổng quan",
    "Nguồn và ghi chú",
  ]);
  const [first, second] = await sent(ipc, "wikiSectionMove");
  expect(second.req).toEqual(first.req);

  await menu(page, "Lệnh của mục Bí mật", "Xuống dưới");
  const children = page.locator("[data-child] h3");
  await expect(children).toHaveText(["Vết sẹo", "Bí mật"]);
  await menu(page, "Lệnh của mục Vết sẹo", "Bỏ mục");
  await expect(children).toHaveText(["Bí mật"]);
  await expect(button(page, "Hiện lại Vết sẹo")).toBeFocused();

  await menu(page, "Lệnh của mục Tình trạng", "Bỏ mục");
  await expect(card(page, "status")).toHaveCount(0);
  await button(toast(page), "Hoàn tác").click();
  await expect
    .poll(() => headings(page))
    .toEqual(["Tình trạng", "Tổng quan", "Nguồn và ghi chú"]);
  await expect(children).toHaveText(["Bí mật"]);
  await button(page, "Hiện lại Vết sẹo").click();
  await expect(children).toHaveText(["Vết sẹo", "Bí mật"]);
});

test("moving past a dropped section swaps with the next shown one", async ({
  page,
}) => {
  await open(page, {
    profiles: [
      sau({
        sections: ROOTS.map((s) => ({
          ...s,
          hidden: s.code === "status",
          fields: [
            text(
              uuid(910 + s.position),
              "f" + s.position,
              "Ô " + s.position,
              "x",
            ),
          ],
        })),
      }),
    ],
  });
  await menu(page, "Lệnh của mục Nguồn và ghi chú", "Lên trên");
  await expect
    .poll(() => headings(page))
    .toEqual(["Nguồn và ghi chú", "Tổng quan"]);
  await page.reload();
  await expect
    .poll(() => headings(page))
    .toEqual(["Nguồn và ghi chú", "Tổng quan"]);
});

test("dropped sections share one line", async ({ page }) => {
  const filled = ROOTS.map((s, i) => ({
    ...s,
    hidden: i > 0,
    fields: [text(uuid(920 + i), "f" + i, "Ô " + i, "x")],
  }));
  await open(page, { profiles: [sau({ sections: filled })] });
  const line = page.locator(".gone");
  await expect(line).toHaveCount(1);
  await expect(line).toContainText("2 mục đã bỏ");
  await expect(line.getByRole("button")).toHaveCount(2);
});

test("a failed change of sections goes back and says so once", async ({
  page,
}) => {
  await open(page, {
    faults: [{ command: "wikiSectionHiddenSet", code: "db.busy" }],
  });
  await menu(page, "Lệnh của mục Tổng quan", "Bỏ mục");
  await expect(toast(page)).toContainText("Kho đang bận");
  await expect(card(page, "overview")).toBeVisible();
  await button(toast(page), "Thử lại").click();
  await expect(card(page, "overview")).toHaveCount(0);
});

test("reading again does not replace words still being typed", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [{ command: "wikiProfileGet", callNumber: 2, hold: true }],
  });
  await box(page, "Tóm tắt").fill("Người lái đò già");
  await page.keyboard.press("Tab");
  await expect.poll(async () => (await ipc.held()).length).toBe(1);
  await box(page, "Vai trong dàn").fill("Đang gõ dở");
  await ipc.release("wikiProfileGet", 2);
  await expect
    .poll(async () => (await stored(page)).summary)
    .toBe("Người lái đò già");
  await expect(box(page, "Vai trong dàn")).toHaveValue("Đang gõ dở");
});

test("the summary refuses to replace another edit without showing it", async ({
  page,
}) => {
  const ipc = await open(page, {
    faults: [
      {
        command: "wikiProfileSummarySet",
        callNumber: 1,
        code: "conflict.stale",
      },
      {
        command: "wikiProfileGet",
        callNumber: 2,
        patch: { summary: "Bản ở máy kia" },
      },
    ],
  });
  await box(page, "Tóm tắt").fill("Bản của tôi");
  await page.keyboard.press("Tab");
  await expect(page.getByText("«Bản ở máy kia»")).toBeVisible();
  await expect(box(page, "Tóm tắt")).toHaveValue("Bản của tôi");
  await button(page, "Thử lại").click();
  await expect
    .poll(async () => (await sent(ipc, "wikiProfileSummarySet")).length)
    .toBe(2);
  const [, second] = await sent(ipc, "wikiProfileSummarySet");
  expect(second.req.expected_summary).toBe("Bản ở máy kia");
});

test("leaving saves the field being typed, then goes", async ({ page }) => {
  await open(page, { route: `wiki-profile?id=${SAU}` });
  await page.getByRole("link", { name: "Soạn", exact: true }).click();
  await box(page, "Vai trong dàn").fill("Người giữ đò");
  await page.goBack();
  await expect(page.getByRole("link", { name: "Soạn" })).toBeVisible();
  await expect(page.getByText("Người giữ đò")).toBeVisible();
  await expect(dialog(page)).toHaveCount(0);
});

test("leaving while a save fails asks once and can stay or drop", async ({
  page,
}) => {
  await open(page, {
    faults: [
      { command: "wikiAttributeSet", callNumber: 1, code: "db.busy" },
      { command: "wikiAttributeSet", callNumber: 2, code: "db.busy" },
    ],
  });
  const leave = () => page.evaluate(() => (location.hash = "#/p/wiki"));
  await box(page, "Vai trong dàn").fill("Người giữ đò");
  await leave();
  await expect(dialog(page)).toContainText("Chưa lưu được: Vai trong dàn.");
  await expect(toast(page)).toHaveCount(0);
  await button(dialog(page), "Ở lại").click();
  await expect(page).toHaveURL(/wiki-edit/);
  await expect(box(page, "Vai trong dàn")).toHaveValue("Người giữ đò");
  await expect(box(page, "Vai trong dàn")).toBeFocused();
  await leave();
  await button(dialog(page), "Bỏ và rời trang").click();
  await expect(page).toHaveURL(/#\/p\/wiki$/);
  expect(await fieldsOf(page, "overview")).toEqual([
    ["Vai trong dàn", "Người lái đò"],
  ]);
});

test("an empty added field stays through reads and is gone after reopening", async ({
  page,
}) => {
  await open(page);
  await addField(page, "Tình trạng", "Sức khỏe");
  await box(page, "Tóm tắt").fill("Một dòng");
  await box(page, "Vai trong dàn").fill("Khác");
  await page.keyboard.press("Tab");
  await expect
    .poll(() => fieldsOf(page, "overview"))
    .toEqual([["Vai trong dàn", "Khác"]]);
  await expect(box(page, "Sức khỏe")).toBeVisible();
  await page.reload();
  await expect(box(page, "Vai trong dàn")).toHaveValue("Khác");
  await expect(box(page, "Sức khỏe")).toHaveCount(0);
});

test("suggestions of the section come first, then known fields, then a new one", async ({
  page,
}) => {
  await open(page);
  await button(page, "Thêm nội dung cho Tình trạng").click();
  await button(page, "Thêm trường vào Tình trạng").click();
  await expect(page.getByRole("menuitem")).toHaveText([
    /Ngoại hình/,
    /Sức khỏe/,
    /Giới tính/,
    /Tạo trường mới…/,
  ]);
  await expect(page.getByRole("menu")).toContainText("Gợi ý cho mục này");
});

test("starts in fields, remembers the way of writing and hides what the core cannot save", async ({
  page,
}) => {
  await open(page);
  await expect(box(page, "Vai trong dàn")).toBeVisible();
  await button(page, "Lệnh của mục Tổng quan").click();
  await expect(page.getByRole("menuitem")).toHaveText([
    /Lên trên/,
    /Xuống dưới/,
    /Bỏ mục/,
  ]);
  await page.keyboard.press("Escape");
  await menu(page, "Mục Wiki", "Thêm hoặc bỏ mục…");
  await expect(dialog(page)).not.toContainText("nhãn khác");
  await button(dialog(page), "Xong").click();
  const draft = page.getByRole("radio", { name: "Bản thảo" });
  await draft.check();
  await expect(draft).toBeChecked();
  await expect(card(page, "overview")).toContainText("Chưa viết bài ở đây.");
  await expect(card(page, "overview")).toContainText("Người lái đò");
  await page.evaluate(() => (location.hash = "#/p/wiki"));
  await expect(page).toHaveURL(/#\/p\/wiki$/);
  await page.evaluate((id) => (location.hash = `#/p/wiki-edit?id=${id}`), SAU);
  await expect(draft).toBeChecked();
});

test.describe("situations", () => {
  test("loading, a read error with retry, and an unknown address", async ({
    page,
  }) => {
    const ipc = await open(page, {
      faults: [
        {
          command: "wikiProfileGet",
          callNumber: 1,
          code: "db.busy",
          hold: true,
          after: true,
        },
      ],
    });
    await expect(page.getByText("Đang mở hồ sơ…")).toBeVisible();
    await ipc.release("wikiProfileGet", 1);
    await button(page, "Thử lại").click();
    await expect(box(page, "Vai trong dàn")).toBeVisible();
    await page.evaluate(() => (location.hash = "#/p/wiki-edit?id=nope"));
    await expect(page.getByText("Không tìm thấy hồ sơ này.")).toBeVisible();
  });

  test("a new profile starts blank and takes its first section", async ({
    page,
  }) => {
    await open(page, { profiles: [profile(SAU, "Ông Sáu")] });
    await expect(page.getByText(/^Trang trống/)).toBeVisible();
    await menu(page, "Mục Wiki", "Thêm hoặc bỏ mục…");
    await dialog(page).getByRole("checkbox", { name: "Tình trạng" }).check();
    await button(dialog(page), "Xong").click();
    await expect(card(page, "status")).toBeVisible();
    await expect.poll(async () => (await stored(page)).sections.length).toBe(1);
  });

  for (const [name, options, note] of [
    ["read-only vault", { query: "?vault=read-only" }, "chỉ đọc"],
    ["Wiki off", { query: "?wiki=off" }, "đang tắt"],
    [
      "archived profile",
      { profiles: [sau({ archived: true })] },
      "đang ở Lưu trữ",
    ],
  ])
    test(`${name}: everything readable, nothing writable`, async ({ page }) => {
      await open(page, options);
      await expect(box(page, "Vai trong dàn")).toBeDisabled();
      await expect(box(page, "Tóm tắt")).toBeDisabled();
      await expect(
        page.getByText(note).filter({ visible: true }).first(),
      ).toBeVisible();
      await expect(button(page, "+ Mục nhỏ")).toHaveCount(0);
      await expect(button(page, "Thêm trường vào Tổng quan")).toHaveCount(0);
    });
});

test("a merged address edits the kept profile", async ({ page }) => {
  const kept = sau();
  const ipc = await open(page, {
    profiles: [
      kept,
      { ...kept, redirected_from: { id: HANH, title: "Sáu Đò" } },
    ],
    route: `wiki-edit?id=${HANH}`,
  });
  await box(page, "Tóm tắt").fill("Một dòng");
  await page.keyboard.press("Tab");
  await expect
    .poll(async () => (await sent(ipc, "wikiProfileSummarySet")).length)
    .toBe(1);
  const [call] = await sent(ipc, "wikiProfileSummarySet");
  expect(call.req.profile_id).toBe(SAU);
});

for (const width of [1440, 1100])
  test(`eighteen sections and forty fields fit at ${width} px, with the full name in a tooltip`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 900 });
    const title = "Ông Sáu ".repeat(12).trim();
    const sections = Array.from({ length: 18 }, (_, i) =>
      section("s" + i, "Mục số " + i, i, {
        fields: Array.from({ length: i < 4 ? 3 : 2 }, (_, j) => ({
          ...text(
            uuid(1000 + i * 10 + j),
            `f${i}_${j}`,
            `Trường ${i}.${j}`,
            "chữ ".repeat(20),
          ),
          position: j,
        })),
      }),
    );
    await open(page, { profiles: [sau({ title, sections })] });
    await expect(page.locator("[data-field]")).toHaveCount(40);
    await expect(page.getByRole("heading", { level: 1 })).toHaveAttribute(
      "title",
      title,
    );
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - innerWidth,
    );
    expect(overflow).toBeLessThanOrEqual(0);
    const style = await page
      .locator("[data-section] h2")
      .first()
      .evaluate((node) => {
        const { fontSize, fontWeight, letterSpacing, textTransform } =
          getComputedStyle(node);
        return { fontSize, fontWeight, letterSpacing, textTransform };
      });
    expect(style).toEqual({
      fontSize: "12px",
      fontWeight: "600",
      letterSpacing: "0.48px",
      textTransform: "uppercase",
    });
  });

test("labels, boxes and the way back line up", async ({ page }) => {
  await open(page);
  await addField(page, "Tổng quan", "Giới tính");
  const top = async (locator) => (await locator.boundingBox()).y;
  const left = async (locator) => (await locator.boundingBox()).x;
  const role = box(page, "Vai trong dàn");
  const gender = page.getByRole("combobox", { name: /^Giới tính/ });
  expect(Math.abs((await top(role)) - (await top(gender)))).toBeLessThan(1);
  expect(
    Math.abs(
      (await left(button(page, "Về trang hồ sơ"))) -
        (await left(card(page, "overview"))),
    ),
  ).toBeLessThan(1);
});

test("the notice never covers the button that brings a section back", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 700 });
  const sections = ROOTS.map((s, i) => ({
    ...s,
    fields: Array.from({ length: 6 }, (_, j) =>
      text(uuid(940 + i * 10 + j), `f${i}_${j}`, `Ô ${i}.${j}`, "x"),
    ),
  }));
  await open(page, { profiles: [sau({ sections })] });
  await menu(page, "Lệnh của mục Nguồn và ghi chú", "Bỏ mục");
  const back = button(page, "Hiện lại Nguồn và ghi chú");
  await expect(back).toBeFocused();
  await expect(toast(page)).toBeVisible();
  await expect
    .poll(async () => {
      const { y, height } = await back.boundingBox();
      return (await toast(page).boundingBox()).y - (y + height);
    })
    .toBeGreaterThanOrEqual(0);
});
