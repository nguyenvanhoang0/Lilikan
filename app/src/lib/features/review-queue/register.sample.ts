// Cần xử lý và nơi đưa việc về Cần xử lý, trên dữ liệu mẫu (phiếu P-B81). Phiếu nối lệnh chuyển sang
// `register.ts`.
import type { FeatureView } from "../../shell/registry";
import ReviewQueueSample from "./ReviewQueueSample.svelte";
import ReviewSourceSample from "./ReviewSourceSample.svelte";

export default [
  {
    id: "review-queue-sample",
    place: "story",
    titleKey: "review_queue.title",
    order: 30,
    component: ReviewQueueSample,
  },
  {
    id: "review-source",
    place: "page",
    titleKey: "review_queue.source_view.title",
    order: 30,
    component: ReviewSourceSample,
  },
] satisfies readonly FeatureView[];
