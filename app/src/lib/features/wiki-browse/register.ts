// Danh sách và trang đọc Wiki của kho đang mở.
import type { FeatureView } from "../../shell/registry";
import WikiBrowseView from "./WikiBrowseView.svelte";
import WikiNewView from "./WikiNewView.svelte";
import WikiProfileView from "./WikiProfileView.svelte";

export default [
  {
    id: "wiki",
    place: "library",
    titleKey: "wiki_browse.list.title",
    order: 20,
    component: WikiBrowseView,
  },
  {
    id: "wiki-profile",
    place: "page",
    titleKey: "wiki_browse.profile.title",
    order: 20,
    needsParams: true,
    component: WikiProfileView,
  },
  {
    id: "wiki-new",
    place: "page",
    titleKey: "wiki_browse.new.title",
    order: 21,
    component: WikiNewView,
  },
] satisfies readonly FeatureView[];
