// Máy chủ Vite để tệp thử Node nạp mô-đun TypeScript, Svelte của app (phiếu P-C48, ca 7). Mọi tệp thử dựng qua đây.
// `node --test` chạy nhiều tệp cùng lúc: chung một thư mục đệm thì tệp này gói lại thư viện trong lúc tệp kia đang nạp,
// trên Windows báo `ERR_OUTDATED_OPTIMIZED_DEP`. Vì vậy không gói sẵn thư viện, và mỗi tệp một thư mục đệm.
import { relative } from "node:path";
import { fileURLToPath } from "node:url";
import { createServer } from "vite";

const root = fileURLToPath(new URL("../..", import.meta.url));

// Plugin Svelte luôn thêm `svelte/*` vào danh sách gói sẵn, nên `noDiscovery` chưa đủ để tắt hẳn.
const neverBundle = {
  name: "lilikan-test-never-bundle",
  configResolved({ environments }) {
    for (const { optimizeDeps } of Object.values(environments))
      optimizeDeps.include = [];
  },
};

export function createTestServer() {
  const testFile = relative(root, process.argv[1] ?? "unknown");
  const optimizeDeps = { noDiscovery: true, include: [] };
  return createServer({
    root,
    appType: "custom",
    logLevel: "error",
    server: { middlewareMode: true, hmr: false, ws: false, watch: null },
    cacheDir: `node_modules/.cache/vite-test/${testFile.replaceAll(/[^\w.-]+/g, "-")}`,
    plugins: [neverBundle],
    optimizeDeps,
    ssr: { optimizeDeps },
  });
}
