// Màn mẫu Đối chiếu bản dịch (phiếu P-B86); chỉ có ở bản dev trên trình duyệt.
import type { FeatureView } from "../../shell/registry";
import TranslationSample from "./TranslationSample.svelte";

export default [
  {
    id: "translation",
    place: "tab",
    titleKey: "translation.title",
    order: 300,
    component: TranslationSample,
  },
] satisfies readonly FeatureView[];
