// Tab Timeline trên dữ liệu mẫu (phiếu P-B70). Màn thật ở `register.ts`.
import type { FeatureView } from "../../shell/registry";
import TimelineSample from "./TimelineSample.svelte";

export default [
  {
    id: "timeline-sample",
    place: "tab",
    titleKey: "timeline.title",
    order: 72,
    component: TimelineSample,
  },
] satisfies readonly FeatureView[];
