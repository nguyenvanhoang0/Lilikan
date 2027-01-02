// nhóm: wiki-usage
import { expect, test } from "@playwright/test";
import {
  addAliases,
  linkVolumes,
  usageGroups,
} from "../src/lib/features/wiki-usage/usage.ts";

// Đổi tên, gộp và lưu trữ hồ sơ Wiki đang dùng, trên dữ liệu mẫu (phiếu P-B67).

const NAMESAKE = "2b6f0f0e-5d0c-5c56-9a53-0c1f6f1f7a22";
const GROUPS = ["Liên kết trong chữ", "Mệnh đề", "Quan hệ", "Bản ghi theo mốc"];

const title = (page) => page.getByRole("heading", { level: 1 });
const usage = (page) => page.getByRole("region", { name: "Đang được dùng" });
const names = (page) => page.getByRole("region", { name: "Tên và bí danh" });
const more = (page) =>
  page.getByRole("button", { name: "Thêm lệnh của hồ sơ" });
const renameButton = (page) =>
  page.getByRole("button", { name: "Đổi tên…", exact: true });
const dialog = (page) => page.getByRole("dialog");
const inDialog = (page, name) =>
  dialog(page).getByRole("button", { name, exact: true });
const cancel = (page) => inDialog(page, "Hủy");
const toast = (page) => page.locator("[data-toast]");
const undo = (page) =>
  toast(page).getByRole("button", { name: "Hoàn tác" }).click();
const group = (root, name) =>
  root.getByRole("button", { name: new RegExp(`^${name}`) });

async function open(page, query = "") {
  await page.goto(`/#/p/wiki-usage${query}`);
  await expect(page.locator("[data-feature-frame]")).toBeVisible();
}

async function command(page, name) {
  await more(page).click();
  await page.getByRole("menuitem", { name }).click();
  await expect(dialog(page)).toBeVisible();
}

async function pick(page, name) {
  await dialog(page).getByRole("combobox").click();
  await page.getByRole("option", { name }).click();
}

async function expectCounts(root, counts) {
  for (const [index, name] of GROUPS.entries())
    await expect(group(root, name)).toHaveText(
      new RegExp(`^\\s*${name}\\s*${counts[index]}\\s*$`),
    );
}

// Ghép chữ như bộ gõ Telex: phím Enter trong lúc ghép thuộc về bộ gõ.
async function composeThenEnter(page, input, text) {
  const session = await page.context().newCDPSession(page);
  await input.focus();
  await session.send("Input.imeSetComposition", {
    text,
    selectionStart: text.length,
    selectionEnd: text.length,
  });
  await input.dispatchEvent("keydown", {
    key: "Enter",
    keyCode: 229,
    isComposing: true,
    bubbles: true,
  });
  return () => session.send("Input.insertText", { text });
}

test.describe("rules", () => {
  const place = (extra) => ({
    place_id: "x",
    profile_id: "a",
    kind: "link",
    text: "",
    confirmed: true,
    volume: null,
    ...extra,
  });

  test("counts only confirmed places of the same profile", () => {
    const groups = usageGroups(
      [
        place({ place_id: "1" }),
        place({ place_id: "2", confirmed: false }),
        place({ place_id: "3", profile_id: "b" }),
        place({ place_id: "4", kind: "relation" }),
      ],
      "a",
    );
    expect(groups.map(({ places }) => places.length)).toEqual([1, 0, 1, 0]);
  });

  test("lists links by volume, those outside a volume last", () => {
    const volumes = linkVolumes([
      place({ place_id: "1" }),
      place({ place_id: "2", volume: "Quyển 2" }),
      place({ place_id: "3", volume: "Quyển 2" }),
    ]);
    expect(
      volumes.map(({ volume, places }) => [volume, places.length]),
    ).toEqual([
      ["Quyển 2", 2],
      [null, 1],
    ]);
  });

  test("never repeats an alias or the current name", () => {
    expect(
      addAliases(
        ["ông lái đò"],
        ["Ông lái đò", "Chú lái", "Ông Sáu"],
        "Ông Sáu",
      ),
    ).toEqual(["ông lái đò", "Chú lái"]);
    // Cùng chữ ở dạng NFD vẫn là một tên.
    expect(addAliases([], ["Ông Sáu".normalize("NFD")], "Ông Sáu")).toEqual([]);
  });
});

