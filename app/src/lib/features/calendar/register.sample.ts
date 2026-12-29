// Màn Bộ lịch trên dữ liệu mẫu (phiếu P-E22). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import CalendarSample from "./CalendarSample.svelte";

export default [
  {
    id: "calendar",
    place: "tab",
    titleKey: "calendar.title",
    order: 73,
    component: CalendarSample,
  },
] satisfies readonly FeatureView[];
