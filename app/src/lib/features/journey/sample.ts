// Dữ liệu mẫu của Hành trình viết (phiếu P-B72). Ngày mẫu cố định 23/11/2026. Số theo bản sao A26 (kỳ 17–23/11: 1.652
// tiếng của Truyện), chỉ mượn ID Truyện, Quyển, Doc của `SAMPLE_WORKSPACE`; phiên tháng 12 của bộ mẫu không dùng.
// Thay đổi giữ trong bộ nhớ; tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type { DocId } from "../../types/gen/DocId";
import type { StoryId } from "../../types/gen/StoryId";
import type { GoalChange, JourneyGoal } from "./goals";
import {
  addDays,
  applyMilestoneAction,
  DEFAULT_FILTER,
  localDay,
  type JourneyFilter,
  type JourneyLink,
  type JourneyMilestone,
  type MilestoneAction,
  type OutputRequest,
} from "./journey";
import {
  outputIn,
  type DayWords,
  type SampleData,
  type SampleSession,
  type WikiDay,
} from "./sample-rules";

const STORY = "00000000-0000-0000-0000-000000000010";
const VOLUME_1 = "1d0b6a52-7c1e-5b0c-9a55-0c5f3b1e7a01";
const VOLUME_2 = "00000000-0000-0000-0000-000000000012";
const BRIDGE_DOC = "00000000-0000-0000-0000-000000000014";
const MANY_SESSIONS = 500;
const MINUTE = 60_000;
const at = (month: number, day: number, hour: number, minute: number) =>
  new Date(2026, month - 1, day, hour, minute).getTime();
const NOW = at(11, 23, 10, 0);
export const TODAY = localDay(NOW);

const sampleId = (prefix: string, no: number): string =>
  `${prefix}-0000-5000-8000-${String(no).padStart(12, "0")}`;
const docId = (no: number): string =>
  no === 12 ? BRIDGE_DOC : sampleId("d0c50000", no);
const DRAFT_DOC = docId(99);

const chapter = (chapter_no: number, title: string, volume_id: string) => ({
  doc_id: docId(chapter_no),
  title,
  story_id: STORY,
  chapter_no,
  volume_id,
});

function session(
  no: number,
  doc_id: string,
  started_utc_ms: number,
  length: number,
  active: number | null,
  words: readonly number[],
  extra: Partial<SampleSession> = {},
): SampleSession {
  const local_day = localDay(started_utc_ms);
  return {
    session_id: sampleId("5e550000", no),
    local_day,
    started_utc_ms,
    ended_utc_ms: started_utc_ms + length * MINUTE,
    open: false,
    end_estimated: false,
    active_ms: active === null ? null : active * MINUTE,
    total_active_ms: active === null ? null : active * MINUTE,
    scope_id: doc_id === DRAFT_DOC ? null : STORY,
    doc_id: doc_id as DocId,
    targets: [{ doc_id: doc_id as DocId, version_id: null, available: true }],
    docs: [],
    note_count: extra.note ? 1 : 0,
    words: words.map((count, index): DayWords => ({
      day: addDays(local_day, index),
      words: count,
    })),
    revision: { version_label: null, available: true },
    note: null,
    ...extra,
  };
}

const SESSIONS: readonly SampleSession[] = [
  session(1, BRIDGE_DOC, at(11, 21, 9, 58), 45, 38, [412], {
    note: "Đã viết xong cảnh đầu cầu.",
  }),
  session(2, BRIDGE_DOC, at(11, 18, 20, 40), 4, 0, [0]),
  session(3, docId(11), at(11, 17, 21, 10), 74, 62, [1240], {
    revision: { version_label: "v1.4", available: true },
  }),
  session(4, DRAFT_DOC, at(11, 17, 18, 40), 15, 12, [150]),
  // Phiên qua nửa đêm: 120 tiếng ngày 14/11, 130 tiếng ngày 15/11. Mốc của phiên không còn.
  session(5, docId(9), at(11, 14, 23, 48), 25, 21, [120, 130], {
    revision: { version_label: null, available: false },
  }),
  // Bản sao không ghi số tiếng của phiên này; số ở đây là số mẫu.
  session(6, docId(10), at(11, 14, 8, 20), 50, 44, [860], {
    revision: { version_label: "v1.2", available: true },
  }),
];

