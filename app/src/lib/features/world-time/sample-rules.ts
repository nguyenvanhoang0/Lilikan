// Luật mà app thật hỏi lõi, dựng lại cho dữ liệu mẫu (phiếu P-E23): quy đổi lịch Âm dương và suy giờ cuối. Phiếu nối
// lệnh bỏ tệp này.
import type {
  CalendarView,
  EndReason,
  EndResult,
  MarkError,
  Position,
  TimedScene,
} from "./world-time";

const DAY = 1440;

// Ngày đầu của 37 tháng năm 1–3 tính từ mốc 0, và ngày liền sau tháng cuối. Lấy từ bộ quy đổi của lõi (P-M46, tháng
// 29,530589 ngày, năm 12,368267 tháng); không viết lại phép tính đó ở đây.
const MONTH_STARTS = [
  0, 29, 59, 88, 118, 147, 177, 206, 236, 265, 295, 324, 354, 383, 413, 442,
  472, 502, 531, 561, 590, 620, 649, 679, 708, 738, 767, 797, 826, 856, 885,
  915, 944, 974, 1004, 1033, 1063, 1092,
];
// Tháng đầu của mỗi năm trong bảng trên; phần tử cuối là tháng liền sau năm 3.
const YEAR_STARTS = [0, 12, 24, 37];

function lunarMinute(position: Position): number | MarkError {
  const { nam = 0, thang = 0, ngay = 0, gio = 0, phut = 0 } = position;
  const yearStart = YEAR_STARTS[nam - 1];
  const yearEnd = YEAR_STARTS[nam];
  if (yearStart === undefined || yearEnd === undefined)
    return { field: "nam", key: "outside" };
  const months = yearEnd - yearStart;
  if (thang < 1 || thang > months)
    return {
      field: "thang",
      key: "month",
      params: { year: nam, count: months },
    };
  const monthStart = MONTH_STARTS[yearStart + thang - 1] ?? 0;
  const days = (MONTH_STARTS[yearStart + thang] ?? 0) - monthStart;
  if (ngay < 1 || ngay > days)
    return {
      field: "ngay",
      key: "day",
      params: { month: thang, year: nam, count: days },
    };
  if (gio > 23) return { field: "gio", key: "hour" };
  if (phut > 59) return { field: "phut", key: "minute" };
  return (monthStart + ngay - 1) * DAY + gio * 60 + phut;
}

function lunarPosition(minute: number): Position | null {
  const day = Math.floor(minute / DAY);
  const month = MONTH_STARTS.findLastIndex((start) => start <= day);
  const year = YEAR_STARTS.findLastIndex((start) => start <= month);
  if (month < 0 || year < 0 || year >= YEAR_STARTS.length - 1) return null;
  return {
    nam: year + 1,
    thang: month - (YEAR_STARTS[year] ?? 0) + 1,
    ngay: day - (MONTH_STARTS[month] ?? 0) + 1,
    gio: Math.floor((minute % DAY) / 60),
    phut: minute % 60,
  };
}

export const LUNAR_CALENDAR: CalendarView = {
  calendar_id: "00000000-0000-0000-0000-000000000028",
  name: "Lịch bến",
  levels: [
    { level_id: "nam", name: "Năm", optional: false },
    { level_id: "thang", name: "Tháng", optional: false },
    { level_id: "ngay", name: "Ngày", optional: false },
    { level_id: "gio", name: "Giờ", optional: true },
    { level_id: "phut", name: "Phút", optional: true },
  ],
  read: lunarMinute,
  write: lunarPosition,
  format: (minute) => {
    const position = lunarPosition(minute);
    if (!position) return null;
    const { nam, thang, ngay, gio, phut } = position;
    return {
      day: `ngày ${ngay} tháng ${thang} năm ${nam}`,
      time: `${gio}:${String(phut).padStart(2, "0")}`,
    };
  },
};

// Luật suy cuối của P-M89 Bất biến 3. `next` là cảnh có bản văn đứng ngay sau; không nhảy qua để tìm cảnh xa hơn.
export function endFrom(
  scene: TimedScene,
  next: TimedScene | undefined,
  from: number,
  threshold: number,
): EndResult {
  const answer = (
    reason: EndReason,
    minute: number | null = null,
  ): EndResult => ({
    reason,
    minute,
    next: next
      ? { title: next.title, minute: next.start?.minute ?? null }
      : null,
    threshold: reason === "next_too_far" ? threshold : null,
  });
  if (scene.planned) return answer("planned");
  if (!next) return answer("no_next");
  if (!next.start) return answer("next_missing");
  if (next.start.minute < from) return answer("next_earlier");
  if (next.start.minute - from > threshold) return answer("next_too_far");
  return answer("inferred", next.start.minute);
}

// Như `endFrom` cho một cảnh trong mạch kể; `start` là giờ đầu chưa lưu, để hộp xem trước.
export function inferEnd(
  scenes: readonly TimedScene[],
  sceneId: string,
  threshold: number,
  start?: number,
): EndResult | null {
  const index = scenes.findIndex((scene) => scene.scene_id === sceneId);
  const scene = scenes[index];
  const from = start ?? scene?.start?.minute;
  if (!scene || from === undefined) return null;
  const next = scenes.find((item, at) => at > index && !item.planned);
  return endFrom(scene, next, from, threshold);
}
