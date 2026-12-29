// Chữ dựng từ dữ liệu của lịch, dùng ở nhiều thành phần (phiếu P-E22).
import { t } from "../../i18n/translate";
import {
  toDayTime,
  type CalendarItem,
  type CalendarLevel,
  type Position,
  type TemplateCode,
} from "./calendar";

export const TEMPLATE_CODES: readonly TemplateCode[] = [
  "greg",
  "amduong",
  "ngay",
  "chuky",
];

export const templateName = (code: TemplateCode): string =>
  t(`calendar.template.${code}.name`);

// Số viết kiểu Việt, đủ sáu chữ số lẻ của lõi.
const NUMBER_FORMAT = new Intl.NumberFormat("vi", {
  maximumFractionDigits: 6,
});

export function showNumber(value: number): string {
  return NUMBER_FORMAT.format(value);
}

export function capitalize(text: string): string {
  return text.charAt(0).toLocaleUpperCase("vi") + text.slice(1);
}

export function worldTime(worldMin: number): string {
  const { before, ...parts } = toDayTime(worldMin);
  const whole = parts.minute === 0;
  if (before)
    return t("calendar.world.before", {
      time: t(
        whole
          ? "calendar.world.distance_hour"
          : "calendar.world.distance_minute",
        parts,
      ),
    });
  return t(
    whole ? "calendar.world.day_hour" : "calendar.world.day_hour_minute",
    parts,
  );
}

const pad = (value: number): string => String(value).padStart(2, "0");

// Bậc của đồng hồ, không thuộc phần ngày. Vị trí đầy đủ của lõi ở lịch Gregory có cả giây.
const CLOCK_LEVELS: readonly string[] = ["gio", "phut", "giay"];

const isDate = ({ level_id }: CalendarLevel, position: Position): boolean =>
  !CLOCK_LEVELS.includes(level_id) && level_id in position;

// Bậc nhỏ đứng trước, mỗi bậc kèm tên tác giả đặt: «ngày 11 tháng 10 năm 1, 22:00».
export function readingText(
  { levels }: Pick<CalendarItem, "levels">,
  position: Position,
): string {
  const date = levels
    .filter((level) => isDate(level, position))
    .map(({ name, level_id }) =>
      t("calendar.reading.part", { level: name, value: position[level_id] }),
    )
    .join(" ");
  if ("phut" in position)
    return t("calendar.reading.clock", {
      date,
      hour: pad(position.gio),
      minute: pad(position.phut),
    });
  const hour = levels.find(({ level_id }) => level_id === "gio");
  return t("calendar.reading.hour", {
    date,
    hour: position.gio,
    level: hour?.name ?? "",
  });
}

// Dạng ngắn trên làn: 11/10/1, hoặc «ngày 276» khi lịch chỉ đếm ngày.
export function shortReading(
  { levels }: Pick<CalendarItem, "levels">,
  position: Position,
): string {
  const dates = levels.filter((level) => isDate(level, position));
  if (dates.length > 1)
    return dates.map(({ level_id }) => position[level_id]).join("/");
  return dates
    .map(({ name, level_id }) =>
      t("calendar.reading.part", { level: name, value: position[level_id] }),
    )
    .join("");
}
