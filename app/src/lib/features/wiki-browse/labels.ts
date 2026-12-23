// Chữ hiện của tên phụ, loại và nguồn, dùng chung cho danh sách và trang hồ sơ (phiếu P-B65).
import { t } from "../../i18n/translate";
import type { WikiOtherName, WikiSource, WikiTypeEntry } from "./sample";

export function otherNameText({ text, merged }: WikiOtherName): string {
  return merged ? t("wiki_browse.name.merged", { name: text }) : text;
}

export function sourceText(source: WikiSource): string {
  return source.kind === "story"
    ? source.title
    : t("wiki_browse.filter.source_shared");
}

// Loại đã ẩn khỏi bộ lọc vẫn có tên, nên tra trên cả danh mục.
export function typeNames(
  catalog: readonly WikiTypeEntry[],
  codes: readonly string[],
): string {
  return catalog
    .filter(({ type_code }) => codes.includes(type_code))
    .map(({ name }) => name)
    .join(", ");
}
