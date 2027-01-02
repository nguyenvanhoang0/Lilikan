// nhóm: ui
import { expect, test } from "@playwright/test";

// Bộ thử của lớp phủ và bộ chọn (phiếu P-B07), chạy trên trang catalog.

const NARROW = { width: 760, height: 600 };

// Khung của phần tử phải nằm trọn trong cửa sổ hiện tại.
async function expectInsideViewport(page, locator) {
  const box = await locator.boundingBox();
  const viewport = page.viewportSize();
  expect(box).not.toBeNull();
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.y).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(viewport.width);
  expect(box.y + box.height).toBeLessThanOrEqual(viewport.height);
}

function example(page, name) {
  return page.locator(`[data-example="${name}"]`);
}

// Nghiệm thu P-B07: lớp đặt vị trí nổi lật lên khi sát mép dưới, kẹp vào lề khi sát mép phải.
test("places floating layers inside the window and flips near edges", async ({
  page,
}) => {
  await page.goto("/");
  const result = await page.evaluate(async () => {
    const { placeFloating, pointBox } =
      await import("/src/lib/ui/overlay/placement.ts");
    const options = { gap: 4, margin: 8 };
    const viewport = { width: 760, height: 600 };
    const anchor = { top: 100, left: 100, width: 120, height: 32 };
    return {
      below: placeFloating(
        anchor,
        { width: 240, height: 200 },
        viewport,
        options,
      ),
      above: placeFloating(
        { ...anchor, top: 520 },
        { width: 240, height: 200 },
        viewport,
        options,
      ),
      rightEdge: placeFloating(
        { ...anchor, left: 700, width: 40 },
        { width: 240, height: 100 },
        viewport,
        options,
      ),
      tooWide: placeFloating(
        anchor,
        { width: 900, height: 100 },
        viewport,
        options,
      ),
      tooTall: placeFloating(
        { ...anchor, top: 280 },
        { width: 240, height: 900 },
        viewport,
        options,
      ),
      point: placeFloating(
        pointBox(750, 590),
        { width: 240, height: 200 },
        viewport,
        options,
      ),
    };
  });

  expect(result.below).toMatchObject({ side: "below", top: 136, left: 100 });
  expect(result.above).toMatchObject({ side: "above", top: 316, left: 100 });
  // Sát mép phải: canh theo mép phải của neo (740 − 240).
  expect(result.rightEdge).toMatchObject({ side: "below", left: 500 });
  expect(result.tooWide).toMatchObject({ left: 8, maxWidth: 744 });
  // Không chỗ nào đủ cao: chọn phía rộng hơn và giới hạn chiều cao để cuộn.
  expect(result.tooTall).toMatchObject({ side: "below", maxHeight: 276 });
  expect(result.point).toMatchObject({ side: "above", left: 510, top: 386 });
});

// Nghiệm thu P-B07: dropdown — mũi tên chọn, gõ chữ nhảy tới mục, Esc đóng không đổi giá trị.
test("dropdown moves with arrows, jumps by initial and keeps value on Escape", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const section = example(page, "right");
  const trigger = section.getByRole("combobox", { name: "Sắp xếp" });
  const listbox = page.locator(
    `#${await trigger.getAttribute("aria-controls")}`,
  );
  const value = section.getByTestId("sort-value");
  await expect(value).toHaveText("Đang chọn: Thứ tự truyện");

  await trigger.focus();
  await page.keyboard.press("ArrowDown");
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await expect(listbox).toBeVisible();
  const active = () =>
    trigger.evaluate((node) =>
      node.ownerDocument
        .getElementById(node.getAttribute("aria-activedescendant"))
        ?.textContent.trim(),
    );
  expect(await active()).toBe("Thứ tự truyện");
  await page.keyboard.press("ArrowDown");
  expect(await active()).toBe("Tên A–Z");

  await page.keyboard.press("Escape");
  await expect(listbox).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(value).toHaveText("Đang chọn: Thứ tự truyện");

  // "s" nhảy tới "Sửa gần nhất", bấm lại nhảy tiếp "Số chữ".
  await page.keyboard.press("Enter");
  await page.keyboard.press("s");
  expect(await active()).toBe("Sửa gần nhất");
  await page.keyboard.press("s");
  expect(await active()).toBe("Số chữ");
  await page.keyboard.press("Enter");
  await expect(listbox).toBeHidden();
  await expect(trigger).toBeFocused();
  await expect(value).toHaveText("Đang chọn: Số chữ");
  await expect(trigger).toContainText("Số chữ");

  // Chuột: bấm một mục thì chọn và đóng.
  await trigger.click();
  await listbox.getByRole("option", { name: "Tên A–Z" }).click();
  await expect(value).toHaveText("Đang chọn: Tên A–Z");
});

