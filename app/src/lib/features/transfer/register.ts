// Màn xuất Markdown trên kho đang mở (phiếu P-B97).
import type { FeatureView } from "../../shell/registry";
import ExportMarkdownView from "./ExportMarkdownView.svelte";

export default [
  {
    id: "export-markdown",
    place: "settings",
    titleKey: "transfer.export.title",
    order: 41,
    component: ExportMarkdownView,
  },
] satisfies readonly FeatureView[];
