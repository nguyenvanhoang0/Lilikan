import type { FeatureView } from "../../shell/registry";
import { counted } from "../../shell/view-count";
import VaultIdeas from "./VaultIdeas.svelte";

export default [
  {
    id: "ideas",
    place: "library",
    titleKey: "ideas.title",
    order: 30,
    component: VaultIdeas,
    count: async (app) =>
      counted((await app.ideaList({ archived: false, limit: 1 })).total),
  },
] satisfies readonly FeatureView[];
