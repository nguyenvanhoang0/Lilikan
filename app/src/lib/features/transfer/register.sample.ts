// Nhập gói và xuất Markdown trên dữ liệu mẫu (phiếu P-B85). Màn thật ở `register.ts` (phiếu P-B97, P-E28); bản mẫu
// giữ các tình huống `?state=`, `?error=`.
import type { FeatureView } from "../../shell/registry";
import ExportMarkdownSample from "./ExportMarkdownSample.svelte";
import ImportPackageSample from "./ImportPackageSample.svelte";

export default [
  {
    id: "import-package-sample",
    place: "settings",
    titleKey: "transfer.import.title",
    order: 40,
    component: ImportPackageSample,
  },
  {
    id: "export-markdown-sample",
    place: "settings",
    titleKey: "transfer.export.title",
    order: 41,
    component: ExportMarkdownSample,
  },
] satisfies readonly FeatureView[];
