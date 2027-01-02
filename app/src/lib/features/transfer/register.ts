// Màn nhập gói, nhập bản thảo và xuất Markdown trên kho đang mở (phiếu P-E28, P-F66, P-B97).
import type { FeatureView } from "../../shell/registry";
import ExportMarkdownView from "./ExportMarkdownView.svelte";
import ImportManuscriptView from "./ImportManuscriptView.svelte";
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
  {
    id: "import-manuscript",
    place: "settings",
    titleKey: "transfer.manuscript.title",
    order: 42,
    component: ImportManuscriptView,
  },
] satisfies readonly FeatureView[];
