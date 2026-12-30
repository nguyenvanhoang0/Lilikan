// Cột Phiên bản trên kho thật (phiếu P-E25), trên ray của Soạn thảo.
import type { FeatureView } from "../../shell/registry";
import LiveVersionsPanel from "./LiveVersionsPanel.svelte";

export default [
  {
    id: "versions",
    place: "tool",
    titleKey: "versions.panel.title",
    order: 60,
    component: LiveVersionsPanel,
    iconPath: "M12 7v5l3 2M4 12a8 8 0 1 0 2.5-5.8L4 8.5M4 4v4.5h4.5",
    // Chỉ chạy trên ray của Soạn thảo, mở riêng thì không có nơi đang viết.
    needsParams: true,
  },
] satisfies readonly FeatureView[];
