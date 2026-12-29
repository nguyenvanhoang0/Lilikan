// Đổi lỗi theo ô của lõi thành câu cho tác giả (phiếu P-E22).
import { t } from "../../i18n/translate";
import type { FieldError } from "../../types/gen/FieldError";
import {
  applyEdit,
  findLevel,
  type BasicEdit,
  type CalendarItem,
} from "./calendar";
import { capitalize, showNumber } from "./labels";

export interface Problem {
  // Câu dưới ô vừa sửa.
  readonly message: string;
  // Lõi trỏ lỗi vào bậc khác: câu hiện thêm ở bậc đó.
  readonly elsewhere?: { readonly level_id: string; readonly message: string };
}

const FIELD = /^levels\.(.+)\.(n|lengths|divide)$/;

export function explain(
  calendar: CalendarItem,
  edit: BasicEdit,
  { field, reason_key }: FieldError,
): Problem {
  if (field === "anchor.t") return { message: t("calendar.error.anchor") };
  const [, levelId = "", part = ""] = FIELD.exec(field) ?? [];
  const tried = applyEdit(calendar, edit);
  const level = findLevel(tried, levelId);
  if (reason_key === "exceeds_parent" && level?.spec.kind === "table") {
    const { lengths, from, within } = level.spec;
    const parent = findLevel(tried, within);
    const params = {
      count: lengths.length,
      child: level.name,
      total: showNumber(lengths.reduce((sum, length) => sum + length, 0)),
      unit: findLevel(tried, from)?.name ?? "",
      parent: parent?.name ?? "",
      length: parent?.spec.kind === "even" ? showNumber(parent.spec.n) : "",
    };
    const long = t("calendar.error.table_too_long", params);
    if ("level_id" in edit && edit.level_id === levelId)
      return { message: long };
    return {
      message: t("calendar.error.parent_too_short", {
        ...params,
        parent: capitalize(params.parent),
      }),
      elsewhere: { level_id: levelId, message: long },
    };
  }
  if (reason_key === "precision")
    return { message: t("calendar.error.precision") };
  return {
    message: t(
      part === "lengths" ? "calendar.error.length" : "calendar.error.number",
    ),
  };
}
