// Dữ liệu mẫu của thẻ Viết tiếp và thanh trạng thái (phiếu P-B76), dựng từ `SAMPLE_WORKSPACE` và phần còn thiếu
// ghi ngay ở đây. Thay đổi giữ trong bộ nhớ, qua cả lúc rời trang; tải lại trang thì về như đầu.
import { createSubscriber, SvelteSet } from "svelte/reactivity";
import type { DocContent } from "../../editor/create-editor";
import { countWords } from "../../editor/word-count";
import { t } from "../../i18n/translate";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import { showToast } from "../../shell/toast";
import type { ViewState } from "../../shell/view-state";
import { PARAMS } from "../../types/gen/params";
import {
  inArchive,
  movePoint,
  resumeNotice,
  type CardPlace,
  type ResumeCase,
  type ResumeLabels,
  type ResumeOutcome,
  type WritingPoint,
} from "./resume";
import {
  DEFAULT_STATUS_ITEMS,
  type SaveState,
  type StatusItemId,
  type StatusValues,
} from "./status";

const STORY = "00000000-0000-0000-0000-000000000010";
const BRIDGE_DOC = "00000000-0000-0000-0000-000000000014";
const WAITING_DOC = "7e5a0000-0000-4000-8000-000000000001";
const EBB_DOC = "7e5a0000-0000-4000-8000-000000000002";
const DRAFT_VERSION = "7e5a0000-0000-4000-8000-000000000012";
const WAITING_VERSION = "7e5a0000-0000-4000-8000-000000000021";
const EBB_VERSION = "7e5a0000-0000-4000-8000-000000000031";

const bridge = SAMPLE_WORKSPACE.docs.find((doc) => doc.doc_id === BRIDGE_DOC);
const bridgeMain = SAMPLE_WORKSPACE.doc_versions.find(
  (item) => item.doc_id === BRIDGE_DOC,
);
const bridgeChapter = SAMPLE_WORKSPACE.chapters.find(
  (item) => item.doc_id === BRIDGE_DOC,
);

export const STORY_TITLE =
  SAMPLE_WORKSPACE.stories.find((item) => item.story_id === STORY)?.title ?? "";
export const VOLUME_TITLE =
  SAMPLE_WORKSPACE.volumes.find((item) => item.story_id === STORY)?.title ?? "";

const LINES = [
  "Gió chướng về sớm năm ấy, thổi ngược con nước.",
  "Ông Sáu đứng đợi ở đầu cầu, tay giữ ngọn đèn trên mũi ghe.",
  "Hạnh giữ mái chèo và nhìn sang bờ đối diện.",
  "Khi ngọn đèn tắt, cô nghe tiếng ông gọi từ phía bến cũ.",
  "Không ai trả lời. Chỉ có nước vỗ vào chân cầu, đều như người đếm.",
  "Hạnh gấp lá thư lại, cất vào túi áo rồi đẩy ghe ra.",
];
// Đoạn đang viết lần trước, tính từ 1.
const POINT_PARAGRAPH = 4;

const paragraphs = (lines: readonly string[]): DocContent => ({
  type: "doc",
  content: lines.map((text) => ({
    type: "paragraph",
    content: [{ type: "text", text }],
  })),
});

interface SampleVersion {
  readonly docId: string;
  readonly versionId: string;
  readonly label: string;
  readonly isMain: boolean;
  content: DocContent;
  // Nội dung lần lưu gần nhất; vắng khi chưa mở lần nào.
  saved?: DocContent;
}

export interface TocRow {
  readonly docId: string;
  readonly no: number;
  readonly title: string;
  readonly main: string;
}

const TOC: readonly TocRow[] = [
  {
    docId: BRIDGE_DOC,
    no: bridgeChapter?.chapter_no ?? 1,
    title: bridgeChapter?.title ?? "",
    main: bridgeMain?.label ?? "",
  },
  { docId: EBB_DOC, no: 2, title: "Nước ròng", main: "v1" },
  { docId: WAITING_DOC, no: 3, title: "Bến đợi", main: "v1" },
];

// Kết quả của lõi cho từng ca, kèm bản và đoạn mà lõi đã chọn (P-A61).
interface Destination extends ResumeOutcome {
  readonly versionId: string;
  readonly paragraph: number;
}

const lost = (code: string): ResumeOutcome["reason"] => ({
  code,
  retry: false,
  detail: null,
  fields: null,
});

const MAIN_VERSION = bridgeMain?.version_id ?? "";