// Nghiệm thu P-B07: trên 7 lựa chọn có ô lọc; gõ để lọc, mũi tên, Enter chọn.
test("dropdown with more than seven options filters as you type", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const trigger = example(page, "filter").getByRole("combobox", {
    name: "Chương",
    exact: true,
  });
  await trigger.click();
  const filter = page.getByRole("combobox", { name: "Lọc Chương" });
  await expect(filter).toBeFocused();
  // Tìm theo aria-controls: catalog P-B06 cũng có một danh sách tên "Chương".
  const listbox = page.locator(
    `#${await trigger.getAttribute("aria-controls")}`,
  );
  await expect(listbox.getByRole("option")).toHaveCount(12);

  await page.keyboard.type("1");
  await expect(listbox.getByRole("option")).toHaveCount(4);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(trigger).toBeFocused();
  await expect(trigger).toContainText("Chương 10");

  await trigger.click();
  await page.keyboard.type("99");
  await expect(listbox).toContainText("Không có lựa chọn khớp");
  await page.keyboard.press("Escape");
  await expect(trigger).toContainText("Chương 10");
});

// Nghiệm thu P-B07: dialog — focus vào trong khi mở, Tab không thoát, Esc đóng, trả focus về nút mở.
test("dialog traps focus, closes on Escape and returns focus", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const opener = page.getByRole("button", { name: "Xóa 3 cảnh…" });
  await opener.click();
  const dialog = page.getByRole("dialog", { name: "Xóa 3 cảnh?" });
  await expect(dialog).toBeVisible();
  const focusInside = () =>
    dialog.evaluate((node) => node.contains(node.ownerDocument.activeElement));
  expect(await focusInside()).toBe(true);

  for (let step = 0; step < 6; step += 1) {
    await page.keyboard.press("Tab");
    expect(await focusInside()).toBe(true);
  }
  for (let step = 0; step < 6; step += 1) {
    await page.keyboard.press("Shift+Tab");
    expect(await focusInside()).toBe(true);
  }

  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(opener).toBeFocused();
  await expect(page.getByTestId("dialog-action")).toHaveText(
    "Thao tác vừa rồi: Đã hủy",
  );

  // Nút trong chân dialog cũng trả focus về nút mở.
  await opener.click();
  await dialog.getByRole("button", { name: "Xóa 3 cảnh" }).click();
  await expect(dialog).toBeHidden();
  await expect(opener).toBeFocused();
  await expect(page.getByTestId("dialog-action")).toHaveText(
    "Thao tác vừa rồi: Đã xóa 3 cảnh",
  );
});

// Sự kiện `close` gốc đến sau khi hộp đã đóng: mở lại trước lúc đó thì hộp mới vẫn mở (TL 24/12).
test("a late close event keeps a dialog that was reopened", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const opener = page.getByRole("button", { name: "Xóa 3 cảnh…" });
  await opener.click();
  const dialog = page.getByRole("dialog", { name: "Xóa 3 cảnh?" });
  await expect(dialog).toBeVisible();

  const closedTwice = await opener.evaluate(async (button) => {
    const node = button.ownerDocument.querySelector("dialog[open]");
    const late = new Promise((done) =>
      node.addEventListener("close", () => setTimeout(done), { once: true }),
    );
    node.querySelector("button.close").click();
    // Chỉ nhường microtask, nên `close` chưa kịp chạy khi hộp mở lại.
    while (node.open) await Promise.resolve();
    button.click();
    await late;
    return !node.open;
  });
  expect(closedTwice).toBe(false);
  await expect(dialog).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(opener).toBeFocused();
});

// Helper dựng thành phần lớp phủ thật bằng đúng runtime Svelte của Vite để thử các tổ hợp không có sẵn ở catalog.
async function loadOverlayRuntime(page) {
  return page.evaluate(async () => {
    const source = await (
      await fetch("/src/lib/ui/overlay/MenuList.svelte")
    ).text();
    const runtime = (name) =>
      source.match(
        new RegExp(`from "(/node_modules/[^"]*/${name}\\.js[^"]*)"`),
      )[1];
    window.__overlayRuntime = {
      svelte: await import(runtime("svelte")),
      client: await import(runtime("svelte_internal_client")),
    };
  });
}

// Nghiệm thu P-B94: focus đã sang nút khác trước khi sự kiện `close` trễ tới thì ở lại nút đó.
test("a late close event leaves focus where it moved after closing", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const opener = page.getByRole("button", { name: "Xóa 3 cảnh…" });
  const other = page.getByRole("button", { name: "Đổi tên Chương…" });
  await opener.click();
  const dialog = page.getByRole("dialog", { name: "Xóa 3 cảnh?" });
  await expect(dialog).toBeVisible();

  const stayedOnOther = await page.evaluate(async () => {
    const node = document.querySelector("dialog[open]");
    const otherButton = [...document.querySelectorAll("button")].find(
      (button) => button.textContent.trim() === "Đổi tên Chương…",
    );
    const late = new Promise((done) =>
      node.addEventListener("close", () => setTimeout(done), { once: true }),
    );
    node.querySelector("button.close").click();
    while (node.open) await Promise.resolve();
    otherButton.focus();
    await late;
    return document.activeElement === otherButton;
  });
  expect(stayedOnOther).toBe(true);
  await expect(other).toBeFocused();
});

