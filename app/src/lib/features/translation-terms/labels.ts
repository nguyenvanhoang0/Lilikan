// Chữ dùng chung của màn Thuật ngữ bản dịch (phiếu P-E12).
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import { vietnameseLanguageName } from "../../text/languages";
import type { TrTermPair } from "../../types/gen/TrTermPair";
import type { TrTermStatus } from "../../types/gen/TrTermStatus";

export function errorText(error: unknown): string {
  return t(isAppError(error) ? `loi.${error.code}` : "loi.internal.bug");
}

export function statusName(status: TrTermStatus): string {
  return t(`translation_terms.status.${status}`);
}

export function shortLanguage(tag: string): string {
  return tag.toUpperCase();
}

export function shortPair({ source_lang, target_lang }: TrTermPair): string {
  return t("translation_terms.pair.value", {
    source: shortLanguage(source_lang),
    target: shortLanguage(target_lang),
  });
}

export function longPair({ source_lang, target_lang }: TrTermPair): string {
  return t("translation_terms.pair.value", {
    source: vietnameseLanguageName(source_lang),
    target: vietnameseLanguageName(target_lang),
  });
}
