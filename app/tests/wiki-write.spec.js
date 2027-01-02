import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Tạo hồ sơ Wiki, đổi tên, tên khác, nhãn, Lưu trữ trên cầu mẫu (phiếu P-E05).
const uuid = (i) => "00000000-0000-0000-0000-" + String(i).padStart(12, "0");
const LIBRARY = uuid(1);
const STORIES = [
  { id: uuid(10), title: "Mùa gió chướng" },
  { id: uuid(11), title: "Nhà ga cuối tuyến" },
  { id: uuid(12), title: "Đèn bên kia sông" },
];
const HANH = uuid(21);
const SAU = uuid(22);
const TYPES = [
  ["character", "Nhân vật"],
  ["place", "Địa điểm"],
].map(([code, name]) => ({ code, name, hidden: false, builtin: true }));

const button = (scope, name) =>
  scope.getByRole("button", { name, exact: true });
const nameBox = (page) => page.getByRole("textbox", { name: "Tên hồ sơ" });
const scopeBox = (page) => page.getByRole("combobox", { name: /^Thuộc về/ });
const title = (page, name) =>
  page.getByRole("heading", { level: 1, name, exact: true });
const toast = (page) => page.locator("[data-toast]");
const names = (page) =>
  page.locator("dl > div").filter({ hasText: "Tên gọi khác" });
const profileUrl = (id, query = "") => `/${query}#/p/wiki-profile?id=${id}`;

function profile(id, name, extra = {}) {
  const aliases = (extra.aliases ?? []).map((text, i) => ({
    id: uuid(Number(id.slice(-3)) * 100 + i),
    text,
    language_tag: "vi",
  }));
  return {
    id,
    scope_id: STORIES[0].id,
    title: name,
    summary: "Tóm tắt riêng",
    type_codes: [],
    types: TYPES,
    archived: false,
    shared: false,
    updated_utc_ms: 0,
    redirected_from: null,
    sections: [],
    suggestions: [],
    tags: [],
    ...extra,
    aliases,
    other_names: [
      ...aliases.map(({ text }) => ({ text, merged: false })),
      ...(extra.other_names ?? []),
    ],
  };
}

async function open(
  page,
  url,
  {
    profiles = [
      profile(HANH, "Hạnh", { aliases: ["Hạt"] }),
      profile(SAU, "Ông Sáu"),
    ],
    writingIn = null,
    archive = [],
    faults = [],
  } = {},
) {
  await page.addInitScript(
    ({ stories, profiles, writingIn, archive, faults }) => {
      if (!sessionStorage.getItem("lilikan.sample")) {
        const doc = "00000000-0000-0000-0003-000000000001";
        const contextOf = (i) => "00000000-0000-0000-0004-00000000000" + i;
        const context_id = contextOf(writingIn ?? 0);
        const target = { context_id, doc_id: doc };
        sessionStorage.setItem(
          "lilikan.sample",
          JSON.stringify({
            stories: stories.map(({ id, title }, i) => ({
              story: { story_id: id, title },
              context_id: contextOf(i),
              volumes: [],
            })),
            chapters: [],
            docs:
              writingIn === null
                ? {}
                : {
                    [doc]: {
                      context_id,
                      title: "Nháp",
                      draft: { volume_id: null },
                      version_id: doc,
                      revision_id: doc,
                      content: { type: "doc", content: [] },
                    },
                  },
            ops: {},
            diagnostics: [],
            doc_points: {},
            space_point:
              writingIn === null
                ? null
                : {
                    target,
                    version_id: doc,
                    revision_id: doc,
                    caret: null,
                    scroll_ratio: null,
                  },
            wiki: profiles,
            archive: { rows: archive, restored: {} },
          }),
        );
      }
      window.lilikanSample = { faults, held: [], calls: [] };
    },
    { stories: STORIES, profiles, writingIn, archive, faults },
  );
  await page.goto(url);
  return sampleIpc(page.evaluate.bind(page));
}

const sent = async (ipc, command) =>
  (await ipc.calls()).filter((call) => call.command === command);
const requests = async (ipc, command) =>
  (await sent(ipc, command)).map(({ req }) => {
    const rest = { ...req };
    delete rest.op_id;
    return rest;
  });

async function command(page, name) {
  await button(page, "Lệnh của hồ sơ").click();
  await page.getByRole("menuitem", { name, exact: true }).click();
}

