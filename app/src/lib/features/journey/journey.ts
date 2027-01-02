// Quy tắc thuần của Hành trình viết (phiếu P-B72; A26 mục 2 và 4). Không đọc bộ mẫu, không giữ trạng thái, để phiếu
// nối lệnh chỉ thay nguồn dữ liệu.
import type { JourMilestone } from "../../types/gen/JourMilestone";
import type { JourOutputDay } from "../../types/gen/JourOutputDay";
import type { JourOutputGetRes } from "../../types/gen/JourOutputGetRes";
import type { JourSession } from "../../types/gen/JourSession";

// Mỗi lần nạp thêm 24 phiên: bằng mặc định của `lib.page_size` ở `danh_muc_ma.toml`.
export const SESSION_BATCH = 24;

// Kỳ là bảy ngày liền nhau, kỳ gần nhất kết thúc hôm nay.
const PERIOD_DAYS = 7;
const DAY_MS = 86_400_000;
const MINUTE_MS = 60_000;

// Vì sao không còn thấy bài ở nơi đã viết: đang ở Lưu trữ, hoặc đã dời đi hay đã xóa (lõi không tách hai việc này).
export type LostPlace = "archived" | "gone";
export type DocPlace = JourneyDoc | LostPlace;

export type JourneyTab = "sessions" | "milestones" | "progress" | "output";

export interface JourneyFilter {
  // "all", "story", "standalone" hoặc `volume:<volume_id>`.
  readonly scope: string;
  // Ngày cuối của kỳ bảy ngày; `null` là kỳ kết thúc hôm nay, qua nửa đêm thì dời theo.
  readonly through: string | null;
  // Ngày đang xem ở mục Phiên, mở từ hàng của Sản lượng; trống là cả kỳ.
  readonly day?: JourOutputDay;
}