// Nghiệm thu P-B94: nếu focus rơi về `body` trước khi `close` tới thì vẫn trả về nơi mở.
test("a late close event restores focus when focus fell back to body", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const opener = page.getByRole("button", { name: "Xóa 3 cảnh…" });
  await opener.click();
  const dialog = page.getByRole("dialog", { name: "Xóa 3 cảnh?" });
  await expect(dialog).toBeVisible();

  const returnedToOpener = await opener.evaluate(async (button) => {
    const node = document.querySelector("dialog[open]");
    const late = new Promise((done) =>
      node.addEventListener("close", () => setTimeout(done), { once: true }),
    );
    node.querySelector("button.close").click();
    while (node.open) await Promise.resolve();
    document.activeElement?.blur?.();
    await late;
    return document.activeElement === button;
  });
  expect(returnedToOpener).toBe(true);
  await expect(opener).toBeFocused();
});

// Nghiệm thu P-B94: hộp thoại mở từ một hộp khác thì đóng (Esc, ×, chân hộp) trả focus về đúng nút ở hộp ngoài.
test("a dialog opened from another dialog returns focus to the outer button", async ({
  page,
}) => {
  await page.goto("/");
  await loadOverlayRuntime(page);
  await page.evaluate(async () => {
    const { mount, flushSync, createRawSnippet } =
      window.__overlayRuntime.svelte;
    const { proxy } = window.__overlayRuntime.client;
    const { default: Dialog } =
      await import("/src/lib/ui/overlay/Dialog.svelte");
    const host = document.createElement("div");
    document.body.append(host);

    const outerProps = proxy({
      open: false,
      title: "Hộp ngoài",
      children: createRawSnippet(() => ({
        render: () =>
          '<div><button type="button" id="inner-opener">Mở hộp trong</button><button type="button" id="outer-other">Nút khác</button></div>',
        setup: (node) => {
          const innerOpener = node.querySelector("#inner-opener");
          innerOpener.addEventListener("click", () => {
            innerProps.open = true;
            flushSync();
          });
        },
      })),
    });
    const innerProps = proxy({
      open: false,
      title: "Hộp trong",
      children: createRawSnippet(() => ({
        render: () => "<p>Nội dung hộp trong</p>",
      })),
      footer: createRawSnippet(() => ({
        render: () => '<button type="button" id="inner-done">Xong</button>',
        setup: (node) => {
          node.addEventListener("click", () => {
            innerProps.open = false;
            flushSync();
          });
        },
      })),
    });

    const opener = document.createElement("button");
    opener.id = "outer-opener";
    opener.type = "button";
    opener.textContent = "Mở hộp ngoài";
    opener.addEventListener("click", () => {
      outerProps.open = true;
      flushSync();
    });
    host.append(opener);
    mount(Dialog, { target: host, props: outerProps });
    mount(Dialog, { target: host, props: innerProps });
  });

  const outerOpener = page.locator("#outer-opener");
  const outer = page.getByRole("dialog", { name: "Hộp ngoài" });
  const innerOpener = page.locator("#inner-opener");
  const outerOther = page.locator("#outer-other");
  const inner = page.getByRole("dialog", { name: "Hộp trong" });

  await outerOpener.click();
  await expect(outer).toBeVisible();

  // Esc
  await innerOpener.click();
  await expect(inner).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(inner).toBeHidden();
  await expect(outer).toBeVisible();
  await expect(innerOpener).toBeFocused();

  // Nút ×
  await innerOpener.click();
  await inner.locator("button.close").click();
  await expect(inner).toBeHidden();
  await expect(outer).toBeVisible();
  await expect(innerOpener).toBeFocused();

  // Nút trong chân hộp
  await innerOpener.click();
  await page.locator("#inner-done").click();
  await expect(inner).toBeHidden();
  await expect(outer).toBeVisible();
  await expect(innerOpener).toBeFocused();

  // Đóng rồi chuyển ngay sang nút khác ở hộp ngoài trước khi `close` trễ tới
  await innerOpener.click();
  const stayedOnOther = await page.evaluate(async () => {
    const dialogs = [...document.querySelectorAll("dialog[open]")];
    const top = dialogs[dialogs.length - 1];
    const other = document.querySelector("#outer-other");
    const late = new Promise((done) =>
      top.addEventListener("close", () => setTimeout(done), { once: true }),
    );
    top.querySelector("button.close").click();
    while (top.open) await Promise.resolve();
    other.focus();
    await late;
    return document.activeElement === other;
  });
  expect(stayedOnOther).toBe(true);
  await expect(outerOther).toBeFocused();
});

