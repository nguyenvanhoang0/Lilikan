// Cột Ý tưởng cạnh bản văn trên kho thật (phiếu P-E29). Ô Ghi ý nhanh do Soạn thảo gắn thẳng, không qua sổ này.
import type { FeatureView } from "../../shell/registry";
import LiveIdeaPanel from "./LiveIdeaPanel.svelte";

export default [
  {
    id: "idea-panel",
    place: "tool",
    titleKey: "idea_capture.panel.title",
    order: 50,
    component: LiveIdeaPanel,
    iconPath:
      "M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.7.7 1 1.5 1 2.5h6c0-1 .3-1.8 1-2.5A6 6 0 0 0 12 3Z",
    // Chỉ chạy trên ray của Soạn thảo, mở riêng thì không có nơi đang viết.
    needsParams: true,
  },
] satisfies readonly FeatureView[];