// Đủ 500 phiên của Truyện, dồn cả vào kỳ 17–23/11 để ca đo nạp thêm có nghĩa; tránh hai ngày tắt ghi. Vì vậy tình huống
// này có số tổng khác 1.652.
const MANY_DAYS = [17, 18, 21, 22, 23];
function manySessions(): readonly SampleSession[] {
  const own = SESSIONS.filter(
    (item) => item.scope_id !== null && item.started_utc_ms >= at(11, 17, 0, 0),
  ).length;
  const extra = Array.from({ length: MANY_SESSIONS - own }, (_, index) =>
    session(
      100 + index,
      docId(9 + (index % 4)),
      at(11, MANY_DAYS[index % MANY_DAYS.length] ?? 17, 0, 1 + index),
      6,
      // Cứ mười phiên có một phiên lõi không đủ căn cứ để tính thời gian.
      index % 10 === 9 ? null : 1 + (index % 5),
      [5 + (index % 20)],
    ),
  );
  return [...SESSIONS, ...extra];
}

const milestone = (
  no: number,
  name: string,
  personal: boolean,
  reached_day: string | null,
  created_utc_ms: number,
  pinned = false,
): JourneyMilestone => ({
  milestone_id: sampleId("3a5e0000", no),
  name,
  scope: personal ? "personal" : { story: STORY as StoryId },
  reached_day,
  hidden: false,
  created_utc_ms,
  pinned,
});

const DATA: SampleData = {
  today: TODAY,
  story_id: STORY,
  story_title:
    SAMPLE_WORKSPACE.stories.find((item) => item.story_id === STORY)?.title ??
    "",
  current_doc_id: BRIDGE_DOC,
  // Bản sao chỉ có Quyển 2 ở Phạm vi; Quyển 1 chưa có trong bộ mẫu.
  volumes: SAMPLE_WORKSPACE.volumes
    .filter((item) => item.volume_id === VOLUME_2)
    .map((item) => ({
      volume_id: item.volume_id,
      title: `${item.title} · Gió chướng`,
    })),
  docs: [
    chapter(9, "Nhà ngoại", VOLUME_1),
    chapter(10, "Đò ngang", VOLUME_2),
    chapter(11, "Lá thư gấp tư", VOLUME_2),
    chapter(12, "Cầu Bến Gió", VOLUME_2),
    {
      doc_id: DRAFT_DOC,
      title: "Một chiều ven sông",
      story_id: null,
      chapter_no: null,
      volume_id: null,
    },
  ],
  sessions: SESSIONS,
  gaps: [{ from_day: "2026-11-19", through_day: "2026-11-20" }],
  milestones: [
    milestone(1, "Viết lại cảnh lá thư", false, null, at(11, 23, 8, 0)),
    // Ngày đạt 14/11, tạo sau đó một ngày: hàng phải hiện ngày đạt.
    milestone(
      2,
      "Xong bản thô Quyển 1",
      false,
      "2026-11-14",
      at(11, 15, 9, 0),
      true,
    ),
    milestone(3, "Bắt đầu Quyển 2", true, null, at(11, 2, 9, 0)),
  ],
  // Cộng hai Quyển được 12, 8, 2, 5 như bản sao; cách chia là số mẫu.
  stages: [
    { volume_id: VOLUME_1, stage: "draft_done", count: 7 },
    { volume_id: VOLUME_1, stage: "edited", count: 5 },
    { volume_id: VOLUME_1, stage: "published", count: 4 },
    { volume_id: VOLUME_2, stage: "draft_done", count: 5 },
    { volume_id: VOLUME_2, stage: "edited", count: 3 },
    { volume_id: VOLUME_2, stage: "ready", count: 2 },
    { volume_id: VOLUME_2, stage: "published", count: 1 },
  ],
};

// Chữ viết ở hồ sơ Wiki: ngày 19/11 tắt ghi một lúc nên thành đo một phần khi xem gồm Wiki, ngày 22/11 chỉ viết hồ sơ.
const WIKI: readonly WikiDay[] = [
  { day: "2026-11-17", words: 500, minutes: 25 },
  { day: "2026-11-19", words: 100, minutes: 5 },
  { day: "2026-11-22", words: 300, minutes: 20 },
];

