// Dữ liệu mẫu của trang Tiến độ (phiếu P-B73), dựng từ `SAMPLE_WORKSPACE` và phần còn thiếu ghi ngay ở đây.
// Thay đổi giữ trong bộ nhớ, qua cả lúc rời trang; tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import {
  applyAction,
  localDay,
  NO_FILTER,
  type ProgressAction,
  type ProgressChapter,
  type ProgressData,
  type ProgressFilter,
  type ProgressVolume,
  type PublicationRecord,
  type Readiness,
  type UntargetedMark,
} from "./progress";

const STORY = "00000000-0000-0000-0000-000000000010";
const VOLUME_1 = "1d0b6a52-7c1e-5b0c-9a55-0c5f3b1e7a01";
const VOLUME_2 = "00000000-0000-0000-0000-000000000012";
const VOLUME_3 = "1d0b6a52-7c1e-5b0c-9a55-0c5f3b1e7a03";
const BRIDGE = "00000000-0000-0000-0000-000000000013";
const NEWSLETTER = "5e2f7c90-41d3-5f0e-8a6b-2f9b6d1c4e02";
const MANY_CHAPTERS = 500;

const sampleId = (prefix: string, no: number, part = 0): string =>
  `${prefix}-0000-5000-8000-${String(no).padStart(6, "0")}${String(part).padStart(6, "0")}`;

const chapterId = (no: number): string =>
  no === 12 ? BRIDGE : sampleId("c4a90000", no);

// Hai mốc đầu của Chương 12 có sẵn trong bộ mẫu; Chương khác chỉ có mã mẫu.
const BRIDGE_REVISIONS = SAMPLE_WORKSPACE.doc_revisions
  .filter(
    (item) =>
      item.doc_id ===
      SAMPLE_WORKSPACE.chapters.find((row) => row.chapter_id === BRIDGE)
        ?.doc_id,
  )
  .map((item) => item.revision_id);

const revisionId = (no: number, version: number): string =>
  (no === 12 ? BRIDGE_REVISIONS[version - 1] : undefined) ??
  sampleId("4e510000", no, version);

function chapter(
  no: number,
  title: string,
  volume_id: string,
  stage: ProgressChapter["stage"],
  versions: number,
): ProgressChapter {
  return {
    chapter_id: chapterId(no),
    doc_id: chapterId(no),
    chapter_no: no,
    title,
    volume_id,
    stage,
    revisions: Array.from({ length: versions }, (_, index) => ({
      revision_id: revisionId(no, index + 1),
      version_no: index + 1,
    })),
  };
}

const VOLUMES: readonly ProgressVolume[] = [
  { volume_id: VOLUME_1, title: "Quyển 1" },
  ...SAMPLE_WORKSPACE.volumes.filter((item) => item.story_id === STORY),
  { volume_id: VOLUME_3, title: "Quyển 3" },
];

const CHAPTERS: readonly ProgressChapter[] = [
  // Chương của bộ mẫu chưa có Doc: không có bản nào để đăng hay bổ sung.
  ...SAMPLE_WORKSPACE.chapters
    .filter((item) => item.story_id === STORY && item.doc_id === null)
    .map((item) => ({
      chapter_id: item.chapter_id,
      chapter_no: item.chapter_no,
      title: item.title,
      volume_id: item.volume_id,
      stage: "planned" as const,
      revisions: [],
    })),
  chapter(8, "Bến cũ", VOLUME_1, "edited", 1),
  chapter(9, "Nhà ngoại", VOLUME_1, "edited", 2),
  chapter(10, "Đò ngang", VOLUME_1, "edited", 2),
  chapter(11, "Nước rong", VOLUME_1, "draft_done", 5),
  chapter(12, "Cầu Bến Gió", VOLUME_2, "draft_done", 2),
  chapter(13, "Bến đợi", VOLUME_2, "edited", 2),
  chapter(14, "Qua vàm", VOLUME_2, "edited", 1),
  chapter(15, "Mái chèo", VOLUME_2, "draft_done", 1),
  chapter(16, "Ngã ba sông", VOLUME_3, "writing", 1),
  chapter(17, "Chợ nổi", VOLUME_3, "planned", 0),
];

const TARGETS = [
  ...SAMPLE_WORKSPACE.pub_targets
    .filter((item) => item.story_id === STORY)
    .map(({ target_id, name, is_default }) => ({
      target_id,
      name,
      is_default: is_default === 1,
    })),
  { target_id: NEWSLETTER, name: "Bản tin", is_default: false },
];
const SITE = TARGETS[0]?.target_id ?? "";

const record = (
  part: number,
  no: number,
  day: readonly [month: number, day: number],
  extra: Partial<PublicationRecord>,
): PublicationRecord => ({
  publication_id: sampleId("9ab10000", no, part),
  chapter_id: chapterId(no),
  target_id: SITE,
  language_tag: "vi",
  record_kind: "publish",
  replaces_publication_id: null,
  published_utc_ms: new Date(2026, day[0] - 1, day[1], 12).getTime(),
  local_day: localDay(new Date(2026, day[0] - 1, day[1], 12).getTime()),
  published_link: null,
  revision_id: null,
  ...extra,
});

