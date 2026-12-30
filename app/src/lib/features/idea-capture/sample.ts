// Ý tưởng mẫu quanh vùng viết (phiếu P-B69), dựng từ `SAMPLE_WORKSPACE`. Bộ mẫu chỉ có ba ý «Mới» của «Mùa gió
// chướng»; chín ý nữa và nội dung ý ghi ngay ở đây. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
import { createSubscriber } from "svelte/reactivity";
import type { DocContent } from "../../editor/create-editor";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import { ideaText } from "../../workspace/idea-text";
import {
  isAttached,
  type AttachTarget,
  type Idea,
  type IdeaUse,
  type Lifecycle,
  type ScopeFilter,
  type UseCode,
} from "./ideas";
import {
  currentCard,
  gradeCard,
  isUnfinished,
  startRun,
  undoStep,
  type ReviewAction,
  type TriageRun,
  type UndoResult,
} from "./triage";

const story = SAMPLE_WORKSPACE.stories[0];
const volume = SAMPLE_WORKSPACE.volumes[0];
const chapter = SAMPLE_WORKSPACE.chapters.find((item) => item.doc_id !== null);

export const STORY_ID: string = story.story_id;
export const LIBRARY_ID: string = SAMPLE_WORKSPACE.library_id;
export const CHAPTER_ID: string = chapter?.chapter_id ?? "";

const CHAPTER_LABEL = `Chương 12 · ${chapter?.title ?? ""}`;
const DRAFT_LABEL = "Hồi ức của ông Sáu";

export const SAMPLE_PLACES = {
  chapter: {
    scope_id: STORY_ID,
    title: chapter?.title ?? "",
    crumb: [story.title, volume.title, "Chương 12"],
  },
  draft: {
    scope_id: LIBRARY_ID,
    title: DRAFT_LABEL,
    crumb: ["Thư viện", "Bản thảo"],
  },
} as const;

export const SAMPLE_SCOPES = [
  { id: STORY_ID, label: story.title },
  { id: LIBRARY_ID, label: "Thư viện" },
] as const;

export const SAMPLE_TARGETS: readonly AttachTarget[] = [
  { id: CHAPTER_ID, kind: "chapter", label: CHAPTER_LABEL },
  { id: STORY_ID, kind: "story", label: story.title },
  { id: volume.volume_id, kind: "volume", label: volume.title },
  ...SAMPLE_WORKSPACE.chapters
    .filter((item) => item.story_id === STORY_ID && item !== chapter)
    .map((item) => ({
      id: item.chapter_id,
      kind: "chapter" as const,
      label: item.title,
    })),
  { id: "sample-ch13", kind: "chapter", label: "Chương 13 · Con nước ròng" },
  { id: "sample-ch14", kind: "chapter", label: "Chương 14 · Ngọn đèn dầu" },
  { id: "sample-ch15", kind: "chapter", label: "Chương 15 · Mũi ghe" },
  { id: "sample-draft", kind: "draft", label: DRAFT_LABEL },
];

const LINES = [
  "Gió chướng về sớm năm ấy. Ông Sáu đứng đợi ở đầu cầu, tay giữ ngọn đèn trên mũi ghe. Hạnh giữ mái chèo và nhìn sang bờ đối diện, nơi bến cũ chỉ còn mấy cây cọc mục.",
  "Khi ngọn đèn tắt, cô nghe tiếng ông gọi từ phía bến cũ. Tiếng nước chạm mạn đò đều như nhịp thở.",
  "«Đừng chèo nữa,» ông nói. «Để con nước đưa mình đi.»",
  "Hạnh gác mái chèo lên be ghe. Lá thư trong túi áo đã ướt một góc, mực loang ra thành một vệt tím nhạt như màu trời trước lúc trăng lên.",
  "Bên kia sông có người thắp đèn. Một đốm, rồi hai đốm, rồi cả dãy nhà sàn sáng lên dọc bờ kinh.",
  "Cô đếm từng ngọn, như hồi nhỏ cha vẫn đếm, và lần nào cũng thiếu một.",
  "Nước lên chậm. Con đò tự xoay mũi về phía cửa sông.",
  "Ông Sáu không quay lại nhìn cô, chỉ kéo vạt áo che gió cho cái đèn vừa nhen lại.",
];

export const SAMPLE_CONTENT: DocContent = {
  type: "doc",
  content: LINES.map((text, index) => ({
    type: "paragraph",
    attrs: { id: `sample-p${index + 1}` },
    content: [{ type: "text", text }],
  })),
};

const BODIES: Readonly<Record<string, string>> = {
  "Lá thư cha để lại":
    "Viết bằng mực tím, gấp làm tư. Hạnh chỉ đọc tới dòng thứ ba rồi cất đi.",
  "Chiếc áo mưa của Hạnh": "Áo của mẹ, vá ở vai. Mặc vào là nghe tiếng mưa cũ.",
  "Sổ nợ của tiệm tạp hóa":
    "Tên cha còn trong sổ, dòng cuối ghi một ngày sau hôm ông mất tích.",
};

