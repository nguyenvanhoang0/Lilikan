// Lưu trữ của Thư viện trên kho đang mở (phiếu P-E20).
import type { FeatureView } from "../../shell/registry";
import { countArchive } from "./vault-list";
import VaultArchive from "./VaultArchive.svelte";

export default [
  {
    id: "archive",
    place: "library",
    titleKey: "archive.title",
    // A0 `EP.arch`; B1 chưa vẽ tab này.
    iconPath: "M3 5h18v4H3zM5 9v10h14V9M10 13h4",
    // Đứng cuối, sau vạch ngăn (B1).
    order: 100,
    component: VaultArchive,
    count: countArchive,
  },
] satisfies readonly FeatureView[];
