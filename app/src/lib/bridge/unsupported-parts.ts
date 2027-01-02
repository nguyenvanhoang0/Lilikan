// Phần nào của kho làm hỏng cả lượt sao lưu hay xuất gói vì bản này chưa đóng gói được. Màn Sao lưu và màn Xuất gói
// nói bằng hai câu khác nhau nên cùng lấy tên phần ở đây (phiếu P-C50).
import { t } from "../i18n/translate";
import messages from "../i18n/vi.json";
import type { AppError } from "../types/gen/AppError";

// Ánh xạ tĩnh từ tên bảng sang chủ mô-đun theo docs/phat-trien/sqlite/so_chu_so_huu.toml.
const EXACT_TABLE_MODULE: Readonly<Record<string, string>> = {
  ideas: "m01_idea",
};

const TABLE_PREFIX_MODULES: ReadonlyArray<readonly [string, string]> = [
  ["idea_", "m01_idea"],
  ["local_idea_review_", "m01_idea"],
  ["wiki_", "m02_wiki"],
  ["rel_", "m03_rel"],
  ["tl_", "m04_tl"],
  ["cal_", "m05_cal"],
  ["prop_", "m06_prop"],
  ["moc_", "m07_moc"],
  ["journey_", "m08_journey"],
  ["pub_", "m09_pub"],
  ["tr_", "m10_tr"],
];

const NO_RETRY_UNREADABLE_REASONS = new Set([
  "missing_codec",
  "unsupported_table",
  "missing_record",
]);

function moduleLabel(code: string): string | undefined {
  const key = `module.${code}`;
  return Object.hasOwn(messages, key) ? t(key) : undefined;
}

function tableModule(tableName: string): string | undefined {
  if (Object.hasOwn(EXACT_TABLE_MODULE, tableName))
    return EXACT_TABLE_MODULE[tableName];
  return TABLE_PREFIX_MODULES.find(([prefix]) =>
    tableName.startsWith(prefix),
  )?.[1];
}

// Tên các phần làm hỏng cả lượt vì bản này chưa đóng gói được; `null` là lỗi khác.
export function unsupportedParts(error: AppError): readonly string[] | null {
  if (error.code !== "io.unreadable" || !error.fields?.length) return null;
  let unsupported = false;
  const labels: string[] = [];
  for (const { field, reason_key } of error.fields) {
    if (!NO_RETRY_UNREADABLE_REASONS.has(reason_key)) continue;
    unsupported = true;
    const code =
      reason_key === "missing_codec"
        ? field
        : reason_key === "unsupported_table"
          ? tableModule(field)
          : undefined;
    const label = code === undefined ? undefined : moduleLabel(code);
    if (label !== undefined && !labels.includes(label)) labels.push(label);
  }
  return unsupported ? labels : null;
}
