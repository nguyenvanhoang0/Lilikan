// Kho Ý tưởng mẫu (phiếu P-B68), dựng từ `SAMPLE_WORKSPACE`; phần bộ mẫu còn thiếu ghi ngay ở đây. Thay đổi giữ
// trong bộ nhớ, tải lại trang thì về như đầu. Quy tắc nơi dùng và tag theo lõi (`m01_idea/uses.rs`, `tags.rs`).
import { createSubscriber } from "svelte/reactivity";
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { ViewState } from "../../shell/view-state";
import type { IdeaTag } from "../../types/gen/IdeaTag";
import type {
  AttachTarget,
  Idea,
  IdeaScope,
  IdeaUse,
  OpenPlace,
  ScopedTag,
  UseCode,
} from "./ideas";

const { library_id, stories, chapters, tl_scenes } = SAMPLE_WORKSPACE;
const story = stories[0];
const chapter = chapters.find((item) => item.doc_id !== null);
const chapterId = chapter?.chapter_id ?? "";

export const SAMPLE_SCOPES: readonly IdeaScope[] = [
  { id: library_id, label: "Thư viện" },
  { id: story.story_id, label: story.title },
];

export const SAMPLE_PLACE: OpenPlace = {
  library_id,
  story_id: story.story_id,
  target_id: chapterId,
};

export const SAMPLE_TARGETS: readonly AttachTarget[] = [
  { id: "sample-ch13", kind: "chapter", label: "Chương 13 · Bến đợi" },
  {
    id: chapterId,
    kind: "chapter",
    label: `Chương 12 · ${chapter?.title ?? ""}`,
  },
  ...tl_scenes.map(({ scene_id, title }) => ({
    id: scene_id,
    kind: "scene" as const,
    label: title,
  })),
  { id: "sample-draft", kind: "draft", label: "Hồi ức của ông Sáu" },
];

const BODIES: Readonly<Record<string, string>> = {
  "Lá thư cha để lại":
    "Viết bằng mực tím, gấp làm tư. Hạnh chỉ đọc tới dòng thứ ba rồi cất đi.",
  "Ngọn đèn dưới chân cầu":
    "Đèn vẫn sáng dù không ai nhận mình thắp. Người đi đò đêm lấy nó làm mốc.",
  "Một chuyến đò cuối":
    "Ông Sáu chở cha Hạnh qua sông đêm cuối cùng. Bà Năm đứng đợi ở bến.",
  "Quán nhỏ mở trước bình minh":
    "Khách đầu tiên luôn là người vừa xuống chuyến ghe đêm.",
};

const SUGGESTED: Readonly<Record<string, string>> = {
  "Một chuyến đò cuối": "Bà Năm",
};

// Ba nơi dùng, mỗi nơi một trạng thái.
const THREE_USES = "Câu hát của người gác bến";

const EXTRA_USES: Readonly<Record<string, readonly IdeaUse[]>> = {
  [THREE_USES]: [
    {
      use_id: "sample-use-1",
      target_id: "sample-ch13",
      target_label: "Chương 13 · Bến đợi",
      target_presence: "active",
      use_code: "reference",
      openable: true,
    },
    {
      use_id: "sample-use-2",
      target_id: "sample-draft",
      target_label: "Hồi ức của ông Sáu",
      target_presence: "active",
      use_code: "planned",
      openable: true,
    },
    {
      use_id: "sample-use-3",
      target_id: chapterId,
      target_label: `Chương 12 · ${chapter?.title ?? ""}`,
      target_presence: "active",
      use_code: "used",
      openable: true,
    },
  ],
  "Lời hẹn sau mùa chướng": [
    {
      use_id: "sample-use-4",
      target_id: "sample-archived-chapter",
      target_label: "Chương 4 · Mùa nước cũ",
      target_presence: "archived",
      use_code: "planned",
      openable: false,
    },
    {
      use_id: "sample-use-5",
      target_id: "sample-missing-scene",
      target_label: "Cảnh ở chợ nổi",
      target_presence: "missing",
      use_code: "reference",
      openable: false,
    },
  ],
};

const ARCHIVED: Idea = {
  id: "sample-archived",
  scope_id: story.story_id,
  title: "Cây cầu ván thiếu một nhịp",
  body: "Ai cũng bước qua chỗ đó mà không nhìn xuống.",
  lifecycle_code: "later",
  archived: true,
  tags: [],
  uses: [],
};

