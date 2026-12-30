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
const select = (radio) => radio.check({ force: true });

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
    settled_by_keeping: [],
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
    conflicts: [],
    story_copy_blocked: null,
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
  await expect(main).toContainText("Wiki: 3 trong gói, 0 mới");
  await button(page, NEXT).click();
  // Hai mốc khác năm hiện tại phải đủ năm (HD-259).
  await expect(main).toContainText(
    "Trong kho sửa 07/12/2025 · trong gói sửa 05/12/2024",
  );
  await select(choice(page, "Ông Sáu", "Nhận từ gói"));
  await select(choice(page, "Bến Gió", "Nhận từ gói"));
  await button(page, "Nhập").click();
  // 13 mục mới và hai hồ sơ nhận từ gói, không phải 412 bản ghi.
  await expect(heading(page)).toHaveText("Đã nhập 15 mục");
  await expect(main).toContainText("1 Truyện · 12 Chương · 2 Wiki");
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
  });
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

test("a chapter edited after the preview is named as not handled", async ({
  page,
}) => {
  const chapters = {
    chapters: [
      {
        chapter_id: id(7),
        doc_id: id(70),
        volume_id: null,
        title: "Nước lên",
        kind_id: "main",
        position_no: 7,
        chapter_no: 7,
        sort_key: "7",
      },
    ],
  };
  const left = (item_key, outcome = { code: "conflict.state" }) => ({
    item_key,
    outcome,
  });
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
      ...Array.from({ length: 12 }, (_, index) => ({
        command: "libChapterList",
        callNumber: index + 1,
        replace: chapters,
      })),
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

test("a read-only vault can preview but not import", async ({ page }) => {
  await openResolve(page, { url: `/?vault=read-only${SCREEN.slice(1)}` });
  await expect(button(page, "Nhập")).toBeDisabled();
});