// Dựng khung xem ảnh với một ảnh mà máy chủ chưa trả, cạnh nút mở và một nút khác.
async function openPendingImage(page) {
  let answer;
  const answered = new Promise((resolve) => (answer = resolve));
  await page.route("**/pending-image.svg", async (route) => {
    await answered;
    // Khung đã đóng thì trình duyệt có thể đã bỏ lượt tải.
    await route
      .fulfill({
        contentType: "image/svg+xml",
        body: "<svg xmlns='http://www.w3.org/2000/svg' width='4000' height='1000'/>",
      })
      .catch(() => undefined);
  });
  await page.goto("/");
  await loadOverlayRuntime(page);
  await page.evaluate(async () => {
    const { mount, flushSync, createRawSnippet } =
      window.__overlayRuntime.svelte;
    const { proxy } = window.__overlayRuntime.client;
    const { default: ImageViewer } =
      await import("/src/lib/ui/overlay/ImageViewer.svelte");
    const host = document.createElement("div");
    host.innerHTML =
      '<button type="button" id="viewer-opener">Xem ảnh lớn</button><button type="button" id="viewer-other">Nút khác</button>';
    document.body.append(host);
    const props = proxy({
      open: false,
      label: "Ảnh lớn",
      children: createRawSnippet(() => ({
        render: () => '<img src="/pending-image.svg" alt="Ảnh đang tải">',
      })),
    });
    host.querySelector("#viewer-opener").addEventListener("click", () => {
      props.open = true;
      flushSync();
    });
    mount(ImageViewer, { target: host, props });
  });
  const requested = page.waitForRequest("**/pending-image.svg");
  await page.locator("#viewer-opener").click();
  await requested;
  await expect(page.getByRole("dialog", { name: "Ảnh lớn" })).toBeVisible();
  expect(
    await page.evaluate(
      () => document.querySelector("dialog[open] img").complete,
    ),
  ).toBe(false);
  return answer;
}

// Nghiệm thu P-C34 ca 4: ảnh lớn chưa tải xong thì khung vẫn đóng ngay, ảnh về sau không làm gì thêm.
for (const [name, close] of [
  ["Escape", (page) => page.keyboard.press("Escape")],
  [
    "the close button",
    (page) =>
      page
        .getByRole("dialog", { name: "Ảnh lớn" })
        .getByRole("button", { name: "Đóng" })
        .click(),
  ],
]) {
  test(`${name} closes the image viewer while its image is still loading`, async ({
    page,
  }) => {
    const answer = await openPendingImage(page);
    await close(page);
    const image = page.locator('img[src="/pending-image.svg"]');
    await expect(page.locator("dialog[open]")).toHaveCount(0);
    await expect(image).toHaveCount(0);
    await expect(page.locator("#viewer-opener")).toBeFocused();
    answer();
    await page.unrouteAll({ behavior: "wait" });
    await expect(page.locator("dialog[open]")).toHaveCount(0);
    await expect(image).toHaveCount(0);
    await expect(page.locator("#viewer-opener")).toBeFocused();
  });
}

// Nghiệm thu P-C34 ca 4: như trên, focus đã sang nút khác trước sự kiện `close` trễ thì ở lại nút đó (P-B94).
test("a late close event of a loading image viewer leaves focus where it moved", async ({
  page,
}) => {
  const answer = await openPendingImage(page);
  const stayedOnOther = await page.evaluate(async () => {
    const node = document.querySelector("dialog[open]");
    const other = document.querySelector("#viewer-other");
    const late = new Promise((done) =>
      node.addEventListener("close", () => setTimeout(done), { once: true }),
    );
    node.querySelector(".bar button").click();
    while (node.open) await Promise.resolve();
    other.focus();
    await late;
    return document.activeElement === other;
  });
  expect(stayedOnOther).toBe(true);
  answer();
  await page.unrouteAll({ behavior: "wait" });
  await expect(page.locator("#viewer-other")).toBeFocused();
});

// Dropdown trong dialog: Esc đầu đóng dropdown, Esc sau mới đóng dialog.
test("Escape inside a dropdown in a dialog closes only the dropdown", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  await page.getByRole("button", { name: "Đổi tên Chương…" }).click();
  const dialog = page.getByRole("dialog", { name: "Đổi tên Chương" });
  const trigger = dialog.getByRole("combobox", { name: "Sắp xếp" });
  await trigger.click();
  const listbox = dialog.getByRole("listbox");
  await expect(listbox).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(listbox).toBeHidden();
  await expect(dialog).toBeVisible();
  await expect(trigger).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
});

