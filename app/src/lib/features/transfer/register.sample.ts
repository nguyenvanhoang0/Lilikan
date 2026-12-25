// Nhập gói và xuất Markdown trên dữ liệu mẫu (phiếu P-B85). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import ExportMarkdownSample from "./ExportMarkdownSample.svelte";
import ImportPackageSample from "./ImportPackageSample.svelte";

export default [
  {
    id: "import-package",
    place: "settings",
    titleKey: "transfer.import.title",
    order: 40,
    component: ImportPackageSample,
  },
  {
    id: "export-markdown",
    place: "settings",
    titleKey: "transfer.export.title",
    order: 41,
    component: ExportMarkdownSample,
  },
] satisfies readonly FeatureView[];
