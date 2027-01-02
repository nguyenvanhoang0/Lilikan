import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

// Nhập gói trên kho đang mở, chạy qua cầu mẫu cùng kiểu (phiếu P-E28).

const button = (root, name) => root.getByRole("button", { name, exact: true });
const heading = (page) => page.getByRole("heading", { level: 1 });
const card = (page) => page.getByRole("region", { name: "Việc nền" });
const choice = (page, title, name) =>
  page
    .getByRole("radiogroup", { name: `Cách xử lý ${title}`, exact: true })
    .getByRole("radio", { name });
const applyAll = (page, name) =>
  page
    .getByRole("radiogroup", { name: "Áp cho tất cả" })
    .getByRole("radio", { name });
// Danh sách vừa vẽ còn dời. `check` tự chờ nút đứng yên rồi mới bấm; đừng thêm `force`, vì nó bỏ bước chờ đó: cú bấm
// trượt, có khi trúng hàng kế (P-C50, hàng 17).
const select = (radio) => radio.check();

const SCREEN = "/#/p/import-package";
const PACKAGE = "D:\\Gói\\Mua-gio-chuong.lilikan";
const NEXT = "Tiếp: chọn cách xử lý";
const STORY = "0195c000-0000-7000-8000-000000000001";
const id = (n) => `0195c000-0000-7000-8000-${String(n).padStart(12, "0")}`;
const LOCAL_MS = new Date(2025, 11, 7, 9, 0).getTime();
const INCOMING_MS = new Date(2024, 11, 5, 9, 0).getTime();

function item(n, extra = {}) {
  return {
    id: id(n),
    kind: "chapter",
    title: `Đoạn ${n}`,
    chapter_no: n,
    using_stories: [],
    identity_conflict: false,
    local_utc_ms: LOCAL_MS,
    incoming_utc_ms: INCOMING_MS,
    copy_blocked: null,
    take_incoming_allowed: true,
    take_incoming_blocked: null,
    kept_local: [],
    settled_by_keeping: [],
    pulled_by: [],
    ...extra,
  };
}

const profile = (n, title, extra = {}) =>
  item(n, {
    kind: "wiki_profile",
    title,
    chapter_no: null,
    using_stories: [{ id: STORY, title: "Mùa gió chướng" }],
    ...extra,
  });

// Mục tiêu của phiếu: 1 Truyện, 12 Chương, 3 hồ sơ khác nhau.
const PROFILES = [
  profile(21, "Ông Sáu"),
  profile(22, "Bến Gió"),
  profile(23, "Cô Lụa"),
];

function ready(extra = {}) {
  return {
    status: "ready",
    package_path: PACKAGE,
    story_title: "Mùa gió chướng",
    package_utc_ms: INCOMING_MS,
    new_count: 13,
    same_count: 0,
    kind_counts: [
      { kind: "story", new: 1, same: 0, different: 0, collides: 0 },
      { kind: "chapter", new: 12, same: 0, different: 0, collides: 0 },
      { kind: "wiki_profile", new: 0, same: 0, different: 3, collides: 0 },
    ],
    items: PROFILES,
    pulled_items: [],
    conflicts: [],
    story_copy_blocked: null,
    other_library: false,
    newer_unreadable: false,
    job_id: id(99),
    scope: { kind: "story", id: STORY },
    snapshot_commit_seq: 355,
    missing_endpoints: [],
    matches: [],
    unsupported_codecs: [],
    ...extra,
  };
}

const status = (extra = {}) => ({
  phase: "done",
  item_count: 412,
  receipt: { unresolved_items: [] },
  error: null,
  ...extra,
});

async function open(page, { preview, faults = [], url = SCREEN } = {}) {
  const all = preview
    ? [
        ...faults,
        ...[1, 2, 3].map((callNumber) => ({
          command: "vaultImportPreview",
          callNumber,
          replace: preview,
        })),
      ]
    : faults;
  await page.addInitScript((list) => {
    window.lilikanSample = { faults: list, held: [], calls: [] };
  }, all);
  await page.goto(url);
  const ipc = sampleIpc((run, arg) => page.evaluate(run, arg));
  return {
    ...ipc,
    requests: async (command) =>
      (await ipc.calls())
        .filter((call) => call.command === command)
        .map(({ req }) => req),
  };
}

async function pick(page) {
  await button(page, "Chọn tệp gói…").click();
  await expect(heading(page)).toHaveText("Nhập gói · xem trước");
  await expect(heading(page)).toBeFocused();
}

async function openResolve(page, options) {
  const ipc = await open(page, options);
  await pick(page);
  await button(page, NEXT).click();
  return ipc;
}

const done = (receipt) => ({
  command: "vaultJobStatus",
  callNumber: 1,
  replace: status(receipt ? { receipt } : {}),
});