const RECORDS: readonly PublicationRecord[] = [
  // Đăng, gỡ rồi đăng lại ở cùng một đích.
  record(1, 10, [10, 20], { revision_id: revisionId(10, 1) }),
  record(2, 10, [11, 2], {
    record_kind: "unpublish",
    replaces_publication_id: sampleId("9ab10000", 10, 1),
  }),
  record(3, 10, [11, 9], {
    record_kind: "republish",
    replaces_publication_id: sampleId("9ab10000", 10, 2),
    revision_id: revisionId(10, 2),
  }),
  // Cùng một Chương ở hai đích, hai bản khác nhau.
  record(1, 9, [10, 12], {
    revision_id: revisionId(9, 1),
    published_link: "https://example.com/nha-ngoai",
  }),
  record(2, 9, [10, 15], {
    target_id: NEWSLETTER,
    revision_id: revisionId(9, 2),
  }),
  // Lần đăng cũ của Chương 12 chưa gắn bản.
  record(1, 12, [11, 20], {}),
  ...SAMPLE_WORKSPACE.pub_records
    .filter((item) => TARGETS.some((row) => row.target_id === item.target_id))
    .map((item) => ({
      publication_id: item.publication_id,
      chapter_id: item.chapter_id,
      target_id: item.target_id,
      language_tag: item.language_tag,
      record_kind: item.record_kind as PublicationRecord["record_kind"],
      replaces_publication_id: item.replaces_publication_id,
      published_utc_ms: item.published_utc_ms,
      local_day: localDay(item.published_utc_ms, 0),
      published_link: item.published_link,
      revision_id:
        SAMPLE_WORKSPACE.pub_record_revisions.find(
          (row) => row.publication_id === item.publication_id,
        )?.revision_id ?? null,
    })),
];

const READINESS: readonly Readiness[] = [
  {
    progress_id: sampleId("7ead0000", 13),
    chapter_id: chapterId(13),
    target_id: SITE,
    revision_id: revisionId(13, 2),
  },
  {
    progress_id: sampleId("7ead0000", 15),
    chapter_id: chapterId(15),
    target_id: NEWSLETTER,
    revision_id: revisionId(15, 1),
  },
];

// Chương 8 được đánh dấu Đã đăng lúc Đăng kỳ còn tắt.
const UNTARGETED: readonly UntargetedMark[] = [
  {
    progress_id: sampleId("7ead0000", 8),
    chapter_id: chapterId(8),
    stage: "published",
    revision_id: revisionId(8, 1),
  },
];

const DATA: ProgressData = {
  story_title:
    SAMPLE_WORKSPACE.stories.find((item) => item.story_id === STORY)?.title ??
    "",
  // `lang.default` của Truyện mẫu.
  language_tag: "vi",
  enabled_stages: ["draft_done", "ready", "published"],
  volumes: VOLUMES,
  chapters: CHAPTERS,
  targets: TARGETS,
  readiness: READINESS,
  untargeted: UNTARGETED,
  records: RECORDS,
};

function sampleData(situation: ViewState): ProgressData {
  if (situation === "first")
    return {
      ...DATA,
      volumes: [],
      chapters: [],
      readiness: [],
      untargeted: [],
      records: [],
    };
  if (situation !== "many") return DATA;
  const extra = Array.from(
    { length: MANY_CHAPTERS - CHAPTERS.length },
    (_, index) => chapter(18 + index, "Chương dự kiến", VOLUME_3, "planned", 0),
  );
  return { ...DATA, chapters: [...CHAPTERS, ...extra] };
}

export class SampleStore {
  // Các việc đã gửi, theo thứ tự.
  readonly sent: ProgressAction[] = [];
  readonly filter: ProgressFilter;
  #data: ProgressData;
  #situation: ViewState;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(situation: ViewState) {
    this.#situation = situation;
    this.#data = sampleData(situation);
    // Quyển 3 chưa có Chương nào Đã đăng.
    this.filter =
      situation === "no_match"
        ? { ...NO_FILTER, volume: VOLUME_3, stage: "published" }
        : NO_FILTER;
  }

  get data(): ProgressData {
    this.#subscribe();
    return this.#data;
  }

  get situation(): ViewState {
    this.#subscribe();
    return this.#situation;
  }

  send(action: ProgressAction): Promise<void> {
    this.sent.push(action);
    this.#data = applyAction(this.#data, action);
    this.#notify();
    return Promise.resolve();
  }

  // Kho hết bận hoặc hết bị giữ.
  retry(): void {
    this.#situation = "normal";
    this.#notify();
  }
}

const stores = new Map<ViewState, SampleStore>();

export function sampleStore(situation: ViewState): SampleStore {
  // Hai tình huống này hết sau khi thử lại; mở lại màn thì gặp lại từ đầu.
  if (situation === "busy" || situation === "locked")
    return new SampleStore(situation);
  const store = stores.get(situation) ?? new SampleStore(situation);
  stores.set(situation, store);
  return store;
}
