// nhóm: ui
import { expect, test } from "@playwright/test";
import { readFile } from "node:fs/promises";

// Thành phần cơ bản của phiếu P-B06, đo trên trang catalog.
const THEMES = ["sys", "sang", "giay_am", "dark"];

// Cách hiện của từng mã lỗi, đọc thẳng từ loi.toml (nguồn của mã sinh).
const loiToml = await readFile(
  new URL("../../docs/phat-trien/hop-dong/loi.toml", import.meta.url),
  "utf8",
);
const PRESENTATION = Object.fromEntries(
  [...loiToml.matchAll(/^"([a-z_.]+)" = \{[^}]*hien = "(\w+)"/gm)].map(
    ([, code, hien]) => [code, hien],
  ),
);

const entry = (page, name) => page.locator(`[data-catalog-entry="${name}"]`);

async function openCatalog(page) {
  const warnings = [];
  page.on("console", (message) => {
    if (message.type() === "warning") warnings.push(message.text());
  });
  await page.goto("/#/catalog");
  await expect(entry(page, "Button")).toBeVisible();
  return warnings;
}

// Tên ví dụ catalog chứa phần tử đang có focus.
const focusedEntry = (page) =>
  page.evaluate(
    () =>
      document.activeElement
        ?.closest("[data-catalog-entry]")
        ?.getAttribute("data-catalog-entry") ?? null,
  );

// Nghiệm thu P-B06: Tab đi qua mọi thành phần có thể tương tác.
test("tabs through every basic component", async ({ page }) => {
  await openCatalog(page);
  await entry(page, "Button").getByRole("button").first().focus();
  const visited = [];
  for (let step = 0; step < 60; step += 1) {
    const name = await focusedEntry(page);
    if (name !== null) visited.push(name);
    if (name === "TextField" && visited.filter((v) => v === name).length === 3)
      break;
    await page.keyboard.press("Tab");
  }
  const stops = (name) => visited.filter((v) => v === name).length;
  // Nút tắt không nhận focus; nút đang chạy vẫn nhận để không mất chỗ.
  expect(stops("Button")).toBe(5);
  expect(stops("Checkbox")).toBe(1);
  expect(stops("EmptyState")).toBe(2);
  // Thử lại và Xem chi tiết theo cờ retry của từng mã.
  expect(stops("ErrorState")).toBeGreaterThanOrEqual(4);
  // Danh sách và nhóm tab mỗi thứ một điểm dừng; nội dung tab thêm một.
  expect(stops("SelectableList")).toBe(1);
  expect(stops("Switch")).toBe(2);
  // Tab đang chọn, nội dung tab, nút đóng của catalog.
  expect(stops("Tabs")).toBe(3);
  expect(stops("TextField")).toBe(3);
  expect(visited).not.toContain("LoadingState");
  expect(visited).not.toContain("Spinner");
});