test("goes from Settings to an imported package, picking once", async ({
  page,
}) => {
  const ipc = await open(page, {
    url: "/#/settings/data",
    preview: ready(),
    faults: [done()],
  });
  await button(page, "Nhập gói…").click();
  await pick(page);
  const main = page.getByRole("main");
  await expect(main).toContainText("Mua-gio-chuong.lilikan");
  await expect(main).toContainText("Truyện: 1 trong gói, 1 mới");
  await expect(main).toContainText("Chương: 12 trong gói, 12 mới");
  await expect(main).toContainText("Hồ sơ: 3 trong gói, 0 mới");
  await button(page, NEXT).click();
  // Hai mốc khác năm hiện tại phải đủ năm (HD-259).
  await expect(main).toContainText(
    "Trong kho sửa 07/12/2025 09:00 · trong gói sửa 05/12/2024 09:00",
  );
  await select(choice(page, "Ông Sáu", "Nhận từ gói"));
  await select(choice(page, "Bến Gió", "Nhận từ gói"));
  await button(page, "Nhập").click();
  // 13 mục mới và hai hồ sơ nhận từ gói, không phải 412 bản ghi.
  await expect(heading(page)).toHaveText("Đã nhập 15 mục");
  await expect(main).toContainText("1 Truyện · 12 Chương · 2 hồ sơ");
  await expect(card(page)).toContainText("Xong · 15 mục");
  const previews = await ipc.requests("vaultImportPreview");
  expect(previews).toHaveLength(1);
  expect(previews[0]).toMatchObject({ package_path: null, source: "zip" });
  const [sent] = await ipc.requests("vaultImport");
  expect(sent).toMatchObject({
    package_path: PACKAGE,
    allow_partial: false,
    decisions: {
      [id(21)]: "take_incoming",
      [id(22)]: "take_incoming",
      [id(23)]: "keep_local",
    },
  });
  await button(card(page), "Đóng").click();
  await expect(heading(page)).toHaveText("Đã nhập 15 mục");
});

test("the folder button asks for a folder", async ({ page }) => {
  const ipc = await open(page);
  await button(page, "Chọn thư mục gói…").click();
  await expect(heading(page)).toHaveText("Nhập gói · xem trước");
  const [request] = await ipc.requests("vaultImportPreview");
  expect(request).toMatchObject({ package_path: null, source: "folder" });
});

const found = (packages, other_library = false) => ({
  status: "found",
  packages,
  other_library,
});
const foundRow = (n, title, published_utc_ms, scope) => ({
  path: `D:\\Sao lưu\\${n}`,
  scope: scope ?? { kind: "story", id: id(n) },
  story_title: title,
  published_utc_ms,
  newer_unreadable: false,
});
const TODAY = new Date().setHours(7, 10, 0, 0);

// P-A90, ca 14 và 14b: thư mục vừa chọn chứa nhiều gói.
test("a folder with several packages asks which one", async ({ page }) => {
  const packages = [
    foundRow(1, null, TODAY, { kind: "library" }),
    foundRow(2, "Mùa gió chướng", LOCAL_MS),
    foundRow(3, null, INCOMING_MS),
  ];
  const ipc = await open(page, {
    faults: [
      {
        command: "vaultImportPreview",
        callNumber: 1,
        replace: found(packages, true),
      },
      { command: "vaultImportPreview", callNumber: 2, code: "io.unreadable" },
      { command: "vaultImportPreview", callNumber: 3, replace: ready() },
    ],
  });
  await button(page, "Chọn thư mục gói…").click();
  const list = page.getByRole("list", { name: "Gói trong thư mục" });
  await expect(list.getByRole("button")).toHaveText([
    "Toàn Thư viện · 7:10 hôm nay",
    /^Mùa gió chướng · 9:00 ngày 07\/12/u,
    "Truyện chưa đặt tên · 9:00 ngày 05/12/2024",
  ]);
  await expect(heading(page)).toBeFocused();
  await expect(
    page.getByText("Thư mục còn bản sao lưu cả kho của máy khác."),
  ).toBeVisible();

  // Gói vừa chọn hỏng thì danh sách còn đó; chọn gói khác bằng bàn phím.
  await list.getByRole("button").first().click();
  await expect(page.getByRole("alert")).toContainText(
    "Không đọc được tệp này.",
  );
  await list.getByRole("button").nth(1).focus();
  await page.keyboard.press("Enter");
  await expect(heading(page)).toHaveText("Nhập gói · xem trước");
  const requests = await ipc.requests("vaultImportPreview");
  expect(requests.map(({ package_path }) => package_path)).toEqual([
    null,
    packages[0].path,
    packages[1].path,
  ]);
});

for (const [name, other, sentence] of [
  ["an empty folder", false, "Chưa thấy gói nào ở đây."],
  [
    "a folder holding only another vault",
    true,
    "Đây là bản sao lưu cả kho của máy khác. Dùng Phục hồi ở kho mới.",
  ],
]) {
  test(`${name} says so and picks again`, async ({ page }) => {
    await open(page, {
      faults: [
        {
          command: "vaultImportPreview",
          callNumber: 1,
          replace: found([], other),
        },
      ],
    });
    await button(page, "Chọn thư mục gói…").click();
    await expect(page.getByRole("status")).toContainText(sentence);
    await expect(page.getByRole("alert")).toHaveCount(0);
    await pick(page);
  });
}

