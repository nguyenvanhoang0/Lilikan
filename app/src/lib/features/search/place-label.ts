import { t } from "../../i18n/translate";
import type { WikiRow } from "./results";

/** Nhãn nơi khớp trong nội dung hồ sơ: tên trường, tên mục, hoặc «Tóm tắt». */
export const placeLabel = ({ match: { place, label } }: WikiRow) =>
  place === "summary" ? t("search.results.place_summary") : label;
