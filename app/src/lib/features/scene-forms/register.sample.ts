// Cảnh ở nơi đang viết và Timeline độc lập trên dữ liệu mẫu (phiếu P-B71). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import SceneFromTextSample from "./SceneFromTextSample.svelte";
import ScenePanelSample from "./ScenePanelSample.svelte";
import TimelinesSample from "./TimelinesSample.svelte";

export default [
  {
    id: "scene-panel-sample",
    place: "tool",
    titleKey: "scene_forms.panel.title",
    order: 30,
    component: ScenePanelSample,
    iconPath: "M4 6h10M4 12h16M4 18h7M17 4v4M11 10v4M14 16v4",
  },
  {
    id: "scene-from-text",
    place: "page",
    titleKey: "scene_forms.page.title",
    order: 71,
    component: SceneFromTextSample,
  },
  {
    id: "timelines-sample",
    place: "library",
    titleKey: "scene_forms.timelines.title",
    order: 70,
    component: TimelinesSample,
  },
] satisfies readonly FeatureView[];