test("a cancelled picker returns to the two buttons", async ({ page }) => {
  await open(page, { preview: { status: "cancelled" } });
  await button(page, "Chọn tệp gói…").click();
  await expect(button(page, "Chọn tệp gói…")).toBeEnabled();
  await expect(page.getByRole("alert")).toHaveCount(0);
});

for (const [code, sentence] of [
  ["io.unreadable", "Không đọc được tệp này."],
  ["vault.format_newer", "do bản Lilikan mới hơn tạo"],
  ["io.disk_full", "Ổ đĩa không còn đủ chỗ để nhập gói."],
]) {
  test(`${code} while checking says one sentence and picks again`, async ({
    page,
  }) => {
    await open(page, {
      faults: [{ command: "vaultImportPreview", callNumber: 1, code }],
    });
    await button(page, "Chọn tệp gói…").click();
    await expect(page.getByRole("alert")).toContainText(sentence);
    await pick(page);
  });
}

test("a field with two kinds is named and locks the import", async ({
  page,
}) => {
  await open(page, {
    preview: ready({
      conflicts: [
        {
          module: "m02_wiki",
          field_code: "age",
          field_label: "Tuổi",
          local_kind: "number",
          incoming_kind: "text",
          reason_key: "field_kind",
        },
      ],
    }),
  });
  await pick(page);
  const notice = page.getByRole("group", {
    name: "Trường khác kiểu giữa máy này và gói",
  });
  await expect(notice).toContainText("Tuổi: ở máy này là Số, ở gói là Chữ");
  await expect(notice).toContainText("kể cả hồ sơ đang Lưu trữ");
  await expect(button(page, "Tạo bản sao cả Truyện")).toBeDisabled();
  await button(page, NEXT).click();
  await expect(notice).toBeVisible();
  await expect(button(page, "Nhập")).toBeDisabled();
});

test("blocked items say why and stay when applying to all", async ({
  page,
}) => {
  const blocked = (reason) => ({
    take_incoming_allowed: false,
    take_incoming_blocked: reason,
  });
  const ipc = await openResolve(page, {
    preview: ready({
      items: [
        profile(21, "Ông Sáu"),
        profile(22, "Bến Gió", blocked("in_use")),
        profile(23, "Cô Lụa", blocked("merge_state")),
        profile(24, "Chợ nổi", blocked("body_unlinked")),
        item(5, blocked(null)),
        item(6, blocked("doc_moved")),
        item(7, blocked("chapter_structure")),
        item(8, blocked("field_conflict")),
      ],
    }),
    faults: [done()],
  });
  const main = page.getByRole("main");
  for (const reason of [
    "Phần gói bỏ đi đang được chỗ khác dùng",
    "Hồ sơ đã gộp khác nhau",
    "ở máy đã có bài viết",
    "chưa nhận được thay đổi của mục này",
    "đã sang Chương hay Truyện khác",
    "khác nhau ở chỗ đứng, nhãn hay cấu trúc",
    "Có phần khác nhau mà Lilikan chưa nhận được",
  ])
    await expect(main).toContainText(reason);
  await expect(choice(page, "Bến Gió", "Nhận từ gói")).toBeDisabled();
  await select(applyAll(page, "Nhận bản trong gói"));
  await button(page, "Nhập").click();
  await expect(heading(page)).toHaveText("Đã nhập 14 mục");
  const [sent] = await ipc.requests("vaultImport");
  expect(sent.decisions).toEqual({
    [id(21)]: "take_incoming",
    [id(22)]: "keep_local",
    [id(23)]: "keep_local",
    [id(24)]: "keep_local",
    [id(5)]: "keep_local",
    [id(6)]: "keep_local",
    [id(7)]: "keep_local",
    [id(8)]: "keep_local",
  });
});

// Nghiệm thu P-G28 ca 3, 9, 10: phần giữ như máy này có dấu, và vẫn nhận được từ gói.
test("items name the parts that stay as on this machine", async ({ page }) => {
  await openResolve(page, {
    preview: ready({
      items: [
        item(5, { kept_local: ["placement"] }),
        item(6, { kept_local: ["language", "same_language"] }),
        item(7, { kept_local: ["later_mark", "newer_mark"] }),
        item(8),
      ],
    }),
  });
  const row = (n) => page.getByRole("row", { name: `Đoạn ${n}` });
  await expect(row(5)).toContainText("Vị trí giữ như máy này.");
  await expect(row(6)).toContainText("Ngôn ngữ giữ như máy này.");
  await expect(row(6)).toContainText("Bản gốc và bản dịch đang cùng ngôn ngữ.");
  await expect(row(7).getByText("Có phần giữ như máy này.")).toHaveCount(1);
  await expect(row(8)).not.toContainText("như máy này");
  await expect(choice(page, "Chương 5 · Đoạn 5", "Nhận từ gói")).toBeEnabled();
});

