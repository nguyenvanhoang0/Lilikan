// Tab Mệnh đề trên dữ liệu mẫu (phiếu P-E21). Phiếu nối lệnh P-E42 chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import PropositionsSample from "./PropositionsSample.svelte";

export default [
  {
    id: "propositions",
    place: "tab",
    titleKey: "propositions.title",
    order: 74,
    component: PropositionsSample,
  },
] satisfies readonly FeatureView[];
