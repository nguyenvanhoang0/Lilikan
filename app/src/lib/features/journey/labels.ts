// Chữ ghép từ dữ liệu của Hành trình viết (phiếu P-B72).
import type { JourOutputAmounts } from "../../types/gen/JourOutputAmounts";
import type { GoalChange } from "./goals";
import type { JourGoalProgressGetRes } from "../../types/gen/JourGoalProgressGetRes";
import { t } from "../../i18n/translate";
import {
  scopeVolume,
  localDay,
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
  return scope === "story" ? data.story_title : t(`journey.scope.${scope}`);
}

export function goalMessage({ kind, goal }: GoalChange, today: string): string {
  if (kind === "archive") return t("journey.goal.archived_done");
  if (kind === "create")
    return t("journey.goal.set_done", { count: formatNumber(goal.target) });
  return goal.scheduled
    ? t("journey.goal.scheduled_done", {
        count: formatNumber(goal.scheduled.target),
        day: dayLabel(goal.scheduled.start_day, today),
      })
    : t("journey.goal.kept_done", { count: formatNumber(goal.target) });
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
