import type { FeatureView } from "../../shell/registry";
import { counted } from "../../shell/view-count";
import VaultIdeas from "./VaultIdeas.svelte";

export default [
  {
    id: "ideas",
    place: "library",
    titleKey: "ideas.title",
    iconPath:
      "M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3Z",
    order: 30,
    component: VaultIdeas,
    count: async (app) =>
      counted((await app.ideaList({ archived: false, limit: 1 })).total),
  },
] satisfies readonly FeatureView[];