const DESTINATIONS: Record<ResumeCase, Destination> = {
  lost_position: {
    point_source: "saved_point",
    fallback: "nearest_paragraph",
    lost_version_id: null,
    lost_archive_item: null,
    reason: null,
    versionId: DRAFT_VERSION,
    paragraph: POINT_PARAGRAPH - 1,
  },
  document_start: {
    point_source: "saved_point",
    fallback: "document_start",
    lost_version_id: null,
    lost_archive_item: null,
    reason: null,
    versionId: DRAFT_VERSION,
    paragraph: 1,
  },
  archived: {
    point_source: "saved_point",
    fallback: "main_version",
    lost_version_id: "v2",
    lost_archive_item: null,
    reason: lost("notfound.archived"),
    versionId: MAIN_VERSION,
    paragraph: 1,
  },
  lost_version: {
    point_source: "saved_point",
    fallback: "main_version",
    lost_version_id: "v2",
    lost_archive_item: null,
    reason: lost("notfound.object"),
    versionId: MAIN_VERSION,
    paragraph: 1,
  },
  new_device: {
    point_source: "main_pane",
    fallback: null,
    lost_version_id: null,
    lost_archive_item: null,
    reason: null,
    versionId: MAIN_VERSION,
    paragraph: 1,
  },
  lost_doc: {
    point_source: "main_pane",
    fallback: null,
    lost_version_id: null,
    lost_archive_item: { kind: "chapter", id: WAITING_DOC },
    reason: lost("notfound.archived"),
    versionId: MAIN_VERSION,
    paragraph: 1,
  },
  lost_doc_gone: {
    point_source: "main_pane",
    fallback: null,
    lost_version_id: null,
    lost_archive_item: null,
    reason: lost("notfound.object"),
    versionId: MAIN_VERSION,
    paragraph: 1,
  },
};

export interface OpenedDoc {
  readonly docId: string;
  readonly chapterNo: number;
  readonly chapterTitle: string;
  readonly version: string;
  readonly isMain: boolean;
  readonly paragraph: number;
  readonly content: DocContent;
  readonly fromToc: boolean;
  readonly notice: ResumeCase | null;
  // Tài liệu của điểm có hàng ở Lưu trữ.
  readonly archived: boolean;
  readonly labels: ResumeLabels;
}

export interface CardPoint {
  readonly place: CardPlace;
  readonly version: string;
  readonly savedAt: string;
}

const CLOCK = new Intl.DateTimeFormat("vi", {
  hour: "2-digit",
  minute: "2-digit",
});
const clock = (time: number): string => CLOCK.format(time);

const sameContent = (left: DocContent, right: DocContent): boolean =>
  JSON.stringify(left) === JSON.stringify(right);

