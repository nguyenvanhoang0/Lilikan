// Chữ của giờ thế giới (phiếu P-E23), dùng chung cho hộp, trục và danh sách.
import { t } from "../../i18n/translate";
import {
  DAY,
  WORLD,
  worldParts,
  type CalendarView,
  type EndResult,
} from "./world-time";

// Ghép các phần khác 0, ví dụ «3 ngày 2 giờ»; `empty` khi mọi phần bằng 0.
function amount(day: number, hour: number, min: number, empty: string): string {
  const parts = [
    day ? t("world_time.unit.days", { count: day }) : "",
    hour ? t("world_time.unit.hours", { count: hour }) : "",
    min ? t("world_time.unit.minutes", { count: min }) : "",
  ];
  return parts.filter(Boolean).join(" ") || empty;
}

export function durationText(minutes: number): string {
  return amount(
    Math.floor(minutes / DAY),
    Math.floor((minutes % DAY) / 60),
    minutes % 60,
    t("world_time.unit.minutes", { count: 0 }),
  );
}

// Giờ trong ngày, luôn có phần giờ: «0 giờ», «6 giờ 30 phút».
function clockText(hour: number, min: number): string {
  const hours = t("world_time.unit.hours", { count: hour });
  return min
    ? `${hours} ${t("world_time.unit.minutes", { count: min })}`
    : hours;
}

export interface TimeText {
  readonly day: string;
  readonly time: string;
  readonly full: string;
}

function worldTime(minute: number): TimeText {
  const { before, day, hour, min } = worldParts(minute);
  if (before) {
    const full = t("world_time.world.before", {
      time: amount(day, hour, min, ""),
    });
    return { day: full, time: "", full };
  }
  const dayText = t("world_time.world.day", { day });
  const time = clockText(hour, min);
  return {
    day: dayText,
    time,
    full: t("world_time.full", { day: dayText, time }),
  };
}

// Theo cách hiện đã chọn; lịch không ghi được phút này thì hiện theo thời gian thế giới.
export function timeText(
  minute: number,
  method: string,
  calendars: readonly CalendarView[],
): TimeText {
  const text = calendars
    .find((calendar) => calendar.calendar_id === method)
    ?.format(minute);
  return text
    ? { ...text, full: t("world_time.full", { ...text }) }
    : worldTime(minute);
}

export function methodOptions(
  calendars: readonly CalendarView[],
): { value: string; label: string }[] {
  return [
    { value: WORLD, label: t("world_time.method.world") },
    ...calendars.map((calendar) => ({
      value: calendar.calendar_id,
      label: calendar.name,
    })),
  ];
}

// Câu nói rõ giờ cuối lấy từ đâu, hoặc vì sao không lấy được.
export function endSentence(
  result: EndResult,
  show: (minute: number) => string,
): string {
  return t(`world_time.end.${result.reason}`, {
    title: result.next?.title ?? "",
    time: result.next?.minute == null ? "" : show(result.next.minute),
    limit: result.threshold === null ? "" : durationText(result.threshold),
  });
}
