// Bốn mẫu lịch của lõi (phiếu P-E22). Chép `m05_cal/templates.json`; `calendar.test.js` giữ số cố định,
// phiếu nối lệnh so với lõi thật.
import type {
  CalendarLevel,
  LeapRule,
  LevelSpec,
  TemplateCode,
} from "./calendar";

// Chỉ nhập kiểu, để bộ thử chạy bằng Node nạp được tệp này.
const GREGORIAN_LEAP: readonly LeapRule[] = [
  [4, 0, 1],
  [100, 0, -1],
  [400, 0, 1],
];

const one: LevelSpec = { kind: "one" };
const even = (
  from: string,
  n: number,
  leap: readonly LeapRule[] = [],
): LevelSpec => ({ kind: "even", from, n, leap });
const level = (
  level_id: string,
  name: string,
  parent: string | null,
  spec: LevelSpec,
  astro: number | null = null,
): CalendarLevel => ({ level_id, name, parent, astro, spec });

export const TEMPLATES: Readonly<
  Record<TemplateCode, readonly CalendarLevel[]>
> = {
  greg: [
    level("giay", "giây", "phut", one),
    level("phut", "phút", "gio", even("giay", 60)),
    level("gio", "giờ", "ngay", even("phut", 60)),
    level("ngay", "ngày", "thang", even("gio", 24)),
    level("thang", "tháng", "nam", {
      kind: "table",
      from: "ngay",
      within: "nam",
      lengths: [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31],
      remainder: 1,
    }),
    level("nam", "năm", null, even("ngay", 365, GREGORIAN_LEAP), 365.2422),
    level("tuan", "tuần", null, even("ngay", 7)),
  ],
  amduong: [
    level("phut", "phút", "gio", one),
    level("gio", "giờ", "ngay", even("phut", 60)),
    level("ngay", "ngày", "thang", even("gio", 24)),
    level("thang", "tháng", "nam", even("ngay", 29.530589)),
    level("nam", "năm", null, even("thang", 12.368267), 12.368267),
  ],
  ngay: [
    level("ngay", "ngày", null, one),
    level("gio", "giờ", null, { kind: "sub", divide: 24 }),
  ],
  chuky: [
    level("ngay", "ngày", null, one),
    level("tuan", "tuần", null, even("ngay", 7)),
    level("mua", "mùa", null, even("ngay", 91.31)),
    level("gio", "giờ", null, { kind: "sub", divide: 24 }),
  ],
};
