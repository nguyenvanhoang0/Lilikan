// nhóm: wiki-browse
// Phiếu P-K19: tìm hồ sơ bằng điều đã ghi trong hồ sơ, ở danh sách Wiki.
import { expect, test } from "@playwright/test";
import { sampleIpc } from "./support/sample-ipc.js";

const SEARCH = "wikiProfileSearch";
const STORY = "00000000-0000-0000-0000-000000000010";
const field = (page) =>
  page.getByRole("textbox", { name: "Tìm theo tên hoặc nội dung" });
const rows = (page) => page.locator("[data-profile-id]");
const names = (page) => page.locator("[data-profile-name]");
const found = (page) => page.locator("[data-content-match]");
const heading = (page, name) => page.getByRole("heading", { name });
const id = (number) =>
  `00000000-0000-0000-0000-${String(number).padStart(12, "0")}`;

const textField = (name, text) => ({
  attribute_id: name,
  code: name,
  name,
  kind: "text",
  unit: null,
  hidden: false,
  position: 0,
  updated_utc_ms: 0,
  unreadable: false,
  value: { kind: "text", text },
});
const section = (code, name, fields, hidden = false) => ({
  code,
  name,
  parent_code: null,
  position: 0,
  collapsed: false,
  hidden,
  on_page: true,
  fields,
});
const profile = (number, title, rest = {}) => ({
  id: id(number),
  scope_id: STORY,
  title,
  summary: null,
  type_codes: ["character"],
  types: [
    { code: "character", name: "Nhân vật", hidden: false, builtin: true },
    { code: "place", name: "Địa điểm", hidden: false, builtin: true },
  ],
  archived: false,
  shared: false,
  aliases: [],
  other_names: [],
  tags: [],
  used_in: [],
  copied_from: null,
  updated_utc_ms: 0,
  redirected_from: null,
  sections: [],
  suggestions: [],
  ...rest,
});

const PROFILES = [
  profile(21, "Hạnh", { summary: "Cháu ông Bảy." }),
  profile(22, "Ông Bảy", {
    sections: [
      section("overview", "Tổng quan", [
        textField("Dấu riêng", "Người gầy. Có vết sẹo ở cổ tay trái. Ít nói."),
      ]),
    ],
  }),
  profile(23, "Bến Gió", {
    type_codes: ["place"],
    summary: "Bến đò ông Bảy giữ.",
    sections: [
      section(
        "geography",
        "Vị trí",
        [textField("Lối vào", "Sau hàng phượng già.")],
        true,
      ),
    ],
  }),
];

async function open(page, state = {}) {
  await page.addInitScript(
    ({ story_id, state }) => {
      sessionStorage.setItem(
        "lilikan.sample",
        JSON.stringify({
          stories: [
            {
              story: {
                story_id,
                title: "Mùa gió chướng",
                created_utc_ms: 0,
                updated_utc_ms: 0,
              },
              volumes: [],
            },
          ],
          chapters: [],
          docs: {},
          ops: {},
          diagnostics: [],
          doc_points: {},
          space_point: null,
          ...state,
        }),
      );
      window.lilikanSample = { faults: [], held: [], calls: [] };
    },
    { story_id: STORY, state: { wiki: PROFILES, ...state } },
  );
  await page.goto("/#/p/wiki");
  await expect(rows(page)).toHaveCount(3);
  return sampleIpc(page.evaluate.bind(page));
}

test("case 1: a scar leads to the profile and back to the same row", async ({
  page,
}) => {
  await open(page);
  for (const text of ["sẹo cổ tay", "seo co tay"]) {
    await field(page).fill(text);
    await expect(names(page)).toHaveText(["Ông Bảy"]);
    await expect(found(page)).toHaveText(
      /^\s*Dấu riêng:\s+Có vết\s+sẹo\s+ở cổ tay trái\.\s*$/,
    );
    await expect(found(page).locator("mark")).toHaveText("sẹo");
  }
  await expect(heading(page, "Khớp nội dung · 1")).toBeVisible();
  await expect(heading(page, /^Khớp tên/)).toHaveCount(0);
  await rows(page).click();
  await expect(page).toHaveURL(/wiki-profile\?id=.*22$/);
  await page.getByRole("button", { name: "Quay lại", exact: true }).click();
  await expect(rows(page)).toBeFocused();
  await expect(names(page)).toHaveText(["Ông Bảy"]);
});