test("copying the whole story still asks about shared profiles", async ({
  page,
}) => {
  const ipc = await open(page, {
    preview: ready({ items: [item(5), profile(21, "Ông Sáu")] }),
    faults: [done()],
  });
  await pick(page);
  await button(page, "Tạo bản sao cả Truyện").click();
  await expect(heading(page)).toHaveText(
    "Tạo bản sao cả Truyện · 1 mục cần bạn chọn",
  );
  await expect(page.getByText("Chương 5 · Đoạn 5")).toHaveCount(0);
  await select(choice(page, "Ông Sáu", "Nhận từ gói"));
  await button(page, "Tạo bản sao cả Truyện").click();
  await expect(heading(page)).toHaveText("Đã tạo bản sao «Mùa gió chướng»");
  const [sent] = await ipc.requests("vaultImport");
  expect(sent.decisions).toEqual({
    [STORY]: "copy",
    [id(21)]: "take_incoming",
    [id(5)]: "keep_local",
  });
});

test("an identical story can be copied unless a target is ready", async ({
  page,
}) => {
  const same = { new_count: 0, same_count: 13, items: [], kind_counts: [] };
  const ipc = await open(page, {
    faults: [
      {
        command: "vaultImportPreview",
        callNumber: 1,
        replace: ready({
          ...same,
          story_copy_blocked: {
            parent_kind: "pub_target",
            parent_id: id(40),
            parent_title: null,
            reason_key: "pub_readiness",
          },
        }),
      },
      {
        command: "vaultImportPreview",
        callNumber: 2,
        replace: ready(same),
      },
      done(),
    ],
  });
  const copy = button(page, "Tạo bản sao cả Truyện");
  await button(page, "Chọn tệp gói…").click();
  await expect(heading(page)).toHaveText("Không có gì mới");
  await expect(copy).toBeDisabled();
  await expect(page.getByRole("main")).toContainText(
    "Có đích xuất bản đã Sẵn sàng nên chưa chép được.",
  );
  await button(page.getByRole("main"), "Đóng").click();
  await page.evaluate(() => (location.hash = "#/p/import-package"));
  await button(page, "Chọn tệp gói…").click();
  await copy.click();
  await expect(heading(page)).toHaveText("Đã tạo bản sao «Mùa gió chướng»");
  const [sent] = await ipc.requests("vaultImport");
  expect(sent.decisions).toEqual({ [STORY]: "copy" });
});

test("running again after a cancel keeps the operation, a new choice does not", async ({
  page,
}) => {
  const cancelled = status({
    phase: "cancelled",
    item_count: 40,
    receipt: null,
    error: { code: "op.cancelled", retry: true, detail: null, fields: null },
  });
  const ipc = await openResolve(page, {
    preview: ready(),
    faults: [1, 2].map((callNumber) => ({
      command: "vaultJobStatus",
      callNumber,
      replace: cancelled,
    })),
  });
  await button(page, "Nhập").click();
  await expect(card(page)).toContainText("Mục đã nhập xong vẫn giữ.");
  await button(card(page), "Chạy lại").click();
  await expect.poll(() => ipc.requests("vaultImport")).toHaveLength(2);
  await expect(button(card(page), "Chạy lại")).toBeVisible();
  await button(card(page), "Đóng").click();
  await select(choice(page, "Ông Sáu", "Nhận từ gói"));
  await button(page, "Nhập").click();
  await expect.poll(() => ipc.requests("vaultImport")).toHaveLength(3);
  const [first, again, changed] = await ipc.requests("vaultImport");
  expect(again).toEqual(first);
  expect(changed.op_id).not.toBe(first.op_id);
});

const chapter = (n, title) => ({
  chapter_id: id(n),
  doc_id: id(n * 10),
  volume_id: null,
  title,
  kind_id: "main",
  position_no: n,
  chapter_no: n,
  sort_key: String(n),
});
const left = (item_key, outcome = { code: "conflict.state" }) => ({
  item_key,
  outcome,
});
// Mỗi lỗi giả chỉ dùng một lần, nên đặt đủ cho mọi lượt đọc của một ca.
const always = (command, replace) => Array(12).fill({ command, replace });

test("a chapter edited after the preview is named as not handled", async ({
  page,
}) => {
  const ipc = await openResolve(page, {
    preview: ready({
      items: [...PROFILES, item(9, { identity_conflict: true })],
    }),
    faults: [
      done({
        unresolved_items: [
          // Chữ và tên của cùng một Chương: hai bản ghi, một mục.
          left(`chapter:{"chapter_id":"${id(7)}"}`),
          left(`doc_head:{"doc_id":"${id(70)}"}`),
          left(`doc_revision:{"id":"${id(90)}"}`, {
            code: "conflict.state",
            detail: { kind: "identity" },
          }),
          left(`chapter:{"chapter_id":"${id(9)}"}`),
        ],
      }),
      ...always("libChapterList", { chapters: [chapter(7, "Nước lên")] }),
    ],
  });
  await button(page, "Nhập").click();
  await expect(heading(page)).toHaveText("Đã nhập 13 mục");
  await expect(page.getByRole("main")).toContainText(
    "1 mục đã đổi sau khi xem trước nên chưa xử lý: Chương 7 · Nước lên.",
  );
  await button(page, "Xem trước lại").click();
  await expect(heading(page)).toHaveText("Nhập gói · xem trước");
  expect((await ipc.requests("vaultImportPreview"))[1]).toMatchObject({
    package_path: PACKAGE,
  });
});