export const DEFAULT_FILTER: JourneyFilter = {
  scope: "story",
  through: null,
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
  // Tên Truyện đang chứa bài, khi bài không thuộc Truyện đang xem.
  readonly story_title?: string | null;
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

export function periodRange(today: string, through: string | null): DayRange {
  const through_day = through ?? today;
  return { from_day: addDays(through_day, 1 - PERIOD_DAYS), through_day };
}

// Kỳ liền trước hoặc liền sau. Kỳ sau không vượt quá hôm nay nên có thể chồng lên kỳ đang xem.
export function stepPeriod(
  today: string,
  through: string | null,
  direction: -1 | 1,
): string | null {
  return periodEnding(
    today,
    addDays(through ?? today, direction * PERIOD_DAYS),
  );
}

// Kỳ kết thúc ở một ngày; từ hôm nay trở đi là kỳ hiện tại.
const periodEnding = (today: string, day: string): string | null =>
  day >= today ? null : day;

// Kỳ để thấy một ngày: kỳ hiện tại khi ngày còn nằm trong đó, không thì kỳ kết thúc đúng ngày đó.
export const periodWith = (today: string, day: string): string | null =>
  within(day, periodRange(today, null)) ? null : periodEnding(today, day);

export const within = (day: string, range: DayRange): boolean =>
  day >= range.from_day && day <= range.through_day;

// Ngày đang lọc. Qua nửa đêm kỳ dời đi, ngày rơi ra ngoài kỳ thì thôi lọc.
export function shownDay(
  today: string,
  { day, through }: JourneyFilter,
): JourOutputDay | undefined {
  return day && within(day.day, periodRange(today, through)) ? day : undefined;
}

export function shownRange(today: string, filter: JourneyFilter): DayRange {
  const day = shownDay(today, filter)?.day;
  return day
    ? { from_day: day, through_day: day }
    : periodRange(today, filter.through);
}

const VOLUME_PREFIX = "volume:";

export const volumeScope = (volume_id: string): string =>
  VOLUME_PREFIX + volume_id;

export const scopeVolume = (scope: string): string | null =>
  scope.startsWith(VOLUME_PREFIX) ? scope.slice(VOLUME_PREFIX.length) : null;

// Mỗi bài một lần, giữ thứ tự của lõi (viết lâu nhất trước): bài đổi nơi giữa phiên có hai mục cùng ID.
export const sessionDocs = ({
  docs,
}: Pick<JourSession, "docs">): JourSession["docs"] =>
  docs.filter(
    (doc, index) =>
      docs.findIndex((item) => item.doc_id === doc.doc_id) === index,
  );

// Phần tối thiểu để xếp hàng; phiên của kho thật và của màn mẫu mang thêm phần riêng.
type Placed = Pick<JourSession, "session_id" | "local_day">;

export type SessionRow<Session extends Placed = JourSession> =
  | {
      readonly kind: "session";
      readonly key: string;
      readonly session: Session;
    }
  | { readonly kind: "gap"; readonly key: string; readonly gap: DayRange };

// Xếp khoảng tắt ghi vào đúng chỗ theo ngày giữa `limit` phiên đầu. Khoảng cũ hơn phiên cuối đang hiện chờ tới khi
// nạp hết, để hàng đã hiện không bị đẩy đi.
export function sessionRows<Session extends Placed>(
  sessions: readonly Session[],
  gaps: readonly DayRange[],
  limit: number,
): readonly SessionRow<Session>[] {
  const waiting = [...gaps].sort((a, b) =>
    b.through_day.localeCompare(a.through_day),
  );
  const rows: SessionRow<Session>[] = [];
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

export interface SessionRequest extends DayRange {
  readonly scope: string;
}

// Mục Phiên của một kỳ, đã lọc theo phạm vi ở lõi.
export interface SessionPage {
  readonly sessions: readonly JourSession[];
  // Các ngày chưa đo vì tắt ghi; `null` khi không đọc được, phiên vẫn hiện.
  readonly gaps: readonly DayRange[] | null;
  // Ngày của phiên gần nhất trước kỳ, không có thì sau kỳ; chỉ có khi kỳ không có phiên.
  readonly nearest: string | null;
  // Cả nhật ký chưa có phiên nào, ở mọi phạm vi.
  readonly blank: boolean;
}

export type ReadSessions = (request: SessionRequest) => Promise<SessionPage>;

// Một lượt đọc Sản lượng của màn; nơi nối đổi sang yêu cầu của lõi.
export interface OutputRequest extends SessionRequest {
  readonly include_wiki: boolean;
}

export type ReadOutput = (request: OutputRequest) => Promise<JourOutputGetRes>;

// Hồ sơ Wiki chỉ thuộc Truyện hoặc cả Thư viện; lõi từ chối `include_wiki` ở Quyển và bản thảo độc lập.
export const scopeHasWiki = (scope: string): boolean =>
  scope === "all" || scope === "story";

// Các ngày chưa đo liền nhau gộp thành khoảng, để câu dẫn không kể từng ngày.
export function unmeasuredRanges(days: readonly JourOutputDay[]): DayRange[] {
  const ranges: DayRange[] = [];
  for (const { day, status } of days) {
    if (status !== "unmeasured") continue;
    const last = ranges.at(-1);
    if (last && addDays(last.through_day, 1) === day)
      ranges[ranges.length - 1] = { ...last, through_day: day };
    else ranges.push({ from_day: day, through_day: day });
  }
  return ranges;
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

// Ngày đầu của kỳ kế tiếp, như lõi: tuần bắt đầu từ thứ Hai.
export function nextPeriodStart(period: "day" | "week", today: string): string {
  if (period === "day") return addDays(today, 1);
  const weekday = new Date(`${today}T00:00:00Z`).getUTCDay();
  return addDays(today, weekday === 0 ? 1 : 8 - weekday);
}

export const periodStart = (period: "day" | "week", today: string): string =>
  period === "day" ? today : addDays(nextPeriodStart(period, today), -7);