function sampleData(situation: ViewState): SampleData {
  if (situation === "first")
    return { ...DATA, sessions: [], gaps: [], milestones: [], stages: [] };
  if (situation === "many") return { ...DATA, sessions: manySessions() };
  return DATA;
}

// Báo cho nơi vẽ đọc lại khi kho mẫu đổi.
class Watched {
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });
  protected track(): void {
    this.#subscribe();
  }
  protected changed(): void {
    this.#notify();
  }
}

export class JourneySampleStore extends Watched {
  // Các nơi màn đã nhờ mở, theo thứ tự.
  readonly opened: JourneyLink[] = [];
  readonly filter: JourneyFilter;
  #data: SampleData;
  #situation: ViewState;
  #clock = NOW;

  constructor(situation: ViewState) {
    super();
    this.#situation = situation;
    this.#data = sampleData(situation);
    this.filter =
      situation === "no_match"
        ? { scope: "standalone", through: "2026-11-16" }
        : DEFAULT_FILTER;
  }

  get data(): SampleData {
    this.track();
    return this.#data;
  }

  get situation(): ViewState {
    this.track();
    return this.#situation;
  }

  output(request: OutputRequest) {
    const wiki = this.#situation === "first" ? [] : WIKI;
    return Promise.resolve(outputIn(this.#data, request, wiki));
  }

  // Mỗi lần gọi muộn hơn một chút để cột mốc tạo sau đứng trước.
  now(): number {
    this.#clock += 1;
    return this.#clock;
  }

  apply(action: MilestoneAction): void {
    this.#data = {
      ...this.#data,
      milestones: applyMilestoneAction(this.#data.milestones, action),
    };
    this.changed();
  }

  // Kho hết bận hoặc hết bị giữ.
  retry(): void {
    this.#situation = "normal";
    this.changed();
  }
}

const stores = new Map<ViewState, JourneySampleStore>();

export function sampleStore(situation: ViewState): JourneySampleStore {
  // Hai tình huống này hết sau khi thử lại; mở lại màn thì gặp lại từ đầu.
  if (situation === "busy" || situation === "locked")
    return new JourneySampleStore(situation);
  const store = stores.get(situation) ?? new JourneySampleStore(situation);
  stores.set(situation, store);
  return store;
}

const goal = (
  no: number,
  target: number,
  extra: Partial<JourneyGoal> = {},
): JourneyGoal => ({
  goal_id: sampleId("60a10000", no),
  measure: "words",
  scope_kind: "story",
  scope_id: STORY,
  period_kind: "day",
  state: "active",
  target,
  scheduled: null,
  pinned: true,
  // Đặt từ trước hôm nay của bộ mẫu.
  created_utc_ms: Date.parse("2026-11-01T08:00:00+07:00"),
  ...extra,
});

// `?goals=1` kèm mục tiêu theo phút, `?goals=2` có một mục tiêu ngày đang tạm dừng.
const GOALS: Readonly<Record<string, readonly JourneyGoal[]>> = {
  "0": [],
  "1": [goal(1, 800), goal(2, 45, { measure: "minutes" })],
  "2": [goal(1, 800), goal(3, 500, { state: "paused" })],
};

export class GoalSampleStore extends Watched {
  readonly story_id = STORY;
  readonly story_title = DATA.story_title;
  #goals: readonly JourneyGoal[];

  constructor(count: string) {
    super();
    this.#goals = GOALS[count] ?? [];
  }

  get goals(): readonly JourneyGoal[] {
    this.track();
    return this.#goals;
  }

  // Ghi thay đổi và trả hàm hoàn tác.
  apply(change: GoalChange): () => void {
    const before = this.#goals;
    this.#set(
      change.kind === "create"
        ? [...before, change.goal]
        : before.map((item) =>
            item.goal_id === change.goal.goal_id ? change.goal : item,
          ),
    );
    return () => this.#set(before);
  }

  #set(goals: readonly JourneyGoal[]): void {
    this.#goals = goals;
    this.changed();
  }
}

const goalStores = new Map<string, GoalSampleStore>();

export function goalStore(count: string): GoalSampleStore {
  const store = goalStores.get(count) ?? new GoalSampleStore(count);
  goalStores.set(count, store);
  return store;
}
