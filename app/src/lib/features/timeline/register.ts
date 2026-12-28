// Timeline trên kho thật (phiếu P-E19): `#/p/timeline?story=<ID>` hoặc `?timeline=<ID>`.
import type { FeatureView } from "../../shell/registry";
import Timeline from "./Timeline.svelte";

export default [
  {
    id: "timeline",
    place: "page",
    titleKey: "timeline.title",
    order: 72,
    component: Timeline,
    needsParams: true,
  },
] satisfies readonly FeatureView[];
