// Số Chương lúc ghi lần đăng (phiếu P-G88): khi nào cần nói, và nói là của lúc đăng hay của lúc ghi. Không có chữ
// giao diện.
import type { PublicationRecord } from "./progress";

export interface RecordedNumber {
  // `bare` là dãy riêng của một loại Chương đã xóa: còn số, không còn tên.
  readonly sequence: "chapter" | "extra" | "bare";
  readonly name: string;
  readonly number: number;
  // Ngày ghi dạng 05/12, khi khác ngày đăng; số là của lúc ghi nên không được nói là lúc đăng.
  readonly late_day: string | null;
}

const DAY_MS = 86_400_000;
const twoDigits = (value: number): string => String(value).padStart(2, "0");

// Ngày địa phương theo độ lệch của chính lần đăng, không theo múi giờ của máy đang xem.
function localDay(ms: number, offsetMin: number): number {
  return Math.floor((ms + offsetMin * 60_000) / DAY_MS);
}

function dayText(day: number, publishedDay: number): string {
  const date = new Date(day * DAY_MS);
  const year = date.getUTCFullYear();
  const text = `${twoDigits(date.getUTCDate())}/${twoDigits(date.getUTCMonth() + 1)}`;
  return year === new Date(publishedDay * DAY_MS).getUTCFullYear()
    ? text
    : `${text}/${year}`;
}

// `null` khi không biết số lúc ghi, hoặc số đó vẫn là số đang hiện.
export function recordedNumber(
  record: PublicationRecord,
  currentNo: number | null,
): RecordedNumber | null {
  const {
    recorded_chapter_no: number,
    recorded_series: series,
    recorded_series_name: name,
    recorded_utc_ms: recordedAt,
    tz_offset_min: offset,
  } = record;
  if (
    number === undefined ||
    series === undefined ||
    recordedAt === undefined ||
    offset === undefined ||
    number === currentNo
  )
    return null;
  const published =
    record.local_day ?? localDay(record.published_utc_ms, offset);
  const recorded = localDay(recordedAt, offset);
  return {
    sequence: series === "main" ? "chapter" : name ? "extra" : "bare",
    name: name ?? "",
    number,
    late_day: recorded === published ? null : dayText(recorded, published),
  };
}
