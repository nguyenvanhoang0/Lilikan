// Chữ ghép từ dữ liệu của Hành trình viết (phiếu P-B72).
import type { JourOutputAmounts } from "../../types/gen/JourOutputAmounts";
import type { GoalChange, SimpleGoal } from "./goals";
import { periodCount } from "./period-count";
import type { JourGoalDayStatus } from "../../types/gen/JourGoalDayStatus";
import type { JourGoalProgressGetRes } from "../../types/gen/JourGoalProgressGetRes";
import { PARAMS } from "../../types/gen/params";
import { t } from "../../i18n/translate";
import type { JourSession } from "../../types/gen/JourSession";
import {
  addDays,
  scopeVolume,
  localDay,
  nextPeriodStart,
  toMinutes,
  type DayRange,
  type JourneyData,
  type JourneyDoc,
} from "./journey";

const NUMBER = new Intl.NumberFormat("vi-VN");

export const formatNumber = (value: number): string => NUMBER.format(value);

// `2026-11-23` → `23/11`; khác năm với `today` thì thêm năm.
export function dayLabel(day: string, today: string): string {
  const [year, month, date] = day.split("-");
  const short = `${date}/${month}`;
  return year === today.slice(0, 4) ? short : `${short}/${year}`;
}

const dayMonth = (day: string): string => dayLabel(day, day);

// Kỳ đang xem: hai đầu cùng năm thì không ghi năm, khác năm thì ghi ở cả hai đầu (phiếu P-F49, ca 19).
export function periodLabel({ from_day, through_day }: DayRange): string {
  return from_day.slice(0, 4) === through_day.slice(0, 4)
    ? rangeLabel({ from_day, through_day }, through_day)
    : `${dayLabel(from_day, through_day)}–${dayLabel(through_day, from_day)}`;
}

// `17–23/11`, qua tháng thì `28/11–04/12`.
export function rangeLabel(range: DayRange, today: string): string {
  const through = dayLabel(range.through_day, today);
  if (range.from_day === range.through_day) return through;
  return `${rangeStart(range, today)}–${through}`;
}

const rangeStart = (range: DayRange, today: string): string =>
  range.from_day.slice(0, 7) === range.through_day.slice(0, 7)
    ? range.from_day.slice(8)
    : dayLabel(range.from_day, today);

export function rangeSentence(range: DayRange): string {
  const [from, through] = periodLabel(range).split("–");
  return t("journey.sessions.lead", { from, through });
}

// Mục Phiên trống khi đang xem một ngày. Phép trừ chỉ để chọn câu, không hiện thành số.
export function emptyDayText(amounts: JourOutputAmounts): string {
  const words = amounts.words ?? 0;
  if (words > (amounts.wiki_words ?? 0)) return t("journey.day.elsewhere");
  return t(words > 0 ? "journey.day.wiki_only" : "journey.day.empty");
}

// Phần viết ở hồ sơ Wiki trong tổng; trống khi cả kỳ chưa đo.
export function wikiShare(total: JourOutputAmounts): string | null {
  if (total.wiki_words === undefined) return null;
  const words = formatNumber(total.wiki_words);
  if (total.wiki_minutes === undefined)
    return t("journey.output.wiki_no_minutes", { words });
  const minutes = Math.round(total.wiki_minutes);
  return total.wiki_words === 0 && minutes === 0
    ? t("journey.output.wiki_none")
    : t("journey.output.wiki_share", { words, minutes: formatNumber(minutes) });
}

const clock = (ms: number): string => {
  const date = new Date(ms);
  return [date.getHours(), date.getMinutes()]
    .map((part) => String(part).padStart(2, "0"))
    .join(":");
};

// Giờ của hàng phiên, không ghi năm vì kỳ đã nói. `local_day` chỉ dùng lọc: ngày và giờ ở cả hai đầu cùng theo múi giờ
// đang xem.
export function sessionTime(
  session: Pick<
    JourSession,
    "started_utc_ms" | "ended_utc_ms" | "end_estimated"
  >,
): string {
  const { started_utc_ms, ended_utc_ms, end_estimated } = session;
  const from = clock(started_utc_ms);
  if (ended_utc_ms === null) return t("journey.sessions.open", { from });
  const day = localDay(started_utc_ms);
  const last = localDay(ended_utc_ms);
  const params = {
    day: dayMonth(day),
    from,
    until: (end_estimated ? "~" : "") + clock(ended_utc_ms),
    last: dayMonth(last),
  };
  if (last === day) return t("journey.sessions.time", params);
  return last === addDays(day, 1)
    ? t("journey.sessions.time_next_day", params)
    : t("journey.sessions.time_later_day", params);
}

export const docTitle = (doc: JourneyDoc | undefined): string => {
  if (!doc) return t("journey.doc.missing");
  if (doc.story_id === null)
    return t("journey.doc.draft", { title: doc.title });
  return doc.chapter_no === null
    ? doc.title
    : t("journey.doc.chapter", { number: doc.chapter_no, title: doc.title });
};

// Tên gọn khi một phiên có nhiều bài: chỉ số Chương, không có số thì lấy tên.
export const docShort = (doc: JourneyDoc): string =>
  doc.chapter_no === null
    ? docTitle(doc)
    : t("library.chapter.number", { number: doc.chapter_no });

export const sessionMinutes = (
  session: Pick<JourSession, "active_ms">,
): string =>
  session.active_ms === null
    ? t("journey.no_data")
    : t("journey.minutes", {
        count: formatNumber(toMinutes(session.active_ms)),
      });

export const backLabel = (doc: JourneyDoc): string =>
  doc.chapter_no === null
    ? t("journey.sessions.to_doc")
    : t("journey.sessions.to_chapter", { number: doc.chapter_no });

