// Kiểm tra trong lúc viết trên dữ liệu mẫu (phiếu P-B98); màn trên bản văn thật ở `register.ts`.
import type { FeatureView } from "../../shell/registry";
import WritingChecksPageSample from "./WritingChecksPageSample.svelte";
import WritingChecksSample from "./WritingChecksSample.svelte";

export default [
  {
    id: "writing-checks-sample",
    place: "tool",
    titleKey: "writing_checks.title",
    order: 40,
    component: WritingChecksSample,
    iconPath: "M4 6h9M4 12h6M4 18h6M13 16l3 3 5-6",
  },
  {
    id: "writing-checks-page",
    place: "page",
    titleKey: "writing_checks.page.title",
    order: 72,
    component: WritingChecksPageSample,
  },
] satisfies readonly FeatureView[];