async function pickScope(page, name) {
  await scopeBox(page).click();
  await page.getByRole("option", { name, exact: true }).click();
  await expect(scopeBox(page)).toContainText(name);
}

test("creates, adds an alias, renames, archives and undoes with reloads in between", async ({
  page,
}) => {
  const ipc = await open(page, "/#/p/wiki", { profiles: [] });
  await button(page, "+ Tạo hồ sơ").click();
  await pickScope(page, "Mùa gió chướng");
  await nameBox(page).fill("Hạnh");
  await page.getByText("Nhân vật", { exact: true }).click();
  await expect(page.getByRole("checkbox", { name: "Nhân vật" })).toBeChecked();
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
  await page.keyboard.press("Enter");
  await expect(title(page, "Hạnh")).toBeFocused();
  expect(await requests(ipc, "wikiProfileCreate")).toEqual([
    { scope_id: STORIES[0].id, title: "Hạnh", type_codes: ["character"] },
  ]);
  await expect(page).toHaveURL(/wiki-profile\?id=/);
  await button(page, "Quay lại").click();
  await expect(page).toHaveURL(/#\/p\/wiki$/);
  await page.getByRole("link", { name: /Hạnh/ }).click();

  await command(page, "Tên khác…");
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Tên khác mới" }).fill("Hạt");
  await page.keyboard.press("Enter");
  await expect(dialog.getByText("Đã thêm «Hạt».")).toBeVisible();
  await button(dialog, "Xong").click();
  await expect(names(page)).toContainText("Hạt");

  await page.reload();
  await command(page, "Đổi tên…");
  await dialog.getByRole("textbox", { name: "Tên mới" }).fill("Hạnh Bến Gió");
  await page.keyboard.press("Enter");
  await expect(title(page, "Hạnh Bến Gió")).toBeVisible();
  const id = new URL(page.url()).hash.split("id=")[1];
  expect(await requests(ipc, "wikiProfileRename")).toEqual([
    { profile_id: id, title: "Hạnh Bến Gió" },
  ]);
  await page.reload();
  await expect(names(page)).toContainText("Hạnh");
  await page.goto("/#/p/wiki");
  await page
    .getByRole("textbox", { name: "Tìm theo tên hoặc bí danh" })
    .fill("hạnh");
  await page.getByRole("link", { name: /Hạnh Bến Gió/ }).click();

  await command(page, "Lưu trữ…");
  await expect(dialog).toContainText(
    "Hồ sơ rời danh sách. Chỗ đang trỏ tới vẫn giữ và hiện tên cũ.",
  );
  await button(dialog, "Lưu trữ").click();
  await expect(page.getByText("Đang ở Lưu trữ", { exact: true })).toBeVisible();
  await button(toast(page), "Hoàn tác").click();
  await expect(page.getByText("Đang ở Lưu trữ", { exact: true })).toHaveCount(
    0,
  );
  const [archived] = await sent(ipc, "wikiProfileArchive");
  const [restored] = await sent(ipc, "wikiProfileRestore");
  expect(restored.req.op_id).not.toBe(archived.req.op_id);
  await page.reload();
  await page.goto("/#/p/wiki");
  await expect(page.getByRole("link", { name: /Hạnh Bến Gió/ })).toHaveCount(1);
});

test("preselects the story being written, then the first story, then the library", async ({
  page,
  browser,
}) => {
  await open(page, "/#/p/wiki-new", { writingIn: 2 });
  await expect(scopeBox(page)).toContainText("Đèn bên kia sông");
  const other = await browser.newPage();
  await open(other, "http://127.0.0.1:1420/#/p/wiki-new");
  await expect(scopeBox(other)).toContainText("Mùa gió chướng");
  await other.close();
});

test("creates a shared profile", async ({ page }) => {
  const ipc = await open(page, "/#/p/wiki-new");
  await pickScope(page, "Dùng chung");
  await nameBox(page).fill("Triều");
  await nameBox(page).press("Enter");
  await expect(title(page, "Triều")).toBeVisible();
  expect((await requests(ipc, "wikiProfileCreate"))[0].scope_id).toBe(LIBRARY);
  await command(page, "Nhãn…");
  await page.getByRole("dialog").getByText("Địa điểm").click();
  await button(page.getByRole("dialog"), "Lưu nhãn").click();
  await expect(page.locator("header .types")).toHaveText("Địa điểm");
});

test("creates when leaving the fields for a blank spot, not for navigation", async ({
  page,
}) => {
  const ipc = await open(page, "/#/p/wiki-new");
  await nameBox(page).fill("Triều");
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  // Tên đã gõ thì được hỏi, không tự tạo (phiếu P-F95, ca 4b).
  await page
    .getByRole("dialog", { name: "Bỏ trang hồ sơ mới?" })
    .getByRole("button", { name: /^Bỏ/ })
    .click();
  await expect(page).toHaveURL(/#\/settings/);
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
  await page.goto("/#/p/wiki-new");
  await nameBox(page).fill("Triều");
  await page.getByRole("heading", { name: "Hồ sơ mới" }).click();
  await expect(title(page, "Triều")).toBeVisible();
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(1);
});

const backButton = (page) => button(page, "Quay lại");
for (const [way, leave] of [
  ["a click on Back", (page) => backButton(page).click()],
  ["a slow click on Back", (page) => backButton(page).click({ delay: 100 })],
  [
    "a click on the Back icon",
    (page) => backButton(page).locator("svg").click(),
  ],
  [
    "Shift+Tab to Back and Enter",
    async (page) => {
      await page.keyboard.press("Shift+Tab");
      await page.keyboard.press("Shift+Tab");
      await expect(backButton(page)).toBeFocused();
      await page.keyboard.press("Enter");
    },
  ],
]) {
  test(`leaves without creating through ${way}`, async ({ page }) => {
    const ipc = await open(page, "/#/p/wiki");
    await button(page, "+ Tạo hồ sơ").click();
    await nameBox(page).fill("Triều");
    await leave(page);
    // Chỉ mới gõ tên cũng được hỏi (phiếu P-F95, ca 4b).
    await button(
      page.getByRole("dialog", { name: "Bỏ trang hồ sơ mới?" }),
      "Bỏ trang mới",
    ).click();
    await expect(page).toHaveURL(/#\/p\/wiki$/);
    await expect(page.getByRole("link", { name: /Hạnh/ })).toBeVisible();
    expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
  });

  test(`asks about the chosen label after ${way}`, async ({ page }) => {
    const ipc = await open(page, "/#/p/wiki");
    await button(page, "+ Tạo hồ sơ").click();
    await page.getByText("Nhân vật", { exact: true }).click();
    await nameBox(page).fill("Triều");
    await leave(page);
    const dialog = page.getByRole("dialog", { name: "Bỏ trang hồ sơ mới?" });
    await button(dialog, "Ở lại").click();
    await expect(nameBox(page)).toHaveValue("Triều");
    await expect(
      page.getByRole("checkbox", { name: "Nhân vật" }),
    ).toBeChecked();
    await backButton(page).click();
    await button(dialog, "Bỏ trang mới").click();
    await expect(page).toHaveURL(/#\/p\/wiki$/);
    expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
  });
}

test("passing over Back with the keyboard keeps the typed name", async ({
  page,
}) => {
  const ipc = await open(page, "/#/p/wiki-new");
  await nameBox(page).fill("Triều");
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Shift+Tab");
  await expect(backButton(page)).toBeFocused();
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(nameBox(page)).toBeFocused();
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
  await page.keyboard.press("Enter");
  await expect(title(page, "Triều")).toBeVisible();
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(1);
});

test("asks before leaving once a label is chosen", async ({ page }) => {
  await open(page, "/#/p/wiki-new");
  await page.getByText("Nhân vật", { exact: true }).click();
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Bỏ trang hồ sơ mới?" });
  await button(dialog, "Ở lại").click();
  await expect(page).toHaveURL(/wiki-new$/);
  await page.getByRole("link", { name: "Cài đặt", exact: true }).click();
  await button(dialog, "Bỏ trang mới").click();
  await expect(page).toHaveURL(/#\/settings/);
});

for (const [typed, message] of [
  ["Ông Sáu", "Đã có hồ sơ tên «Ông Sáu»."],
  ["ông SÁU", "Đã có hồ sơ tên «Ông Sáu»."],
  ["Hạt", "«Hạt» là tên khác của hồ sơ «Hạnh»."],
])
  test(`warns that ${typed} already exists`, async ({ page }) => {
    const ipc = await open(page, "/#/p/wiki-new");
    await nameBox(page).fill(typed);
    // Enter trước khi lượt tra sau 200 ms kịp về: lượt tra ngay trước khi tạo vẫn chặn.
    await nameBox(page).press("Enter");
    await expect(page.getByText(message)).toBeVisible();
    await nameBox(page).press("Enter");
    expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
    // Truyện khác không có hồ sơ này.
    await pickScope(page, "Nhà ga cuối tuyến");
    await expect(page.getByText(message)).toHaveCount(0);
    // Truyện không có thì tra tiếp ở Dùng chung (phiếu P-F16).
    await expect
      .poll(async () => (await requests(ipc, "wikiProfileFind")).slice(-2))
      .toEqual([
        { scope_id: STORIES[1].id, text: typed, limit: 1 },
        { scope_id: LIBRARY, text: typed, limit: 1 },
      ]);
    await pickScope(page, "Mùa gió chướng");
    await expect(page.getByText(message)).toBeVisible();
    await button(page, "Vẫn tạo hồ sơ mới").click();
    await expect(title(page, typed)).toBeVisible();
    expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(1);
  });

test("P-G47: a name that differs only in accents is not a duplicate", async ({
  page,
}) => {
  // Ca 10: tạo thẳng, không hỏi. Gõ tìm không dấu ra cả hai thì thử ở lõi.
  const ipc = await open(page, "/#/p/wiki-new", {
    profiles: [profile(HANH, "Thanh")],
  });
  await nameBox(page).fill("Thành");
  await nameBox(page).press("Enter");
  await expect(title(page, "Thành")).toBeVisible();
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(1);
});

test("P-G47: adds and edits other names that differ only in accents", async ({
  page,
}) => {
  await open(page, profileUrl(HANH), {
    profiles: [profile(HANH, "Thanh Lan", { aliases: ["Cô Lan"] })],
  });
  await command(page, "Tên khác…");
  await newAlias(page).fill("Thánh Lan");
  await newAlias(page).press("Enter");
  await expect(button(page, "Sửa tên «Thánh Lan»")).toBeVisible();
  await button(page, "Sửa tên «Cô Lan»").click();
  const edit = page.getByRole("textbox", { name: "Sửa «Cô Lan»" });
  await edit.fill("Thành Lan");
  await edit.press("Enter");
  await expect(button(page, "Sửa tên «Thành Lan»")).toBeFocused();
  expect(await aliasesOf(page, HANH)).toEqual(["Thành Lan", "Thánh Lan"]);
});

test("drops a late lookup of the previous name", async ({ page }) => {
  const ipc = await open(page, "/#/p/wiki-new", {
    faults: [{ command: "wikiProfileFind", callNumber: 1, hold: true }],
  });
  await nameBox(page).fill("Ông Sáu");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await nameBox(page).fill("Triều");
  const done = async (command, count) =>
    (await sent(ipc, command)).filter((call) => call.done).length === count;
  // Hai lượt tra của tên mới (Truyện, rồi Dùng chung) về trước, rồi lượt của tên cũ mới về và đọc xong hồ sơ trùng.
  await expect.poll(() => done("wikiProfileFind", 2)).toBe(true);
  await ipc.release("wikiProfileFind", 1);
  await expect.poll(() => done("wikiProfileGet", 1)).toBe(true);
  await expect(page.getByText(/Đã có hồ sơ tên/)).toHaveCount(0);
});

test("opens the existing profile instead", async ({ page }) => {
  await open(page, "/#/p/wiki-new");
  await nameBox(page).fill("Ông Sáu");
  await button(page, "Mở hồ sơ đó").click();
  await expect(title(page, "Ông Sáu")).toBeFocused();
});

// `internal.bug` là mã giao diện nhận khi phản hồi IPC bị mất, dù danh mục ghi không thử lại.
for (const [typed, code, next] of [
  ["Triều", "op.timeout", null],
  ["Triều", "op.timeout", "db.busy"],
  ["Triều", "op.timeout", "module.off"],
  ["Triều", "internal.bug", null],
  ["Ông Sáu", "op.timeout", "db.busy"],
  ["Ông Sáu", "internal.bug", "db.busy"],
])
  test(`resends the same creation of ${typed} after ${code}, then ${next}`, async ({
    page,
  }) => {
    const sends = next ? 3 : 2;
    const ipc = await open(page, "/#/p/wiki-new", {
      faults: [
        { command: "wikiProfileCreate", callNumber: 1, code, after: true },
        ...(next
          ? [{ command: "wikiProfileCreate", callNumber: 2, code: next }]
          : []),
      ],
    });
    await nameBox(page).fill(typed);
    await nameBox(page).press("Enter");
    if (typed === "Ông Sáu") await button(page, "Vẫn tạo hồ sơ mới").click();
    for (let count = 1; count < sends; count += 1) {
      await expect(button(page, "Thử lại")).toBeVisible();
      await expect(nameBox(page)).toHaveAttribute("readonly", "");
      await button(page, "Thử lại").click();
    }
    await expect(title(page, typed)).toBeVisible();
    const [first, ...resent] = await sent(ipc, "wikiProfileCreate");
    expect(resent).toHaveLength(sends - 1);
    for (const { req } of resent) expect(req).toEqual(first.req);
    await page.goto("/#/p/wiki");
    await expect(
      page.locator("[data-profile-name]", { hasText: typed }),
    ).toHaveCount(typed === "Ông Sáu" ? 2 : 1);
  });

test("unlocks the name when the resend is refused", async ({ page }) => {
  const ipc = await open(page, "/#/p/wiki-new", {
    faults: [
      { command: "wikiProfileCreate", callNumber: 1, code: "op.timeout" },
      { command: "wikiProfileCreate", callNumber: 2, code: "input.invalid" },
    ],
  });
  await nameBox(page).fill("Triều");
  await nameBox(page).press("Enter");
  await button(page, "Thử lại").click();
  await expect(nameBox(page)).toBeEditable();
  await nameBox(page).fill("Triều Dâng");
  await nameBox(page).press("Enter");
  await expect(title(page, "Triều Dâng")).toBeVisible();
  const ids = (await sent(ipc, "wikiProfileCreate")).map(
    ({ req }) => req.op_id,
  );
  expect(ids[1]).toBe(ids[0]);
  expect(ids[2]).not.toBe(ids[0]);
});

test("locks the name while sending and ignores Enter during composition", async ({
  page,
}) => {
  const ipc = await open(page, "/#/p/wiki-new", {
    faults: [{ command: "wikiProfileCreate", callNumber: 1, hold: true }],
  });
  await nameBox(page).focus();
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.imeSetComposition", {
    text: "Triều",
    selectionStart: 5,
    selectionEnd: 5,
  });
  await nameBox(page).dispatchEvent("keydown", {
    key: "Enter",
    keyCode: 229,
    isComposing: true,
  });
  await page.getByRole("heading", { name: "Hồ sơ mới" }).dispatchEvent("click");
  expect(await sent(ipc, "wikiProfileFind")).toHaveLength(0);
  await cdp.send("Input.insertText", { text: "Triều" });
  await expect(nameBox(page)).toHaveValue("Triều");
  await nameBox(page).press("Enter");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await expect(nameBox(page)).toHaveAttribute("readonly", "");
  await ipc.release("wikiProfileCreate", 1);
  await expect(title(page, "Triều")).toBeVisible();
});

test("keeps the typed name when the core says Wiki is off", async ({
  page,
}) => {
  await open(page, "/#/p/wiki-new", {
    faults: [{ command: "wikiProfileCreate", code: "module.off" }],
  });
  await nameBox(page).fill("Triều");
  await nameBox(page).press("Enter");
  await expect(page.getByText("Tính năng này đang tắt ở đây.")).toBeVisible();
  await expect(nameBox(page)).toHaveValue("Triều");
  await expect(nameBox(page)).toBeEditable();
});

test("says Wiki is off when only the lookup knows it", async ({ page }) => {
  const ipc = await open(page, "/#/p/wiki-new", {
    faults: [1, 2].map((callNumber) => ({
      command: "wikiProfileFind",
      callNumber,
      code: "contract.provider_off",
    })),
  });
  await nameBox(page).fill("Triều");
  await expect
    .poll(async () => (await sent(ipc, "wikiProfileFind")).length)
    .toBe(1);
  await nameBox(page).press("Enter");
  await expect(page.getByRole("alert")).toContainText(
    "Tính năng này đang tắt ở đây.",
  );
  await expect(nameBox(page)).toHaveValue("Triều");
  await expect(nameBox(page)).toBeEditable();
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
  // Cờ đã nhớ bị bỏ: trở lại phạm vi này thì hỏi lõi lại.
  const reads = async () =>
    (await requests(ipc, "cfgScopeGet")).filter(
      ({ target }) => target.id === STORIES[0].id,
    ).length;
  const before = await reads();
  await pickScope(page, "Nhà ga cuối tuyến");
  await pickScope(page, "Mùa gió chướng");
  await expect.poll(reads).toBe(before + 1);
});

test("explains a story whose Wiki is off", async ({ page }) => {
  const ipc = await open(page, "/?wiki=off#/p/wiki-new");
  await expect(page.getByText("Tính năng này đang tắt ở đây.")).toBeVisible();
  await nameBox(page).fill("Triều");
  await nameBox(page).press("Enter");
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
  await page.goto(profileUrl(HANH, "?wiki=off"));
  await expect(page.getByText("Tính năng này đang tắt ở đây.")).toBeVisible();
  await button(page, "Lệnh của hồ sơ").click();
  for (const item of await page.getByRole("menuitem").all())
    await expect(item).toBeDisabled();
});

test("offers no write in a read-only vault", async ({ page }) => {
  await open(page, "/?vault=read-only#/p/wiki");
  await expect(button(page, "+ Tạo hồ sơ")).toBeDisabled();
  await page.goto(profileUrl(HANH, "?vault=read-only"));
  await expect(page.getByText(/Kho đang mở chỉ đọc/).first()).toBeVisible();
  await button(page, "Lệnh của hồ sơ").click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Đổi tên…",
    "Nhãn…",
    "Tên khác…",
    "Gộp với hồ sơ khác…",
    "Sao chép sang Truyện… Kho đang mở chỉ đọc",
    "Lưu trữ…",
  ]);
  for (const item of await page.getByRole("menuitem").all())
    await expect(item).toBeDisabled();
});

test("restores an archived profile and offers only that", async ({ page }) => {
  await open(page, profileUrl(HANH), {
    profiles: [profile(HANH, "Hạnh", { archived: true })],
  });
  await button(page, "Lệnh của hồ sơ").click();
  await expect(page.getByRole("menuitem", { name: "Đổi tên…" })).toBeDisabled();
  await page.getByRole("menuitem", { name: "Khôi phục" }).click();
  await expect(toast(page)).toContainText("«Hạnh» trở lại Wiki.");
  await button(page, "Lệnh của hồ sơ").click();
  await expect(page.getByRole("menuitem", { name: "Lưu trữ…" })).toBeEnabled();
});

const aliasesOf = (page, id) =>
  page.evaluate(
    (wanted) =>
      JSON.parse(sessionStorage.getItem("lilikan.sample"))
        .wiki.find((entry) => entry.id === wanted)
        .aliases.map(({ text }) => text)
        .sort(),
    id,
  );

async function rename(page, name) {
  await command(page, "Đổi tên…");
  const dialog = page.getByRole("dialog");
  await dialog.getByRole("textbox", { name: "Tên mới" }).fill(name);
  await button(dialog, "Lưu tên").click();
  await expect(title(page, name)).toBeVisible();
}

for (const name of ["Hạnh Bến Gió", "Hạt", "hạnh"])
  test(`undoes a rename to ${name}`, async ({ page }) => {
    await open(page, profileUrl(HANH));
    await rename(page, name);
    expect(await aliasesOf(page, HANH)).toContain("Hạnh");
    await button(toast(page), "Hoàn tác").click();
    await expect(toast(page)).toContainText("Đã khôi phục tên «Hạnh».");
    await expect(title(page, "Hạnh")).toBeVisible();
    expect(await aliasesOf(page, HANH)).toEqual(["Hạt"]);
  });

test("names the alias left behind when undo cannot remove it", async ({
  page,
}) => {
  await open(page, profileUrl(HANH), {
    faults: [{ command: "wikiAliasRemove", code: "db.busy" }],
  });
  await rename(page, "Hạnh Bến Gió");
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText(
    "Đã đổi lại tên; tên «Hạnh Bến Gió» còn ở Tên khác",
  );
  await expect(title(page, "Hạnh")).toBeVisible();
  await expect(names(page)).toContainText("Hạnh Bến Gió");
});

test("undoes a rename from the list and retries a busy undo", async ({
  page,
}) => {
  await open(page, "/#/p/wiki", {
    faults: [{ command: "wikiProfileRename", callNumber: 2, code: "db.busy" }],
  });
  await page.getByRole("link", { name: /Hạnh/ }).click();
  await rename(page, "Hạnh Bến Gió");
  await button(page, "Quay lại").click();
  await expect(page.getByRole("link", { name: /Hạnh Bến Gió/ })).toBeVisible();
  await button(toast(page), "Hoàn tác").click();
  await expect(toast(page)).toContainText("Kho đang bận.");
  await button(toast(page), "Thử lại").click();
  await expect(page.getByRole("link", { name: /Hạnh Bến Gió/ })).toHaveCount(0);
  await expect(page.locator("[data-profile-name]")).toHaveText([
    "Hạnh",
    "Ông Sáu",
  ]);
});

test("opens the archived profile in the archive from the notice", async ({
  page,
}) => {
  // Lưu trữ của cầu mẫu không nối với Wiki mẫu, nên cấp sẵn hàng mà lõi sẽ trả.
  const row = (object_id, name) => ({
    number: null,
    object_id,
    item_kind: "wiki_profile",
    title: name,
    scope_id: STORIES[0].id,
    story_id: STORIES[0].id,
    story_title: STORIES[0].title,
    archived_utc_ms: 0,
    root_id: object_id,
    volume: null,
    attached: null,
  });
  await open(page, profileUrl(HANH), {
    archive: [row(HANH, "Hạnh"), row(SAU, "Ông Sáu")],
  });
  await command(page, "Lưu trữ…");
  await button(page.getByRole("dialog"), "Lưu trữ").click();
  await expect(button(toast(page), "Hoàn tác")).toBeVisible();
  await button(toast(page), "Xem trong Lưu trữ").click();
  await expect(page).toHaveURL(new RegExp(`#/p/archive\\?focus=${HANH}$`));
  await expect(page.locator("li[data-highlighted]")).toHaveCount(1);
  await expect(page.locator("li[data-highlighted]")).toContainText("Hạnh");
  await expect(toast(page)).toHaveCount(0);
});

for (const code of ["db.busy", "conflict.stale"])
  test(`archives after ${code} and a retry`, async ({ page }) => {
    await open(page, profileUrl(HANH), {
      faults: [{ command: "wikiProfileArchive", callNumber: 1, code }],
    });
    await command(page, "Lưu trữ…");
    const dialog = page.getByRole("dialog");
    await button(dialog, "Lưu trữ").click();
    await expect(dialog.getByRole("alert")).toBeVisible();
    await button(dialog, "Thử lại").click();
    await expect(dialog).toHaveCount(0);
    await expect(
      page.getByText("Đang ở Lưu trữ", { exact: true }),
    ).toBeVisible();
    await expect(toast(page)).toContainText("Đã lưu trữ «Hạnh».");
  });

const newAlias = (page) => page.getByRole("textbox", { name: "Tên khác mới" });

test("reports an alias saved by a lost reply as added", async ({ page }) => {
  const ipc = await open(page, profileUrl(HANH), {
    faults: [
      {
        command: "wikiAliasAdd",
        callNumber: 1,
        code: "op.timeout",
        after: true,
      },
    ],
  });
  await command(page, "Tên khác…");
  await newAlias(page).fill("Út Hạnh");
  await newAlias(page).press("Enter");
  await button(page, "Thử lại").click();
  await expect(page.getByText("Đã thêm «Út Hạnh».")).toBeVisible();
  await expect(page.getByText("Đã có tên này")).toHaveCount(0);
  const [first, second] = await sent(ipc, "wikiAliasAdd");
  expect(second.req).toEqual(first.req);
  expect(await aliasesOf(page, HANH)).toEqual(["Hạt", "Út Hạnh"]);
});

test("rejects known aliases, edits and removes own names only", async ({
  page,
}) => {
  await open(page, profileUrl(HANH), {
    profiles: [
      profile(HANH, "Hạnh", {
        aliases: ["Hạt", "Út"],
        other_names: [{ text: "Tên cũ", merged: true }],
      }),
    ],
  });
  await command(page, "Tên khác…");
  await expect(newAlias(page)).toBeFocused();
  await newAlias(page).fill("HẠNH");
  await newAlias(page).press("Enter");
  await expect(page.getByText("Trùng tên chính")).toBeVisible();
  await newAlias(page).fill("hạt");
  await newAlias(page).press("Enter");
  await expect(page.getByText("Đã có tên này")).toBeVisible();
  await expect(button(page, "Sửa tên «Tên cũ»")).toHaveCount(0);
  await expect(page.getByText("từ hồ sơ đã gộp")).toBeVisible();

  await button(page, "Sửa tên «Út»").click();
  const edit = page.getByRole("textbox", { name: "Sửa «Út»" });
  await edit.fill("hạt");
  await edit.press("Enter");
  await expect(edit).toHaveAttribute("aria-invalid", "true");
  await expect(edit).toBeFocused();
  await edit.fill("Út Hạnh");
  await edit.press("Enter");
  await expect(button(page, "Sửa tên «Út Hạnh»")).toBeFocused();
  await button(page, "Gỡ tên «Hạt»").click();
  await expect(page.getByText("Đã gỡ «Hạt».")).toBeVisible();
  expect(await aliasesOf(page, HANH)).toEqual(["Út Hạnh"]);
  await page.keyboard.press("Escape");
  await expect(button(page, "Lệnh của hồ sơ")).toBeFocused();
  await expect(names(page)).toContainText("Út Hạnh, Tên cũ (đã gộp)");
});

test("shows a hidden label only while the profile wears it and allows none", async ({
  page,
}) => {
  const types = [
    ...TYPES,
    { code: "creature", name: "Sinh vật", hidden: true, builtin: true },
    { code: "item", name: "Vật phẩm", hidden: true, builtin: true },
  ];
  const ipc = await open(page, profileUrl(HANH), {
    profiles: [profile(HANH, "Hạnh", { types, type_codes: ["creature"] })],
  });
  await command(page, "Nhãn…");
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("checkbox")).toHaveCount(3);
  await expect(dialog.getByText("Vật phẩm")).toHaveCount(0);
  await dialog.getByText("Sinh vật").click();
  await button(dialog, "Lưu nhãn").click();
  await expect(page.locator("header .types")).toHaveText("");
  expect(await requests(ipc, "wikiProfileTypesSet")).toEqual([
    { profile_id: HANH, type_codes: [] },
  ]);
});