test("shows the four groups and opens each one", async ({ page }) => {
  await open(page);
  await expect(title(page)).toHaveText("Ông Sáu");
  await expectCounts(usage(page), [12, 8, 6, 4]);
  for (const [name, item] of [
    [GROUPS[0], "Ch. 12 · Cầu Bến Gió"],
    [GROUPS[1], "Ai giữ lá thư?"],
    [GROUPS[2], "Hạnh · cha nuôi"],
    [GROUPS[3], "Ch. 10 · Rời bến"],
  ]) {
    await expect(usage(page).getByText(item, { exact: true })).toHaveCount(0);
    await group(usage(page), name).click();
    await expect(usage(page).getByText(item, { exact: true })).toBeVisible();
  }
});

test("renames, previews the 12 places and undoes name, alias and places", async ({
  page,
}) => {
  await open(page);
  const before = await names(page).innerText();
  await renameButton(page).click();
  const replace = dialog(page).getByRole("checkbox", {
    name: "Thay chữ trong bản văn",
  });
  await expect(replace).not.toBeChecked();
  await expect(
    dialog(page).getByRole("checkbox", { name: "Giữ tên cũ làm bí danh" }),
  ).toBeChecked();
  await expect(inDialog(page, "Lưu tên")).toBeDisabled();
  await dialog(page).getByLabel("Tên mới").fill("Ông Sáu Bến Gió");
  await replace.check();
  await expect(dialog(page)).toContainText(
    "12 vị trí sẽ thay · Ông Sáu → Ông Sáu Bến Gió",
  );
  await expect(dialog(page).getByText("Ch. 15 · Mũi ghe")).toHaveCount(0);
  await group(dialog(page), "Quyển 3").click();
  await expect(dialog(page).getByText("Ch. 15 · Mũi ghe")).toBeVisible();
  await inDialog(page, "Lưu tên").click();

  await expect(title(page)).toHaveText("Ông Sáu Bến Gió");
  await expect(toast(page)).toContainText(
    "Đã đổi tên «Ông Sáu» thành «Ông Sáu Bến Gió» và thay 12 vị trí.",
  );
  await expect(names(page)).toContainText(
    "bí danh ông lái đò, Sáu lái đò, Ông Sáu",
  );
  await undo(page);
  await expect(title(page)).toHaveText("Ông Sáu");
  expect(await names(page).innerText()).toBe(before);
  await expectCounts(usage(page), [12, 8, 6, 4]);
  await expect(toast(page)).toContainText(
    "Đã khôi phục tên «Ông Sáu» và 12 vị trí.",
  );
  await expect(renameButton(page)).toBeFocused();
});

test("renaming without the alias or the replacement only changes the name", async ({
  page,
}) => {
  await open(page);
  await renameButton(page).click();
  await dialog(page).getByLabel("Tên mới").fill("Ông Sáu Bến Gió");
  await dialog(page)
    .getByRole("checkbox", { name: "Giữ tên cũ làm bí danh" })
    .uncheck();
  await dialog(page).getByLabel("Tên mới").press("Enter");
  await expect(title(page)).toHaveText("Ông Sáu Bến Gió");
  await expect(toast(page)).toContainText(
    "Đã đổi tên «Ông Sáu» thành «Ông Sáu Bến Gió».",
  );
  await expect(names(page)).toContainText("bí danh ông lái đò, Sáu lái đò");
  await expect(names(page)).not.toContainText("Sáu lái đò, Ông Sáu");
});

