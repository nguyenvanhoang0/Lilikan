// nhóm: ui
import { expect, test } from "@playwright/test";
import { borderContrast, SURFACES, THEMES } from "./support/border-contrast.js";

// Viền nút phụ đủ 3:1 ở sáu chủ đề (phiếu P-E55), đo trên trang catalog.
const entry = (page, name) => page.locator(`[data-catalog-entry="${name}"]`);

const secondaryButtons = (page) => ({
  button: entry(page, "Button").getByRole("button", {
    name: "Tạo nháp",
    exact: true,
  }),
  menuButton: entry(page, "Menu").locator("button.trigger:not(.quiet)").first(),
  dropdown: entry(page, "Dropdown").getByRole("combobox").first(),
});

const borderColor = (locator) =>
  locator.evaluate((element) => getComputedStyle(element).borderTopColor);

const cssColor = (page, value) =>
  page.evaluate((input) => {
    const probe = document.createElement("span");
    probe.style.color = input;
    document.body.append(probe);
    const color = getComputedStyle(probe).color;
    probe.remove();
    return color;
  }, value);

async function applyTheme(page, { theme, colorScheme }) {
  await page.emulateMedia({ colorScheme, forcedColors: "none" });
  await page.locator("html").evaluate((root, value) => {
    root.dataset.chuDe = value;
  }, theme);
}

test.beforeEach(async ({ page }) => {
  await page.goto("/#/catalog");
  await expect(entry(page, "Button")).toBeVisible();
});

for (const name of ["button", "menuButton", "dropdown"]) {
  test(`P-E55 keeps the ${name} border at 3:1 on every surface`, async ({
    page,
  }) => {
    const target = secondaryButtons(page)[name];
    for (const mode of THEMES) {
      await applyTheme(page, mode);
      const measured = await borderContrast(target, SURFACES);
      for (const [surface, ratio] of Object.entries(measured)) {
        expect(
          ratio,
          `${mode.theme}/${mode.colorScheme} on ${surface}`,
        ).toBeGreaterThanOrEqual(3);
      }
    }
  });
}

test("P-E55 keeps disabled buttons fainter than enabled ones", async ({
  page,
}) => {
  const { button, dropdown } = secondaryButtons(page);
  const disabled = entry(page, "Button").locator("button:disabled");
  // Catalog chưa có dropdown tắt: tắt ngay trên trang để đo luật `:disabled` thật.
  const disabledDropdown = entry(page, "Dropdown").getByRole("combobox").nth(1);
  await disabledDropdown.evaluate((element) => {
    element.disabled = true;
  });
  for (const mode of THEMES) {
    await applyTheme(page, mode);
    const line = await cssColor(page, "var(--color-line)");
    const where = `${mode.theme}/${mode.colorScheme}`;
    expect(await borderColor(disabled), where).toBe(line);
    expect(await borderColor(disabledDropdown), where).toBe(line);
    expect(await borderColor(button), where).not.toBe(line);
    expect(await borderColor(dropdown), where).not.toBe(line);
  }
});

test("P-E55 leaves the primary border and every border width alone", async ({
  page,
}) => {
  const primary = entry(page, "Button").getByRole("button").first();
  for (const mode of THEMES) {
    await applyTheme(page, mode);
    expect(await borderColor(primary)).toBe(
      await cssColor(page, "var(--color-accent)"),
    );
  }
  await page.emulateMedia({ forcedColors: "active", colorScheme: "light" });
  for (const target of [primary, ...Object.values(secondaryButtons(page))]) {
    await expect(target).toHaveCSS("border-top-width", "1px");
    await expect(target).toHaveCSS("border-top-style", "solid");
  }
});
