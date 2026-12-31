// Màn nhập gói và xuất Markdown trên kho đang mở (phiếu P-E28, P-B97).
import type { FeatureView } from "../../shell/registry";
import ExportMarkdownView from "./ExportMarkdownView.svelte";
import ImportPackageView from "./ImportPackageView.svelte";

export default [
  {
    id: "import-package",
    place: "settings",
    titleKey: "transfer.import.title",
    order: 40,
    component: ImportPackageView,
  },
  {
    id: "export-markdown",
    place: "settings",
    titleKey: "transfer.export.title",
    order: 41,
    component: ExportMarkdownView,
  },
] satisfies readonly FeatureView[];