test("case 2: names come first, then contents, and filters cover both", async ({
  page,
}) => {
  await open(page);
  await field(page).fill("ông bảy");
  await expect(names(page)).toHaveText(["Ông Bảy", "Bến Gió", "Hạnh"]);
  await expect(page.getByRole("heading", { name: /^Khớp/ })).toHaveText([
    "Khớp tên · 1",
    "Khớp nội dung · 2",
  ]);
  await expect(page.getByText("3 hồ sơ", { exact: true })).toBeVisible();
  // Đủ mọi từ ở tên mà khác thứ tự vẫn là khớp tên.
  await field(page).fill("bảy ông");
  await expect(names(page).first()).toHaveText("Ông Bảy");
  await expect(heading(page, "Khớp tên · 1")).toBeVisible();

  await page.getByRole("combobox", { name: "Loại" }).click();
  await page.getByRole("option", { name: "Địa điểm" }).click();
  await expect(names(page)).toHaveText(["Bến Gió"]);
});

test("case 2b: part of a name matches without waiting for the contents", async ({
  page,
}) => {
  const ipc = await open(page);
  await ipc.hold(SEARCH, 1);
  await field(page).fill("Hạ");
  await expect(names(page)).toHaveText(["Hạnh"]);
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await ipc.release(SEARCH, 1);
  await expect(names(page)).toHaveText(["Hạnh"]);
});

test("case 3: says when the words sit in a hidden section", async ({
  page,
}) => {
  await open(page);
  await field(page).fill("phượng già");
  await expect(names(page)).toHaveText(["Bến Gió"]);
  await expect(found(page)).toContainText("Lối vào:");
  await expect(found(page).getByText("mục ẩn", { exact: true })).toBeVisible();
  await field(page).fill("cháu");
  await expect(found(page)).toContainText("Tóm tắt:");
  await expect(found(page).getByText("mục ẩn")).toHaveCount(0);
});

test("case 4: says the index is catching up and searches again", async ({
  page,
}) => {
  await open(page, { wikiIndexLag: 1 });
  await field(page).fill("sẹo");
  await expect(page.getByText("Đang cập nhật tìm kiếm…")).toBeVisible();
  await expect(page.getByText("Không có hồ sơ khớp.")).toHaveCount(0);
  await expect(names(page)).toHaveText(["Ông Bảy"]);
  await expect(page.getByText("Đang cập nhật tìm kiếm…")).toHaveCount(0);
  await field(page).fill("không có chữ này");
  await expect(page.getByText("Không có hồ sơ khớp.")).toBeVisible();
});

test("a failed search keeps the names and can be retried", async ({ page }) => {
  const ipc = await open(page);
  await ipc.fail(SEARCH, 1, "db.busy", { retry: true });
  await field(page).fill("bảy");
  const retry = page.getByRole("button", { name: "Thử lại" });
  await expect(retry).toBeVisible();
  await expect(names(page)).toHaveText(["Ông Bảy"]);
  await retry.click();
  await expect(names(page)).toHaveText(["Ông Bảy", "Bến Gió", "Hạnh"]);
  await expect(retry).toHaveCount(0);
});

test("a failed search does not claim that nothing matches", async ({
  page,
}) => {
  const ipc = await open(page);
  await ipc.fail(SEARCH, 1, "db.busy", { retry: true });
  await field(page).fill("sẹo");
  const retry = page.getByRole("button", { name: "Thử lại" });
  await expect(retry).toBeVisible();
  await expect(page.getByText("Không có hồ sơ khớp.")).toHaveCount(0);
  await retry.click();
  await expect(names(page)).toHaveText(["Ông Bảy"]);
  await field(page).fill("không có chữ này");
  await expect(page.getByText("Không có hồ sơ khớp.")).toBeVisible();
});

test("a focused row keeps its focus when contents arrive or a count changes", async ({
  page,
}) => {
  const ipc = await open(page);
  await ipc.hold(SEARCH, 1);
  await field(page).fill("bảy");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  const name = page.locator(`[data-profile-id="${id(22)}"]`);
  await name.focus();
  await ipc.release(SEARCH, 1);
  await expect(heading(page, "Khớp nội dung · 2")).toBeVisible();
  await expect(name).toBeFocused();

  // Lọc theo loại đổi cả hai số; hàng còn lại vẫn là hàng đó.
  const content = page.locator(`[data-profile-id="${id(23)}"]`);
  const kept = await content.elementHandle();
  await page.getByRole("combobox", { name: "Loại" }).click();
  await page.getByRole("option", { name: "Địa điểm" }).click();
  await expect(heading(page, "Khớp nội dung · 1")).toBeVisible();
  expect(await kept.evaluate((row) => row.isConnected)).toBe(true);
});

test("an old answer never stands beside a newer query", async ({ page }) => {
  const ipc = await open(page);
  await ipc.hold(SEARCH, 1);
  await field(page).fill("sẹo");
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await expect(page.getByText("Đang tìm trong nội dung hồ sơ…")).toBeVisible();
  await field(page).fill("cháu");
  await expect(names(page)).toHaveText(["Hạnh"]);
  await ipc.release(SEARCH, 1);
  await expect(names(page)).toHaveText(["Hạnh"]);
});
