// nhóm: text
import { expect, test } from "@playwright/test";
import { readFile } from "node:fs/promises";

// Bộ thử P-B09: `foldVi` khớp `bo_dau.py` trên bo_dau_mau.json, và dropdown lọc, nhảy chữ đầu không phân biệt dấu.

const SAMPLES = new URL(
  "../../docs/phat-trien/sqlite/bo_dau_mau.json",
  import.meta.url,
);

// Nghiệm thu P-B09: mọi ca của bo_dau_mau.json đạt, với đầu vào NFC và NFD (miền hỗ trợ của phiếu).
test("foldVi matches bo_dau.py on every sample case", async ({ page }) => {
  const { phien_ban: version, ca: cases } = JSON.parse(
    await readFile(SAMPLES, "utf8"),
  );
  expect(version).toBe(2);
  expect(cases.length).toBeGreaterThan(0);
  await page.goto("/");
  const results = await page.evaluate(
    async (inputs) => {
      const { foldVi } = await import("/src/lib/text/fold-vi.ts");
      return inputs.map((input) => ({
        nfc: foldVi(input.normalize("NFC")),
        nfd: foldVi(input.normalize("NFD")),
        raw: foldVi(input),
      }));
    },
    cases.map((sample) => sample.vao),
  );
  cases.forEach((sample, index) => {
    const result = results[index];
    expect(result.raw, JSON.stringify(sample.vao)).toBe(sample.bo_dau);
    expect(result.nfc, `NFC ${JSON.stringify(sample.vao)}`).toBe(sample.bo_dau);
    expect(result.nfd, `NFD ${JSON.stringify(sample.vao)}`).toBe(sample.bo_dau);
  });
});

function example(page, name) {
  return page.locator(`[data-example="${name}"]`);
}

// Nghiệm thu P-B09: gõ `chuong` lọc ra `Chương 12`, cả khi chuỗi gõ ở dạng NFD.
test("dropdown filter ignores diacritics", async ({ page }) => {
  await page.goto("/#/catalog");
  const trigger = example(page, "filter").getByRole("combobox", {
    name: "Chương",
    exact: true,
  });
  await trigger.click();
  const listbox = page.locator(
    `#${await trigger.getAttribute("aria-controls")}`,
  );
  await page.keyboard.type("chuong");
  await expect(listbox.getByRole("option")).toHaveCount(12);
  await page.keyboard.type(" 12");
  await expect(listbox.getByRole("option")).toHaveCount(1);
  await expect(listbox.getByRole("option")).toHaveText("Chương 12");
  await page.keyboard.press("Enter");
  await expect(trigger).toContainText("Chương 12");

  await trigger.click();
  await page.keyboard.insertText("Chương 1".normalize("NFD"));
  await expect(listbox.getByRole("option")).toHaveCount(4);
  await page.keyboard.press("Escape");
});

// Nghiệm thu P-B09: nhấn `d` khi dropdown mở nhảy tới mục bắt đầu bằng `Đ` hoặc `D` kế tiếp.
test("dropdown typeahead jumps to Đ and D with the d key", async ({ page }) => {
  await page.goto("/#/catalog");
  const trigger = example(page, "description").getByRole("combobox", {
    name: "Góc nhìn",
  });
  await trigger.focus();
  await page.keyboard.press("Enter");
  const active = () =>
    trigger.evaluate((node) =>
      node.ownerDocument
        .getElementById(node.getAttribute("aria-activedescendant"))
        ?.querySelector("span > span")
        ?.textContent.trim(),
    );
  expect(await active()).toBe("Người kể");
  await page.keyboard.press("d");
  expect(await active()).toBe("Đào");
  await page.keyboard.press("d");
  expect(await active()).toBe("Dũng");
  await page.keyboard.press("d");
  expect(await active()).toBe("Đào");
  await page.keyboard.press("Enter");
  await expect(trigger).toContainText("Đào");
});
