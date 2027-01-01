// nhóm: ui
import { expect, test } from "@playwright/test";
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  rmdir,
  stat,
  symlink,
  unlink,
  writeFile,
} from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const THEMES = ["sys", "sang", "giay_am", "dark"];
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

// Nghiệm thu P-B02: chữ chính và chữ phụ ≥ 4,5:1 trên nền tương ứng ở cả 4 chủ đề.
for (const scheme of ["light", "dark"]) {
  for (const theme of THEMES) {
    // `giay_am` và `dark` không theo hệ thống; chỉ `sys` cần thử cả hai chế độ Windows.
    // `sang` thử khi máy tối: ở máy sáng nó luôn trùng `sys` (P-B90).
    if (theme === "sang" && scheme === "light") continue;
    if (scheme === "dark" && theme !== "sys" && theme !== "sang") continue;
    test(
      `keeps text contrast at 4.5:1 in ${theme} (${scheme} system)`,
      { tag: theme === "sang" ? [] : "@lap" },
      async ({ page }) => {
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
      },
    );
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
  // Tìm lại `.catalog` ở mỗi lần đọc: trang có thể dựng lại giữa hai lần đo (phiếu P-B08).
  const background = () =>
    page
      .locator(".catalog")
      .evaluate((element) => getComputedStyle(element).backgroundColor);
  const before = await background();

  const themes = page.getByRole("combobox", { name: "Chủ đề" });
  await themes.press("Enter");
  await themes.press("End");
  await themes.press("Enter");
  await page.getByRole("radio", { name: "Phẳng" }).check();

  await expect(root).toHaveAttribute("data-chu-de", "dark");
  await expect(root).toHaveAttribute("data-kieu", "flat");
  await expect.poll(background).not.toBe(before);
  const paperShadow = () =>
    page.evaluate(() =>
      getComputedStyle(document.documentElement)
        .getPropertyValue("--shadow-paper")
        .trim(),
    );
  await expect.poll(paperShadow).toBe("none");
  // Chỉ Bàn nổi còn bóng (A1.2 #120, phiếu P-F01).
  await page.getByRole("radio", { name: "Bàn nổi" }).check();
  await expect.poll(paperShadow).not.toBe("none");
  expect(await page.evaluate(() => window.sameDocument)).toBe(true);
});

const APP_ROOT = fileURLToPath(new URL("../", import.meta.url));

// Chép phần trang cần để dựng app vào thư mục tạm riêng của lượt chạy, ngoài `app/`, gọi body với
// thư mục đó, rồi chỉ xóa thư mục tạm đó, kể cả khi body lỗi (quy ước mã §3, bộ thử chỉ xóa thứ
// nó tạo). Bản sao nằm ngoài `app/` nên tệp ghi vào đó không phát cập nhật nóng tới máy chủ Vite
// chung mà ca khác đang đo, và bộ thử không bao giờ ghi vào `app/src/` (phiếu P-B08).
async function withAppCopy(body) {
  const root = await mkdtemp(join(tmpdir(), "lilikan-catalog-"));
  const modules = join(root, "node_modules");
  try {
    for (const entry of ["index.html", "svelte.config.js", "tsconfig.json"]) {
      await cp(join(APP_ROOT, entry), join(root, entry));
    }
    await cp(join(APP_ROOT, "src"), join(root, "src"), { recursive: true });
    // Dùng chung thư viện đã cài; `junction` để Windows không cần quyền tạo liên kết.
    await symlink(join(APP_ROOT, "node_modules"), modules, "junction");
    return await body(root);
  } finally {
    // Gỡ liên kết trước để bước xóa đệ quy không đi vào `app/node_modules`.
    // Bước chép lỗi trước khi tạo liên kết thì không có gì để gỡ.
    await unlink(modules).catch((error) => {
      if (error.code !== "ENOENT") throw error;
    });
    await rm(root, { recursive: true, force: true });
  }
}

// Chạy máy chủ Vite riêng trên bản sao, cùng cấu hình `vite.config.ts` nhưng cổng do hệ điều hành cấp.
async function withViteServer(root, body) {
  const server = await createServer({
    configFile: join(APP_ROOT, "vite.config.ts"),
    root,
    cacheDir: join(root, ".vite"),
    logLevel: "error",
    server: { port: 0, strictPort: false, fs: { allow: [root, APP_ROOT] } },
  });
  try {
    await server.listen();
    const [url] = server.resolvedUrls?.local ?? [];
    if (url === undefined) throw new Error("isolated vite server has no url");
    return await body(url);
  } finally {
    await server.close();
  }
}

