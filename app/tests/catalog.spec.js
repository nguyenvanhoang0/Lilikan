import { expect, test } from "@playwright/test";
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  rmdir,
  stat,
  writeFile,
} from "node:fs/promises";
import { fileURLToPath } from "node:url";

const THEMES = ["sys", "giay_am", "dark"];
const LAYOUT_STYLES = ["paper", "floating", "flat"];

// Đọc màu đã tính của một biến token và trả tỷ lệ tương phản WCAG giữa hai biến.
async function contrast(page, foreground, background) {
  return page.evaluate(
    ([fg, bg]) => {
      const probe = document.createElement("span");
      document.body.append(probe);
      const read = (name) => {
        probe.style.color = `var(${name})`;
        const [r, g, b] = getComputedStyle(probe)
          .color.match(/[\d.]+/g)
          .map(Number);
        const channel = (value) => {
          const c = value / 255;
          return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
        };
        return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
      };
      const a = read(fg);
      const b = read(bg);
      probe.remove();
      return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    },
    [foreground, background],
  );
}

// Nghiệm thu P-B02: chữ chính và chữ phụ ≥ 4,5:1 trên nền tương ứng ở cả 3 chủ đề.
for (const scheme of ["light", "dark"]) {
  for (const theme of THEMES) {
    // `giay_am` và `dark` không theo hệ thống; chỉ `sys` cần thử cả hai chế độ Windows.
    if (scheme === "dark" && theme !== "sys") continue;
    test(`keeps text contrast at 4.5:1 in ${theme} (${scheme} system)`, async ({
      page,
    }) => {
      await page.emulateMedia({ colorScheme: scheme });
      await page.goto("/#/catalog");
      for (const layoutStyle of LAYOUT_STYLES) {
        await page.evaluate(
          ([chuDe, kieu]) => {
            document.documentElement.dataset.chuDe = chuDe;
            document.documentElement.dataset.kieu = kieu;
          },
          [theme, layoutStyle],
        );
        const pairs = [
          ["--color-text", "--color-bg"],
          ["--color-text", "--color-paper"],
          ["--color-text-muted", "--color-bg"],
          ["--color-text-muted", "--color-paper"],
          ["--color-on-accent", "--color-accent"],
          ["--color-error", "--color-bg"],
          ["--color-error", "--color-error-bg"],
          ["--color-warm", "--color-bg"],
        ];
        for (const [fg, bg] of pairs) {
          const ratio = await contrast(page, fg, bg);
          expect(
            ratio,
            `${fg} on ${bg} (${layoutStyle})`,
          ).toBeGreaterThanOrEqual(4.5);
        }
      }
    });
  }
}

// Nghiệm thu P-B02: đổi chủ đề, kiểu trình bày trên catalog áp ngay, không tải lại.
test("applies theme and layout style changes without reloading", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "light" });
  await page.goto("/#/catalog");
  await page.evaluate(() => {
    window.sameDocument = true;
  });
  const root = page.locator("html");
  await expect(root).toHaveAttribute("data-chu-de", "sys");
  await expect(root).toHaveAttribute("data-kieu", "paper");
  const background = () =>
    page.evaluate(
      () =>
        getComputedStyle(document.querySelector(".catalog")).backgroundColor,
    );
  const before = await background();

  await page.getByRole("radio", { name: "Tối" }).check();
  await page.getByRole("radio", { name: "Phẳng" }).check();

  await expect(root).toHaveAttribute("data-chu-de", "dark");
  await expect(root).toHaveAttribute("data-kieu", "flat");
  expect(await background()).not.toBe(before);
  expect(
    await page.evaluate(() =>
      getComputedStyle(document.documentElement)
        .getPropertyValue("--shadow-paper")
        .trim(),
    ),
  ).toBe("none");
  expect(await page.evaluate(() => window.sameDocument)).toBe(true);
});

const UI_ROOT = fileURLToPath(new URL("../src/lib/ui/", import.meta.url));

