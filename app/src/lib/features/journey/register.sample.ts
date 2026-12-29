import type { FeatureView } from "../../shell/registry";
import GoalSample from "./GoalSample.svelte";
import JourneySample from "./JourneySample.svelte";

export default [
  {
    id: "journey-sample",
    place: "tab",
    titleKey: "journey.title",
    order: 320,
    component: JourneySample,
  },
  {
    id: "journey-goal-sample",
    place: "page",
    titleKey: "journey.sample.goal_title",
    order: 321,
    component: GoalSample,
  },
] satisfies readonly FeatureView[];
