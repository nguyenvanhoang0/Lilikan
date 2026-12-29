// Thuật ngữ bản dịch trên bảng mẫu của A28 (phiếu P-E12); chỉ có ở bản dev trên trình duyệt.
import type { FeatureView } from "../../shell/registry";
import TranslationTermsSample from "./TranslationTermsSample.svelte";

export default [
  {
    id: "translation-terms-sample",
    place: "page",
    titleKey: "translation_terms.title",
    order: 302,
    component: TranslationTermsSample,
  },
] satisfies readonly FeatureView[];
