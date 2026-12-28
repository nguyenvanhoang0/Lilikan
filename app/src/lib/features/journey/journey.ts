// Quy tắc thuần của Hành trình viết (phiếu P-B72; A26 mục 2 và 4). Không đọc bộ mẫu, không giữ trạng thái, để phiếu
// nối lệnh chỉ thay nguồn dữ liệu.
import type { JourMilestone } from "../../types/gen/JourMilestone";
import type { JourNote } from "../../types/gen/JourNote";
import type { JourSession } from "../../types/gen/JourSession";

// Mỗi lần nạp thêm 24 phiên: bằng mặc định của `lib.page_size` ở `danh_muc_ma.toml`.
export const SESSION_BATCH = 24;

// Kỳ là bảy ngày liền nhau, kỳ gần nhất kết thúc hôm nay.
const PERIOD_DAYS = 7;
const DAY_MS = 86_400_000;
const MINUTE_MS = 60_000;

export type JourneyTab = "sessions" | "milestones" | "progress" | "output";
export type JourneyPeriodKey = "current" | "previous";

export interface JourneyFilter {
  // "all", "story", "standalone" hoặc `volume:<volume_id>`.
  readonly scope: string;
  readonly period: JourneyPeriodKey;
}

export const DEFAULT_FILTER: JourneyFilter = {
  scope: "story",
  period: "current",
};

export interface DayRange {
  readonly from_day: string;
  readonly through_day: string;
}

export interface JourneyDoc {
  readonly doc_id: string;
  readonly title: string;
  // `null` là bản thảo độc lập.
  readonly story_id: string | null;
  readonly chapter_no: number | null;
  readonly volume_id: string | null;
}

export interface DayWords {
  readonly day: string;
  readonly words: number;
}

// `JourSession` của lõi cộng những phần lõi chưa trả: số tiếng theo ngày và mốc của phiên.
export interface JourneySession extends JourSession {
  readonly notes?: readonly JourNote[];
  // Số tiếng viết thêm theo ngày của từng lượt gõ; phiên qua nửa đêm có hai ngày.
  readonly words: readonly DayWords[];
  readonly revision: {
    readonly version_label: string | null;
    readonly available: boolean;
  };
  readonly note: string | null;
}

export interface JourneyMilestone extends JourMilestone {
  // Ẩn cột mốc không đổi dấu ghim.
  readonly pinned: boolean;
}

export const STAGES = ["draft_done", "edited", "ready", "published"] as const;
export type JourneyStage = (typeof STAGES)[number];

export interface StageCount {
  readonly volume_id: string | null;
  readonly stage: JourneyStage;
  readonly count: number;
}

export interface JourneyVolume {
  readonly volume_id: string;
  readonly title: string;
}

export interface JourneyData {
  // Ngày địa phương lúc đọc, `YYYY-MM-DD`.
  readonly today: string;
  readonly story_id: string;
  readonly story_title: string;
  // Chương đang viết, đích của «Mở Chương N».
  readonly current_doc_id: string | null;
  readonly volumes: readonly JourneyVolume[];
  readonly docs: readonly JourneyDoc[];
  readonly sessions: readonly JourneySession[];
  // Các khoảng Truyện này tắt ghi hoạt động.
  readonly gaps: readonly DayRange[];
  readonly milestones: readonly JourneyMilestone[];
  readonly stages: readonly StageCount[];
}

export type MilestoneAction =
  | { readonly kind: "create"; readonly milestone: JourneyMilestone }
  | { readonly kind: "undo_create"; readonly milestone_id: string }
  | {
      readonly kind: "rename";
      readonly milestone_id: string;
      readonly name: string;
    }
  | {
      readonly kind: "pin";
      readonly milestone_id: string;
      readonly pinned: boolean;
    }
  | {
      readonly kind: "hide";
      readonly milestone_id: string;
      readonly hidden: boolean;
    };