// Khóa đúng dạng lõi ghi cho gói «Sao lưu ngay» của cả Thư viện; `package_jobs/library.rs` giữ dạng đó.
const docKeys = (doc, version, outcome) => {
  const at = `"context_id":"${id(500)}","doc_id":"${id(doc)}"`;
  return [
    left(`doc_head:{${at}}`, outcome),
    left(`doc_version_tip:{${at},"version_id":"${id(version)}"}`, outcome),
  ];
};
const LIBRARY = { story_title: null, scope: { kind: "library" } };
const PLACE = {
  kind: "chapter",
  story_id: STORY,
  story_title: "Mùa gió chướng",
  volume_id: null,
  volume_title: null,
};

async function importLibrary(page, unresolved_items, faults) {
  const ipc = await openResolve(page, {
    preview: ready(LIBRARY),
    faults: [done({ unresolved_items }), ...faults],
  });
  await button(page, "Nhập").click();
  await expect(heading(page)).toHaveText("Đã nhập 13 mục");
  return ipc;
}

test("a library package counts one edited chapter once and names it", async ({
  page,
}) => {
  await importLibrary(
    page,
    [left(`chapter:{"chapter_id":"${id(2)}"}`), ...docKeys(20, 80)],
    [
      ...always("libDocPlaceGet", {
        ...PLACE,
        chapter_id: id(2),
        title: "Nước lên",
      }),
      ...always("libChapterList", { chapters: [chapter(2, "Nước lên")] }),
    ],
  );
  await expect(page.getByRole("main")).toContainText(
    "1 mục đã đổi sau khi xem trước nên chưa xử lý: Chương 2 · Nước lên.",
  );
});

test("a library package names a renamed chapter, a story and a draft", async ({
  page,
}) => {
  await importLibrary(
    page,
    [
      // Chỉ đổi tên thì không có bản ghi Doc nào để hỏi chỗ.
      left(`chapter:{"chapter_id":"${id(3)}"}`),
      left(`story:{"story_id":"${STORY}"}`),
      ...docKeys(40, 81),
    ],
    [
      ...always("libShelfList", {
        stories: [{ story_id: STORY, title: "Mùa gió chướng" }],
        total_stories: 1,
        library_context_id: null,
        library_id: null,
      }),
      ...always("libDocPlaceGet", {
        ...PLACE,
        kind: "draft",
        title: "Ghi vội",
      }),
      ...always("libChapterList", { chapters: [chapter(3, "Bến cũ")] }),
    ],
  );
  await expect(page.getByRole("main")).toContainText(
    "3 mục đã đổi sau khi xem trước nên chưa xử lý: Chương 3 · Bến cũ, Truyện “Mùa gió chướng”, Ghi vội.",
  );
});

test("records of one item stay one item when its name cannot be read", async ({
  page,
}) => {
  await importLibrary(page, docKeys(20, 80), [
    ...Array(2).fill({ command: "libDocPlaceGet", code: "notfound.object" }),
  ]);
  await expect(page.getByRole("main")).toContainText(
    "1 mục đã đổi sau khi xem trước nên chưa xử lý: Mục khác.",
  );
});

test("an announced collision does not hide one that came later", async ({
  page,
}) => {
  const identity = { code: "conflict.state", detail: { kind: "identity" } };
  await openResolve(page, {
    preview: ready({ items: [item(9, { identity_conflict: true })] }),
    faults: [
      done({
        unresolved_items: [
          ...docKeys(70, 82, identity),
          ...docKeys(90, 83, identity),
        ],
      }),
      ...[7, 9].map((n) => ({
        command: "libDocPlaceGet",
        match: { doc_id: id(n * 10) },
        replace: { ...PLACE, chapter_id: id(n), title: "" },
      })),
      ...always("libChapterList", {
        chapters: [chapter(7, "Nước lên"), chapter(9, "Đoạn 9")],
      }),
    ],
  });
  await button(page, "Nhập").click();
  await expect(page.getByRole("main")).toContainText(
    "1 mục đã đổi sau khi xem trước nên chưa xử lý: Chương 7 · Nước lên.",
  );
});

test("a library package of another vault says so and only picks again", async ({
  page,
}) => {
  await open(page, { preview: ready({ ...LIBRARY, other_library: true }) });
  await pick(page);
  const main = page.getByRole("main");
  await expect(main).toContainText(
    "Gói cả Thư viện chỉ nhập lại được vào đúng kho đã tạo ra nó",
  );
  await expect(button(page, NEXT)).toHaveCount(0);
  await expect(button(main, "Nhập")).toHaveCount(0);
  await expect(button(page, "Chọn tệp khác…")).toBeEnabled();
});