// Nghiệm thu P-B06: mũi tên đổi tab và mục danh sách, Home/End tới đầu cuối, đi vòng ở hai đầu.
test("moves between tabs and list items with arrow keys", async ({ page }) => {
  await openCatalog(page);
  const tabs = entry(page, "Tabs").getByRole("tab");
  const panel = entry(page, "Tabs").getByRole("tabpanel");
  await tabs.nth(0).focus();
  await page.keyboard.press("ArrowRight");
  await expect(tabs.nth(1)).toBeFocused();
  await expect(tabs.nth(1)).toHaveAttribute("aria-selected", "true");
  await expect(panel).toContainText("chú Sáu");
  await page.keyboard.press("End");
  await expect(tabs.nth(2)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("ArrowRight");
  await expect(tabs.nth(0)).toBeFocused();
  await page.keyboard.press("ArrowLeft");
  await expect(tabs.nth(2)).toBeFocused();
  await page.keyboard.press("Home");
  await expect(tabs.nth(0)).toHaveAttribute("aria-selected", "true");
  await expect(panel).toContainText("Ông Sáu đứng đợi");
  // Nhãn dài có chú giải đủ tên.
  await expect(tabs.nth(2)).toHaveAttribute(
    "title",
    "Mùa gió chướng › Quyển 2 › Chương 13 · Nhà ngoại bên kia sông",
  );

  const options = entry(page, "SelectableList").getByRole("option");
  await options.nth(1).focus();
  await page.keyboard.press("ArrowDown");
  await expect(options.nth(2)).toBeFocused();
  await expect(options.nth(2)).toHaveAttribute("aria-selected", "true");
  await expect(options.nth(1)).toHaveAttribute("aria-selected", "false");
  await page.keyboard.press("ArrowDown");
  await expect(options.nth(0)).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(options.nth(2)).toBeFocused();
  await page.keyboard.press("Home");
  await expect(options.nth(0)).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("End");
  await expect(options.nth(2)).toHaveAttribute("aria-selected", "true");
  // Tab rời danh sách từ mục đang chọn, quay lại thì về đúng mục đó.
  await page.keyboard.press("Tab");
  await page.keyboard.press("Shift+Tab");
  await expect(options.nth(2)).toBeFocused();
});

// Nghiệm thu P-B06: Space và Enter kích hoạt.
test("activates components with Space and Enter", async ({ page }) => {
  await openCatalog(page);
  const count = page.getByTestId("button-count");
  const resume = entry(page, "Button").getByRole("button", {
    name: "Viết tiếp",
  });
  await resume.focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Space");
  await expect(count).toHaveText("Đã bấm 2 lần");
  // Nút chỉ biểu tượng có tên truy cập và chú giải.
  const icon = entry(page, "Button").getByRole("button", {
    name: "Tìm kiếm",
    exact: true,
  });
  await expect(icon.last()).toHaveAttribute("title", "Tìm kiếm");
  // Nút đang chạy giữ focus nhưng bỏ qua lần bấm.
  const busy = entry(page, "Button").getByRole("button", {
    name: "Đang tạo nháp",
  });
  await expect(busy).toHaveAttribute("aria-busy", "true");
  await busy.focus();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Space");
  await expect(count).toHaveText("Đã bấm 2 lần");

  const toggle = entry(page, "Switch").getByRole("switch").first();
  await toggle.focus();
  await page.keyboard.press("Space");
  await expect(toggle).toHaveAttribute("aria-checked", "true");
  await page.keyboard.press("Enter");
  await expect(toggle).toHaveAttribute("aria-checked", "false");

  const box = entry(page, "Checkbox").getByRole("checkbox").first();
  await box.focus();
  await page.keyboard.press("Space");
  await expect(box).toBeChecked();
  // Quyết định Q3 (06/12): ô chọn theo vai trò ARIA chỉ nhận Space, Enter không đổi.
  await page.keyboard.press("Enter");
  await expect(box).toBeChecked();
  await page.keyboard.press("Space");
  await expect(box).not.toBeChecked();

  const options = entry(page, "SelectableList").getByRole("option");
  await options.nth(0).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByTestId("list-opened")).toHaveText(
    "Đã mở: Lá thư gấp tư",
  );
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Space");
  await expect(page.getByTestId("list-opened")).toHaveText(
    "Đã mở: Cầu Bến Gió",
  );
});

