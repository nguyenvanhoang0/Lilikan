// Quy tắc đọc phiên của màn mẫu (phiếu P-B72). Kho thật lọc phiên và tính Sản lượng ở lõi; tệp này chỉ cho bộ mẫu
// và bộ thử, không dùng ở màn thật.
import type { JourOutputAmounts } from "../../types/gen/JourOutputAmounts";
import type { JourOutputDay } from "../../types/gen/JourOutputDay";
import type { JourOutputGetRes } from "../../types/gen/JourOutputGetRes";
import type { JourSession } from "../../types/gen/JourSession";
import {
  addDays,
  scopeVolume,
  shownRange,
  within,
  type DayRange,
  type JourneyData,
  type JourneyDoc,
  type JourneyFilter,
  type OutputRequest,
} from "./journey";

const MINUTE_MS = 60_000;

export interface DayWords {
  readonly day: string;
  readonly words: number;
}

// `JourSession` của lõi cộng những phần lõi không trả: số tiếng theo ngày, mốc và ghi chú của phiên.
export interface SampleSession extends JourSession {
  // Số tiếng viết thêm theo ngày của từng lượt gõ; phiên qua nửa đêm có hai ngày.
  readonly words: readonly DayWords[];
  readonly revision: {
    readonly version_label: string | null;
    readonly available: boolean;
  };
  readonly note: string | null;
}

export interface SampleData extends JourneyData {
  readonly sessions: readonly SampleSession[];
  // Các khoảng Truyện này tắt ghi hoạt động.
  readonly gaps: readonly DayRange[];
}

// Phiên bắt đầu ở bản thảo độc lập mà bài nay thuộc Truyện này (P-C44).
export const writtenAsDraft = (
  data: SampleData,
  session: SampleSession,
): boolean =>
  session.scope_id === null &&
  sessionDoc(data, session)?.story_id === data.story_id;

function inScope(
  data: SampleData,
  session: SampleSession,
  scope: string,
): boolean {
  if (scope === "all") return true;
  const moved = writtenAsDraft(data, session);
  if (scope === "standalone") return session.scope_id === null && !moved;
  if (session.scope_id !== data.story_id && !moved) return false;
  const volume = scopeVolume(scope);
  return volume === null || sessionDoc(data, session)?.volume_id === volume;
}

export const sessionDoc = (
  data: SampleData,
  session: SampleSession,
): JourneyDoc | undefined =>
  data.docs.find((doc) => doc.doc_id === session.doc_id);

// Khoảng tắt ghi nằm trong kỳ. Khoảng này của Truyện nên không hiện ở bản thảo độc lập.
export function gapsIn(
  data: SampleData,
  filter: JourneyFilter,
): readonly DayRange[] {
  if (filter.scope === "standalone") return [];
  const range = shownRange(data.today, filter);
  return data.gaps
    .filter(
      (gap) =>
        gap.from_day <= range.through_day && gap.through_day >= range.from_day,
    )
    .map((gap) => ({
      from_day: gap.from_day < range.from_day ? range.from_day : gap.from_day,
      through_day:
        gap.through_day > range.through_day
          ? range.through_day
          : gap.through_day,
    }));
}

// Phiên của kỳ, mới nhất trước. Phiên qua nửa đêm tính một lần, ở ngày bắt đầu.
export function sessionsIn(
  data: SampleData,
  filter: JourneyFilter,
): readonly SampleSession[] {
  const range = shownRange(data.today, filter);
  return data.sessions
    .filter(
      (session) =>
        within(session.local_day, range) &&
        inScope(data, session, filter.scope),
    )
    .sort((a, b) => b.started_utc_ms - a.started_utc_ms);
}

export interface WikiDay {
  readonly day: string;
  readonly words: number;
  readonly minutes: number;
}

// Sản lượng tính từ phiên của màn mẫu, cùng dạng và cùng quy tắc với `jour_output_get`: số tiếng theo ngày của từng
// lượt gõ, phiên và phút theo ngày bắt đầu. `null` là chưa đo hoặc thiếu căn cứ, khác với 0.
export function outputIn(
  data: SampleData,
  request: OutputRequest,
  wiki: readonly WikiDay[] = [],
): JourOutputGetRes {
  const sessions = data.sessions.filter((item) =>
    inScope(data, item, request.scope),
  );
  const gaps = request.scope === "standalone" ? [] : data.gaps;
  const days: JourOutputDay[] = [];
  for (
    let day = request.from_day;
    day <= request.through_day;
    day = addDays(day, 1)
  ) {
    const words = sum(
      sessions.flatMap((item) =>
        item.words.filter((typed) => typed.day === day),
      ),
      (typed) => typed.words,
    );
    const started = sessions.filter((item) => item.local_day === day);
    const active = started.map((item) => item.active_ms);
    const known = active.filter((ms) => ms !== null);
    const minutes =
      scopeVolume(request.scope) !== null || known.length < active.length
        ? null
        : sum(known, (ms) => ms) / MINUTE_MS;
    const profile = request.include_wiki
      ? {
          words: 0,
          minutes: 0,
          ...wiki.find((item) => item.day === day),
        }
      : null;
    const typed = started.filter((item) =>
      item.words.some((count) => count.words > 0),
    );
    const amounts: JourOutputAmounts = {
      words: words + (profile?.words ?? 0),
      minutes: minutes === null ? null : minutes + (profile?.minutes ?? 0),
      sessions: typed.length,
      ...(profile && {
        wiki_words: profile.words,
        wiki_minutes: profile.minutes,
      }),
    };
    const off = gaps.some((gap) => within(day, gap));
    const empty = !amounts.words && !amounts.sessions && !amounts.minutes;
    if (off && empty)
      days.push({
        day,
        amounts: { words: null, minutes: null, sessions: null },
        status: "unmeasured",
      });
    else
      days.push({
        day,
        amounts,
        status: off ? "partially_measured" : "measured",
      });
  }
  const measured = days
    .filter((item) => item.status !== "unmeasured")
    .map((item) => item.amounts);
  const total = (
    key: Exclude<keyof JourOutputAmounts, "drafts_untimed">,
  ): number | null => {
    const values = measured.map((item) => item[key] ?? null);
    const known = values.filter((value) => value !== null);
    return !values.length || known.length < values.length
      ? null
      : sum(known, (value) => value);
  };
  return {
    days,
    total: {
      words: total("words"),
      minutes: total("minutes"),
      sessions: total("sessions"),
      ...(request.include_wiki && {
        wiki_words: total("wiki_words") ?? undefined,
        wiki_minutes: total("wiki_minutes") ?? undefined,
      }),
    },
  };
}

const sum = <Item>(
  items: readonly Item[],
  value: (item: Item) => number,
): number => items.reduce((total, item) => total + value(item), 0);
