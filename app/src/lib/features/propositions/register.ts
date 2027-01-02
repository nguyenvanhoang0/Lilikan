// Mệnh đề của một Truyện trên kho thật (phiếu P-E42).
import type { FeatureView } from "../../shell/registry";
import Propositions from "./Propositions.svelte";

export default [
  {
    id: "propositions",
    place: "tab",
    titleKey: "propositions.title",
    order: 74,
    component: Propositions,
    needsStory: true,
    feature: "wiki.prop",
  },
] satisfies readonly FeatureView[];
