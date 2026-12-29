// Dữ liệu mẫu của Lưu trữ (phiếu P-B80), dựng từ `SAMPLE_WORKSPACE` và phần còn thiếu ghi ngay ở đây theo bản thử
// A20 (hằng `CH`, `Q3CH`, `BASE`). Hai màn dùng chung một kho để đi từ thông báo sang Lưu trữ vẫn thấy đúng mục.
// Thay đổi giữ trong bộ nhớ; tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import {
  applyCommand,
  type ArchiveChapter,
  type ArchiveCommand,
  type ArchiveDraft,
  type ArchiveOther,
  type ArchiveState,
  type ArchiveVolume,
  type Batch,
  type CommandOutcome,
  type Group,
  type ItemKind,
  type StoryRef,
} from "./archive";

const WHARF_BRIDGE = SAMPLE_WORKSPACE.chapters.find(
  (item) => item.title === "Cầu Bến Gió",
);
const STORY = SAMPLE_WORKSPACE.stories.find(
  (item) => item.story_id === WHARF_BRIDGE?.story_id,
);

// ID cố định cho phần bộ mẫu chung chưa có. `group`: 1 Quyển, 2 Chương, 3 bản thảo, 4 mục khác, 5 Truyện.
const sampleId = (group: number, index: number): string =>
  `b8000000-0000-4000-8${String(group).padStart(3, "0")}-${String(index).padStart(12, "0")}`;

export const SAMPLE_TODAY = "2026-12-18";

const STORY_ID = STORY?.story_id ?? sampleId(5, 1);
const LUC_THUY = sampleId(5, 2);
const FLOATING_MARKET = sampleId(5, 3);

const STORIES: readonly StoryRef[] = [
  { id: STORY_ID, title: STORY?.title ?? "Mùa gió chướng" },
  { id: sampleId(5, 4), title: "Chậu mai của ông Bảy" },
  { id: LUC_THUY, title: "Bến Lục Thủy" },
  { id: FLOATING_MARKET, title: "Chợ nổi" },
];

export const VOLUME_2 = WHARF_BRIDGE?.volume_id ?? sampleId(1, 2);
const volumeId = (number: number): string =>
  number === 2 ? VOLUME_2 : sampleId(1, number);
const LUC_THUY_VOLUME = sampleId(1, 101);

const volume = (
  number: number,
  title: string,
  extra: Partial<ArchiveVolume> = {},
): ArchiveVolume => ({
  id: volumeId(number),
  story_id: STORY_ID,
  number,
  title,
  anchors: 0,
  planned_scenes: 0,
  ...extra,
});

const VOLUMES: readonly ArchiveVolume[] = [
  volume(2, "Gió chướng", { edited: "hôm nay" }),
  volume(3, "Ra cửa sông", { anchors: 1 }),
  volume(4, "Nước rong"),
  volume(5, "Con nước lớn"),
  volume(6, "Sổ tay bến sông"),
  volume(7, "Mùa cá"),
  volume(8, "Ngược dòng"),
  {
    ...volume(1, "Chín đêm"),
    id: LUC_THUY_VOLUME,
    story_id: LUC_THUY,
  },
];

const chapter = (
  number: number,
  volumeNumber: number,
  title: string,
  extra: Partial<ArchiveChapter> = {},
): ArchiveChapter => ({
  id: sampleId(2, number),
  story_id: STORY_ID,
  volume_id: volumeId(volumeNumber),
  number,
  title,
  label: `Chương ${String(number)} · ${title}`,
  note: "02/11",
  stage: "planned",
  words: null,
  attached: [],
  ...extra,
});

const WAITING_WHARF = sampleId(2, 34);
const LUC_THUY_CHAPTER = sampleId(2, 101);