// Tỷ lệ tương phản WCAG giữa hai màu CSS đã tính.
function contrastOf(a, b) {
  const luminance = (color) => {
    const [r, g, bl] = color.match(/[\d.]+/g).map(Number);
    const channel = (value) => {
      const c = value / 255;
      return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    };
    return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(bl);
  };
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

// Các loại phần tử nhận focus của thành phần cơ bản.
const FOCUSABLE = [
  ["Button", "button"],
  ["TextField", "input"],
  ["Checkbox", "input"],
  ["Switch", '[role="switch"]'],
  ["SelectableList", '[role="option"][tabindex="0"]'],
  ["Tabs", '[role="tab"][tabindex="0"]'],
  ["Tabs", '[role="tabpanel"]'],
];

// Đo viền của phần tử ở trạng thái :focus-visible ép qua DevTools, không dựa vào cửa sổ trình duyệt
// đang có focus (CI chạy song song nên trang có thể "inactive"); việc Tab tới được kiểm ở bộ thử Tab.
// Hồi quy B06-1: mỗi lần thử tìm lại phần tử đang hiển thị qua locator và đánh dấu mới, không giữ
// ID DevTools cũ; số đo đọc trên chính phần tử đã ép, phần tử bị thay giữa chừng thì đo lại.
const MEASURE = `function () {
  const style = getComputedStyle(this);
  const ring = {
    style: style.outlineStyle,
    width: parseFloat(style.outlineWidth),
    color: style.outlineColor,
  };
  const probe = document.createElement("span");
  document.body.append(probe);
  probe.style.color = "var(--color-bg)";
  const bg = getComputedStyle(probe).color;
  probe.style.color = "var(--color-paper)";
  const paper = getComputedStyle(probe).color;
  probe.remove();
  this.removeAttribute("data-ring");
  return { ...ring, bg, paper, connected: this.isConnected };
}`;

async function focusRing(page, client, target) {
  const ATTEMPTS = 3;
  for (let attempt = 1; attempt <= ATTEMPTS; attempt += 1) {
    const mark = `ring-${attempt}`;
    let nodeId = 0;
    try {
      await target.evaluate(
        (element, value) => element.setAttribute("data-ring", value),
        mark,
      );
      await client.send("DOM.getDocument", { depth: 0 });
      const { result } = await client.send("Runtime.evaluate", {
        expression: `document.querySelector('[data-ring="${mark}"]')`,
      });
      ({ nodeId } = await client.send("DOM.requestNode", {
        objectId: result.objectId,
      }));
      await client.send("CSS.forcePseudoState", {
        nodeId,
        forcedPseudoClasses: ["focus", "focus-visible"],
      });
      const { result: measured } = await client.send("Runtime.callFunctionOn", {
        objectId: result.objectId,
        functionDeclaration: MEASURE,
        returnByValue: true,
      });
      if (measured.value.connected) return measured.value;
    } catch (error) {
      if (attempt === ATTEMPTS) throw error;
    } finally {
      // Phần tử đã bị thay thì trạng thái ép mất cùng nó: lỗi dọn ở đây không ảnh hưởng số đo.
      if (nodeId !== 0)
        await client
          .send("CSS.forcePseudoState", { nodeId, forcedPseudoClasses: [] })
          .catch(() => {});
    }
  }
  throw new Error("focus ring target re-rendered on every attempt");
}

async function devtools(page) {
  const client = await page.context().newCDPSession(page);
  await client.send("DOM.enable");
  await client.send("CSS.enable");
  return client;
}

// Nghiệm thu P-B06: vòng focus thấy rõ ở cả 4 chủ đề (viền ≥ 2 px, tương phản ≥ 3 : 1 với nền).
for (const scheme of ["light", "dark"]) {
  for (const theme of THEMES) {
    // `sang` thử khi máy tối: ở máy sáng nó luôn trùng `sys` (P-B90).
    if (theme === "sang" && scheme === "light") continue;
    if (scheme === "dark" && theme !== "sys" && theme !== "sang") continue;
    test(
      `shows a visible focus ring in ${theme} (${scheme} system)`,
      { tag: theme === "sang" ? [] : "@lap" },
      async ({ page }) => {
        await page.emulateMedia({ colorScheme: scheme });
        await openCatalog(page);
        await page.evaluate((value) => {
          document.documentElement.dataset.chuDe = value;
        }, theme);
        const client = await devtools(page);
        for (const [name, selector] of FOCUSABLE) {
          const target = entry(page, name).locator(selector).first();
          const ring = await focusRing(page, client, target);
          expect(ring.style, `${name} ${selector}`).toBe("solid");
          expect(ring.width).toBeGreaterThanOrEqual(2);
          expect(contrastOf(ring.color, ring.bg)).toBeGreaterThanOrEqual(3);
          expect(contrastOf(ring.color, ring.paper)).toBeGreaterThanOrEqual(3);
        }
      },
    );
  }
}

// Ngoài miền (tương phản cao của Windows): chỉ cần không mất focus và không mất chữ.
test("keeps focus ring and labels in forced colors", async ({ page }) => {
  await page.emulateMedia({ forcedColors: "active" });
  await openCatalog(page);
  const toggle = entry(page, "Switch").getByRole("switch").first();
  const ring = await focusRing(page, await devtools(page), toggle);
  expect(ring.style).not.toBe("none");
  await expect(toggle).toContainText("Theo dõi hành trình viết");
});

// Nghiệm thu P-B06 và quyết định Q2 (06/12): nhận một AppError, hiện theo `hien` của loi.toml,
// câu mặc định theo khóa `loi.<code>` (Hợp đồng giao tiếp §4), nơi gọi ghi đè bằng câu theo ngữ cảnh.
// Mức `dialog` chưa có hộp thoại (P-B07): tạm hiện thành cảnh báo dạng banner.
test("routes each AppError by loi.toml, dialog as a temporary banner", async ({
  page,
}) => {
  await openCatalog(page);
  const sample = (code) =>
    entry(page, "ErrorState").locator(`[data-error-sample="${code}"]`);
  for (const code of [
    "input.invalid",
    "vault.read_only",
    "db.busy",
    "vault.not_found",
  ]) {
    await expect(
      sample(code).locator("[data-presentation]"),
      code,
    ).toHaveAttribute("data-presentation", PRESENTATION[code]);
  }
  // Bốn cách hiện của danh mục đều có ví dụ.
  expect(
    new Set(
      await entry(page, "ErrorState")
        .locator("[data-presentation]")
        .evaluateAll((nodes) =>
          nodes.map((node) => node.getAttribute("data-presentation")),
        ),
    ),
  ).toEqual(new Set(["inline", "banner", "toast", "dialog"]));

  // Câu mặc định lấy từ khóa loi.<code>.
  await expect(sample("input.invalid").getByRole("alert")).toHaveText(
    "Có thông tin chưa hợp lệ. Xem lại các trường được đánh dấu.",
  );
  // Câu theo ngữ cảnh của nơi gọi thắng câu mặc định.
  await expect(sample("vault.read_only").getByRole("alert")).toContainText(
    "Kho đang mở chỉ đọc.",
  );
  // Thử lại chỉ hiện khi mã cho phép thử lại (db.busy có retry = true).
  await expect(sample("db.busy").getByRole("status")).toContainText(
    "Chưa lưu được.",
  );
  await expect(
    sample("db.busy").getByRole("button", { name: "Thử lại" }),
  ).toBeVisible();
  await expect(
    sample("vault.read_only").getByRole("button", { name: "Thử lại" }),
  ).toHaveCount(0);
  await expect(
    sample("vault.read_only").getByRole("button", { name: "Xem chi tiết" }),
  ).toBeVisible();
  // Mức dialog: một cảnh báo thấy được, chưa có hộp thoại.
  await expect(sample("vault.not_found").getByRole("alert")).toContainText(
    "Không tìm thấy thư mục kho.",
  );
  await expect(sample("vault.not_found").getByRole("dialog")).toHaveCount(0);

  // MHT-03: mã ngoài danh mục coi là internal.bug, không tin cờ retry của giá trị lạ.
  await expect(
    sample("outside").locator("[data-presentation]"),
  ).toHaveAttribute("data-presentation", PRESENTATION["internal.bug"]);
  await expect(sample("outside").getByRole("alert")).toContainText(
    "Lilikan gặp lỗi ngoài dự kiến.",
  );
  await expect(
    sample("outside").getByRole("button", { name: "Thử lại" }),
  ).toHaveCount(0);
});

// Nghiệm thu P-B06: mọi chữ qua t(); không thiếu khóa, không thiếu tham số khi dựng catalog.
test("renders basic components without missing i18n keys", async ({ page }) => {
  const warnings = await openCatalog(page);
  await entry(page, "SelectableList").getByRole("option").first().click();
  expect(warnings.filter((text) => text.startsWith("missing i18n"))).toEqual(
    [],
  );
});

// Khóa của phiếu nằm liền một khối `ui.basic.*`, xếp theo chữ (quy ước mã §5).
test("keeps ui.basic keys in one sorted block", async () => {
  const messages = JSON.parse(
    await readFile(new URL("../src/lib/i18n/vi.json", import.meta.url), "utf8"),
  );
  const keys = Object.keys(messages);
  const block = keys.filter((key) => key.startsWith("ui.basic."));
  expect(block.length).toBeGreaterThan(0);
  const start = keys.indexOf(block[0]);
  expect(keys.slice(start, start + block.length)).toEqual(block);
  expect(block).toEqual([...block].sort());
});

// Cửa sổ hẹp: thành phần không tràn ngang khỏi khung ví dụ.
test("fits basic components in a narrow window", async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await openCatalog(page);
  for (const name of [
    "Button",
    "Checkbox",
    "EmptyState",
    "ErrorState",
    "LoadingState",
    "SelectableList",
    "Switch",
    "Tabs",
    "TextField",
  ]) {
    const overflow = await entry(page, name).evaluate(
      (element) => element.scrollWidth - element.clientWidth,
    );
    expect(overflow, name).toBeLessThanOrEqual(0);
  }
});

