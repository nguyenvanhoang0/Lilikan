import type { FeatureView } from "../../shell/registry";
import JourneyView from "./JourneyView.svelte";
export default [
  {
    id: "journey",
    place: "page",
    titleKey: "journey.title",
    order: 320,
    component: JourneyView,
  },
] satisfies readonly FeatureView[];