// Nghiệm thu P-B07: menu nút — mũi tên, gõ chữ, Esc đóng không chọn, chọn trả focus về nút.
test("menu button navigates with arrows and initials, Escape selects nothing", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const button = page.getByRole("button", { name: "Thêm lệnh" });
  const chosen = page.getByTestId("menu-chosen");
  await button.focus();
  await page.keyboard.press("Enter");
  const menu = page.getByRole("menu", { name: "Thêm lệnh" });
  await expect(menu).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: "Đổi tên" })).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(menu.getByRole("menuitem", { name: /Nhân bản/ })).toBeFocused();
  await page.keyboard.press("End");
  await expect(menu.getByRole("menuitem", { name: "Xóa" })).toBeFocused();
  // Mục "Lưu trữ" bị tắt: ↑ bỏ qua nó.
  await page.keyboard.press("ArrowUp");
  await expect(
    menu.getByRole("menuitem", { name: "Dời sang Quyển khác" }),
  ).toBeFocused();
  await page.keyboard.press("n");
  await expect(menu.getByRole("menuitem", { name: /Nhân bản/ })).toBeFocused();

  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(button).toBeFocused();
  await expect(chosen).toHaveText("");

  await page.keyboard.press("ArrowUp");
  await expect(menu.getByRole("menuitem", { name: "Xóa" })).toBeFocused();
  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  await expect(menu).toBeHidden();
  await expect(button).toBeFocused();
  await expect(chosen).toHaveText("Đã chọn: Đổi tên");
});

// Nghiệm thu P-B07: menu ngữ cảnh mở bằng chuột phải và Shift+F10, Esc đóng trả focus về hàng.
test("context menu opens at the pointer and from the keyboard", async ({
  page,
}) => {
  await page.goto("/#/catalog");
  const row = page.locator('[data-row="bridge"]');
  const menu = page.getByRole("menu", { name: "Chương trong Quyển 2" });

  await row.click({ button: "right", position: { x: 40, y: 10 } });
  await expect(menu).toBeVisible();
  const rowBox = await row.boundingBox();
  const menuBox = await menu.boundingBox();
  expect(Math.abs(menuBox.x - (rowBox.x + 40))).toBeLessThanOrEqual(8);
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(row).toBeFocused();

  await page.keyboard.press("Shift+F10");
  await expect(menu).toBeVisible();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(menu).toBeHidden();
  await expect(row).toBeFocused();
  await expect(page.getByTestId("menu-chosen")).toContainText(
    "Đã chọn “Nhân bản” cho",
  );
  await expect(page.getByTestId("menu-chosen")).toContainText("Cầu Bến Gió");

  // Bấm chuột ra ngoài đóng menu.
  await row.click({ button: "right" });
  await expect(menu).toBeVisible();
  await page.mouse.click(1, 1);
  await expect(menu).toBeHidden();
});

// Nghiệm thu P-B07: lớp nổi không tràn khỏi cửa sổ hẹp 760 px, kể cả khi neo sát mép dưới.
test("overlays stay inside a 760 px window", async ({ page }) => {
  await page.setViewportSize(NARROW);
  await page.goto("/#/catalog");

  for (const name of ["right", "filter", "description"]) {
    const trigger = example(page, name).getByRole("combobox").first();
    // Đưa nút xuống sát mép dưới để lớp nổi phải lật lên.
    await trigger.evaluate((node) =>
      node.scrollIntoView({ block: "end", inline: "nearest" }),
    );
    await trigger.click();
    const listbox = page.locator(
      `#${await trigger.getAttribute("aria-controls")}`,
    );
    await expect(listbox).toBeVisible();
    await expectInsideViewport(page, page.locator(":popover-open"));
    await page.keyboard.press("Escape");
  }

  const more = page.getByRole("button", { name: "Thêm lệnh" });
  await more.evaluate((node) => node.scrollIntoView({ block: "end" }));
  await more.click();
  await expectInsideViewport(
    page,
    page.getByRole("menu", { name: "Thêm lệnh" }),
  );
  await page.keyboard.press("Escape");

  // Chuột phải sát góc dưới phải của cửa sổ.
  const row = page.locator('[data-row="wind"]');
  await row.evaluate((node) => node.scrollIntoView({ block: "end" }));
  const box = await row.boundingBox();
  await page.mouse.click(box.x + box.width - 2, box.y + box.height - 2, {
    button: "right",
  });
  await expectInsideViewport(
    page,
    page.getByRole("menu", { name: "Chương trong Quyển 2" }),
  );
  await page.keyboard.press("Escape");

  await page.getByRole("button", { name: "Đổi tên Chương…" }).click();
  await expectInsideViewport(
    page,
    page.getByRole("dialog", { name: "Đổi tên Chương" }),
  );
});

// ---- Hồi quy duyệt vòng 1 PR #47 (lỗi Chặn B07-1…B07-4). ----