test("switching vaults drops a package that is still being checked", async ({
  page,
}) => {
  const ipc = await open(page);
  await ipc.hold("vaultImportPreview", 1);
  await button(page, "Chọn tệp gói…").click();
  await expect.poll(ipc.held).toHaveLength(1);
  await page.evaluate(() => (location.hash = "#/settings/data"));
  await button(page, "Phục hồi toàn Thư viện…").click();
  const dialog = page.getByRole("dialog");
  await button(dialog, "Tiếp").click();
  await button(dialog, "Phục hồi").click();
  await button(dialog, "Mở kho mới").click();
  await expect.poll(() => ipc.requests("vaultOpen")).toHaveLength(2);
  await expect(page).toHaveURL(/#\/library$/);
  await page.evaluate(() => (location.hash = "#/p/import-package"));
  await expect(button(page, "Chọn tệp gói…")).toBeVisible();
  await ipc.release("vaultImportPreview", 1);
  await expect.poll(ipc.held).toHaveLength(0);
  await expect(button(page, "Chọn tệp gói…")).toBeEnabled();
  await expect(heading(page)).toHaveText("Nhập gói");
});

test("leaving while it runs keeps the job and reports it once", async ({
  page,
}) => {
  const ipc = await openResolve(page, { preview: ready() });
  await ipc.hold("vaultJobStatus", 1);
  await button(page, "Nhập").click();
  await expect(card(page)).toContainText("Đang chờ tới lượt");
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(heading(page)).toHaveText("Thư viện");
  await expect.poll(ipc.held).toHaveLength(1);
  await ipc.release("vaultJobStatus", 1);
  await page.evaluate(() => (location.hash = "#/p/import-package"));
  await expect(heading(page)).toHaveText("Đã nhập 13 mục", { timeout: 15000 });
  await page.evaluate(() => (location.hash = "#/library"));
  await expect(heading(page)).toHaveText("Thư viện");
  await page.evaluate(() => (location.hash = "#/p/import-package"));
  await expect(button(page, "Chọn tệp gói…")).toBeVisible();
  await expect(card(page)).toHaveCount(0);
});

// Phiếu P-F98: màn nói đúng mục nào mất bản cũ khi nhận từ gói.
const KEEPS_TEXT = "Chữ đang có vẫn còn trong lịch sử; tên lấy theo gói.";
const KEEPS_NAMED =
  "Chương và bản thảo: chữ đang có vẫn còn trong lịch sử; tên lấy theo gói.";
const REPLACES =
  "Hồ sơ và ý tưởng nhận từ gói sẽ thay hẳn bản trong kho. Muốn giữ cả hai thì chọn Tạo bản sao.";
const draft = (n) =>
  item(n, { kind: "doc", title: `Nháp ${n}`, chapter_no: null });
const idea = (n) =>
  item(n, { kind: "idea", title: `Ý ${n}`, chapter_no: null });

for (const [name, items, shown, hidden] of [
  ["chapters and drafts", [item(5), draft(6)], [KEEPS_TEXT], ["thay hẳn"]],
  ["a profile", [profile(21, "Ông Sáu")], [REPLACES], ["lịch sử"]],
  ["an idea", [idea(31)], [REPLACES], ["lịch sử"]],
  [
    "chapters, drafts and profiles",
    [item(5), draft(6), profile(21, "Ông Sáu")],
    [KEEPS_NAMED, REPLACES],
    [KEEPS_TEXT],
  ],
  [
    "items that cannot be taken",
    [
      profile(21, "Ông Sáu", {
        take_incoming_allowed: false,
        take_incoming_blocked: "in_use",
      }),
      item(9, { identity_conflict: true, take_incoming_allowed: false }),
    ],
    [],
    ["thay hẳn", "lịch sử"],
  ],
]) {
  test(`taking ${name} says what happens to the local copy`, async ({
    page,
  }) => {
    await openResolve(page, { preview: ready({ items }) });
    await expect(page.getByRole("table")).toBeVisible();
    const main = page.getByRole("main");
    for (const sentence of shown) await expect(main).toContainText(sentence);
    for (const sentence of hidden)
      await expect(main).not.toContainText(sentence);
  });
}

test("every kind that is overwritten is named, an unknown one too", async ({
  page,
}) => {
  const kinds = [
    ["tl_scene", "cảnh"],
    ["tl_arc", "Arc"],
    ["rel_relation", "quan hệ"],
    ["rel_type", "loại quan hệ"],
    ["rel_rank_system", "hệ cấp bậc"],
    ["rel_skill_tree", "cây kỹ năng"],
    ["prop_proposition", "mệnh đề"],
    ["cal_calendar", "lịch"],
    ["cal_event", "sự kiện"],
    ["pub_target", "đích xuất bản"],
    ["asset", "ảnh"],
    ["story", "thiết lập của Truyện"],
    ["volume", "thiết lập của Quyển"],
    ["later_kind", "mục khác"],
  ];
  await openResolve(page, {
    preview: ready({
      items: kinds.map(([kind], n) => item(40 + n, { kind, chapter_no: null })),
    }),
  });
  const note = page.getByText("sẽ thay hẳn bản trong kho");
  for (const [, label] of kinds)
    await expect(note).toContainText(new RegExp(label, "iu"));
  await expect(page.getByRole("main")).not.toContainText("lịch sử");
});

for (const width of [1440, 1100]) {
  test(`the overwrite warning sits by the button that takes all at ${width}`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    await openResolve(page, {
      preview: ready({
        items: [...Array.from({ length: 30 }, (_, n) => item(n + 1)), idea(31)],
      }),
    });
    const box = (locator) => locator.boundingBox();
    const buttons = await box(
      page.getByRole("radiogroup", { name: "Áp cho tất cả" }),
    );
    const warning = page.getByText(REPLACES);
    await expect(warning).toBeInViewport({ ratio: 1 });
    const note = await box(warning);
    const gap = note.y - (buttons.y + buttons.height);
    expect(gap).toBeGreaterThanOrEqual(0);
    expect(gap).toBeLessThanOrEqual(16);
    expect(note.x).toBeLessThan(buttons.x + buttons.width);
    expect(note.x + note.width).toBeGreaterThan(buttons.x);
    expect((await box(page.getByRole("table"))).y).toBeGreaterThanOrEqual(
      note.y + note.height,
    );
    expect(
      await page.evaluate(
        () =>
          document.documentElement.scrollWidth -
          document.documentElement.clientWidth,
      ),
    ).toBe(0);
  });
}

