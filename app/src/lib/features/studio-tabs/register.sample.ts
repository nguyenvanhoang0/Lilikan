// Màn mẫu Soạn thảo nhiều tab (phiếu P-B63); chỉ có ở bản dev trên trình duyệt.
import type { FeatureView } from "../../shell/registry";
import StudioSample from "./StudioSample.svelte";

export default [
  {
    id: "studio",
    place: "page",
    titleKey: "studio_tabs.title",
    order: 100,
    component: StudioSample,
  },
] satisfies readonly FeatureView[];
