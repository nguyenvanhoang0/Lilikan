// Thuật ngữ bản dịch trên kho thật (phiếu P-E12): `#/p/translation-terms?story=<ID>`.
import type { FeatureView } from "../../shell/registry";
import AddTerm from "./AddTerm.svelte";
import TranslationTerms from "./TranslationTerms.svelte";

export default [
  {
    id: "translation-terms",
    place: "tab",
    titleKey: "translation_terms.title",
    order: 301,
    component: TranslationTerms,
    needsStory: true,
    feature: "lang.term",
  },
  {
    // Hộp «Thêm thuật ngữ» cho một hồ sơ, hồ sơ Wiki dựng ngay trên trang của nó (phiếu P-F76).
    id: "translation-term-add",
    place: "page",
    titleKey: "translation_terms.dialog.new_title",
    order: 301,
    component: AddTerm,
    needsParams: true,
    feature: "lang.term",
  },
] satisfies readonly FeatureView[];
