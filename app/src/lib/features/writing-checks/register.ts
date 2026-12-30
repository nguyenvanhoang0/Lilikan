// Cột Kiểm tra trên bản văn thật (phiếu P-E27), trên ray của Soạn thảo.
import type { FeatureView } from "../../shell/registry";
import LiveWritingChecks from "./LiveWritingChecks.svelte";

export default [
  {
    id: "writing-checks",
    place: "tool",
    titleKey: "writing_checks.title",
    order: 40,
    component: LiveWritingChecks,
    iconPath: "M4 6h9M4 12h6M4 18h6M13 16l3 3 5-6",
    // Chỉ chạy trên ray của Soạn thảo, mở riêng thì không có nơi đang viết.
    needsParams: true,
  },
] satisfies readonly FeatureView[];
