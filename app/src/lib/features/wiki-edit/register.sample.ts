import type { FeatureView } from "../../shell/registry";
import WikiEditSample from "./WikiEditSample.svelte";
import WikiNewSample from "./WikiNewSample.svelte";

export default [
  {
    id: "wiki-new-sample",
    place: "tab",
    titleKey: "wiki_edit.new_title",
    order: 311,
    component: WikiNewSample,
  },
  {
    id: "wiki-edit-sample",
    place: "tab",
    titleKey: "wiki_edit.title",
    order: 312,
    component: WikiEditSample,
  },
] satisfies readonly FeatureView[];
