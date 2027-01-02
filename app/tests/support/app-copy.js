// Bản sao tạm của giao diện để thử việc thêm một thư mục màn mà không đụng tới cây mã thật (phiếu P-B62).
// Đặt trong `node_modules/.cache`: máy chủ dev của các ca khác không theo dõi chỗ này nên không tự tải lại.
import { cp, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const APP = fileURLToPath(new URL("../..", import.meta.url));

// Đúng những tệp một phiếu màn sẽ thêm: một thư mục trong `features/`, không sửa tệp nào khác. Id màn mẫu trùng
// tên thư mục, như `ideas`, `wiki` của các phiếu sau: chuỗi đó còn trong bản phát hành qua khóa chữ là hợp lệ.
const PROBE_FILES = {
  "vi.json": JSON.stringify({
    "probe.page": "Màn dò",
    "probe.tab": "Tab dò",
    "probe.real": "Nhóm dò",
    "probe.other": "Nhóm dò khác",
    "probe.first": "Trang dò một",
    "probe.second": "Trang dò hai",
    "probe.back": "Về nơi mở màn dò",
  }),
  "register.sample.ts": `import type { FeatureView } from "../../shell/registry";
import Probe from "./Probe.svelte";
import ProbeToast from "./ProbeToast.svelte";
export default [
  { id: "probe", place: "page", titleKey: "probe.page", order: 1, component: Probe },
  { id: "probe-tab", place: "tab", titleKey: "probe.tab", order: 1, component: ProbeToast },
] satisfies readonly FeatureView[];
`,
  "register.ts": `import type { FeatureView } from "../../shell/registry";
import Probe from "./Probe.svelte";
export default [
  { id: "probe-real", place: "library", titleKey: "probe.real", order: 1, component: Probe },
  { id: "probe-other", place: "library", titleKey: "probe.other", order: 2, component: Probe },
  { id: "probe-first", place: "page", titleKey: "probe.first", order: 3, component: Probe },
  { id: "probe-second", place: "page", titleKey: "probe.second", order: 4, component: Probe },
] satisfies readonly FeatureView[];
`,
  "Probe.svelte": `<script lang="ts">
  import { t } from "../../i18n/translate";
  import type { FeatureViewProps } from "../../shell/registry";
  let { params, onback }: FeatureViewProps = $props();
</script>
<div data-probe>{params.get("note") ?? "probe"}</div>
<button onclick={onback}>{t("probe.back")}</button>
`,
  // Giữ Toast lại sau khi ẩn để lộ lần gọi thừa của \`onundo\`, \`ondismiss\`.
  "ProbeToast.svelte": `<script lang="ts">
  import Toast from "../../shell/Toast.svelte";
  let undone = $state(0);
  let dismissed = $state(0);
</script>
<output data-undone>{undone}</output>
<output data-dismissed>{dismissed}</output>
<Toast message="probe" onundo={() => (undone += 1)} ondismiss={() => (dismissed += 1)} />
`,
};

export async function copyAppWithProbe() {
  const cache = path.join(APP, "node_modules", ".cache");
  await mkdir(cache, { recursive: true });
  const root = await mkdtemp(path.join(cache, "app-copy-"));
  for (const entry of [
    "src",
    "public",
    "index.html",
    "package.json",
    "svelte.config.js",
    "tsconfig.json",
    "vite.config.ts",
  ]) {
    await cp(path.join(APP, entry), path.join(root, entry), {
      recursive: true,
    });
  }
  const folder = path.join(root, "src/lib/features/probe");
  await mkdir(folder, { recursive: true });
  for (const [name, content] of Object.entries(PROBE_FILES)) {
    await writeFile(path.join(folder, name), content);
  }
  return {
    root,
    remove: () => rm(root, { recursive: true, force: true, maxRetries: 5 }),
  };
}
