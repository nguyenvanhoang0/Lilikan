// Dữ liệu mẫu của trang Quyển và trang Truyện (phiếu P-B79), dựng từ `SAMPLE_WORKSPACE` và phần còn thiếu ghi
// ngay ở đây theo bản thử A21. Thay đổi giữ trong bộ nhớ; tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type { ChapterId } from "../../types/gen/ChapterId";
import type { DocId } from "../../types/gen/DocId";
import type { ProgressRow } from "../../types/gen/ProgressRow";
import type { VolumeId } from "../../types/gen/VolumeId";
import { moveChapters } from "./renumber";
import type { Stage, StageCommand } from "./stages";
import type {
  ChapterKind,
  MoveOutcome,
  MoveRequest,
  Structure,
  StructureChapter,
  StructureVolume,
} from "./structure";

const WHARF_BRIDGE = SAMPLE_WORKSPACE.chapters.find(
  (item) => item.title === "Cầu Bến Gió",
);
const STORY = SAMPLE_WORKSPACE.stories.find(
  (item) => item.story_id === WHARF_BRIDGE?.story_id,
);

// ID cố định cho phần bộ mẫu chung chưa có. `group` tách Quyển, Chương, Doc, bản lưu và mốc.
const sampleId = (group: number, index: number): string =>
  `b7900000-0000-4000-8${String(group).padStart(3, "0")}-${String(index).padStart(12, "0")}`;

const VOLUME_1 = sampleId(1, 1) as VolumeId;
export const VOLUME_2 = WHARF_BRIDGE?.volume_id ?? (sampleId(1, 2) as VolumeId);

const KINDS: readonly ChapterKind[] = [
  {
    kind_id: "main",
    name: "Chương",
    counts_in_order: true,
    numbering: "main_seq",
  },
  {
    kind_id: "side",
    name: "Ngoại truyện",
    counts_in_order: false,
    numbering: "own_seq",
  },
];

let made = 0;

interface Extra {
  id?: ChapterId | undefined;
  doc_id?: DocId | null | undefined;
  kind_id?: string;
  words?: number;
  // Số bản lưu mới nhất, và bản mang nhãn khi khác bản mới nhất.
  latest?: number;
  marked?: number;
  reader_marks?: number;
}

function chapter(
  volume_id: VolumeId | null,
  title: string,
  note: string,
  stage: Stage,
  extra: Extra = {},
): StructureChapter {
  made += 1;
  const index = made;
  const doc_id = extra.doc_id ?? (sampleId(3, index) as DocId);
  const revisions = Array.from({ length: extra.latest ?? 0 }, (_, no) => ({
    revision_id: sampleId(4, index * 100 + no + 1),
    // Mỗi bản cách nhau một ngày.
    saved_utc_ms: Date.UTC(2026, 9, 1 + no, 5),
  }));
  const marked = revisions[(extra.marked ?? extra.latest ?? 0) - 1];
  const milestone = stage !== "planned" && stage !== "writing";
  return {
    chapter_id: extra.id ?? (sampleId(2, index) as ChapterId),
    volume_id,
    kind_id: extra.kind_id ?? "main",
    title,
    doc_id,
    word_count: extra.words ?? null,
    note,
    revisions,
    progress: [
      {
        progress_id: sampleId(5, index),
        stage_code: stage,
        doc_id: milestone ? doc_id : null,
        revision_id: milestone ? (marked?.revision_id ?? null) : null,
        confirmed_utc_ms: index,
        language_tag: "vi",
        revision_saved_utc_ms: null,
      },
    ],
    reader_marks: extra.reader_marks ?? 0,
  };
}

const published = (title: string, words: number, reader_marks = 0) =>
  chapter(VOLUME_1, title, "05/11", "published", {
    words,
    latest: 3,
    reader_marks,
  });
const planned = (title: string) => chapter(VOLUME_2, title, "02/11", "planned");

const VOLUME_1_CHAPTERS = [
  published("Mùa nước đổ", 2810),
  published("Bến cũ", 2645),
  published("Người lái đò", 2930),
  published("Đêm không trăng", 2512, 1),
  published("Hội ghe chài", 2788, 1),
  published("Lá thư thứ nhất", 2545),
];