export class SampleResume {
  readonly #case: ResumeCase | null;
  readonly #versions: SampleVersion[];
  readonly #firstPoint: WritingPoint | null;
  #point: WritingPoint | null;
  #save: SaveState = "saved";
  #savedAt = new Date().setHours(11, 42, 0, 0);
  // Ổ đĩa mẫu còn lỗi cho tới khi bấm «Thử lại».
  #failing: boolean;
  #open: SampleVersion | null = null;
  // Chữ chờ lưu của từng bản và đoạn vừa sửa; bản gõ sau cùng đứng cuối.
  readonly #pending = new Map<SampleVersion, number>();
  #timer: ReturnType<typeof setTimeout> | undefined;
  #notify: () => void = () => undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(resumeCase: ResumeCase | null, failing: boolean) {
    this.#case = resumeCase;
    this.#failing = failing;
    if (failing) this.#save = "error";
    const lines =
      resumeCase === "lost_position"
        ? LINES.filter((_, index) => index !== POINT_PARAGRAPH - 1)
        : LINES;
    this.#versions = [
      {
        docId: BRIDGE_DOC,
        versionId: MAIN_VERSION,
        label: bridgeMain?.label ?? "",
        isMain: true,
        content: bridge?.content ?? paragraphs([]),
      },
      {
        docId: BRIDGE_DOC,
        versionId: DRAFT_VERSION,
        label: "v2",
        isMain: false,
        content: paragraphs(lines),
      },
      {
        docId: WAITING_DOC,
        versionId: WAITING_VERSION,
        label: "v1",
        isMain: true,
        content: paragraphs(LINES),
      },
      {
        docId: EBB_DOC,
        versionId: EBB_VERSION,
        label: "v1",
        isMain: true,
        content: paragraphs(LINES),
      },
    ];
    this.#firstPoint =
      resumeCase === "new_device"
        ? null
        : {
            docId: resumeCase === "lost_doc" ? WAITING_DOC : BRIDGE_DOC,
            versionId:
              resumeCase === "lost_doc" ? WAITING_VERSION : DRAFT_VERSION,
            paragraph: POINT_PARAGRAPH,
            savedAt: this.#savedAt,
          };
    this.#point = this.#firstPoint;
  }

  get save(): SaveState {
    this.#subscribe();
    return this.#save;
  }

  get savedAt(): string {
    this.#subscribe();
    return clock(this.#savedAt);
  }

  get card(): CardPoint | null {
    this.#subscribe();
    if (!this.#point) return null;
    const { docId, versionId, savedAt } = this.#point;
    const chapter = TOC.find((row) => row.docId === docId);
    const version = this.#version(versionId);
    return {
      place: {
        kind: "chapter",
        story: STORY_TITLE,
        no: chapter?.no ?? null,
        title: chapter?.title ?? "",
        version: t(
          version.isMain ? "resume.version.main" : "resume.version.draft",
        ),
      },
      version: version.label,
      savedAt: clock(savedAt),
    };
  }

  // Chương đã vào Lưu trữ không còn trong Mục lục.
  get toc(): readonly TocRow[] {
    return this.#case === "lost_doc" || this.#case === "lost_doc_gone"
      ? TOC.filter((row) => row.docId !== WAITING_DOC)
      : TOC;
  }

  // Bản đang viết khác bản chính của một Chương, nếu điểm Viết tiếp đang ở đó.
  draftOf(docId: string): string | null {
    this.#subscribe();
    if (this.#point?.docId !== docId) return null;
    const version = this.#version(this.#point.versionId);
    return version.isMain ? null : version.label;
  }

  // Bấm thẻ. Điểm chưa dời thì theo ca đang xem; đã dời rồi thì điểm mới luôn còn nguyên.
  resume(): OpenedDoc {
    const point = this.#point;
    const destination: Destination | null =
      this.#case && point === this.#firstPoint
        ? DESTINATIONS[this.#case]
        : point && {
            point_source: "saved_point",
            fallback: null,
            lost_version_id: null,
            lost_archive_item: null,
            reason: null,
            versionId: point.versionId,
            paragraph: point.paragraph,
          };
    const { versionId, paragraph, ...outcome } =
      destination ?? DESTINATIONS.new_device;
    return this.#opened(
      this.#version(versionId),
      paragraph,
      resumeNotice(outcome),
      false,
      inArchive(outcome),
    );
  }

  // Mở từ Mục lục luôn mở bản chính và không dời điểm.
  openMain(docId: string): OpenedDoc {
    const main = this.#versions.find(
      (item) => item.docId === docId && item.isMain,
    );
    return this.#opened(main ?? this.#version(MAIN_VERSION), 1, null, true);
  }

  // Vùng viết đã dựng xong. Lần mở đầu tiên, editor cấp ID cho các đoạn nên nội dung này mới là mốc để so.
  begin(content: DocContent): void {
    if (!this.#open || this.#open.saved) return;
    this.#open.content = content;
    this.#open.saved = content;
  }

  edit(content: DocContent, paragraph: number): void {
    if (!this.#open?.saved) return;
    this.#open.content = content;
    clearTimeout(this.#timer);
    // Hoàn tác về đúng bản đã lưu trước khi hết nhịp đợi: không lưu, không dời điểm.
    if (sameContent(content, this.#open.saved)) {
      this.#pending.delete(this.#open);
      this.#set(this.#failing ? "error" : "saved");
      return;
    }
    this.#pending.delete(this.#open);
    this.#pending.set(this.#open, paragraph);
    this.#set(this.#failing ? "error" : "editing");
    this.#timer = setTimeout(() => void this.flush(), PARAMS.luu.tu_luu_lang);
  }

  // Hết nhịp đợi, hoặc rời tài liệu khi còn chữ chưa lưu.
  async flush(): Promise<void> {
    clearTimeout(this.#timer);
    const saving = Array.from(this.#pending, ([version, paragraph]) => ({
      version,
      paragraph,
      content: version.content,
    }));
    const last = saving.at(-1);
    if (this.#failing || !last) return;
    this.#pending.clear();
    this.#set("saving");
    await Promise.resolve();
    for (const { version, content } of saving) version.saved = content;
    this.#savedAt = Date.now();
    this.#set("saved");
    this.#moveTo({
      docId: last.version.docId,
      versionId: last.version.versionId,
      paragraph: last.paragraph,
      savedAt: this.#savedAt,
    });
  }

  retry(): void {
    this.#failing = false;
    this.#set("saved");
    void this.flush();
  }

  #moveTo(saved: WritingPoint): void {
    const previous = this.#point;
    const { point, announce } = movePoint(previous, saved);
    this.#point = point;
    this.#notify();
    if (!announce) return;
    showToast({
      message: t("resume.toast.moved", {
        version: this.#version(point.versionId).label,
        paragraph: point.paragraph,
      }),
      // Chỉ trả điểm cũ; chữ đã lưu giữ nguyên.
      onundo: () => {
        this.#point = previous;
        this.#notify();
        showToast({ message: t("resume.toast.restored") });
      },
    });
  }

  #opened(
    version: SampleVersion,
    paragraph: number,
    notice: ResumeCase | null,
    fromToc: boolean,
    archived = false,
  ): OpenedDoc {
    this.#open = version;
    const chapter = TOC.find((row) => row.docId === version.docId);
    const main = this.#versions.find(
      (item) => item.docId === version.docId && item.isMain,
    );
    return {
      docId: version.docId,
      chapterNo: chapter?.no ?? 0,
      chapterTitle: chapter?.title ?? "",
      version: version.label,
      isMain: version.isMain,
      paragraph,
      content: version.content,
      fromToc,
      notice,
      archived,
      labels: {
        version: version.label,
        main: main?.label ?? "",
        doc: chapter?.title ?? "",
        paragraph,
      },
    };
  }

  #version(versionId: string): SampleVersion {
    const found = this.#versions.find((item) => item.versionId === versionId);
    if (!found) throw new Error(`unknown sample version: ${versionId}`);
    return found;
  }

  #set(state: SaveState): void {
    this.#save = state;
    this.#notify();
  }
}

