import { t } from "../i18n/translate";
import type { WikiMatchPlace } from "../types/gen/WikiMatchPlace";

// Nơi khớp trong nội dung hồ sơ (phiếu P-K19), dùng chung cho danh sách Wiki và màn Tìm kiếm; khớp tên thì bên gọi đã hiện tên.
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