function workspaceUses(ideaId: string): IdeaUse[] {
  return SAMPLE_WORKSPACE.idea_uses
    .filter((use) => use.idea_id === ideaId)
    .map((use) => {
      // Gắn vào Doc của Chương cũng là gắn vào Chương đang mở.
      const target_id =
        use.target_id === chapter?.doc_id ? chapterId : use.target_id;
      return {
        use_id: use.use_id,
        target_id,
        target_label:
          SAMPLE_TARGETS.find((item) => item.id === target_id)?.label ?? "",
        target_presence: "active",
        use_code: use.use_code as UseCode,
        openable: true,
      };
    });
}

function sampleIdeas(): Idea[] {
  const { ideas, idea_tags, idea_tag_links, objects } = SAMPLE_WORKSPACE;
  return [
    ...ideas.map((idea) => ({
      id: idea.idea_id,
      scope_id:
        objects.find((item) => item.object_id === idea.idea_id)
          ?.owner_scope_id ?? "",
      title: idea.title,
      body: BODIES[idea.title] ?? "",
      lifecycle_code: idea.lifecycle_code,
      archived: false,
      tags: idea_tag_links
        .filter((link) => link.idea_id === idea.idea_id)
        .flatMap(({ tag_id }) =>
          idea_tags.filter((tag) => tag.tag_id === tag_id),
        )
        .map(({ tag_id: id, name }) => ({ id, name })),
      uses: [...workspaceUses(idea.idea_id), ...(EXTRA_USES[idea.title] ?? [])],
      suggested_name: SUGGESTED[idea.title],
    })),
    ARCHIVED,
  ];
}

const MANY = 5000;

// Tình huống `many`: ý của bộ mẫu và ý đánh số cho đủ 5.000 ý đang dùng.
function manyIdeas(): Idea[] {
  const known = sampleIdeas();
  const active = known.filter((idea) => !idea.archived);
  return [
    ...known,
    ...Array.from({ length: MANY - active.length }, (_, index) => ({
      ...active[index % active.length],
      id: `sample-${index + 1}`,
      title: `Ý mẫu ${String(index + 1).padStart(4, "0")}`,
      uses: [],
      suggested_name: undefined,
    })),
  ];
}

// Khóa so tên tag như lõi: bỏ khoảng trắng thừa, không phân biệt hoa thường, còn phân biệt dấu.
const tagKey = (name: string): string =>
  name.normalize("NFC").trim().replace(/\s+/g, " ").toLowerCase();

