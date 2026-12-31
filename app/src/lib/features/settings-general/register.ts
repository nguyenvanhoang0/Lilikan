// Thư viện chức năng, mở từ Trợ giúp và Bảng lệnh (phiếu P-F70). Trang Cài đặt thật do vỏ dựng, không qua sổ này.
import type { FeatureView } from "../../shell/registry";
import FeatureLibraryView from "./FeatureLibraryView.svelte";

export default [
  {
    id: "feature-library",
    place: "settings",
    titleKey: "settings_general.features.title",
    order: 90,
    component: FeatureLibraryView,
  },
] satisfies readonly FeatureView[];
