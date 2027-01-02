// Tab Mệnh đề trên dữ liệu mẫu (phiếu P-E21). Màn trên kho thật ở `register.ts`.
import type { FeatureView } from "../../shell/registry";
import PropositionsSample from "./PropositionsSample.svelte";

export default [
  {
    id: "propositions-sample",
    place: "tab",
    titleKey: "propositions.title",
    order: 74,
    component: PropositionsSample,
  },
] satisfies readonly FeatureView[];