test("a profile with the same name and unconfirmed words stay as they are", async ({
  page,
}) => {
  await open(page);
  await renameButton(page).click();
  await dialog(page).getByLabel("Tên mới").fill("Ông Sáu Bến Gió");
  await dialog(page)
    .getByRole("checkbox", { name: "Thay chữ trong bản văn" })
    .check();
  await expect(dialog(page)).toContainText("12 vị trí sẽ thay");
  await inDialog(page, "Lưu tên").click();
  await expect(title(page)).toHaveText("Ông Sáu Bến Gió");

  // Đọc thẳng kho mẫu của trang: hai chỗ chưa xác nhận và ba chỗ của hồ sơ trùng tên giữ chữ cũ.
  const words = await page.evaluate(async () => {
    const { sampleStore } =
      await import("/src/lib/features/wiki-usage/sample.ts");
    const count = {};
    for (const { text, confirmed, profile_id } of sampleStore("normal", null)
      .places) {
      if (!text) continue;
      const key = `${profile_id.slice(0, 8)}|${confirmed}|${text}`;
      count[key] = (count[key] ?? 0) + 1;
    }
    return count;
  });
  expect(words["00000000|true|Ông Sáu Bến Gió"]).toBe(12);
  expect(words["00000000|false|Ông Sáu"]).toBe(2);
  expect(words["2b6f0f0e|true|Ông Sáu"]).toBe(3);

  await page.evaluate((id) => {
    location.hash = `#/p/wiki-usage?id=${id}`;
  }, NAMESAKE);
  await expect(page.getByText("Nhân vật · Chậu mai của ông Bảy")).toBeVisible();
  await expect(title(page)).toHaveText("Ông Sáu");
  await expectCounts(usage(page), [3, 0, 0, 0]);
});

test("merges «Ông lái đò», focuses the kept profile and undoes everything", async ({
  page,
}) => {
  await open(page);
  const before = await names(page).innerText();
  await command(page, "Gộp với hồ sơ khác…");
  await expect(dialog(page)).toContainText("3 bí danh, 7 liên kết, 2 quan hệ");
  await inDialog(page, "Gộp hai hồ sơ").click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(title(page)).toBeFocused();
  await expect(toast(page)).toContainText("Đã gộp «Ông lái đò» vào «Ông Sáu».");
  await expectCounts(usage(page), [19, 8, 8, 4]);
  await expect(names(page)).toContainText("Chú lái");

  await undo(page);
  await expect(toast(page)).toContainText(
    "Đã tách lại «Ông lái đò» và mọi chỗ trỏ tới.",
  );
  await expectCounts(usage(page), [12, 8, 6, 4]);
  expect(await names(page).innerText()).toBe(before);
  await command(page, "Gộp với hồ sơ khác…");
  await expect(dialog(page).getByRole("combobox")).toContainText("Ông lái đò");
});

test("blocks a merge with another story or another type and says why", async ({
  page,
}) => {
  await open(page);
  await command(page, "Gộp với hồ sơ khác…");
  await pick(page, /^Ông Sáu/);
  await expect(dialog(page)).toContainText(
    "Hồ sơ thuộc Truyện khác. Chuyển sang Dùng chung trước khi gộp.",
  );
  await expect(inDialog(page, "Gộp hai hồ sơ")).toBeDisabled();
  await pick(page, /^Bến Gió/);
  await expect(dialog(page)).toContainText(
    "Khác loại hồ sơ (Địa điểm). Không gộp được với Nhân vật.",
  );
  await expect(inDialog(page, "Gộp hai hồ sơ")).toBeDisabled();
});

