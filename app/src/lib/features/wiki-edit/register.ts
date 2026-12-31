// Trang soạn hồ sơ Wiki của kho đang mở (phiếu P-E31).
import type { FeatureView } from "../../shell/registry";
import WikiEditView from "./WikiEditView.svelte";

export default [
  {
    id: "wiki-edit",
    place: "page",
    titleKey: "wiki_edit.title",
    order: 22,
    needsParams: true,
    component: WikiEditView,
  },
] satisfies readonly FeatureView[];