const chapters = (attached: readonly Group[]): readonly ArchiveChapter[] => [
  chapter(11, 2, "Lá thư gấp tư", {
    note: "Hôm qua",
    stage: "drafted",
    words: 2767,
  }),
  chapter(12, 2, "Cầu Bến Gió", {
    id: WHARF_BRIDGE?.chapter_id ?? sampleId(2, 12),
    note: "Đang dở · Hôm nay",
    stage: "writing",
    words: 3164,
    attached,
  }),
  chapter(13, 2, "Con nước ròng"),
  chapter(14, 2, "Ngọn đèn dầu"),
  chapter(28, 3, "Cửa sông", {
    note: "Tuần trước",
    stage: "drafted",
    words: 2410,
  }),
  chapter(29, 3, "Nước lợ", {
    note: "Tuần trước",
    stage: "writing",
    words: 1208,
  }),
  chapter(30, 3, "Hàng đáy", { note: "05/11" }),
  chapter(31, 3, "Biển động", { note: "05/11" }),
  chapter(34, 4, "Bến đợi", { label: "Bến đợi" }),
  chapter(35, 4, "Đêm trên sông"),
  chapter(36, 5, "Nước lên"),
  chapter(37, 5, "Ghe về"),
  chapter(38, 8, "Con nước ngược"),
  chapter(39, 8, "Qua vàm"),
  chapter(1, 1, "Đêm đầu tiên", {
    id: LUC_THUY_CHAPTER,
    story_id: LUC_THUY,
    volume_id: LUC_THUY_VOLUME,
  }),
];

const draft = (
  index: number,
  volumeNumber: number,
  title: string,
  words: number,
): ArchiveDraft => ({
  id: sampleId(3, index),
  story_id: STORY_ID,
  volume_id: volumeId(volumeNumber),
  title,
  words,
});

const DRAFTS: readonly ArchiveDraft[] = [
  draft(1, 3, "Ghi chép cửa sông", 820),
  draft(2, 4, "Nháp mùa nước rong", 410),
  draft(3, 5, "Lời ru trên ghe", 265),
  draft(4, 6, "Từ vựng sông nước", 540),
];

const CHAPTER_12_ATTACHED: readonly Group[] = [
  { code: "chapter_doc", count: 2 },
  { code: "chapter_note", count: 3 },
  { code: "doc_version", count: 4 },
];
const MANY_ATTACHED: readonly Group[] = [
  { code: "chapter_doc", count: 20 },
  { code: "chapter_note", count: 60 },
  { code: "doc_version", count: 120 },
];

interface Entry {
  day: string;
  root: string;
  members?: readonly string[];
  other?: ArchiveOther;
}

let otherIndex = 0;

function other(
  day: string,
  kind: ItemKind,
  name: string,
  storyId: string | null,
  place: string,
  extra: Partial<ArchiveOther> = {},
): Entry {
  otherIndex += 1;
  const id = sampleId(4, otherIndex);
  return {
    day,
    root: id,
    other: { id, kind, name, story_id: storyId, place, attached: [], ...extra },
  };
}

const VOLUME_4_BATCH: Entry = {
  day: "2026-12-17",
  root: volumeId(4),
  members: [sampleId(2, 35), sampleId(3, 2)],
};