test("asks a second time before merging profiles that differ", async ({
  page,
}) => {
  await open(page);
  await command(page, "Gộp với hồ sơ khác…");
  await pick(page, /^Bà Tư/);
  await expect(dialog(page)).toContainText(
    "Hai hồ sơ khác người; chỉ gộp khi chắc là một.",
  );
  await inDialog(page, "Gộp hai hồ sơ").click();
  await expect(dialog(page).getByRole("alert")).toContainText(
    "Vẫn gộp «Bà Tư» vào «Ông Sáu»?",
  );
  await expect(cancel(page)).toBeFocused();

  // Đổi lựa chọn thì hỏi lại từ đầu.
  await pick(page, /^Ông lái đò/);
  await expect(dialog(page).getByRole("alert")).toHaveCount(0);
  await pick(page, /^Bà Tư/);
  await expect(dialog(page).getByRole("alert")).toHaveCount(0);

  // Bấm đúp ở lần hỏi đầu không được tính là trả lời lần hai.
  await inDialog(page, "Gộp hai hồ sơ").dblclick();
  await expect(dialog(page).getByRole("alert")).toBeVisible();
  await expectCounts(usage(page), [12, 8, 6, 4]);
  await inDialog(page, "Gộp hai hồ sơ").click();
  await expect(toast(page)).toContainText("Đã gộp «Bà Tư» vào «Ông Sáu».");
  await expectCounts(usage(page), [17, 8, 10, 4]);
});

test("refuses to undo a merge after a place was edited", async ({ page }) => {
  await open(page, "?case=undo_conflict");
  await command(page, "Gộp với hồ sơ khác…");
  await inDialog(page, "Gộp hai hồ sơ").click();
  await undo(page);
  const notice = page.getByRole("alert");
  await expect(notice).toContainText(
    "Không hoàn tác được vì đã sửa chỗ dùng sau khi gộp. Hai hồ sơ giữ như sau khi gộp.",
  );
  await expectCounts(usage(page), [19, 8, 8, 4]);
  await expect(names(page)).toContainText("Chú lái");
  await notice.getByRole("button", { name: "Xem chỗ đã sửa" }).click();
  await expect(group(usage(page), GROUPS[0])).toBeFocused();
  await expect(usage(page).getByText("Ch. 7 · Người bên sông")).toBeVisible();
});

test("previews the 30 places before archiving, then undoes", async ({
  page,
}) => {
  await open(page);
  await command(page, "Lưu trữ…");
  await expect(
    dialog(page).getByRole("heading", { name: "Lưu trữ «Ông Sáu»?" }),
  ).toBeVisible();
  await expectCounts(dialog(page), [12, 8, 6, 4]);
  await expect(dialog(page)).toContainText(
    "30 chỗ vẫn trỏ tới hồ sơ đã lưu trữ.",
  );
  await inDialog(page, "Lưu trữ").click();
  await expect(toast(page)).toContainText("Đã lưu trữ «Ông Sáu».");
  await expect(
    toast(page).getByRole("button", { name: "Xem trong Lưu trữ" }),
  ).toBeVisible();
  await expect(
    page.getByText(
      "Hồ sơ đang ở Lưu trữ. 30 chỗ vẫn trỏ tới và hiện tên như cũ.",
    ),
  ).toBeVisible();
  await expect(title(page)).toHaveText("Ông Sáu");
  await undo(page);
  await expect(page.getByText(/^Hồ sơ đang ở Lưu trữ/)).toHaveCount(0);
  await expect(toast(page)).toContainText(
    "Đã hoàn tác. «Ông Sáu» trở lại Wiki.",
  );
  await expectCounts(usage(page), [12, 8, 6, 4]);
});

test("an unused profile is archived at once, and renaming has nothing to replace", async ({
  page,
}) => {
  await open(page, "?state=first");
  await renameButton(page).click();
  await expect(
    dialog(page).getByRole("checkbox", { name: "Thay chữ trong bản văn" }),
  ).toBeDisabled();
  await expect(dialog(page)).toContainText(
    "Chưa có vị trí đã xác nhận. Chỉ cập nhật tên hồ sơ.",
  );
  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  await more(page).click();
  await page.getByRole("menuitem", { name: "Lưu trữ…" }).click();
  await expect(toast(page)).toContainText("Đã lưu trữ «Ông Sáu».");
  await expect(dialog(page)).toHaveCount(0);
  await expect(page.getByText("Hồ sơ đang ở Lưu trữ.")).toBeVisible();
  await undo(page);
  await expect(page.getByText("Hồ sơ đang ở Lưu trữ.")).toHaveCount(0);
});