export class IdeasStore {
  #situation: ViewState;
  #ideas: readonly Idea[];
  #tags: readonly ScopedTag[];
  // Nơi dùng đã gỡ, giữ nguyên trạng thái và chỗ đứng để Hoàn tác trả đúng lượt cũ.
  #detached = new Map<
    string,
    { ideaId: string; index: number; use: IdeaUse }
  >();
  #ignoredNames = new Map<string, string>();
  #serial = 0;
  #notify: () => void = () => undefined;
  #subscribe = createSubscriber((update) => {
    this.#notify = update;
  });

  constructor(situation: ViewState) {
    this.#situation = situation;
    this.#ideas =
      situation === "first"
        ? []
        : situation === "many"
          ? manyIdeas()
          : sampleIdeas();
    this.#tags = SAMPLE_WORKSPACE.idea_tags.map((tag) => ({
      id: tag.tag_id,
      scope_id: tag.scope_id,
      name: tag.name,
    }));
  }

  get situation(): ViewState {
    this.#subscribe();
    return this.#situation;
  }

  get ideas(): readonly Idea[] {
    this.#subscribe();
    return this.#ideas;
  }

  get tags(): readonly ScopedTag[] {
    this.#subscribe();
    return this.#tags;
  }

  // Kho đọc lại được: `busy` sau «Thử lại», `locked` sau «Mở lại».
  recover(): void {
    this.#situation = "normal";
    this.#notify();
  }

  setBody(ideaId: string, body: string): void {
    this.#edit(ideaId, (idea) => ({ ...idea, body }));
  }

  linkTag(ideaId: string, tagId: string, linked: boolean): void {
    const tag = this.#tags.find((item) => item.id === tagId);
    this.#edit(ideaId, (idea) => {
      if (!tag || tag.scope_id !== idea.scope_id) return idea;
      const tags = idea.tags.filter((item) => item.id !== tagId);
      return {
        ...idea,
        tags: linked ? [...tags, { id: tag.id, name: tag.name }] : tags,
      };
    });
  }

  // Tên đã có trong phạm vi thì trả tag đang có.
  createTag(scope_id: string, name: string): IdeaTag {
    const known = this.#tagNamed(scope_id, name);
    if (known) return known;
    this.#serial += 1;
    const tag = { id: `sample-tag-${this.#serial}`, scope_id, name };
    this.#tags = [...this.#tags, tag];
    this.#notify();
    return tag;
  }

  // Trả `false` khi tên trùng tag khác cùng phạm vi.
  renameTag(tagId: string, name: string): boolean {
    const tag = this.#tags.find((item) => item.id === tagId);
    if (!tag) return false;
    const known = this.#tagNamed(tag.scope_id, name);
    if (known && known.id !== tagId) return false;
    const rename = <T extends IdeaTag>(item: T): T =>
      item.id === tagId ? { ...item, name } : item;
    this.#tags = this.#tags.map(rename);
    this.#ideas = this.#ideas.map((idea) =>
      idea.tags.some((item) => item.id === tagId)
        ? { ...idea, tags: idea.tags.map(rename) }
        : idea,
    );
    this.#notify();
    return true;
  }

  removeTag(tagId: string): void {
    this.#tags = this.#tags.filter((tag) => tag.id !== tagId);
    this.#ideas = this.#ideas.map((idea) =>
      idea.tags.some((item) => item.id === tagId)
        ? { ...idea, tags: idea.tags.filter((item) => item.id !== tagId) }
        : idea,
    );
    this.#notify();
  }

  setUse(ideaId: string, useId: string, use_code: UseCode): void {
    this.#edit(ideaId, (idea) => ({
      ...idea,
      uses: idea.uses.map((use) =>
        use.use_id === useId ? { ...use, use_code } : use,
      ),
    }));
  }

  // Trả mã nơi dùng mới, hoặc `null` khi đích đang gắn sẵn: khi đó không đổi gì.
  attach(ideaId: string, target: AttachTarget): string | null {
    const idea = this.#ideas.find((item) => item.id === ideaId);
    if (!idea || idea.uses.some((use) => use.target_id === target.id))
      return null;
    this.#serial += 1;
    const use: IdeaUse = {
      use_id: `sample-attached-${this.#serial}`,
      target_id: target.id,
      target_label: target.label,
      target_presence: "active",
      use_code: "reference",
      openable: true,
    };
    this.#edit(ideaId, (item) => ({ ...item, uses: [...item.uses, use] }));
    return use.use_id;
  }

  detach(ideaId: string, useId: string): void {
    this.#edit(ideaId, (idea) => {
      const index = idea.uses.findIndex((use) => use.use_id === useId);
      if (index < 0) return idea;
      this.#detached.set(useId, { ideaId, index, use: idea.uses[index] });
      return { ...idea, uses: idea.uses.toSpliced(index, 1) };
    });
  }

  // Trả `false`, không ghi gì, khi đích đã được gắn lại bằng một lượt khác.
  restoreUse(useId: string): boolean {
    const detached = this.#detached.get(useId);
    if (!detached) return true;
    const { ideaId, index, use } = detached;
    const idea = this.#ideas.find((item) => item.id === ideaId);
    if (!idea || idea.uses.some((item) => item.target_id === use.target_id))
      return false;
    this.#detached.delete(useId);
    this.#edit(ideaId, (item) => ({
      ...item,
      uses: item.uses.toSpliced(index, 0, use),
    }));
    return true;
  }

  ignoreName(ideaId: string): void {
    this.#edit(ideaId, (idea) => {
      if (idea.suggested_name)
        this.#ignoredNames.set(ideaId, idea.suggested_name);
      return { ...idea, suggested_name: undefined };
    });
  }

  restoreName(ideaId: string): void {
    const suggested_name = this.#ignoredNames.get(ideaId);
    this.#edit(ideaId, (idea) => ({ ...idea, suggested_name }));
  }

  #tagNamed(scopeId: string, name: string): ScopedTag | undefined {
    const key = tagKey(name);
    return this.#tags.find(
      (tag) => tag.scope_id === scopeId && tagKey(tag.name) === key,
    );
  }

  #edit(ideaId: string, change: (idea: Idea) => Idea): void {
    this.#ideas = this.#ideas.map((idea) =>
      idea.id === ideaId ? change(idea) : idea,
    );
    this.#notify();
  }
}

const stores = new Map<ViewState, IdeasStore>();

// Mỗi tình huống một kho riêng, giữ qua các lần mở màn trong cùng trang.
export function sampleStore(situation: ViewState): IdeasStore {
  let store = stores.get(situation);
  if (!store) {
    store = new IdeasStore(situation);
    stores.set(situation, store);
  }
  return store;
}
