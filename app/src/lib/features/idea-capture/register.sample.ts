// Ghi ý nhanh, Duyệt nhanh và bảng Ý tưởng trên dữ liệu mẫu (phiếu P-B69). Phiếu nối lệnh chuyển sang
// `register.ts`.
import type { FeatureView } from "../../shell/registry";
import IdeaPanelSample from "./IdeaPanelSample.svelte";
import IdeaQuickSample from "./IdeaQuickSample.svelte";
import IdeaTriageSample from "./IdeaTriageSample.svelte";

export default [
  {
    id: "idea-triage-sample",
    place: "page",
    titleKey: "idea_capture.triage.title",
    order: 51,
    component: IdeaTriageSample,
  },
  {
    id: "idea-quick-sample",
    place: "page",
    titleKey: "idea_capture.quick.title",
    order: 52,
    component: IdeaQuickSample,
  },
  {
    id: "idea-panel-sample",
    place: "tool",
    titleKey: "idea_capture.panel.title",
    order: 50,
    component: IdeaPanelSample,
    iconPath:
      "M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.7.7 1 1.5 1 2.5h6c0-1 .3-1.8 1-2.5A6 6 0 0 0 12 3Z",
  },
] satisfies readonly FeatureView[];
