// Lưu trữ của Thư viện trên kho đang mở (phiếu P-E20).
import type { FeatureView } from "../../shell/registry";
import { NO_FILTER } from "./archive";
import { openListing } from "./vault-list";
import VaultArchive from "./VaultArchive.svelte";

export default [
  {
    id: "archive",
    place: "library",
    titleKey: "archive.title",
    // Đứng cuối, sau vạch ngăn (B1).
    order: 100,
    component: VaultArchive,
    count: async (app, library_id) =>
      (await openListing(app, { library_id, stories: [] }, NO_FILTER, 1)).total,
  },
] satisfies readonly FeatureView[];
