// Trang Cài đặt trên dữ liệu mẫu (phiếu P-B77). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import SettingsGeneralSample from "./SettingsGeneralSample.svelte";

export default [
  {
    id: "settings-general",
    place: "settings",
    titleKey: "settings_general.title",
    order: 10,
    component: SettingsGeneralSample,
  },
] satisfies readonly FeatureView[];
