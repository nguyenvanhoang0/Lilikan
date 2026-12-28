// Danh sách và trang hồ sơ Wiki trên dữ liệu mẫu (phiếu P-B65). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import WikiBrowseSample from "./WikiBrowseSample.svelte";
import WikiProfileSample from "./WikiProfileSample.svelte";

export default [
  {
    id: "wiki-sample",
    place: "library",
    titleKey: "wiki_browse.list.title",
    order: 20,
    component: WikiBrowseSample,
  },
  {
    id: "wiki-profile-sample",
    place: "page",
    titleKey: "wiki_browse.profile.title",
    order: 20,
    needsParams: true,
    component: WikiProfileSample,
  },
] satisfies readonly FeatureView[];
