import type { FeatureView } from "../../shell/registry";
import ChapterScenes from "./ChapterScenes.svelte";
import Timelines from "./Timelines.svelte";

export default [
  {
    id: "scene-panel",
    place: "tool",
    titleKey: "scene_forms.panel.title",
    order: 30,
    feature: "tl.lin",
    component: ChapterScenes,
    iconPath: "M4 6h10M4 12h16M4 18h7M17 4v4M11 10v4M14 16v4",
    // Chỉ chạy trên ray của Soạn thảo, mở riêng thì không có nơi đang viết.
    needsParams: true,
  },
  {
    id: "timelines",
    place: "library",
    titleKey: "scene_forms.timelines.title",
    order: 70,
    component: Timelines,
    count: async (app) => (await app.tlTimelineAllList({})).timelines.length,
  },
] satisfies readonly FeatureView[];
