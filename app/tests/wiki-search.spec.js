// Phiếu P-K19: tìm hồ sơ bằng điều đã ghi trong hồ sơ, ở danh sách Wiki.
import { expect, test } from "@playwright/test";
import { installSampleHook, sampleIpc } from "./support/sample-ipc.js";

const search = (page) =>
  page.getByRole("textbox", { name: "Tìm theo tên hoặc nội dung" });
const list = (page, name) => page.getByRole("list", { name, exact: true });
const titles = (page, name) => list(page, name).locator("[data-profile-name]");
const PROFILES = [
  { title: "Hạnh", summary: "Con gái ông Sáu.", field: null },
  { title: "Ông Sáu", summary: "Cha của Hạnh.", field: "Bị sẹo ở cổ tay" },
  { title: "An", summary: "Bạn của Hạnh.", field: null },
];
const id = (number) =>
  `00000000-0000-0000-0000-${String(number).padStart(12, "0")}`;

// Kho mẫu chỉ có ba hồ sơ trên; mục «Ngoại hình» của Ông Sáu đang ẩn.
async function open(page) {
  await page.addInitScript(installSampleHook);
  await page.addInitScript(
    (wiki) => {
      if (sessionStorage.getItem("lilikan.sample")) return;
      sessionStorage.setItem(
        "lilikan.sample",
        JSON.stringify({
          stories: [
            {
              story: { story_id: wiki[0].scope_id, title: "Mùa gió chướng" },
              volumes: [],
            },
          ],
          chapters: [],
          docs: {},
          ops: {},
          diagnostics: [],
          doc_points: {},
          space_point: null,
          wiki,
        }),
      );
    },
    PROFILES.map(({ title, summary, field }, at) => ({
      id: id(20 + at),
      scope_id: id(10),
      title,
      summary,
      type_codes: ["character"],
      types: [
        { code: "character", name: "Nhân vật", hidden: false, builtin: true },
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
      suggestions: [],
      sections: field
        ? [
            {
              code: "appearance",
              name: "Ngoại hình",
              parent_code: null,
              hidden: true,
              on_page: true,
              collapsed: false,
              position: 0,
              fields: [
                {
                  attribute_id: id(90),
                  code: "scar",
                  name: "Dấu vết",
                  kind: "text",
                  unit: null,
                  hidden: false,
                  unreadable: false,
                  position: 0,
                  updated_utc_ms: 0,
                  value: { kind: "text", text: field },
                },
              ],
            },
          ]
        : [],
    })),
  );
  await page.goto("/#/p/wiki");
  await expect(titles(page, "Hồ sơ Wiki")).toHaveCount(3);
  return sampleIpc(page.evaluate.bind(page));
}

// Ca 1, 3: không nhớ tên, chỉ nhớ một điều đã ghi; chữ khớp nằm trong mục ẩn thì nói.
test("case 1: finds a profile by what was written in it, with the matching words", async ({
  page,
}) => {
  await open(page);
  for (const text of ["sẹo cổ tay", "seo co tay"]) {
    await search(page).fill(text);
    await expect(titles(page, "Khớp nội dung")).toHaveText(["Ông Sáu"]);
    const row = list(page, "Khớp nội dung").getByRole("link");
    await expect(row).toContainText("Dấu vết");
    await expect(row).toContainText("mục ẩn");
    await expect(row.locator("mark")).toHaveText(["sẹo", "cổ tay"]);
    await expect(page.getByText("1 hồ sơ", { exact: true })).toBeVisible();
  }
  await search(page).fill("sẹo cổ chân");
  await expect(page.getByText("Không có hồ sơ khớp.")).toBeVisible();
});

// Ca 2, 2b: khớp tên ra từ phím thứ hai, không chờ lõi; khớp nội dung thêm vào sau.
test("case 2: names filter at once and content matches join below", async ({
  page,
}) => {
  const ipc = await open(page);
  await ipc.hold("wikiProfileSearch", 1);
  await search(page).fill("Hạ");
  await expect(titles(page, "Hồ sơ Wiki")).toHaveText(["Hạnh"]);
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await search(page).fill("Hạnh");
  await expect(titles(page, "Khớp tên")).toHaveText(["Hạnh"]);
  await expect(titles(page, "Khớp nội dung")).toHaveText(["An", "Ông Sáu"]);
  await expect(page.getByText("3 hồ sơ", { exact: true })).toBeVisible();
  // Câu cũ trả lời muộn thì bỏ.
  await ipc.release("wikiProfileSearch", 1);
  await expect(titles(page, "Khớp nội dung")).toHaveText(["An", "Ông Sáu"]);
});

// Quay lại từ một hồ sơ khớp nội dung thì hàng đó còn đó và nhận focus.
test("comes back to the content match that was opened", async ({ page }) => {
  await open(page);
  await search(page).fill("sẹo");
  const row = list(page, "Khớp nội dung").getByRole("link");
  await row.click();
  await expect(
    page.getByRole("heading", { level: 1, name: "Ông Sáu" }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Quay lại", exact: true }).click();
  await expect(row).toBeFocused();
});

// Ca 4, 4b: chỉ mục chưa kịp thì nói, hồ sơ vẫn ra theo tên, rồi tự đọc lại.
test("case 4: says the index is catching up and reads again", async ({
  page,
}) => {
  const ipc = await open(page);
  await ipc.fail("wikiProfileSearch", 1, undefined, {
    patch: { matches: [], total: 0, index_updating: true },
  });
  await search(page).fill("Hạnh");
  await expect(page.getByText("Đang cập nhật tìm kiếm…")).toBeVisible();
  await expect(titles(page, "Hồ sơ Wiki")).toHaveText(["Hạnh"]);
  await expect(titles(page, "Khớp nội dung")).toHaveText(["An", "Ông Sáu"]);
  await expect(page.getByText("Đang cập nhật tìm kiếm…")).toHaveCount(0);
});

test("a failed content search keeps the names and can be tried again", async ({
  page,
}) => {
  const ipc = await open(page);
  await ipc.fail("wikiProfileSearch", 1, "db.busy");
  await search(page).fill("Hạnh");
  const retry = page.getByRole("button", { name: "Thử lại" });
  await expect(retry).toBeVisible();
  await expect(titles(page, "Hồ sơ Wiki")).toHaveText(["Hạnh"]);
  await retry.click();
  await expect(titles(page, "Khớp nội dung")).toHaveText(["An", "Ông Sáu"]);
  await expect(retry).toHaveCount(0);
});

test("long matches stay on one line inside the row at 840 px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 840, height: 650 });
  const ipc = await open(page);
  await ipc.fail("wikiProfileSearch", 1, undefined, {
    patch: {
      total: 1,
      matches: [
        {
          profile_id: id(22),
          place: "section",
          label: "Một mục có cái tên rất dài để thử chỗ cắt của nhãn",
          section_hidden: true,
          excerpt: `…${"chữ trước ".repeat(4)}sẹo ${"chữ sau ".repeat(20)}…`,
          matches_utf16: [[41, 44]],
        },
      ],
    },
  });
  await search(page).fill("sẹo");
  const row = list(page, "Khớp nội dung").getByRole("link");
  await expect(row.locator("mark")).toHaveText("sẹo");
  const boxes = await row.evaluate((element) => {
    const rect = (selector) =>
      element.querySelector(selector).getBoundingClientRect();
    const [text, found, mark] = [".text", ".found", "mark"].map(rect);
    return {
      inside: found.right <= text.right + 1,
      oneLine: found.height < 2 * mark.height,
      overflow: element.scrollWidth > element.clientWidth,
    };
  });
  expect(boxes).toEqual({ inside: true, oneLine: true, overflow: false });
});