const HEAD: readonly Entry[] = [
  { day: "2026-12-17", root: WAITING_WHARF },
  VOLUME_4_BATCH,
  other("2026-12-16", "story", "Chậu mai của ông Bảy", sampleId(5, 4), "Kệ", {
    attached: [
      { code: "chapter", count: 9 },
      { code: "doc", count: 3 },
      { code: "wiki_profile", count: 12 },
      { code: "tl_timeline", count: 1 },
    ],
  }),
  other(
    "2026-12-16",
    "doc",
    "Lá thư gấp tư · bản tả cảnh bến sông sau trận nước lớn cuối mùa",
    STORY_ID,
    "Mùa gió chướng › Quyển 1 · Mùa nước nổi",
  ),
  other(
    "2026-12-15",
    "wiki_profile",
    "Người giữ đèn",
    STORY_ID,
    "Mùa gió chướng › Wiki",
    { uses: 30 },
  ),
  other(
    "2026-12-15",
    "doc_version",
    "Lần viết trước khi đổi đoạn kết",
    STORY_ID,
    "Mùa gió chướng › Chương 12 · Cầu Bến Gió",
  ),
  other(
    "2026-12-14",
    "tl_timeline",
    "Lịch kể mùa nước",
    STORY_ID,
    "Mùa gió chướng",
    { attached: [{ code: "tl_scene", count: 6 }] },
  ),
  other(
    "2026-12-14",
    "tl_scene",
    "Đợi đò lúc trời tạnh",
    STORY_ID,
    "Mùa gió chướng › Lịch kể mùa nước",
  ),
  other("2026-12-13", "idea", "Con đò ở bến sau", null, "Độc lập › Ý tưởng"),
  other("2026-12-13", "asset", "Ảnh bến lúc chạng vạng", null, "Độc lập › Ảnh"),
  other(
    "2026-12-12",
    "wiki_tag",
    "nhân vật phụ",
    STORY_ID,
    "Mùa gió chướng › Thẻ Wiki",
  ),
  // Quyển 8 chỉ còn hai Chương ở Lưu trữ; Quyển 5 còn một bản thảo ở Lưu trữ.
  { day: "2026-12-12", root: sampleId(2, 38) },
  { day: "2026-12-12", root: sampleId(2, 39) },
  { day: "2026-12-12", root: sampleId(3, 3) },
];

const FILLERS: readonly (readonly [string, ItemKind, string, string])[] = [
  ["Chuyến xuồng thứ", "chapter", LUC_THUY, "Bến Lục Thủy"],
  ["Người giữ bến", "wiki_profile", LUC_THUY, "Bến Lục Thủy › Wiki"],
  ["Sáng chợ", "doc", FLOATING_MARKET, "Chợ nổi"],
  ["Ghe hàng", "asset", FLOATING_MARKET, "Chợ nổi › Ảnh"],
  ["Đêm thứ", "tl_scene", LUC_THUY, "Bến Lục Thủy › Chín đêm"],
  ["Bến nước", "doc", STORY_ID, "Mùa gió chướng › Bản thảo"],
  ["Con sóng", "asset", STORY_ID, "Mùa gió chướng › Ảnh"],
  ["Lời ru", "idea", STORY_ID, "Mùa gió chướng › Ý tưởng"],
];

function fillers(count: number, perDay: number): Entry[] {
  return Array.from({ length: count }, (_, index) => {
    const [name, kind, storyId, place] = FILLERS[index % FILLERS.length] ?? [
      "",
      "doc" as const,
      STORY_ID,
      "",
    ];
    const day = 11 - Math.floor(index / perDay);
    return other(
      `2026-12-${String(day).padStart(2, "0")}`,
      kind,
      `${name} · ${String(index + 1)}`,
      storyId,
      place,
    );
  });
}

// Lượt cuối cùng: một Quyển và Chương đi cùng, nằm trọn ở trang cuối.
const LAST: Entry = {
  day: "2026-12-01",
  root: LUC_THUY_VOLUME,
  members: [LUC_THUY_CHAPTER],
};

const NORMAL: readonly Entry[] = [...HEAD, ...fillers(32, 4), LAST];

// 300 mục; Quyển 4 ở hàng 24 nên Chương và bản thảo đi cùng sang trang 2.
function manyEntries(): readonly Entry[] {
  const rest = [
    ...HEAD.filter((entry) => entry !== VOLUME_4_BATCH),
    ...fillers(282, 30),
  ];
  return [...rest.slice(0, 23), VOLUME_4_BATCH, ...rest.slice(23), LAST];
}

