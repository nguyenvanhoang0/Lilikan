// Thẻ Viết tiếp và thanh trạng thái trên dữ liệu mẫu (phiếu P-B76). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import ResumeSample from "./ResumeSample.svelte";
import StatusBarSample from "./StatusBarSample.svelte";

export default [
  {
    id: "resume",
    place: "page",
    titleKey: "resume.title",
    order: 10,
    component: ResumeSample,
  },
  {
    id: "status-bar",
    place: "page",
    titleKey: "resume.status.label",
    order: 11,
    component: StatusBarSample,
  },
] satisfies readonly FeatureView[];