// Hồi quy B06-1: catalog dựng lại giữa lúc đo (Vite cập nhật nóng khi bộ thử khác tạo tệp catalog).
// Bất biến: đo đúng phần tử đang hiển thị; phần tử bị thay giữa chừng không làm hỏng phép đo
// hay bước dọn; số đo lấy từ đúng phần tử đã ép trạng thái.
test("measures the focus ring when the catalog re-renders mid-measure", async ({
  page,
}) => {
  await openCatalog(page);
  // Lần đầu trang đọc kiểu đã tính của nút, thay nút bằng bản sao như khi Svelte dựng lại.
  await page.evaluate((selector) => {
    const original = window.getComputedStyle;
    let replaced = false;
    window.getComputedStyle = (element, pseudo) => {
      const style = original.call(window, element, pseudo);
      if (
        !replaced &&
        element instanceof Element &&
        element.matches(selector)
      ) {
        replaced = true;
        element.replaceWith(element.cloneNode(true));
      }
      return style;
    };
  }, '[data-catalog-entry="Button"] button');
  const ring = await focusRing(
    page,
    await devtools(page),
    entry(page, "Button").locator("button").first(),
  );
  expect(ring.style).toBe("solid");
  expect(ring.width).toBeGreaterThanOrEqual(2);
});