test("writes to the kept profile when opened through a merged address", async ({
  page,
}) => {
  const old = uuid(25);
  const kept = profile(SAU, "Ông Sáu");
  const ipc = await open(page, profileUrl(old), {
    profiles: [kept, { ...kept, redirected_from: { id: old, title: "Sáu" } }],
  });
  await page.getByRole("link", { name: "Mở Ông Sáu" }).click();
  await rename(page, "Ông Sáu lái đò");
  expect(await requests(ipc, "wikiProfileRename")).toEqual([
    { profile_id: SAU, title: "Ông Sáu lái đò" },
  ]);
});

for (const name of ["Đổi tên…", "Nhãn…", "Tên khác…", "Lưu trữ…"])
  test(`Esc closes ${name} and returns focus to the menu button`, async ({
    page,
  }) => {
    await open(page, profileUrl(HANH));
    await command(page, name);
    await expect(page.getByRole("dialog")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(button(page, "Lệnh của hồ sơ")).toBeFocused();
  });

test("shows the shelf error and retries", async ({ page }) => {
  await open(page, "/#/p/wiki-new", {
    writingIn: 1,
    faults: [
      {
        command: "libShelfList",
        match: { sort: null, limit: null },
        code: "db.busy",
      },
    ],
  });
  await button(page, "Thử lại").click();
  await expect(scopeBox(page)).toContainText("Nhà ga cuối tuyến");
});

test("reloads the labels of the chosen story after an error", async ({
  page,
}) => {
  await open(page, "/#/p/wiki-new", {
    faults: [
      {
        command: "wikiProfileList",
        match: { scope_id: STORIES[1].id },
        code: "db.busy",
      },
    ],
  });
  await pickScope(page, "Nhà ga cuối tuyến");
  await button(page, "Thử lại").click();
  await expect(page.getByRole("checkbox")).toHaveCount(2);
  await expect(scopeBox(page)).toContainText("Nhà ga cuối tuyến");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("choosing the scope after typing does not create yet", async ({
  page,
}) => {
  const ipc = await open(page, "/#/p/wiki-new");
  await nameBox(page).fill("Triều");
  await pickScope(page, "Dùng chung");
  // Lượt tra trùng tên của phạm vi mới về rồi mà vẫn chưa có lượt tạo.
  await expect
    .poll(async () => (await requests(ipc, "wikiProfileFind")).at(-1))
    .toEqual({ scope_id: LIBRARY, text: "Triều", limit: 1 });
  expect(await sent(ipc, "wikiProfileCreate")).toHaveLength(0);
});