for (const [name, primary, run] of [
  ["rename", "Lưu tên", (page) => renameButton(page).click()],
  ["merge", "Gộp hai hồ sơ", (page) => command(page, "Gộp với hồ sơ khác…")],
  ["archive", "Lưu trữ", (page) => command(page, "Lưu trữ…")],
]) {
  test(`${name} writes nothing until the changed places are reviewed`, async ({
    page,
  }) => {
    await open(page, "?case=stale");
    await run(page);
    if (name === "rename") {
      await dialog(page).getByLabel("Tên mới").fill("Ông Sáu Bến Gió");
      await dialog(page)
        .getByRole("checkbox", { name: "Thay chữ trong bản văn" })
        .check();
      await dialog(page).getByLabel("Tên mới").press("Enter");
    }
    await expect(dialog(page).getByRole("alert")).toBeVisible();
    await expect(inDialog(page, primary)).toBeDisabled();
    await expect(title(page)).toHaveText("Ông Sáu");
    if (name === "archive") await expectCounts(dialog(page), [12, 8, 6, 4]);
    await inDialog(page, "Xem trước lại").click();
    await expect(dialog(page).getByRole("alert")).toHaveCount(0);
    await expect(cancel(page)).toBeFocused();
    if (name === "archive") await expectCounts(dialog(page), [13, 8, 6, 4]);
    if (name === "rename")
      await expect(dialog(page)).toContainText("13 vị trí sẽ thay");
    await inDialog(page, primary).click();
    await expect(dialog(page)).toHaveCount(0);
    await expect(toast(page)).toBeVisible();
  });
}

test("says it is still checking the places while they load", async ({
  page,
}) => {
  await open(page, "?state=loading");
  await expect(usage(page)).toContainText("Đang kiểm tra các chỗ dùng hồ sơ…");
  await command(page, "Lưu trữ…");
  await expect(dialog(page)).toContainText("Đang kiểm tra các chỗ dùng hồ sơ…");
  await expect(inDialog(page, "Lưu trữ")).toBeDisabled();
});

// Chưa đếm xong chỗ dùng thì tác giả chưa thấy ảnh hưởng của lượt gộp (phiếu P-E30, ca 9).
test("cannot merge while the places are still loading", async ({ page }) => {
  await open(page, "?state=loading");
  await command(page, "Gộp với hồ sơ khác…");
  await expect(dialog(page)).toContainText("Đang kiểm tra các chỗ dùng hồ sơ…");
  await expect(inDialog(page, "Gộp hai hồ sơ")).toBeDisabled();
});

test("a read-only vault dims every write and still lets you look", async ({
  page,
}) => {
  await open(page, "?state=read_only");
  await expect(
    page.getByText(
      "Kho đang mở chỉ đọc. Bạn vẫn xem được nhưng chưa sửa được.",
    ),
  ).toBeVisible();
  await expect(renameButton(page)).toBeDisabled();
  await more(page).click();
  const items = page.getByRole("menuitem");
  await expect(items).toHaveCount(4);
  for (const item of await items.all())
    await expect(item).toHaveAttribute("aria-disabled", "true");
  await page.keyboard.press("Escape");
  await group(usage(page), GROUPS[1]).click();
  await expect(usage(page).getByText("Ai giữ lá thư?")).toBeVisible();
});

test("a disabled Wiki points to the toolkit", async ({ page }) => {
  await open(page, "?state=off");
  await expect(page.getByText("Wiki đang tắt ở Truyện này.")).toBeVisible();
  await expect(
    page.getByText(
      "Hồ sơ vẫn nằm trong kho. Bật Wiki ở Bộ công cụ của Truyện để xem và sửa.",
    ),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Mở Bộ công cụ" }),
  ).toBeVisible();
  await expect(renameButton(page)).toHaveCount(0);
});