const ADDED: readonly (readonly [title: string, body: string, tag: string])[] =
  [
    [
      "Chợ nổi họp trước khi trời sáng",
      "Ghe treo đèn bão, người mua nhận ra nhau bằng giọng.",
      "Bến sông",
    ],
    [
      "Tiếng gõ mạn thuyền làm dấu",
      "Ba tiếng là gọi, hai tiếng là đừng lại gần.",
      "Chi tiết",
    ],
    [
      "Bà Năm biết chuyện từ đầu",
      "Bà ngừng quạt lửa mỗi khi ai nhắc tới bến cũ.",
      "Nhân vật",
    ],
    [
      "Cọc mục nhô lên lúc nước ròng",
      "Đủ mười hai cọc, thằng Tư đếm được mười một.",
      "Bến sông",
    ],
    [
      "Con chó đợi ở đầu cầu",
      "Nó chỉ chạy theo đúng một chiếc ghe.",
      "Chi tiết",
    ],
    [
      "Người lạ hỏi đường ra cửa sông",
      "Giày khô giữa mùa nước nổi.",
      "Nhân vật",
    ],
    ["Mùi khói lá dừa trong tóc mẹ", "", "Chi tiết"],
    [
      "Cây cầu ván thiếu một nhịp",
      "Ai cũng bước qua chỗ đó mà không nhìn xuống.",
      "Bến sông",
    ],
    [
      "Hạnh tự chèo đò qua sông lần đầu",
      "Nước chảy xiết hơn cô tưởng; tới giữa dòng mới biết mình không sợ.",
      "Nhân vật",
    ],
  ];

function targetLabel(targetId: string): string {
  const scene = SAMPLE_WORKSPACE.tl_scenes.find(
    (item) => item.scene_id === targetId,
  );
  return (
    SAMPLE_TARGETS.find((item) => item.id === targetId)?.label ??
    (scene ? `Cảnh · ${scene.title}` : "")
  );
}

function workspaceIdeas(): Idea[] {
  const { idea_tag_links, idea_tags, idea_uses, ideas, objects } =
    SAMPLE_WORKSPACE;
  return ideas.map((idea) => ({
    id: idea.idea_id,
    scope_id:
      objects.find((item) => item.object_id === idea.idea_id)?.owner_scope_id ??
      "",
    title: idea.title,
    body: BODIES[idea.title] ?? "",
    lifecycle_code: idea.lifecycle_code as Lifecycle,
    archived: false,
    updated_utc_ms: idea.updated_utc_ms,
    tags: idea_tag_links
      .filter((link) => link.idea_id === idea.idea_id)
      .flatMap((link) => idea_tags.filter((tag) => tag.tag_id === link.tag_id))
      .map((tag) => ({ id: tag.tag_id, name: tag.name })),
    uses: idea_uses
      .filter((use) => use.idea_id === idea.idea_id)
      .map((use): IdeaUse => {
        // Gắn vào Doc của Chương cũng là gắn vào Chương đang mở.
        const target_id =
          use.target_id === chapter?.doc_id ? CHAPTER_ID : use.target_id;
        return {
          target_id,
          target_label: targetLabel(target_id),
          use_code: use.use_code as UseCode,
        };
      }),
  }));
}

function sampleIdeas(): Idea[] {
  const known = workspaceIdeas();
  const updated_utc_ms = known[0].updated_utc_ms;
  return [
    ...known,
    ...ADDED.map(([title, body, tag], index) => ({
      id: `sample-idea-${index + 1}`,
      scope_id: STORY_ID,
      title,
      body,
      lifecycle_code: "new" as const,
      archived: false,
      updated_utc_ms,
      tags: SAMPLE_WORKSPACE.idea_tags
        .filter((item) => item.scope_id === STORY_ID && item.name === tag)
        .map((item) => ({ id: item.tag_id, name: item.name })),
      uses: [],
    })),
  ];
}

export type AttachOutcome =
  | { readonly kind: "done"; readonly undo: () => void }
  | { readonly kind: "busy" };

// `undo_conflict`: ý vừa chấm bị sửa ngay ở nơi khác, ý vừa Lưu trữ thì bị xóa hẳn, để xem Hoàn tác bị từ chối.
type SampleCase = "undo_conflict" | null;

export class IdeaStore {
  #situation: ViewState;
  #case: SampleCase;
  #ideas: readonly Idea[];
  #runs = new Map<string, TriageRun>();
  #clock: number;
  #captured = 0;
  #draft = "";
  #filter: ScopeFilter = "draft";
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(situation: ViewState, sampleCase: SampleCase) {
    this.#situation = situation;
    this.#case = sampleCase;
    const ideas = sampleIdeas();
    this.#clock = ideas[0].updated_utc_ms;
    this.#ideas = situation === "first" ? [] : ideas;
  }

