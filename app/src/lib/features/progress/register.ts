import type { FeatureView } from "../../shell/registry";
import StoryProgress from "./StoryProgress.svelte";

export default [
  {
    id: "progress",
    place: "story",
    titleKey: "progress.title",
    order: 30,
    feature: "lib.pub",
    needsParams: true,
    component: StoryProgress,
  },
] satisfies readonly FeatureView[];
