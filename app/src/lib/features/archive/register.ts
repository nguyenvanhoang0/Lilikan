// Lưu trữ của Thư viện trên kho đang mở (phiếu P-E20).
import type { FeatureView } from "../../shell/registry";
import VaultArchive from "./VaultArchive.svelte";

export default [
  {
    id: "archive",
    place: "library",
    titleKey: "archive.title",
    order: 60,
    component: VaultArchive,
  },
] satisfies readonly FeatureView[];