// Nơi màn nhờ bên ngoài mở; màn không tự biết tuyến.
export type JourneyLink =
  | { readonly kind: "revision"; readonly session_id: string }
  | { readonly kind: "doc"; readonly doc_id: string }
  | { readonly kind: "progress" | "log_options" | "tools" | "goals" };

// Tính ngày bằng UTC để đổi giờ mùa hè không làm lệch một ngày.
export function addDays(day: string, count: number): string {
  return new Date(Date.parse(`${day}T00:00:00Z`) + count * DAY_MS)
    .toISOString()
    .slice(0, 10);
}

export function periodRange(today: string, key: JourneyPeriodKey): DayRange {
  const through_day = key === "current" ? today : addDays(today, -PERIOD_DAYS);
  return { from_day: addDays(through_day, 1 - PERIOD_DAYS), through_day };
}

const within = (day: string, range: DayRange): boolean =>
  day >= range.from_day && day <= range.through_day;

const VOLUME_PREFIX = "volume:";

export const volumeScope = (volume_id: string): string =>
  VOLUME_PREFIX + volume_id;

export const scopeVolume = (scope: string): string | null =>
  scope.startsWith(VOLUME_PREFIX) ? scope.slice(VOLUME_PREFIX.length) : null;

// Lõi mới lọc theo Truyện và bản thảo (`JourSessionFilter`), nên lọc theo Quyển ở đây qua Doc đầu phiên.
function inScope(
  data: JourneyData,
  session: JourneySession,
  scope: string,
): boolean {
  if (scope === "all") return true;
  if (scope === "standalone") return session.scope_id === null;
  if (session.scope_id !== data.story_id) return false;
  const volume = scopeVolume(scope);
  return volume === null || sessionDoc(data, session)?.volume_id === volume;
}

export const sessionDoc = (
  data: JourneyData,
  session: JourneySession,
): JourneyDoc | undefined =>
  data.docs.find((doc) => doc.doc_id === session.doc_id);

// Khoảng tắt ghi nằm trong kỳ. Khoảng này của Truyện nên không hiện ở bản thảo độc lập.
export function gapsIn(
  data: JourneyData,
  filter: JourneyFilter,
): readonly DayRange[] {
  if (filter.scope === "standalone") return [];
  const range = periodRange(data.today, filter.period);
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
  data: JourneyData,
  filter: JourneyFilter,
): readonly JourneySession[] {
  const range = periodRange(data.today, filter.period);
  return data.sessions
    .filter(
      (session) =>
        within(session.local_day, range) &&
        inScope(data, session, filter.scope),
    )
    .sort((a, b) => b.started_utc_ms - a.started_utc_ms);
}

export type SessionRow =
  | {
      readonly kind: "session";
      readonly key: string;
      readonly session: JourneySession;
    }
  | { readonly kind: "gap"; readonly key: string; readonly gap: DayRange };

// Xếp khoảng tắt ghi vào đúng chỗ theo ngày giữa `limit` phiên đầu. Khoảng cũ hơn phiên cuối đang hiện chờ tới khi
// nạp hết, để hàng đã hiện không bị đẩy đi.
export function sessionRows(
  sessions: readonly JourneySession[],
  gaps: readonly DayRange[],
  limit: number,
): readonly SessionRow[] {
  const waiting = [...gaps].sort((a, b) =>
    b.through_day.localeCompare(a.through_day),
  );
  const rows: SessionRow[] = [];
  const pushGap = (gap: DayRange) =>
    rows.push({ kind: "gap", key: `gap-${gap.from_day}`, gap });
  for (const session of sessions.slice(0, limit)) {
    while (waiting[0] && waiting[0].from_day > session.local_day) {
      pushGap(waiting[0]);
      waiting.shift();
    }
    rows.push({ kind: "session", key: session.session_id, session });
  }
  if (sessions.length <= limit) waiting.forEach(pushGap);
  return rows;
}

export interface OutputDay {
  readonly range: DayRange;
  // `null` là chưa đo, khác với 0 là đã đo mà không viết thêm.
  readonly words: number | null;
}

