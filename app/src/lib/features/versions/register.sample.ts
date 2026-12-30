// Màn mẫu của cột Phiên bản và trang so sánh (phiếu P-B82). Chạy trên dữ liệu mẫu nên chỉ có ở bản dev.
import type { FeatureView } from "../../shell/registry";
import VersionCompareSample from "./VersionCompareSample.svelte";
import VersionsSample from "./VersionsSample.svelte";

export default [
  {
    id: "versions-sample",
    place: "tool",
    titleKey: "versions.panel.title",
    order: 60,
    component: VersionsSample,
    iconPath: "M12 7v5l3 2M4 12a8 8 0 1 0 2.5-5.8L4 8.5M4 4v4.5h4.5",
  },
  {
    id: "version-compare-sample",
    place: "page",
    titleKey: "versions.compare.title",
    order: 120,
    component: VersionCompareSample,
  },
] satisfies readonly FeatureView[];