const books = new Map<string, SampleResume>();

export function sampleResume(
  situation: ViewState,
  resumeCase: ResumeCase | null,
  failing: boolean,
): SampleResume {
  const key = [situation, resumeCase, failing].join("|");
  // Thẻ lúc chưa có điểm và ca máy mới là một.
  const book =
    books.get(key) ??
    new SampleResume(
      situation === "first" ? "new_device" : resumeCase,
      failing,
    );
  books.set(key, book);
  return book;
}

// Mục đang bật trên thanh, dùng chung cho mọi màn mẫu.
export const statusItems = new SvelteSet<StatusItemId>(DEFAULT_STATUS_ITEMS);

export function toggleStatusItem(id: StatusItemId): void {
  if (!statusItems.delete(id)) statusItems.add(id);
}

const textOf = (content: DocContent): string =>
  (content.content ?? [])
    .map((block) =>
      (block.content ?? []).map((node) => node.text ?? "").join(""),
    )
    .join("\n");

export interface WritingPlace {
  readonly content: DocContent;
  readonly paragraph: number;
  readonly paragraphs: number;
  readonly version: string;
  readonly isMain: boolean;
}

const languageTags = new Set(
  SAMPLE_WORKSPACE.docs
    .filter((doc) =>
      SAMPLE_WORKSPACE.chapter_docs.some((row) => row.doc_id === doc.doc_id),
    )
    .map((doc) => doc.language_tag),
);
const LANGUAGE_NAMES = new Intl.DisplayNames("vi", { type: "language" });

// Giá trị của một khung, một tab; `place` vắng là không ở vùng viết.
export function statusValues(place: WritingPlace | null): StatusValues {
  const text = place ? textOf(place.content) : "";
  return {
    writing: place !== null,
    words: countWords(text),
    characters: Array.from(text.replaceAll("\n", "")).length,
    paragraph: place?.paragraph ?? 0,
    paragraphs: place?.paragraphs ?? 0,
    version: place?.version ?? "",
    isMainVersion: place?.isMain ?? false,
    language: LANGUAGE_NAMES.of(bridge?.language_tag ?? "vi") ?? "",
    languages: languageTags.size,
    reviewCount: SAMPLE_WORKSPACE.review_queue.filter(
      (item) => item.scope_id === STORY,
    ).length,
    goal: 2000,
    todayGoal: t("resume.status.goal.words", { a: "450", b: "800" }),
    ideas: SAMPLE_WORKSPACE.ideas.length,
    sessionMinutes: 42,
    frames: 1,
    tabs: 1,
    editDoc: t("resume.chapter_short", { no: bridgeChapter?.chapter_no ?? 1 }),
    editTab: bridgeChapter?.title ?? "",
    mainTab: bridgeChapter?.title ?? "",
    backupAt: "11:44",
  };
}

// Vùng viết của màn mẫu thanh trạng thái.
export const SAMPLE_PLACE: WritingPlace = {
  content: paragraphs(LINES),
  paragraph: POINT_PARAGRAPH,
  paragraphs: LINES.length,
  version: "v2",
  isMain: false,
};
export const SAMPLE_LINES: readonly string[] = LINES;
