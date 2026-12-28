import type { FeatureView } from "../../shell/registry";
import Timelines from "./Timelines.svelte";

export default [
  {
    id: "timelines",
    place: "library",
    titleKey: "scene_forms.timelines.title",
    order: 70,
    component: Timelines,
  },
] satisfies readonly FeatureView[];