test("a busy vault keeps the dialog and what was typed, then retries", async ({
  page,
}) => {
  await open(page, "?state=busy");
  await renameButton(page).click();
  const name = dialog(page).getByLabel("Tên mới");
  await name.fill("Ông Sáu Bến Gió");
  await inDialog(page, "Lưu tên").click();
  await expect(dialog(page)).toContainText(
    "Kho đang bận. Thử lại sau giây lát.",
  );
  await expect(name).toHaveValue("Ông Sáu Bến Gió");
  await expect(toast(page)).toHaveCount(0);
  await inDialog(page, "Thử lại").click();
  await expect(title(page)).toHaveText("Ông Sáu Bến Gió");
});

test("dialogs open on Cancel, Escape returns to the opener, Enter while composing does not send", async ({
  page,
}) => {
  await open(page);
  await renameButton(page).click();
  await expect(cancel(page)).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(renameButton(page)).toBeFocused();

  for (const name of ["Đổi tên…", "Gộp với hồ sơ khác…", "Lưu trữ…"]) {
    await command(page, name);
    await expect(cancel(page)).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(dialog(page)).toHaveCount(0);
    await expect(more(page)).toBeFocused();
  }

  await renameButton(page).click();
  const input = dialog(page).getByLabel("Tên mới");
  await input.fill("");
  const commit = await composeThenEnter(page, input, "Ông Sáu Bến");
  await expect(dialog(page)).toBeVisible();
  await expect(title(page)).toHaveText("Ông Sáu");
  await commit();
  await input.press("Enter");
  await expect(title(page)).toHaveText("Ông Sáu Bến");
});

for (const viewport of [
  { width: 1440, height: 900 },
  { width: 1100, height: 700 },
]) {
  test(
    `fits at ${viewport.width} px`,
    { tag: viewport.width === 1100 ? [] : "@lap" },
    async ({ page }) => {
      await page.setViewportSize(viewport);
      await open(page);
      const smallTargets = (root) =>
        root.evaluate((node) =>
          [...node.querySelectorAll("button, a[href], input, [role=combobox]")]
            .filter((item) => item.getClientRects().length > 0)
            .map((item) => {
              // Ô chọn bấm được trên cả nhãn.
              const target = item.closest("label") ?? item;
              const { width, height } = target.getBoundingClientRect();
              return [target.textContent.trim(), width, height];
            })
            .filter(([, width, height]) => width < 24 || height < 24),
        );
      const overflow = () =>
        page.evaluate(
          () =>
            document.querySelector("[data-scroll-pane]").scrollWidth -
            document.querySelector("[data-scroll-pane]").clientWidth,
        );
      for (const name of GROUPS) await group(usage(page), name).click();
      expect(await overflow()).toBe(0);
      expect(await smallTargets(page.locator("[data-feature-frame]"))).toEqual(
        [],
      );

      for (const [name, primary] of [
        ["Đổi tên…", "Lưu tên"],
        ["Gộp với hồ sơ khác…", "Gộp hai hồ sơ"],
        ["Lưu trữ…", "Lưu trữ"],
      ]) {
        await command(page, name);
        if (name === "Đổi tên…")
          await dialog(page)
            .getByRole("checkbox", { name: "Thay chữ trong bản văn" })
            .check();
        // Mở hết các nhóm để danh sách dài nhất có thể.
        const closed = dialog(page).locator("li > button[aria-expanded=false]");
        while ((await closed.count()) > 0) await closed.first().click();
        const box = await dialog(page).boundingBox();
        expect(box.width).toBeGreaterThanOrEqual(520);
        expect(box.width).toBeLessThanOrEqual(560);
        await expect(inDialog(page, primary)).toBeInViewport({ ratio: 1 });
        const button = await inDialog(page, primary).boundingBox();
        expect(button.y + button.height).toBeLessThanOrEqual(
          box.y + box.height,
        );
        expect(await smallTargets(dialog(page))).toEqual([]);
        expect(await overflow()).toBe(0);
        await page.keyboard.press("Escape");
        await expect(dialog(page)).toHaveCount(0);
      }
    },
  );
}
