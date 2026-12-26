// Trang Ý tưởng trên dữ liệu mẫu (phiếu P-B68). Phiếu nối lệnh chuyển sang `register.ts`.
import type { FeatureView } from "../../shell/registry";
import IdeasSample from "./IdeasSample.svelte";

export default [
  {
    id: "ideas-sample",
    place: "library",
    titleKey: "ideas.title",
    order: 30,
    component: IdeasSample,
  },
] satisfies readonly FeatureView[];