const VOLUME_2_CHAPTERS = [
  chapter(VOLUME_2, "Phố huyện", "18/11", "ready", { words: 3079, latest: 4 }),
  chapter(VOLUME_2, "Gió trở mùa", "18/11", "ready", {
    words: 3476,
    latest: 4,
  }),
  // Xong nháp ở r5, sau đó đã lưu tiếp tới r7.
  chapter(VOLUME_2, "Người viết thư", "18/11", "draft_done", {
    words: 3873,
    latest: 7,
    marked: 5,
  }),
  chapter(VOLUME_2, "Về lại bến", "18/11", "draft_done", {
    words: 2370,
    latest: 3,
  }),
  chapter(VOLUME_2, "Lá thư gấp tư", "Hôm qua", "draft_done", {
    words: 2767,
    latest: 2,
  }),
  chapter(VOLUME_2, WHARF_BRIDGE?.title ?? "", "Đang dở · Hôm nay", "writing", {
    id: WHARF_BRIDGE?.chapter_id,
    doc_id: WHARF_BRIDGE?.doc_id,
    words: 3164,
    latest: 2,
  }),
  ...[
    "Con nước ròng",
    "Ngọn đèn dầu",
    "Mũi ghe",
    "Người ở lại",
    "Khói đốt đồng",
    "Chợ nổi cuối năm",
    "Tiếng máy đuôi tôm",
    "Vườn mận bỏ hoang",
    "Bức ảnh ngả màu",
    "Con rạch cụt",
    "Đám cưới bên sông",
    "Mưa trái mùa",
    "Lời hứa của Hạnh",
    "Chuyến ghe đêm",
    "Bờ kè mới",
    "Người khách lạ",
    "Lá thư thứ hai",
    "Đò ngang",
    "Gió chướng về",
  ].map(planned),
];

const OUTSIDE_CHAPTERS = [
  chapter(null, "Đêm hội đèn", "10/12", "draft_done", {
    kind_id: "side",
    words: 1960,
    latest: 2,
  }),
  chapter(null, "Bên kia bến", "15/12", "planned"),
  chapter(null, "Chiếc đò quay lại", "15/12", "planned"),
];

// 24 Quyển và đúng 500 Chương cho `many` và `no_match`.
const MANY_VOLUMES = 24;
const MANY_CHAPTERS = 500;

const BIG_VOLUMES: StructureVolume[] = [];
const BIG_CHAPTERS: StructureChapter[] = [];
{
  const known =
    VOLUME_1_CHAPTERS.length +
    VOLUME_2_CHAPTERS.length +
    OUTSIDE_CHAPTERS.length;
  const added = MANY_VOLUMES - 2;
  for (let index = 0; index < added; index += 1) {
    const volume_id = sampleId(1, index + 3) as VolumeId;
    BIG_VOLUMES.push({ volume_id, title: `Phần ${index + 3}` });
    const left = MANY_CHAPTERS - known - BIG_CHAPTERS.length;
    const count = Math.ceil(left / (added - index));
    for (let no = 1; no <= count; no += 1)
      BIG_CHAPTERS.push(
        chapter(volume_id, `Khúc sông ${index + 3}.${no}`, "02/11", "planned"),
      );
  }
}

function initial(situation: ViewState): Structure {
  const base = {
    rev: 1,
    story_title: STORY?.title ?? "",
    branch_title: "nhánh chính",
    kinds: KINDS,
    progress_read: true,
    reader_marks_read: true,
    empty_volume_id: null,
  };
  if (situation === "first")
    return { ...base, volumes: [], chapters: OUTSIDE_CHAPTERS };
  const big = situation === "many" || situation === "no_match";
  return {
    ...base,
    volumes: [
      { volume_id: VOLUME_1, title: "Mùa nước nổi" },
      { volume_id: VOLUME_2, title: "Gió chướng" },
      ...(big ? BIG_VOLUMES : []),
    ],
    chapters: [
      ...VOLUME_1_CHAPTERS,
      ...VOLUME_2_CHAPTERS,
      ...(big ? BIG_CHAPTERS : []),
      ...OUTSIDE_CHAPTERS,
    ],
  };
}

export class StructureStore {
  // Mọi lệnh nhãn đã nhận, để bộ thử đọc.
  readonly stageCommands: StageCommand[] = [];

