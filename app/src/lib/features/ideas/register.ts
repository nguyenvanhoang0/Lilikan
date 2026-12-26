import type { FeatureView } from "../../shell/registry";
import VaultIdeas from "./VaultIdeas.svelte";

export default [
  {
    id: "ideas",
    place: "library",
    titleKey: "ideas.title",
    order: 30,
    component: VaultIdeas,
  },
] satisfies readonly FeatureView[];
