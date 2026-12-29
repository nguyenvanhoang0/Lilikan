// Tab Quan hệ của hồ sơ trên dữ liệu mẫu (phiếu P-E37). Phiếu nối lệnh P-E38 chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import RelationsSample from "./RelationsSample.svelte";

export default [
  {
    id: "relations",
    place: "tab",
    titleKey: "relations.title",
    order: 77,
    needsParams: true,
    component: RelationsSample,
  },
] satisfies readonly FeatureView[];
