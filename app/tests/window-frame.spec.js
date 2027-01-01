// nhóm: app
import { expect, test } from "@playwright/test";
import { PARAMS } from "../src/lib/types/gen/params";
import { freezePageClock, sampleIpc } from "./support/sample-ipc.js";

// Dải khung riêng của phiếu P-B23 (A19 mục 1) trên bộ lệnh mẫu. Trình duyệt không có cửa sổ: nút Đóng gọi thẳng
// đường đóng mà sự kiện CloseRequested của Tauri gọi (main.ts), nên cổng kết phiên là cùng một đường.
//   B23-1 ba nút nằm trong nhóm "Điều khiển cửa sổ", tên theo trạng thái, không nằm trong vòng Tab của trang;
//   B23-2 Đóng chờ cổng kết phiên; quá `[cua_so] hien_dang_luu_khi_dong` mới hiện "Đang lưu trước khi đóng…";
//   B23-3 đóng bị hủy vì lưu lỗi thì chữ ẩn, Chương vẫn mở để viết tiếp như khi Alt+F4;
//   B23-4 trên mọi màn (chưa vào vỏ và trong vỏ), ở cửa sổ rộng và hẹp, thường và phóng to: dải phủ hết bề rộng ở
//         mép trên, ba nút liền nhau 46 × 36 px ở mép phải, Đóng chạm góc trên phải (A19 mục 1, số 4–6, Mép màn
//         hình; A19 mục 4, hình 4a–4c).

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    window.lilikanSample = { faults: [], held: [], calls: [] };
  });
});

const mainNav = (page) =>
  page.getByRole("navigation", { name: "Điều hướng chính" });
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
  await page.getByRole("button", { name: "+ Tạo Truyện", exact: true }).click();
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
  expect(await names()).toEqual(["Thu xuống thanh tác vụ", "Phóng to", "Đóng"]);
  await group.getByRole("button", { name: "Phóng to" }).click();
  expect(await names()).toEqual(["Thu xuống thanh tác vụ", "Về cỡ cũ", "Đóng"]);
  await group.getByRole("button", { name: "Về cỡ cũ" }).click();
  expect(await names()).toEqual(["Thu xuống thanh tác vụ", "Phóng to", "Đóng"]);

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

// Hộp bao của dải và ba nút, làm tròn tới 0,5 px (cỡ theo DIP).
async function frameBoxes(page) {
  const box = async (locator) => {
    const { x, y, width, height } = await locator.boundingBox();
    const round = (value) => Math.round(value * 2) / 2;
    return {
      left: round(x),
      top: round(y),
      right: round(x + width),
      width: round(width),
      height: round(height),
    };
  };
  const buttons = controls(page).getByRole("button");
  return {
    strip: await box(page.locator("header").first()),
    buttons: [
      await box(buttons.nth(0)),
      await box(buttons.nth(1)),
      await box(buttons.nth(2)),
    ],
  };
}

const screens = [
  {
    name: "vault not opened",
    async open(page) {
      await page.addInitScript(() =>
        window.lilikanSample.faults.push({
          command: "vaultOpen",
          callNumber: 1,
          code: "io.permission",
        }),
      );
      await page.goto("/");
      await expect(
        page.getByRole("heading", { name: "Chưa mở kho" }),
      ).toBeVisible();
    },
  },
  {
    name: "vault opening",
    async open(page) {
      await page.addInitScript(() =>
        window.lilikanSample.faults.push({
          command: "vaultOpen",
          callNumber: 1,
          hold: true,
        }),
      );
      await page.goto("/");
      await expect
        .poll(() => page.evaluate(() => window.lilikanSample.held.length))
        .toBe(1);
    },
  },
  {
    name: "vault status page",
    async open(page) {
      await page.goto("/#/vault-status");
      await expect(mainNav(page)).toHaveCount(0);
    },
  },
  {
    name: "library in the shell",
    async open(page) {
      await page.goto("/");
      await expect(page.getByRole("heading", { level: 1 })).toHaveText(
        "Thư viện",
      );
      await expect(mainNav(page)).toBeVisible();
    },
  },
];

