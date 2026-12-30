import type { FeatureView } from "../../shell/registry";
import JourneyView from "./JourneyView.svelte";
export default [
  {
    id: "journey",
    place: "tab",
    titleKey: "journey.title",
    order: 320,
    needsStory: true,
    feature: "jour.goal",
    featureScope: "library",
    component: JourneyView,
  },
] satisfies readonly FeatureView[];