export function scopeName(data: JourneyData, scope: string): string {
  const volume = scopeVolume(scope);
  if (volume !== null)
    return data.volumes.find((item) => item.volume_id === volume)?.title ?? "";
  // Chưa đọc được tên Truyện thì ô lọc vẫn phải có chữ (phiếu P-F78).
  return (scope === "story" && data.story_title) || t(`journey.scope.${scope}`);
}

// «3.000 tiếng mỗi tuần».
export const targetText = (
  { measure, period_kind }: Pick<SimpleGoal, "measure" | "period_kind">,
  target: number,
): string =>
  t("journey.goal.amount", {
    count: formatNumber(target),
    unit: t(`journey.goal.unit.${measure}`),
    period: t(`journey.goal.each.${period_kind}`),
  });

export function goalMessage(change: GoalChange, today: string): string {
  const { kind, goal } = change;
  if (kind === "archive") return t("journey.goal.archived_done");
  if (kind === "pause") return t("journey.goal.paused_done");
  if (kind === "resume") return t("journey.goal.resumed_done");
  if (kind === "create")
    return t("journey.goal.set_done", {
      target: targetText(goal, goal.target),
    });
  if (kind === "replace")
    return t("journey.goal.replaced_done", {
      target: targetText(goal, goal.target),
      old: targetText(change.previous, change.previous.target),
    });
  if (goal.scheduled)
    return t("journey.goal.scheduled_done", {
      target: targetText(goal, goal.scheduled.target),
      day: dayLabel(goal.scheduled.start_day, today),
    });
  const target = targetText(goal, goal.target);
  return change.kind === "update" && change.applied_day !== null
    ? t("journey.goal.changed_done", {
        target,
        day: dayLabel(change.applied_day, today),
      })
    : t("journey.goal.kept_done", { target });
}

// Phút viết được tính thế nào; ngưỡng ngừng tay lấy từ tham số, không viết cứng (P-F51, ca 2c).
export function activeTimeText(
  seconds: number = PARAMS.phien.cap_thao_tac_tich_cuc,
): string {
  const gap =
    seconds === 60
      ? t("journey.active_time.one_minute")
      : seconds % 60 === 0
        ? t("journey.active_time.minutes", { count: seconds / 60 })
        : t("journey.active_time.seconds", { count: seconds });
  return t("journey.active_time", { gap });
}

// Tuần đầu của mục tiêu đặt giữa tuần: chỉ tiêu chia theo số ngày còn lại, làm tròn lên như lõi. Thứ Hai thì `null`.
export function firstWeekText(
  measure: SimpleGoal["measure"],
  target: number,
  today: string,
): string | null {
  const monday = nextPeriodStart("week", today);
  const days = (Date.parse(monday) - Date.parse(today)) / 86_400_000;
  if (days === 7) return null;
  return t("journey.goal.first_week_note", {
    count: formatNumber(Math.ceil((target * days) / 7)),
    unit: t(`journey.goal.unit.${measure}`),
    days,
    day: dayLabel(monday, today),
    target: formatNumber(target),
  });
}

// Dòng mục tiêu trên danh sách Phiên. Kỳ tuần cộng các ngày đã đo; ngày tắt ghi lõi đã trừ khỏi chỉ tiêu thì nói ra.
export function goalLineText(
  { measure, period_kind }: SimpleGoal,
  progress: JourGoalProgressGetRes,
  day: string,
): string {
  if (measure === "words" && period_kind === "day")
    return progressLabel(progress, day);
  const row = progress.days.find((item) => item.day === day);
  if (row?.status === "paused") return t("journey.goal.paused");
  const count = periodCount(progress, day);
  if (count === null)
    return t(
      row?.status === "recording_off"
        ? "journey.goal.recording_off"
        : "journey.goal.unmeasured",
    );
  const text = t(
    count.value >= progress.target
      ? "journey.goal.count_reached"
      : "journey.goal.count",
    {
      period: t(`journey.goal.this.${period_kind}`),
      a: formatNumber(Math.floor(count.value)),
      b: formatNumber(progress.target),
      unit: t(`journey.goal.unit.${measure}`),
    },
  );
  const daysWith = (wanted: JourGoalDayStatus) =>
    progress.days.filter(({ status }) => status === wanted).length;
  const off = daysWith("recording_off");
  const paused = daysWith("paused");
  // Ngày trước khi đặt mục tiêu không có trong kỳ, nên chỉ tiêu tuần đầu nhỏ hơn số đã đặt: nói tính từ ngày nào.
  const first = progress.days[0]?.day;
  return [
    text,
    ...(count.partial ? [t("journey.goal.partly_measured")] : []),
    ...(period_kind === "week" && first > progress.start_day
      ? [t("journey.goal.first_week", { day: dayLabel(first, day) })]
      : []),
    ...(off ? [t("journey.goal.days_off", { count: off })] : []),
    ...(paused ? [t("journey.goal.days_paused", { count: paused })] : []),
  ].join(" · ");
}

export function progressLabel(progress: JourGoalProgressGetRes, day: string) {
  const row = progress.days.find((d) => d.day === day);
  if (row?.status === "paused") return t("journey.goal.paused");
  if (row?.status === "recording_off") return t("journey.goal.recording_off");
  if (!row || row.value === null) return t("journey.goal.unmeasured");
  const text = t(
    row.value >= progress.target
      ? "journey.goal.reached"
      : "journey.goal.today",
    { a: formatNumber(row.value), b: formatNumber(progress.target) },
  );
  return row.status === "partially_unmeasured"
    ? t("journey.goal.partial", { text })
    : text;
}
