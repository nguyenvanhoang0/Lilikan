// Tab Wiki × Timeline trên dữ liệu mẫu (phiếu P-E24). Phiếu nối lệnh P-E44 chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import FactsTimelineSample from "./FactsTimelineSample.svelte";

export default [
  {
    id: "facts-timeline",
    place: "tab",
    titleKey: "facts_timeline.title",
    order: 76,
    component: FactsTimelineSample,
  },
] satisfies readonly FeatureView[];
