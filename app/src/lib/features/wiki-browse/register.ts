// Danh sách và trang đọc Wiki của kho đang mở.
import type { FeatureView } from "../../shell/registry";
import { counted } from "../../shell/view-count";
import WikiBrowseView from "./WikiBrowseView.svelte";
import WikiNewView from "./WikiNewView.svelte";
import WikiProfileView from "./WikiProfileView.svelte";

export default [
  {
    id: "wiki",
    place: "library",
    titleKey: "wiki_browse.list.title",
    iconPath: "M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3ZM5 17a3 3 0 0 1 3-3h11",
    order: 20,
    component: WikiBrowseView,
    count: async (app) =>
      counted((await app.wikiProfileList({ limit: 1 })).total),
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
