#!/usr/bin/env node
// Chụp một màn của app và đo giá trị thật của phần tử, cho lượt đối chiếu với thiết kế (ra-soat-dinh-ky.md).
// Cần app đang chạy: (cd app && pnpm run dev). Chỉ đọc, không đổi gì trong repo.
//
//   node docs/quy-trinh/cong-cu/do_man.mjs '#/p/archive' --anh /tmp/luu-tru.png --do 'main h1' --do 'main li:first-child'
//
//   --bam <bộ chọn>      bấm trước khi chụp, dùng nhiều lần theo thứ tự (cú pháp Playwright, ví dụ 'text=Chương 12')
//   --co 1100x900        cỡ cửa sổ, mặc định 1440x900
//   --chu-de dark        sys, sang, nga, dong_co, giay_am, dark; mặc định sang
//   --truy-van 'vault=read-only'   tham số trước dấu #, để vào tình huống của bộ mẫu
//   --cay                in cây tên cho trình đọc màn hình
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const require = createRequire(fileURLToPath(new URL("../../../app/package.json", import.meta.url)));
const { chromium } = require("@playwright/test");

const args = process.argv.slice(2);
const hash = args.shift();
if (!hash?.startsWith("#")) {
  console.error("Thiếu địa chỉ màn, ví dụ '#/p/archive'");
  process.exit(2);
}
const options = { bam: [], do: [], co: "1440x900", "chu-de": "sang", "truy-van": "", anh: "/tmp/man.png", cay: false };
while (args.length > 0) {
  const name = args.shift().replace(/^--/, "");
  if (!(name in options)) {
    console.error(`Không có tham số --${name}`);
    process.exit(2);
  }
  if (name === "cay") options.cay = true;
  else if (Array.isArray(options[name])) options[name].push(args.shift());
  else options[name] = args.shift();
}

const [width, height] = options.co.split("x").map(Number);
const theme = options["chu-de"];
const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
const page = await browser.newPage({ viewport: { width, height }, colorScheme: theme === "dark" ? "dark" : "light" });
page.setDefaultTimeout(20_000);
page.on("pageerror", (error) => console.log("LỖI TRANG:", error.message));
const query = options["truy-van"] ? `?${options["truy-van"]}` : "";
await page.goto(`http://127.0.0.1:1420/${query}${hash}`, { waitUntil: "networkidle" });
await page.evaluate((value) => (document.documentElement.dataset.chuDe = value), theme);
for (const target of options.bam) await page.locator(target).first().click();
await page.evaluate(() => document.fonts.ready);
await page.waitForTimeout(400);
await page.screenshot({ path: options.anh });
console.log(`Ảnh ${options.anh} · ${options.co} · ${theme} · ${page.url()}`);

const PROPS =
  "display color backgroundColor fontFamily fontSize fontWeight lineHeight padding margin gap borderTop borderRadius boxShadow opacity".split(" ");
for (const target of options.do) {
  const found = page.locator(target);
  const total = await found.count();
  console.log(`\n${target} · ${total} phần tử`);
  if (total === 0) continue;
  const value = await found.first().evaluate((node, names) => {
    const box = node.getBoundingClientRect();
    const style = getComputedStyle(node);
    const round = (number) => Math.round(number * 10) / 10;
    return {
      chu: node.innerText?.slice(0, 80),
      hop: `x ${round(box.x)} · y ${round(box.y)} · rộng ${round(box.width)} · cao ${round(box.height)}`,
      ...Object.fromEntries(names.map((name) => [name, style[name]])),
    };
  }, PROPS);
  for (const [name, content] of Object.entries(value)) console.log(`  ${name}: ${content}`);
}
if (options.cay) console.log("\n" + (await page.locator("body").ariaSnapshot()));
await browser.close();
