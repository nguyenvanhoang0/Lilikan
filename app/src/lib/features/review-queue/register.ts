// P-E10 · Hiện trên trang Truyện kể cả khi mọi công cụ đã tắt.
import type { FeatureView } from "../../shell/registry";
import ReviewView from "./ReviewView.svelte";
export default [
  {
    id: "review-queue",
    place: "story",
    titleKey: "review_queue.title",
    order: 30,
    needsParams: true,
    storyTab: true,
    component: ReviewView,
  },
] satisfies readonly FeatureView[];