// Tạo một tệp ví dụ catalog trong thư mục tạm riêng dưới `lib/ui` của bản sao (vẫn nằm trong
// glob lib/ui/**), gọi body, rồi chỉ xóa thư mục tạm đó, kể cả khi body lỗi.
async function withCatalogProbe(root, name, body) {
  const folder = await mkdtemp(
    join(root, "src", "lib", "ui", "catalog-probe-"),
  );
  try {
    await writeFile(
      join(folder, `${name}.catalog.svelte`),
      "<p>probe</p>\n",
      "utf8",
    );
    return await body(folder);
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

// Nghiệm thu P-B02: thêm một tệp *.catalog.svelte thì catalog hiện mà không sửa tệp khác.
// Nghiệm thu P-B08: ca này chạy trên máy chủ Vite riêng, không ghi tệp vào `app/src/`.
test("collects a newly added catalog file", async ({ page }) => {
  // Máy chủ riêng dùng bộ đệm mới nên lần tải đầu phải gói lại thư viện, chậm hơn trên Windows.
  test.slow();
  await withAppCopy((root) =>
    withViteServer(root, async (url) => {
      await page.goto(`${url}#/catalog`);
      await expect(page.locator('[data-catalog-entry="Tokens"]')).toBeVisible({
        timeout: 15000,
      });

      await withCatalogProbe(root, "Probe", async () => {
        await expect(async () => {
          await page.reload();
          await expect(
            page.locator('[data-catalog-entry="Probe"]'),
          ).toBeVisible({ timeout: 1000 });
        }).toPass({ timeout: 15000 });
      });
    }),
  );
});

// Hồi quy B02-1 (duyệt vòng 1 PR #26): ví dụ catalog có sẵn trong catalog-probe/ không bị bộ thử xóa.
// Bộ thử này chỉ dọn đúng tệp và thư mục chính nó tạo.
test("keeps catalog examples that existed before the run", async () => {
  await withAppCopy(async (root) => {
    const folder = join(root, "src", "lib", "ui", "catalog-probe");
    const existing = join(folder, "Existing.catalog.svelte");
    const createdFolder = await mkdir(folder, { recursive: true });
    await writeFile(existing, "<p>Existing local catalog example</p>\n", {
      encoding: "utf8",
      flag: "wx",
    });
    try {
      await withCatalogProbe(root, "Probe", async () => {});
      expect(await readFile(existing, "utf8")).toBe(
        "<p>Existing local catalog example</p>\n",
      );
    } finally {
      await rm(existing, { force: true });
      // rmdir chỉ xóa thư mục rỗng: không đụng thứ khác có thể đã nằm trong đó.
      if (createdFolder !== undefined) await rmdir(createdFolder);
    }
  });
});

// Thư mục tạm của lượt chạy bị dọn cả khi bộ thử bên trong lỗi, và nằm ngoài `app/`.
test("removes its own probe folder even when the check fails", async () => {
  let copy = "";
  let folder = "";
  await expect(
    withAppCopy(async (root) => {
      copy = root;
      await withCatalogProbe(root, "Probe", async (created) => {
        folder = created;
        throw new Error("probe check failed");
      });
    }),
  ).rejects.toThrow("probe check failed");
  expect(copy.startsWith(join(tmpdir(), "lilikan-catalog-"))).toBe(true);
  expect(
    folder.startsWith(join(copy, "src", "lib", "ui", "catalog-probe-")),
  ).toBe(true);
  await expect(stat(folder)).rejects.toMatchObject({ code: "ENOENT" });
  await expect(stat(copy)).rejects.toMatchObject({ code: "ENOENT" });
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
      scrollbar: ["thin", "hover", "hide"].map((mode) =>
        t(`catalog.scrollbar.${mode}`),
      ),
      themes: ["nga", "dong_co"].map((theme) => t(`catalog.theme.${theme}`)),
      missing: t("catalog.page.not_a_key"),
      params: t("catalog.tokens.paper_position", { current: 12, total: 31 }),
      partialParams: t("catalog.tokens.paper_position", { current: 3 }),
    };
  });

  expect(result).toEqual({
    present: "Tối",
    scrollbar: ["Gọn", "Hiện khi rê", "Ẩn"],
    themes: ["Ngà", "Đồng cỏ"],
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