  #structure: Structure;
  #moveBehind: boolean;
  // Đồng hồ giả: mốc sau luôn mới hơn mốc trước.
  #clock = made;
  #newVolumes = 0;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(situation: ViewState, moveBehind: boolean) {
    this.#structure = initial(situation);
    this.#moveBehind = moveBehind;
  }

  get structure(): Structure {
    this.#subscribe();
    return this.#structure;
  }

  // `?case=moved`: ngay sau khi hộp đầu tiên mở, nơi khác đổi chỗ hai Chương 4 và 5.
  previewOpened(): void {
    if (!this.#moveBehind) return;
    this.#moveBehind = false;
    const { chapters } = this.#structure;
    const [fourth, fifth] = chapters.slice(3, 5);
    if (!fourth || !fifth) return;
    this.#place(
      moveChapters(chapters, [fifth.chapter_id], fifth.volume_id, {
        before: fourth.chapter_id,
      }),
    );
  }

  move(request: MoveRequest): Promise<MoveOutcome> {
    const { rev, volumes, chapters } = this.#structure;
    if (request.expected_rev !== rev) return Promise.resolve({ kind: "stale" });
    let volumeId = request.volume;
    let nextVolumes = volumes;
    if (volumeId === "new") {
      this.#newVolumes += 1;
      volumeId = sampleId(6, this.#newVolumes) as VolumeId;
      nextVolumes = [...volumes, { volume_id: volumeId, title: "" }];
    }
    const target = volumeId;
    this.#place(
      request.moves.reduce<readonly StructureChapter[]>(
        (list, { chapter_id, before_chapter_id }) =>
          moveChapters(
            list,
            [chapter_id],
            target,
            before_chapter_id === null ? "end" : { before: before_chapter_id },
          ),
        chapters,
      ),
      nextVolumes,
    );
    return Promise.resolve({
      kind: "done",
      undo: () => {
        // Chỉ trả vị trí; nhãn đổi sau lượt dời vẫn giữ.
        const now = new Map(
          this.#structure.chapters.map((item) => [item.chapter_id, item]),
        );
        this.#place(
          chapters.map((item) => ({
            ...(now.get(item.chapter_id) ?? item),
            volume_id: item.volume_id,
          })),
          volumes,
        );
        return Promise.resolve(
          request.volume === "new" ? "volume_removed" : "done",
        );
      },
    });
  }

  stage(id: ChapterId, commands: readonly StageCommand[]): Promise<void> {
    for (const command of commands) {
      this.stageCommands.push(command);
      this.#structure = {
        ...this.#structure,
        chapters: this.#structure.chapters.map((item) =>
          item.chapter_id === id
            ? { ...item, progress: this.#marked(item.progress, command) }
            : item,
        ),
      };
    }
    this.#notify();
    return Promise.resolve();
  }

  // Như lõi: xác nhận thay mốc cùng loại, thu hồi bỏ đúng một mốc.
  #marked(
    rows: readonly ProgressRow[],
    command: StageCommand,
  ): readonly ProgressRow[] {
    if (command.kind === "revoke")
      return rows.filter((row) => row.progress_id !== command.progress_id);
    this.#clock += 1;
    return [
      ...rows.filter((row) => row.stage_code !== command.stage_code),
      {
        progress_id: command.progress_id,
        stage_code: command.stage_code,
        doc_id: command.doc_id ?? null,
        revision_id: command.revision_id ?? null,
        confirmed_utc_ms: this.#clock,
        language_tag: "vi",
        revision_saved_utc_ms: null,
      },
    ];
  }

  #place(
    chapters: readonly StructureChapter[],
    volumes = this.#structure.volumes,
  ): void {
    const rev = this.#structure.rev + 1;
    this.#structure = { ...this.#structure, rev, volumes, chapters };
    this.#notify();
  }
}

const stores = new Map<string, StructureStore>();

// Mỗi tình huống một kho riêng, hai màn dùng chung để thấy kết quả của nhau.
export function sampleStore(
  situation: ViewState,
  sampleCase: string | null,
): StructureStore {
  const moved = sampleCase === "moved";
  const key = `${situation}/${moved}`;
  let store = stores.get(key);
  if (!store) {
    store = new StructureStore(situation, moved);
    stores.set(key, store);
  }
  return store;
}

// Trang Quyển cùng tình huống với trang Truyện đang xem.
export function volumeHref(params: URLSearchParams, id: VolumeId): string {
  const next = new URLSearchParams(params);
  next.set("id", id);
  return `#/p/structure-volume?${next.toString()}`;
}