  get situation(): ViewState {
    this.#subscribe();
    return this.#situation;
  }

  get ideas(): readonly Idea[] {
    this.#subscribe();
    return this.#ideas;
  }

  // Chữ gõ dở và bộ lọc của bảng: cột và cửa sổ lớn là hai bản của cùng một bảng nên phải dùng chung.
  get draft(): string {
    this.#subscribe();
    return this.#draft;
  }

  set draft(value: string) {
    this.#draft = value;
    this.#notify();
  }

  get filter(): ScopeFilter {
    this.#subscribe();
    return this.#filter;
  }

  set filter(value: ScopeFilter) {
    this.#filter = value;
    this.#notify();
  }

  retry(): void {
    if (this.#situation !== "busy") return;
    this.#situation = "normal";
    this.#notify();
  }

  // Ý mới đứng đầu danh sách, như lõi xếp theo lần sửa gần nhất. Trả mã của ý, hoặc `undefined` khi chưa ghi được.
  capture(value: string, scope_id: string): string | undefined {
    const title = ideaText(value);
    if (title === undefined || this.#blocked()) return undefined;
    this.#captured += 1;
    const id = `sample-captured-${this.#captured}`;
    this.#ideas = [
      {
        id,
        scope_id,
        title,
        body: "",
        lifecycle_code: "new",
        archived: false,
        updated_utc_ms: this.#now(),
        tags: [],
        uses: [],
      },
      ...this.#ideas,
    ];
    this.#notify();
    return id;
  }

  attach(ideaId: string, target: AttachTarget): AttachOutcome {
    if (this.#blocked()) return { kind: "busy" };
    const use: IdeaUse = {
      target_id: target.id,
      target_label: target.label,
      use_code: "reference",
    };
    this.#edit(ideaId, (idea) =>
      isAttached(idea, target.id) ? idea.uses : [...idea.uses, use],
    );
    return {
      kind: "done",
      undo: () =>
        this.#edit(ideaId, (idea) => idea.uses.filter((item) => item !== use)),
    };
  }

  run(scopeId: string): TriageRun | undefined {
    this.#subscribe();
    return this.#runs.get(scopeId);
  }

  unfinishedRun(scopeId: string): TriageRun | undefined {
    const run = this.run(scopeId);
    return run && isUnfinished(this.#ideas, run) ? run : undefined;
  }

  startRun(scopeId: string, lifecycle: Lifecycle): void {
    this.#runs.set(scopeId, startRun(this.#ideas, scopeId, lifecycle));
    this.#notify();
  }

  grade(scopeId: string, action: ReviewAction): void {
    const run = this.#runs.get(scopeId);
    if (!run || (action !== "skip" && this.#blocked())) return;
    const graded = currentCard(this.#ideas, run)?.idea.id;
    const result = gradeCard(this.#ideas, run, action, this.#now());
    if (!result) return;
    this.#ideas = result.ideas;
    this.#runs.set(scopeId, result.run);
    if (this.#case === "undo_conflict" && action !== "skip") {
      const updated_utc_ms = this.#now();
      this.#ideas =
        action === "archive"
          ? this.#ideas.filter((idea) => idea.id !== graded)
          : this.#ideas.map((idea) =>
              idea.id === graded ? { ...idea, updated_utc_ms } : idea,
            );
    }
    this.#notify();
  }

  undo(scopeId: string, force = false): UndoResult | undefined {
    const run = this.#runs.get(scopeId);
    if (!run) return undefined;
    if (run.steps.at(-1)?.action !== "skip" && this.#blocked())
      return undefined;
    const result = undoStep(this.#ideas, run, this.#now(), force);
    if (result?.kind === "done") {
      this.#ideas = result.ideas;
      this.#runs.set(scopeId, result.run);
      this.#notify();
    }
    return result;
  }

  #edit(ideaId: string, uses: (idea: Idea) => readonly IdeaUse[]): void {
    const updated_utc_ms = this.#now();
    this.#ideas = this.#ideas.map((idea) =>
      idea.id === ideaId ? { ...idea, uses: uses(idea), updated_utc_ms } : idea,
    );
    this.#notify();
  }

  #blocked(): boolean {
    return ["read_only", "busy", "locked", "off"].includes(this.#situation);
  }

  #now(): number {
    this.#clock += 1;
    return this.#clock;
  }
}

const stores = new Map<string, IdeaStore>();

// Mỗi tình huống một kho riêng, dùng chung cho ba màn và giữ qua các lần mở màn trong cùng trang.
export function sampleStore(
  situation: ViewState,
  sampleCase: string | null,
): IdeaStore {
  const known = sampleCase === "undo_conflict" ? sampleCase : null;
  const key = `${situation}/${known ?? ""}`;
  let store = stores.get(key);
  if (!store) {
    store = new IdeaStore(situation, known);
    stores.set(key, store);
  }
  return store;
}
