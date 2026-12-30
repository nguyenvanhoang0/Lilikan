import type { FeatureView } from "../../shell/registry";
import StoryProgress from "./StoryProgress.svelte";

export default [
  {
    id: "progress",
    place: "story",
    titleKey: "progress.title",
    order: 40,
    feature: "lib.pub",
    needsParams: true,
    storyTab: true,
    component: StoryProgress,
  },
] satisfies readonly FeatureView[];