// Hồi quy B07-1: bất biến "Enter/Space chỉ kích hoạt mục đang nhận focus thật"
// và "mục bị tắt không bao giờ kích hoạt".
for (const key of ["Enter", " "]) {
  test(`menu ignores ${key === " " ? "Space" : key} on a disabled item focused by mouse`, async ({
    page,
  }) => {
    await page.goto("/#/catalog");
    const button = page.getByRole("button", { name: "Thêm lệnh" });
    await button.focus();
    await page.keyboard.press("Enter");
    const menu = page.getByRole("menu", { name: "Thêm lệnh" });
    await page.keyboard.press("End");
    await expect(menu.getByRole("menuitem", { name: "Xóa" })).toBeFocused();
    // Bấm chuột thật vào giữa mục (Playwright không cho click() vào mục aria-disabled).
    const archive = await menu
      .getByRole("menuitem", { name: "Lưu trữ" })
      .boundingBox();
    await page.mouse.click(
      archive.x + archive.width / 2,
      archive.y + archive.height / 2,
    );
    await page.keyboard.press(key);
    await expect(page.getByTestId("menu-chosen")).toHaveText("");
    await expect(menu).toBeVisible();
  });
}

// Nghiệm thu P-B94: menu nút mọi mục đều mờ vẫn focus được để đi bằng phím, không kích hoạt, và đóng bằng Esc/Tab.
test("all-disabled menu button navigates, ignores activation and closes on Escape and Tab", async ({
  page,
}) => {
  await page.goto("/");
  await loadOverlayRuntime(page);
  await page.evaluate(async () => {
    const { mount } = window.__overlayRuntime.svelte;
    const { default: MenuButton } =
      await import("/src/lib/ui/overlay/MenuButton.svelte");
    const host = document.createElement("div");
    document.body.append(host);
    window.__selectedMenuItems = [];
    mount(MenuButton, {
      target: host,
      props: {
        label: "Lệnh chương mờ",
        items: [
          { id: "rename", label: "Đổi tên", disabled: true },
          { id: "duplicate", label: "Nhân bản", disabled: true },
          { id: "delete", label: "Xóa", disabled: true },
        ],
        onselect: (id) => window.__selectedMenuItems.push(id),
      },
    });
  });

  const button = page.getByRole("button", { name: "Lệnh chương mờ" });
  const menu = page.getByRole("menu", { name: "Lệnh chương mờ" });
  await button.focus();
  await page.keyboard.press("Enter");
  await expect(menu).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: "Đổi tên" })).toBeFocused();

  await page.keyboard.press("ArrowDown");
  await expect(menu.getByRole("menuitem", { name: "Nhân bản" })).toBeFocused();
  await page.keyboard.press("End");
  await expect(menu.getByRole("menuitem", { name: "Xóa" })).toBeFocused();
  await page.keyboard.press("Home");
  await expect(menu.getByRole("menuitem", { name: "Đổi tên" })).toBeFocused();
  await page.keyboard.press("n");
  await expect(menu.getByRole("menuitem", { name: "Nhân bản" })).toBeFocused();

  await page.keyboard.press("Enter");
  await page.keyboard.press(" ");
  const box = await menu
    .getByRole("menuitem", { name: "Nhân bản" })
    .boundingBox();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  expect(await page.evaluate(() => window.__selectedMenuItems)).toEqual([]);
  await expect(menu).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(button).toBeFocused();

  await page.keyboard.press("ArrowUp");
  await expect(menu).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: "Xóa" })).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(menu).toBeHidden();
});

// Nghiệm thu P-B94: menu ngữ cảnh mọi mục đều mờ đóng được bằng Esc và trả focus về hàng.
test("all-disabled context menu closes on Escape", async ({ page }) => {
  await page.goto("/");
  await loadOverlayRuntime(page);
  await page.evaluate(async () => {
    const { mount, flushSync } = window.__overlayRuntime.svelte;
    const { proxy } = window.__overlayRuntime.client;
    const { default: ContextMenu } =
      await import("/src/lib/ui/overlay/ContextMenu.svelte");
    const host = document.createElement("div");
    const row = document.createElement("button");
    row.id = "disabled-menu-row";
    row.type = "button";
    row.textContent = "Chương chỉ đọc";
    host.append(row);
    document.body.append(host);
    const props = proxy({
      target: host,
      label: "Lệnh ngữ cảnh mờ",
      items: [
        { id: "confirm", label: "Xác nhận", disabled: true },
        { id: "revoke", label: "Thu hồi", disabled: true },
      ],
      onselect: () => {},
    });
    mount(ContextMenu, { target: host, props });
    flushSync();
  });

  const row = page.locator("#disabled-menu-row");
  const menu = page.getByRole("menu", { name: "Lệnh ngữ cảnh mờ" });
  await row.focus();
  await page.keyboard.press("Shift+F10");
  await expect(menu).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: "Xác nhận" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(row).toBeFocused();
});

