// Thuật ngữ bản dịch trên kho thật (phiếu P-E12): `#/p/translation-terms?story=<ID>`.
import type { FeatureView } from "../../shell/registry";
import TranslationTerms from "./TranslationTerms.svelte";

export default [
  {
    id: "translation-terms",
    place: "page",
    titleKey: "translation_terms.title",
    order: 301,
    component: TranslationTerms,
    needsParams: true,
  },
] satisfies readonly FeatureView[];
