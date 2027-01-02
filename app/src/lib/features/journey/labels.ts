// Chữ ghép từ dữ liệu của Hành trình viết (phiếu P-B72).
import type { JourOutputAmounts } from "../../types/gen/JourOutputAmounts";
import type { GoalChange, SimpleGoal } from "./goals";
import { periodCount } from "./period-count";
import type { JourGoalDayStatus } from "../../types/gen/JourGoalDayStatus";
import type { JourGoalProgressGetRes } from "../../types/gen/JourGoalProgressGetRes";
import { PARAMS } from "../../types/gen/params";
import { t } from "../../i18n/translate";
import {
  scopeVolume,
  localDay,
  nextPeriodStart,
  sessionDoc,
  toMinutes,
  type DayRange,
  type JourneyData,
  type JourneyDoc,
  type JourneySession,
} from "./journey";

const NUMBER = new Intl.NumberFormat("vi-VN");

export const formatNumber = (value: number): string => NUMBER.format(value);

// `2026-11-23` → `23/11`; khác năm với `today` thì thêm năm.
export function dayLabel(day: string, today: string): string {
  const [year, month, date] = day.split("-");
  const short = `${date}/${month}`;
  return year === today.slice(0, 4) ? short : `${short}/${year}`;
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

export const rangeSentence = (range: DayRange, today: string): string =>
  t("journey.sessions.lead", {
    from: rangeStart(range, today),
    through: dayLabel(range.through_day, today),
  });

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

export function sessionTime(session: JourneySession, today: string): string {
  // local_day chỉ dùng lọc. Ngày và giờ ở cả hai đầu cùng theo múi giờ đang xem.
  const startDay = localDay(session.started_utc_ms);
  const start = new Date(session.started_utc_ms);
  const time = [start.getHours(), start.getMinutes()]
    .map((part) => String(part).padStart(2, "0"))
    .join(":");
  // Phiên đang mở chưa có giờ kết thúc; cách hiện riêng của nó do P-F49 làm.
  if (session.ended_utc_ms === null)
    return `${dayLabel(startDay, today)} · ${time}`;
  const end = new Date(session.ended_utc_ms);
  const date = localDay(session.ended_utc_ms);
  const until = [end.getHours(), end.getMinutes()]
    .map((n) => String(n).padStart(2, "0"))
    .join(":");
  return `${dayLabel(startDay, today)} · ${time}–${date === startDay ? "" : dayLabel(date, today) + " · "}${session.end_estimated ? "~" : ""}${until}`;
}

export const docTitle = (doc: JourneyDoc | undefined): string => {
  if (!doc) return t("journey.doc.missing");
  if (doc.story_id === null)
    return t("journey.doc.draft", { title: doc.title });
  return doc.chapter_no === null
    ? doc.title
    : t("journey.doc.chapter", { number: doc.chapter_no, title: doc.title });
};

// Dòng phụ của hàng phiên: ghi chú, lý do thiếu số, rồi mốc.
export function sessionDetail(
  data: JourneyData,
  session: JourneySession,
): string {
  if (!session.revision.available) return t("journey.sessions.no_revision");
  if (session.note) return session.note;
  if (session.active_ms === 0) return t("journey.sessions.zero");
  if (sessionDoc(data, session)?.story_id === null)
    return t("journey.scope.standalone");
  return session.revision.version_label
    ? t("journey.sessions.revision", {
        version: session.revision.version_label,
      })
    : t("journey.sessions.saved_revision");
}

export const sessionMinutes = (session: JourneySession): string =>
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
