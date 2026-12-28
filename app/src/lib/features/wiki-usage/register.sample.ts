// Đổi tên, gộp và lưu trữ hồ sơ Wiki đang dùng, trên dữ liệu mẫu (phiếu P-B67). Phiếu nối lệnh chuyển sang
// `register.ts`.
import type { FeatureView } from "../../shell/registry";
import WikiUsageSample from "./WikiUsageSample.svelte";

export default [
  {
    id: "wiki-usage",
    place: "page",
    titleKey: "wiki_usage.title",
    order: 22,
    needsParams: true,
    component: WikiUsageSample,
  },
] satisfies readonly FeatureView[];