test("copying the whole story only warns about shared profiles", async ({
  page,
}) => {
  await open(page, {
    preview: ready({
      same_count: 7,
      items: [item(5), profile(21, "Ông Sáu")],
    }),
  });
  await pick(page);
  await button(page, "Tạo bản sao cả Truyện").click();
  const main = page.getByRole("main");
  await expect(main).toContainText(REPLACES);
  await expect(main).not.toContainText("lịch sử");
  await expect(main).not.toContainText("được dùng lại");
});

// HD-437: nói từ bước chọn gói, không đợi kiểm xong.
test("a read-only vault says so first, can preview but not import", async ({
  page,
}) => {
  await open(page, { url: `/?vault=read-only${SCREEN.slice(1)}` });
  const notice = page
    .getByRole("main")
    .getByRole("status")
    .filter({ hasText: "Kho đang mở chỉ đọc." });
  await expect(button(page, "Chọn tệp gói…")).toBeEnabled();
  await expect(button(page, "Chọn thư mục gói…")).toBeEnabled();
  await expect(notice).toHaveCount(1);
  await pick(page);
  await expect(notice).toHaveCount(1);
  await button(page, NEXT).click();
  await expect(button(page, "Nhập")).toBeDisabled();
});

test("a writable vault has no read-only notice", async ({ page }) => {
  await open(page);
  await expect(button(page, "Chọn tệp gói…")).toBeVisible();
  await expect(page.getByText("Kho đang mở chỉ đọc.")).toHaveCount(0);
});

// HD-438: nút có dấu «…» phải mở hộp chọn, đúng loại vừa dùng.
for (const [source, opener] of [
  ["zip", "Chọn tệp gói…"],
  ["folder", "Chọn thư mục gói…"],
]) {
  const sources = async (ipc) =>
    (await ipc.requests("vaultImportPreview")).map((req) => [
      req.package_path,
      req.source,
    ]);

  test(`picking another package after a failed import reopens the ${source} picker`, async ({
    page,
  }) => {
    const ipc = await open(page, {
      preview: ready(),
      faults: [
        {
          command: "vaultJobStatus",
          callNumber: 1,
          replace: status({
            phase: "failed",
            receipt: null,
            error: {
              code: "io.unreadable",
              retry: false,
              detail: null,
              fields: null,
            },
          }),
        },
      ],
    });
    await button(page, opener).click();
    await button(page, NEXT).click();
    await button(page, "Nhập").click();
    await button(card(page), "Chọn tệp khác…").click();
    await expect(heading(page)).toHaveText("Nhập gói · xem trước");
    await expect(card(page)).toHaveCount(0);
    expect(await sources(ipc)).toEqual([
      [null, source],
      [null, source],
    ]);
  });

  test(`cancelling the reopened ${source} picker returns to the first step`, async ({
    page,
  }) => {
    const ipc = await open(page, {
      faults: [
        ready({ ...LIBRARY, other_library: true }),
        { status: "cancelled" },
      ].map((replace, index) => ({
        command: "vaultImportPreview",
        callNumber: index + 1,
        replace,
      })),
    });
    await button(page, opener).click();
    await button(page, "Chọn tệp khác…").click();
    await expect(heading(page)).toHaveText("Nhập gói");
    await expect(button(page, "Chọn tệp gói…")).toBeEnabled();
    await expect(page.getByRole("alert")).toHaveCount(0);
    expect(await sources(ipc)).toEqual([
      [null, source],
      [null, source],
    ]);
  });
}

test("counts call profiles by name and keep unnamed ones readable", async ({
  page,
}) => {
  await openResolve(page, {
    preview: ready({
      kind_counts: [
        { kind: "chapter", new: 2, same: 0, different: 0, collides: 0 },
        { kind: "wiki_profile", new: 12, same: 97, different: 1, collides: 0 },
      ],
      items: [profile(21, null)],
    }),
    faults: [done()],
  });
  const main = page.getByRole("main");
  await expect(main).toContainText("Hồ sơ chưa đặt tên");
  await button(page, "Quay lại").click();
  await expect(main).toContainText("Hồ sơ: 110 trong gói, 12 mới");
  await button(page, NEXT).click();
  await button(page, "Nhập").click();
  await expect(main).toContainText("2 Chương · 12 hồ sơ");
});