for (const screen of screens) {
  for (const width of [1280, 800]) {
    test(
      `B23-4 frame controls sit flush top-right: ${screen.name}, ${width} px`,
      { tag: width === 800 ? [] : "@lap" },
      async ({ page }) => {
        await page.setViewportSize({ width, height: 720 });
        await screen.open(page);
        const expectFlush = async () => {
          const { strip, buttons } = await frameBoxes(page);
          expect(strip).toMatchObject({
            left: 0,
            top: 0,
            right: width,
            height: 36,
          });
          // Ba nút liền nhau, mỗi nút 46 × 36, chạm mép trên; Đóng chạm mép phải.
          expect(buttons).toEqual([
            {
              left: width - 138,
              top: 0,
              right: width - 92,
              width: 46,
              height: 36,
            },
            {
              left: width - 92,
              top: 0,
              right: width - 46,
              width: 46,
              height: 36,
            },
            { left: width - 46, top: 0, right: width, width: 46, height: 36 },
          ]);
        };
        await expectFlush();
        // Phóng to: không chừa lề phải (A19 mục 1, Mép màn hình).
        await controls(page).getByRole("button", { name: "Phóng to" }).click();
        await expect(
          controls(page).getByRole("button", { name: "Về cỡ cũ" }),
        ).toBeVisible();
        await expectFlush();
      },
    );
  }
}

// Phiếu P-E16, dòng 31 của sổ nợ hình: dấu « · » trước đoạn cuối còn đủ hai dấu cách, cả khi phần đầu bị cắt.
test("P-E16 the title keeps its last separator when the lead is cut", async ({
  page,
}) => {
  await page.goto("/#/settings/data");
  const title = page.locator("header [data-tauri-drag-region] .title");
  await expect(title).toHaveText("Cài đặt · Dữ liệu · Kho và sao lưu");
  const measure = () =>
    title.evaluate((element) => {
      const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
      const range = document.createRange();
      const canvas = document.createElement("canvas").getContext("2d");
      canvas.font = getComputedStyle(element).font;
      let dot;
      let node;
      while ((node = walker.nextNode())) {
        const at = node.data.lastIndexOf("·");
        if (at === -1) continue;
        range.setStart(node, at);
        range.setEnd(node, at + 1);
        dot = range.getBoundingClientRect();
      }
      const lead = element.querySelector(".lead");
      const tail = element.querySelector(".tail").getBoundingClientRect();
      return {
        before: dot.left - lead.getBoundingClientRect().right,
        after: tail.left - dot.right,
        space: canvas.measureText(" ").width,
        cut: lead.scrollWidth > lead.clientWidth,
      };
    });
  // Phông mặc định của máy, rồi một phông hẹp: giới hạn tính từ bề rộng đo được, không ghi số px.
  for (const font of ["", "Carlito"]) {
    await title.evaluate((element, family) => {
      element.style.removeProperty("max-inline-size");
      if (family)
        document.documentElement.style.setProperty(
          "--font-ui",
          `"${family}", sans-serif`,
        );
    }, font);
    const wide = await measure();
    expect(wide.cut, font).toBe(false);
    expect(wide.after, font).toBeGreaterThanOrEqual(wide.space - 0.5);
    for (const part of [0.25, 0.5, 0.75]) {
      // Bỏ một phần bề rộng của phần đầu, nên phần đầu luôn bị cắt.
      await title.evaluate((element, cut) => {
        element.style.removeProperty("max-inline-size");
        const lead = element.querySelector(".lead").getBoundingClientRect();
        const full = element.getBoundingClientRect();
        element.style.maxInlineSize = `${full.width - lead.width * cut}px`;
      }, part);
      const narrow = await measure();
      const name = `${font} ${part}`;
      expect(narrow.cut, name).toBe(true);
      expect(narrow.before, name).toBeGreaterThanOrEqual(narrow.space - 0.5);
      expect(narrow.after, name).toBeGreaterThanOrEqual(narrow.space - 0.5);
    }
  }
});