export interface Output {
  readonly words: number;
  readonly minutes: number;
  // Phiên có thời gian viết đo được lớn hơn 0.
  readonly active_sessions: number;
  readonly days: readonly OutputDay[];
}

// Sản lượng của kỳ. Số tiếng tính theo ngày của từng lượt gõ, nên phiên mở trước kỳ vẫn góp phần nằm trong kỳ.
export function outputIn(data: JourneyData, filter: JourneyFilter): Output {
  const range = periodRange(data.today, filter.period);
  const words = new Map<string, number>();
  for (const session of data.sessions) {
    if (!inScope(data, session, filter.scope)) continue;
    for (const item of session.words)
      if (within(item.day, range))
        words.set(item.day, (words.get(item.day) ?? 0) + item.words);
  }
  const days: OutputDay[] = [...words].map(([day, count]) => ({
    range: { from_day: day, through_day: day },
    words: count,
  }));
  for (const gap of gapsIn(data, filter))
    days.push({ range: gap, words: null });
  days.sort((a, b) => a.range.from_day.localeCompare(b.range.from_day));
  const active = sessionsIn(data, filter).filter(
    (session) => (session.active_ms ?? 0) > 0,
  );
  return {
    words: [...words.values()].reduce((sum, count) => sum + count, 0),
    minutes: toMinutes(
      active.reduce((sum, session) => sum + (session.active_ms ?? 0), 0),
    ),
    active_sessions: active.length,
    days,
  };
}

export const toMinutes = (ms: number): number => Math.round(ms / MINUTE_MS);

const pad = (value: number): string => String(value).padStart(2, "0");

export function localDay(ms: number): string {
  const date = new Date(ms);
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

export const milestoneDay = (milestone: JourneyMilestone): string =>
  milestone.reached_day ?? localDay(milestone.created_utc_ms);

// Cột mốc theo Phạm vi, ngày mới trước. Lõi chỉ gắn cột mốc với Truyện hoặc Cá nhân, nên khi chọn một Quyển vẫn hiện
// cột mốc của cả Truyện.
export function milestonesIn(
  data: JourneyData,
  scope: string,
  hidden: boolean,
): readonly JourneyMilestone[] {
  if (scope === "standalone") return [];
  return data.milestones
    .filter(
      (item) =>
        item.hidden === hidden &&
        (scope === "all" ||
          (item.scope !== "personal" && item.scope.story === data.story_id)),
    )
    .sort(
      (a, b) =>
        milestoneDay(b).localeCompare(milestoneDay(a)) ||
        b.created_utc_ms - a.created_utc_ms,
    );
}

export function applyMilestoneAction(
  milestones: readonly JourneyMilestone[],
  action: MilestoneAction,
): readonly JourneyMilestone[] {
  if (action.kind === "create")
    return milestones.some(
      (item) => item.milestone_id === action.milestone.milestone_id,
    )
      ? milestones
      : [action.milestone, ...milestones];
  if (action.kind === "undo_create")
    return milestones.filter(
      (item) => item.milestone_id !== action.milestone_id,
    );
  return milestones.map((item) => {
    if (item.milestone_id !== action.milestone_id) return item;
    if (action.kind === "rename") return { ...item, name: action.name };
    if (action.kind === "pin") return { ...item, pinned: action.pinned };
    return { ...item, hidden: action.hidden };
  });
}

// Số Chương theo nhãn; `null` khi phạm vi không có tiến độ Chương.
export function stageTotals(
  data: JourneyData,
  scope: string,
): readonly { stage: JourneyStage; count: number }[] | null {
  if (scope === "standalone") return null;
  const volume = scopeVolume(scope);
  return STAGES.map((stage) => ({
    stage,
    count: data.stages
      .filter(
        (item) =>
          item.stage === stage &&
          (volume === null || item.volume_id === volume),
      )
      .reduce((sum, item) => sum + item.count, 0),
  }));
}