// Hai máy sửa cùng ngày: thiếu giờ thì hai mốc trông như nhau (MD-363).
test("two edits on the same day show their hours", async ({ page }) => {
  await page.clock.setFixedTime(new Date(2026, 11, 31, 23, 50));
  const local = new Date(2026, 11, 30, 8, 15).getTime();
  const incoming = new Date(2026, 11, 30, 22, 40).getTime();
  const today = new Date(2026, 11, 31, 7, 5).getTime();
  await openResolve(page, {
    preview: ready({
      items: [
        item(5, { local_utc_ms: local, incoming_utc_ms: incoming }),
        item(6, { local_utc_ms: today, incoming_utc_ms: incoming }),
      ],
    }),
  });
  const row = (n) => page.getByRole("row", { name: `Đoạn ${n}` });
  await expect(row(5)).toContainText(
    "Trong kho sửa 30/12 08:15 · trong gói sửa 30/12 22:40",
  );
  await expect(row(6)).toContainText(
    "Trong kho sửa hôm nay 07:05 · trong gói sửa 30/12 22:40",
  );
});

test("the result names what stayed as on this machine", async ({ page }) => {
  await openResolve(page, {
    preview: ready({
      items: [
        item(14, { title: "Lá thư gấp tư" }),
        profile(21, "Ông Sáu"),
        item(9, { identity_conflict: true }),
        item(7),
      ],
    }),
    faults: [
      done({ unresolved_items: [left(`chapter:{"chapter_id":"${id(7)}"}`)] }),
    ],
  });
  await select(choice(page, "Ông Sáu", "Nhận từ gói"));
  await button(page, "Nhập").click();
  // Mục nhận từ gói, mục bỏ và mục chưa xử lý không nằm trong câu này.
  await expect(
    page.getByText("Giữ như máy này: Chương 14 · Lá thư gấp tư", {
      exact: true,
    }),
  ).toBeVisible();
});

for (const [count, tail] of [
  [5, "Ý 104, Ý 105"],
  [6, "Ý 105 và 1 mục khác"],
  [8, "Ý 105 và 3 mục khác"],
]) {
  test(`the result names at most five of ${count} kept items`, async ({
    page,
  }) => {
    await openResolve(page, {
      preview: ready({
        items: Array.from({ length: count }, (_, n) => idea(101 + n)),
      }),
      faults: [done()],
    });
    await button(page, "Nhập").click();
    const line = page.getByText("Giữ như máy này:");
    await expect(line).toHaveText(
      new RegExp(`^\\s*Giữ như máy này: Ý 101, .*${tail}\\s*$`, "u"),
    );
    await expect(line).not.toContainText("Ý 106");
  });
}

test("P-C50 row 8: nothing kept leaves no line about keeping", async ({
  page,
}) => {
  await openResolve(page, { preview: ready(), faults: [done()] });
  for (const title of ["Ông Sáu", "Bến Gió", "Cô Lụa"])
    await select(choice(page, title, "Nhận từ gói"));
  await button(page, "Nhập").click();
  await expect(heading(page)).toHaveText("Đã nhập 16 mục");
  await expect(page.getByText("Giữ như máy này")).toHaveCount(0);
});

test("P-C50 row 3: a newer package that cannot be read is named in the list and in the preview", async ({
  page,
}) => {
  const damaged = "Có bản mới hơn nhưng không đọc được.";
  await open(page, {
    faults: [
      {
        command: "vaultImportPreview",
        callNumber: 1,
        replace: found([
          {
            ...foundRow(2, "Mùa gió chướng", LOCAL_MS),
            newer_unreadable: true,
          },
          foundRow(3, null, INCOMING_MS),
        ]),
      },
      {
        command: "vaultImportPreview",
        callNumber: 2,
        replace: ready({ newer_unreadable: true }),
      },
    ],
  });
  await button(page, "Chọn thư mục gói…").click();
  const rows = page.getByRole("list", { name: "Gói trong thư mục" });
  await expect(rows.getByRole("listitem").nth(0)).toContainText(damaged);
  await expect(rows.getByRole("listitem").nth(1)).not.toContainText(damaged);
  await button(page, "Chọn thư mục gói…").click();
  await expect(heading(page)).toHaveText("Nhập gói · xem trước");
  await expect(page.getByRole("main")).toContainText(
    "Thư mục này có bản mới hơn của Truyện nhưng không đọc được",
  );
});

test("a story copied whole lists only what was asked", async ({ page }) => {
  await open(page, {
    preview: ready({
      items: [item(5), profile(21, "Ông Sáu"), profile(22, "Bến Gió")],
    }),
    faults: [done()],
  });
  await pick(page);
  await button(page, "Tạo bản sao cả Truyện").click();
  await select(choice(page, "Ông Sáu", "Nhận từ gói"));
  await button(page, "Tạo bản sao cả Truyện").click();
  await expect(heading(page)).toHaveText("Đã tạo bản sao «Mùa gió chướng»");
  await expect(
    page.getByText("Giữ như máy này: Bến Gió", { exact: true }),
  ).toBeVisible();
});