// Hồi quy B07-2: bất biến "phím đang được bộ gõ xử lý (isComposing) không được lớp phủ xử lý".
test("Enter that commits an IME composition does not choose an option", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await page.goto("/#/catalog");
  const trigger = example(page, "filter").getByRole("combobox", {
    name: "Chương",
    exact: true,
  });
  await trigger.click();
  const filter = page.getByRole("combobox", { name: "Lọc Chương" });
  await expect(filter).toBeFocused();
  const client = await page.context().newCDPSession(page);
  await client.send("Input.imeSetComposition", {
    text: "Ch",
    selectionStart: 2,
    selectionEnd: 2,
  });
  await page.keyboard.press("Enter");
  await expect(filter).toBeVisible();
  await expect(trigger).toContainText("Chương 12");
});

test("Escape that cancels an IME composition keeps the dialog open", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await page.goto("/#/catalog");
  await page.getByRole("button", { name: "Đổi tên Chương…" }).click();
  const dialog = page.getByRole("dialog", { name: "Đổi tên Chương" });
  await dialog.getByRole("textbox", { name: "Tên Chương" }).focus();
  const client = await page.context().newCDPSession(page);
  await client.send("Input.imeSetComposition", {
    text: "Ch",
    selectionStart: 2,
    selectionEnd: 2,
  });
  await page.keyboard.press("Escape");
  await expect(dialog).toBeVisible();
});

// Hồi quy B07-3: bất biến "lớp nổi luôn nằm trong cửa sổ", kể cả khi neo đã ra ngoài cửa sổ.
test("placement stays inside the window when the anchor is outside it", async ({
  page,
}) => {
  await page.goto("/");
  const result = await page.evaluate(async () => {
    const { placeFloating } = await import("/src/lib/ui/overlay/placement.ts");
    const options = { gap: 4, margin: 8 };
    const viewport = { width: 760, height: 600 };
    const size = { width: 240, height: 160 };
    return [
      placeFloating(
        { top: -38, left: 100, width: 120, height: 32 },
        size,
        viewport,
        options,
      ),
      placeFloating(
        { top: 640, left: 100, width: 120, height: 32 },
        size,
        viewport,
        options,
      ),
    ];
  });
  for (const placement of result) {
    const height = Math.min(160, placement.maxHeight);
    expect(placement.top).toBeGreaterThanOrEqual(8);
    expect(placement.top + height).toBeLessThanOrEqual(592);
  }
});

test("open dropdown stays inside the window after scrolling past its anchor", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await page.goto("/#/catalog");
  const trigger = example(page, "right").getByRole("combobox", {
    name: "Sắp xếp",
  });
  await trigger.evaluate((node) => node.scrollIntoView({ block: "center" }));
  await trigger.click();
  await page.mouse.move(5, 300);
  await page.mouse.wheel(0, 500);
  await expect(async () => {
    const anchor = await trigger.boundingBox();
    expect(anchor.y + anchor.height).toBeLessThan(0);
  }).toPass();
  const popover = page.locator(":popover-open");
  if ((await popover.count()) > 0) await expectInsideViewport(page, popover);
});

// Hồi quy B07-4: bất biến "lớp nổi còn mở thì Esc luôn đóng và giữ giá trị"
// và "đóng do bấm vùng không nhận focus thì focus về nút mở; đích nhận focus thì giữ ở đích".
test("Escape still closes a dropdown after clicking its padding", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await page.goto("/#/catalog");
  const trigger = example(page, "right").getByRole("combobox", {
    name: "Sắp xếp",
  });
  await trigger.click();
  const popover = page.locator(":popover-open");
  const box = await popover.boundingBox();
  await page.mouse.click(box.x + 2, box.y + 2);
  await page.keyboard.press("Escape");
  await expect(popover).toHaveCount(0);
  await expect(trigger).toBeFocused();
  await expect(example(page, "right").getByTestId("sort-value")).toHaveText(
    "Đang chọn: Thứ tự truyện",
  );
});

test("clicking empty space outside returns focus to the opener", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await page.goto("/#/catalog");
  const chapter = example(page, "filter").getByRole("combobox", {
    name: "Chương",
    exact: true,
  });
  await chapter.evaluate((node) => node.scrollIntoView({ block: "center" }));
  await chapter.click();
  await page.mouse.click(5, 300);
  await expect(page.locator(":popover-open")).toHaveCount(0);
  await expect(chapter).toBeFocused();

  const more = page.getByRole("button", { name: "Thêm lệnh" });
  await more.evaluate((node) => node.scrollIntoView({ block: "center" }));
  await more.click();
  await expect(page.getByRole("menu", { name: "Thêm lệnh" })).toBeVisible();
  await page.mouse.click(5, 300);
  await expect(page.getByRole("menu")).toHaveCount(0);
  await expect(more).toBeFocused();

  // Đích bấm nhận focus được thì focus ở lại đích.
  await more.click();
  const other = page.locator('[data-row="letter"]');
  await other.click();
  await expect(other).toBeFocused();
});