// Tạo một tệp ví dụ catalog trong thư mục tạm riêng của lượt chạy (vẫn nằm trong glob lib/ui/**),
// gọi body, rồi chỉ xóa thư mục tạm đó, kể cả khi body lỗi (quy ước mã §3, bộ thử chỉ xóa thứ nó tạo).
async function withCatalogProbe(name, body) {
  const folder = await mkdtemp(`${UI_ROOT}catalog-probe-`);
  try {
    await writeFile(
      `${folder}/${name}.catalog.svelte`,
      "<p>probe</p>\n",
      "utf8",
    );
    return await body(folder);
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

// Nghiệm thu P-B02: thêm một tệp *.catalog.svelte thì catalog hiện mà không sửa tệp khác.
test("collects a newly added catalog file", async ({ page }) => {
  await page.goto("/#/catalog");
  await expect(page.locator('[data-catalog-entry="Tokens"]')).toBeVisible();

  await withCatalogProbe("Probe", async () => {
    await expect(async () => {
      await page.reload();
      await expect(page.locator('[data-catalog-entry="Probe"]')).toBeVisible({
        timeout: 1000,
      });
    }).toPass({ timeout: 15000 });
  });
});

// Hồi quy B02-1 (duyệt vòng 1 PR #26): ví dụ catalog có sẵn trong catalog-probe/ không bị bộ thử xóa.
// Bộ thử này chỉ dọn đúng tệp và thư mục chính nó tạo.
test("keeps catalog examples that existed before the run", async () => {
  const folder = `${UI_ROOT}catalog-probe/`;
  const existing = `${folder}Existing.catalog.svelte`;
  const createdFolder = await mkdir(folder, { recursive: true });
  await writeFile(existing, "<p>Existing local catalog example</p>\n", {
    encoding: "utf8",
    flag: "wx",
  });
  try {
    await withCatalogProbe("Probe", async () => {});
    expect(await readFile(existing, "utf8")).toBe(
      "<p>Existing local catalog example</p>\n",
    );
  } finally {
    await rm(existing, { force: true });
    // rmdir chỉ xóa thư mục rỗng: không đụng thứ khác có thể đã nằm trong đó.
    if (createdFolder !== undefined) await rmdir(createdFolder);
  }
});

// Thư mục tạm của lượt chạy bị dọn cả khi bộ thử bên trong lỗi.
test("removes its own probe folder even when the check fails", async () => {
  let folder = "";
  await expect(
    withCatalogProbe("Probe", async (created) => {
      folder = created;
      throw new Error("probe check failed");
    }),
  ).rejects.toThrow("probe check failed");
  expect(folder.startsWith(`${UI_ROOT}catalog-probe-`)).toBe(true);
  await expect(stat(folder)).rejects.toMatchObject({ code: "ENOENT" });
});

// Nghiệm thu P-B02: bộ thử t() cho khóa có, khóa thiếu và tham số.
test("translates present keys, falls back on missing keys and fills params", async ({
  page,
}) => {
  const warnings = [];
  page.on("console", (message) => {
    if (message.type() === "warning") warnings.push(message.text());
  });
  await page.goto("/");

  const result = await page.evaluate(async () => {
    const { t } = await import("/src/lib/i18n/translate.ts");
    return {
      present: t("ui.theme.dark"),
      missing: t("catalog.page.not_a_key"),
      params: t("catalog.tokens.paper_position", { current: 12, total: 31 }),
      partialParams: t("catalog.tokens.paper_position", { current: 3 }),
    };
  });

  expect(result).toEqual({
    present: "Tối",
    missing: "catalog.page.not_a_key",
    params: "12 / 31 chương",
    partialParams: "3 / {total} chương",
  });
  expect(warnings).toContain("missing i18n key: catalog.page.not_a_key");
  expect(warnings).toContain(
    "missing i18n param: total in catalog.tokens.paper_position",
  );
  // Tham số đủ thì không cảnh báo.
  expect(
    warnings.filter((text) => text.startsWith("missing i18n param: current")),
  ).toEqual([]);
});
