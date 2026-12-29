// Trang Tiến độ trên dữ liệu mẫu (phiếu P-B73). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import ProgressSample from "./ProgressSample.svelte";

export default [
  {
    id: "progress-sample",
    place: "story",
    titleKey: "progress.title",
    order: 30,
    component: ProgressSample,
  },
] satisfies readonly FeatureView[];