// ---- Hồi quy duyệt vòng 2 PR #47 (lỗi Chặn B07-5). ----

// Mở dropdown "Chương" (12 mục) ở giữa cửa sổ hẹp; lớp nổi thấp hơn nội dung nên phải cuộn trong.
async function openChapterDropdown(page) {
  await page.setViewportSize(NARROW);
  await page.goto("/#/catalog");
  const trigger = example(page, "filter").getByRole("combobox", {
    name: "Chương",
    exact: true,
  });
  await trigger.evaluate((node) => node.scrollIntoView({ block: "center" }));
  await trigger.click();
  const popover = page.locator(":popover-open");
  await expect(popover).toBeVisible();
  return { trigger, popover };
}

// Hồi quy B07-5: bất biến "mục đang trỏ bằng phím luôn nằm trong vùng nhìn thấy của lớp nổi".
test("arrow keys keep the active option visible inside a scrolling dropdown", async ({
  page,
}) => {
  const { trigger, popover } = await openChapterDropdown(page);
  const filter = page.getByRole("combobox", { name: "Lọc Chương" });
  // Ô lọc giữ Home/End cho con trỏ chữ, nên đi bằng mũi tên: lên tới Chương 1 rồi xuống lại Chương 11.
  const keys = [...Array(11).fill("ArrowUp"), ...Array(10).fill("ArrowDown")];
  for (const key of keys) {
    await page.keyboard.press(key);
    await expect(async () => {
      const id = await filter.getAttribute("aria-activedescendant");
      const option = await page.locator(`#${id}`).boundingBox();
      const frame = await popover.boundingBox();
      expect(option.y).toBeGreaterThanOrEqual(frame.y);
      expect(option.y + option.height).toBeLessThanOrEqual(
        frame.y + frame.height,
      );
    }).toPass({ timeout: 2000 });
  }
  await page.keyboard.press("Enter");
  await expect(trigger).toContainText("Chương 11");
});

// Hồi quy B07-5: bất biến "cuộn bên trong lớp nổi giữ vị trí; chỉ cuộn khung cha hay đổi cỡ mới đặt lại vị trí".
test("wheel scrolling inside a dropdown keeps its scroll position", async ({
  page,
}) => {
  const { popover } = await openChapterDropdown(page);
  const box = await popover.boundingBox();
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.wheel(0, 200);
  await expect(async () => {
    expect(await popover.evaluate((node) => node.scrollTop)).toBeGreaterThan(0);
  }).toPass({ timeout: 2000 });
  await expect(popover).toBeVisible();
});

// ---- Hồi quy duyệt vòng 3 PR #47 (B07-5 còn lại; hướng chủ dự án chốt 06/12). ----
// Bất biến lớp nổi: (1) đang mở thì không tháo giới hạn chiều cao của phần tử cuộn;
// (2) sau mọi lần đặt lại vị trí, mục đang trỏ nằm trong vùng nhìn thấy;
// (3) scrollTop chỉ đổi do người dùng hoặc bước (2).

// Mục do ô lọc trỏ tới nằm trọn trong khung lớp nổi.
async function expectActiveOptionVisible(page, popover) {
  const filter = page.getByRole("combobox", { name: "Lọc Chương" });
  const id = await filter.getAttribute("aria-activedescendant");
  const option = await page.locator(`#${id}`).boundingBox();
  const frame = await popover.boundingBox();
  expect(option.y).toBeGreaterThanOrEqual(frame.y);
  expect(option.y + option.height).toBeLessThanOrEqual(frame.y + frame.height);
}

const REPOSITIONS = {
  // Đổi chiều cao cửa sổ 1 px.
  "a window resize": async (page) =>
    page.setViewportSize({ width: 760, height: 601 }),
  // Cuộn trang 24 px tại một điểm ngoài lớp nổi.
  "a parent scroll": async (page) => {
    await page.mouse.move(743, 300);
    await page.mouse.wheel(0, 24);
  },
};

for (const [name, reposition] of Object.entries(REPOSITIONS)) {
  test(`keeps the active option visible after ${name}`, async ({ page }) => {
    const { trigger, popover } = await openChapterDropdown(page);
    await page.keyboard.press("ArrowUp");
    await expectActiveOptionVisible(page, popover);
    const before = await popover.boundingBox();
    await reposition(page);
    // Chờ lớp nổi được đặt lại (khung đổi), rồi kiểm ngay, không chờ mục tự hiện lại.
    await expect(async () => {
      const after = await popover.boundingBox();
      expect(after).not.toEqual(before);
    }).toPass({ timeout: 2000 });
    await expectActiveOptionVisible(page, popover);
    await page.keyboard.press("Enter");
    await expect(trigger).toContainText("Chương 11");
  });
}
