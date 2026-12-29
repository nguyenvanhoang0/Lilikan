// Vite chỉ dịch tệp khi có trang hỏi tới, nên ca chạy đầu tiên phải trả thời gian dịch mọi màn mẫu. Trên Windows
// của CI việc đó vượt hạn chờ 5 giây, và ca nào rơi vào đầu lượt chia (`--shard`) thì đỏ dù mã đúng.
import { chromium } from "@playwright/test";

const LIMIT_MS = 120_000;

/** @param {import("@playwright/test").FullConfig} config */
export default async function warmUp(config) {
  const { baseURL, launchOptions } = config.projects[0].use;
  const browser = await chromium.launch(launchOptions);
  try {
    const page = await browser.newPage({ baseURL });
    // Tuyến `#/p/…` nạp mọi `register.sample.ts`; chờ mạng lặng để không phụ thuộc tên của màn nào.
    await page.goto("/#/p/demo-library", {
      waitUntil: "networkidle",
      timeout: LIMIT_MS,
    });
  } finally {
    await browser.close();
  }
}
