// Chữ hiện của tên phụ, loại và nguồn, dùng chung cho danh sách và trang hồ sơ (phiếu P-B65).
import { t } from "../../i18n/translate";
import type { WikiMatchPlace } from "../../types/gen/WikiMatchPlace";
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

// Nơi khớp trong nội dung hồ sơ (phiếu P-K19); khớp tên thì bên gọi đã hiện tên.
export function placeText(place: WikiMatchPlace): string {
  switch (place.kind) {
    case "field":
      return place.name;
    case "body":
      return place.section ?? t("wiki_browse.match.body");
    case "summary":
      return t("wiki_browse.match.summary");
    default:
      return "";
  }
}
