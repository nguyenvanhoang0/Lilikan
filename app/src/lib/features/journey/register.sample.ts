// Hành trình viết trên dữ liệu mẫu (phiếu P-B72). Phiếu nối lệnh (P-B49, dự kiến) chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import GoalSample from "./GoalSample.svelte";
import JourneySample from "./JourneySample.svelte";

export default [
  {
    id: "journey",
    place: "tab",
    titleKey: "journey.title",
    order: 320,
    component: JourneySample,
  },
  {
    id: "journey-goal",
    place: "page",
    titleKey: "journey.sample.goal_title",
    order: 321,
    component: GoalSample,
  },
] satisfies readonly FeatureView[];
