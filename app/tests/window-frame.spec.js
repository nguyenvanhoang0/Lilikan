import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params";
import { freezePageClock, sampleIpc } from "./support/sample-ipc.js";

// Dải khung riêng của phiếu P-B23 (A19 mục 1) trên bộ lệnh mẫu. Trình duyệt không có cửa sổ: nút Đóng gọi thẳng
// đường đóng mà sự kiện CloseRequested của Tauri gọi (main.ts), nên cổng kết phiên là cùng một đường.
//   B23-1 ba nút nằm trong nhóm "Điều khiển cửa sổ", tên theo trạng thái, không nằm trong vòng Tab của trang;
//   B23-2 Đóng chờ cổng kết phiên; quá `[cua_so] hien_dang_luu_khi_dong` mới hiện "Đang lưu trước khi đóng…";
//   B23-3 đóng bị hủy vì lưu lỗi thì chữ ẩn, Chương vẫn mở để viết tiếp như khi Alt+F4.

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const controls = (page) =>
  page.getByRole("group", { name: "Điều khiển cửa sổ" });
const savingBeforeClose = (page) =>
  page.getByRole("status").filter({ hasText: "Đang lưu trước khi đóng…" });
const editor = (page) => page.getByRole("textbox", { name: "Vùng viết" });
const sessionEnds = (page) =>
  page.evaluate(
    () =>
      window.lilikanSample.calls.filter(
        (call) =>
          call.command === "edDocSave" && call.req.save_kind === "session_end",
      ).length,
  );

async function createChapter(page) {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await page.getByRole("button", { name: "Truyện mới" }).click();
  await page.getByRole("button", { name: "Chương mới" }).click();
  await expect(editor(page)).toBeFocused();
}

test("B23-1 frame controls are named by state and stay out of the Tab order", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Thư viện");
  await expect(page).toHaveTitle("Thư viện");
  const group = controls(page);
  await expect(group.getByRole("button")).toHaveText(["", "", ""]);
  const names = () =>
    group
      .getByRole("button")
      .evaluateAll((buttons) =>
        buttons.map((button) => button.getAttribute("aria-label")),
      );
  expect(await names()).toEqual(["Ẩn", "Phóng to", "Đóng"]);
  await group.getByRole("button", { name: "Phóng to" }).click();
  expect(await names()).toEqual(["Ẩn", "Thu gọn", "Đóng"]);
  await group.getByRole("button", { name: "Thu gọn" }).click();
  expect(await names()).toEqual(["Ẩn", "Phóng to", "Đóng"]);

  // Đi hết vòng Tab của trang (quay về điểm đầu): focus không lần nào vào nhóm nút cửa sổ.
  await page.locator("body").focus();
  const visited = [];
  for (let step = 0; step < 40; step += 1) {
    await page.keyboard.press("Tab");
    visited.push(
      await page.evaluate(() => {
        const active = document.activeElement;
        return {
          inFrame: Boolean(active?.closest("[role=group]")?.closest("header")),
          name: active?.getAttribute("aria-label") ?? active?.textContent,
        };
      }),
    );
  }
  expect(visited.filter((stop) => stop.inFrame)).toEqual([]);
  expect(visited.map((stop) => stop.name)).toContain("Thư viện");
});

test("B23-2 close waits for the session gate and shows saving only after the threshold", async ({
  page,
}) => {
  await createChapter(page);
  const ipc = sampleIpc(page.evaluate.bind(page));
  await freezePageClock(page);
  await page.keyboard.type("Chốt trước khi đóng");
  await ipc.hold("edDocSave", 1, { save_kind: "session_end" });

  await controls(page).getByRole("button", { name: "Đóng" }).click();
  await expect
    .poll(() => ipc.held())
    .toEqual([{ command: "edDocSave", callNumber: 1 }]);
  await page.clock.runFor(PARAMS.cua_so.hien_dang_luu_khi_dong - 1);
  await expect(savingBeforeClose(page)).toHaveCount(0);
  await page.clock.runFor(1);
  await expect(savingBeforeClose(page)).toBeVisible();

  // Bấm Đóng lần nữa trong lúc chờ: cùng lượt đóng, không có lượt chốt thứ hai.
  await controls(page).getByRole("button", { name: "Đóng" }).click();
  await ipc.release("edDocSave", 1);
  await expect.poll(() => sessionEnds(page)).toBe(1);
  // Đóng xong: chữ giữ tới khi adapter hủy cửa sổ.
  await expect(savingBeforeClose(page)).toBeVisible();
});

test("B23-3 a refused close hides the saving status and keeps the chapter open", async ({
  page,
}) => {
  await createChapter(page);
  const ipc = sampleIpc(page.evaluate.bind(page));
  await freezePageClock(page);
  await page.keyboard.type("Lưu lỗi");
  // Lượt chốt bị giữ rồi trả lỗi: cổng kết phiên hủy việc đóng như khi Alt+F4 (17 §5.2 bất biến 2).
  await page.evaluate(() =>
    window.lilikanSample.faults.push({
      command: "edDocSave",
      callNumber: 1,
      match: { save_kind: "session_end" },
      hold: true,
      code: "db.busy",
    }),
  );
  await controls(page).getByRole("button", { name: "Đóng" }).click();
  await expect.poll(() => ipc.held()).toHaveLength(1);
  await page.clock.runFor(PARAMS.cua_so.hien_dang_luu_khi_dong);
  await expect(savingBeforeClose(page)).toBeVisible();

  await ipc.release("edDocSave", 1);
  await expect(page.getByText("Kho đang bận")).toBeVisible();
  await expect(savingBeforeClose(page)).toHaveCount(0);
  await expect(editor(page)).toHaveAttribute("contenteditable", "true");
});