// Quyết định Q4 (06/12): tab đang chọn biến mất thì Tabs chọn tab kề (bên phải, hết thì bên trái),
// cập nhật bind:selected và chuyển focus nếu focus đang trong Tabs.
test("selects the neighbour tab when the selected tab is closed", async ({
  page,
}) => {
  await openCatalog(page);
  const tabs = entry(page, "Tabs").getByRole("tab");
  const bound = page.getByTestId("tabs-selected");
  await tabs.nth(0).focus();
  await page.keyboard.press("ArrowRight");
  await expect(bound).toHaveText("Đang chọn: wiki");
  // Đóng khi focus ở trong Tabs: chọn tab bên phải và focus theo.
  await page.keyboard.press("Delete");
  await expect(tabs).toHaveCount(2);
  await expect(tabs.nth(1)).toHaveAttribute("aria-selected", "true");
  await expect(tabs.nth(1)).toBeFocused();
  await expect(bound).toHaveText("Đang chọn: long");
  await expect(entry(page, "Tabs").getByRole("tabpanel")).toContainText(
    "Nhãn tab dài",
  );
  // Tab cuối đóng khi focus ở ngoài: chọn tab bên trái, focus ở nguyên chỗ.
  const close = entry(page, "Tabs").getByRole("button", {
    name: "Đóng tab đang chọn",
  });
  await close.click();
  await expect(tabs).toHaveCount(1);
  await expect(tabs.nth(0)).toHaveAttribute("aria-selected", "true");
  await expect(bound).toHaveText("Đang chọn: chapter");
  await expect(close).toBeFocused();
});

// Quyết định Q4: hết tab thì không có tabpanel và không còn điểm dừng Tab nào trong Tabs.
test("leaves no tab panel or tab stop when every tab is closed", async ({
  page,
}) => {
  await openCatalog(page);
  const close = entry(page, "Tabs").getByRole("button", {
    name: "Đóng tab đang chọn",
  });
  for (let count = 0; count < 3; count += 1) await close.click();
  await expect(entry(page, "Tabs").getByRole("tab")).toHaveCount(0);
  await expect(entry(page, "Tabs").getByRole("tabpanel")).toHaveCount(0);
  await expect(
    entry(page, "Tabs").locator(
      '[role="tablist"] [tabindex], [role="tabpanel"]',
    ),
  ).toHaveCount(0);
  await expect(page.getByTestId("tabs-selected")).toHaveText("Đang chọn:");
});
