// Màn mẫu của Bộ công cụ (phiếu P-B84). Chạy trên dữ liệu mẫu nên chỉ có ở bản dev.
import type { FeatureView } from "../../shell/registry";
import ToolsetSample from "./ToolsetSample.svelte";

export default [
  {
    id: "toolset-sample",
    place: "story",
    titleKey: "toolset.page.title",
    order: 40,
    component: ToolsetSample,
  },
] satisfies readonly FeatureView[];
