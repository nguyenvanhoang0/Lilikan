// Giờ của cảnh và trục thời gian thế giới trên dữ liệu mẫu (phiếu P-E23). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import WorldTimeSample from "./WorldTimeSample.svelte";

export default [
  {
    id: "world-time",
    place: "tab",
    titleKey: "world_time.title",
    order: 73,
    component: WorldTimeSample,
  },
] satisfies readonly FeatureView[];