function initial(situation: ViewState): ArchiveState {
  const many = situation === "many";
  // Lần đầu: chưa lưu trữ gì, nên phần chỉ có ở Lưu trữ cũng chưa có.
  const entries = situation === "first" ? [] : many ? manyEntries() : NORMAL;
  const batches: Batch[] = entries.map((entry, index) => ({
    seq: entries.length - index,
    day: entry.day,
    root_id: entry.root,
    member_ids: entry.members ?? [],
  }));
  return {
    stories: STORIES,
    volumes: VOLUMES,
    chapters: chapters(many ? MANY_ATTACHED : CHAPTER_12_ATTACHED),
    drafts: DRAFTS,
    others: entries.flatMap((entry) => entry.other ?? []),
    batches,
    gone: [],
  };
}

const commandKey = (command: ArchiveCommand): string =>
  `${command.kind}:${command.id}`;

export class SampleArchive {
  #state: ArchiveState;
  #changeBehind: boolean;
  #slow: boolean;
  #tried = new Set<string>();
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(situation: ViewState, changeBehind: boolean) {
    this.#state = initial(situation);
    this.#changeBehind = changeBehind;
    this.#slow = situation === "busy";
  }

  // `busy`: lượt ghi vừa hỏng lúc mở màn, để thấy ngay dải và nút Thử lại (A20 dùng «Sáng chợ · 3»).
  failed(command: ArchiveCommand | null): ArchiveCommand | null {
    if (!this.#slow || !command) return null;
    this.#tried.add(commandKey(command));
    return command;
  }

  get state(): ArchiveState {
    this.#subscribe();
    return this.#state;
  }

  #set(state: ArchiveState): void {
    this.#state = state;
    this.#notify();
  }

  // `?case=stale`: ngay sau khi hộp đầu tiên mở, nơi khác thêm một phiên bản vào mọi Chương và một mục đi kèm
  // vào mọi mục khác.
  previewOpened(): void {
    if (!this.#changeBehind) return;
    this.#changeBehind = false;
    const grow = <T extends { attached: readonly Group[] }>(item: T): T => ({
      ...item,
      attached:
        item.attached.length > 0
          ? item.attached.map((group, index, all) =>
              index === all.length - 1
                ? { ...group, count: group.count + 1 }
                : group,
            )
          : [{ code: "doc_version", count: 1 }],
    });
    const added = this.#state.volumes.map((item, index) => ({
      ...draft(200 + index, item.number, "Bản thảo vừa thêm", 0),
      volume_id: item.id,
      story_id: item.story_id,
    }));
    this.#set({
      ...this.#state,
      chapters: this.#state.chapters.map(grow),
      others: this.#state.others.map(grow),
      drafts: [...this.#state.drafts, ...added],
      batches: this.#state.batches.map((batch) => ({
        ...batch,
        member_ids: [
          ...batch.member_ids,
          ...added
            .filter((item) => item.volume_id === batch.root_id)
            .map((item) => item.id),
        ],
      })),
    });
  }

  run(command: ArchiveCommand): Promise<CommandOutcome> {
    // `busy`: lần ghi đầu của mỗi lệnh gặp kho bận, thử lại thì xong.
    const key = commandKey(command);
    if (this.#slow && !this.#tried.has(key)) {
      this.#tried.add(key);
      return Promise.resolve({ kind: "busy" });
    }
    const applied = applyCommand(this.#state, command, SAMPLE_TODAY);
    if (!applied) return Promise.resolve({ kind: "busy" });
    this.#set(applied.state);
    const { undo } = applied;
    return Promise.resolve({
      kind: "done",
      undo:
        undo &&
        (() => {
          this.#set(undo(this.#state));
          return Promise.resolve();
        }),
    });
  }
}

const stores = new Map<string, SampleArchive>();

// Tình huống không đổi dữ liệu thì dùng chung kho thường, để thay đổi còn nguyên khi đổi tình huống.
export function sampleArchive(
  situation: ViewState,
  sampleCase: string | null,
): SampleArchive {
  const own = ["first", "many", "busy"].includes(situation);
  const stale = sampleCase === "stale";
  const key = `${own ? situation : "normal"}:${String(stale)}`;
  let store = stores.get(key);
  if (!store) {
    store = new SampleArchive(situation, stale);
    stores.set(key, store);
  }
  return store;
}
