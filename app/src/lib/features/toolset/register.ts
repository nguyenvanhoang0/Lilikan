// Bộ công cụ của Truyện (phiếu P-E04). Luôn có ở trang Truyện: đây là chỗ duy nhất bật lại một công cụ đang tắt.
import type { FeatureView } from "../../shell/registry";
import StoryToolset from "./StoryToolset.svelte";

export default [
  {
    id: "toolset",
    place: "story",
    titleKey: "toolset.page.title",
    order: 50,
    needsParams: true,
    component: StoryToolset,
  },
] satisfies readonly FeatureView[];
