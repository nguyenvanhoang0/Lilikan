// Trang Ý tưởng (phiếu P-B68): kiểu, bộ lọc và danh sách tag. Không phụ thuộc giao diện.
import { foldVi } from "../../text/fold-vi";
import { hasEveryTerm, parseSearch, searchKeys } from "../../text/search-terms";
import type { IdeaDetail } from "../../types/gen/IdeaDetail";
import type { IdeaTag } from "../../types/gen/IdeaTag";

export const DEFAULT_PAGE_SIZE = 24;

export const USE_CODES = ["reference", "planned", "used"] as const;
export type UseCode = (typeof USE_CODES)[number];

export type TargetKind = "chapter" | "scene" | "draft";
export type TargetPresence = "active" | "archived" | "missing";

export interface IdeaUse {
  readonly use_id: string;
  readonly target_id: string;
  readonly target_label: string;
  readonly target_presence: TargetPresence;
  readonly use_code: UseCode;
  // Có chỗ để mở. Đích ở Lưu trữ, đã mất hoặc chưa có màn thì không hiện nút mở.
  readonly openable: boolean;
  // Truyện có Timeline để mở khi đích là cảnh (phiếu P-F27, Phần 2).
  readonly timeline_story?: string;
  // Tên Truyện chứa đích, chỉ khi khác nơi chứa ý.
  readonly place?: string;
}

export interface Idea extends Readonly<
  Pick<
    IdeaDetail,
    "id" | "scope_id" | "title" | "body" | "lifecycle_code" | "archived"
  >
> {
  readonly tags: readonly IdeaTag[];
  readonly uses: readonly IdeaUse[];
  // Tên trong nội dung chưa có hồ sơ Wiki; gợi ý đã bỏ qua thì không còn ở đây.
  readonly suggested_name?: string;
}

export interface ScopedTag extends Readonly<IdeaTag> {
  readonly scope_id: string;
}

export interface IdeaScope {
  readonly id: string;
  readonly label: string;
}

export interface AttachTarget {
  readonly id: string;
  readonly kind: TargetKind;
  readonly label: string;
  // Dòng đầu của bản thảo đã có tên: hiện dưới tên và tìm được (phiếu P-F12).
  readonly preview?: string;
}

// Truyện và bản thảo đang mở, để hiểu «Trong Truyện này» và «Gắn với bản thảo này».
export interface OpenPlace {
  readonly library_id: string;
  readonly story_id: string;
  readonly target_id: string;
}

export const SCOPE_FILTERS = ["all", "free", "story", "draft"] as const;
export const LIFECYCLE_FILTERS = [
  "all",
  "new",
  "keep",
  "later",
  "archived",
] as const;
export const USE_FILTERS = ["all", "unused", "none", ...USE_CODES] as const;

export interface IdeaFilter {
  readonly query: string;
  readonly scope: (typeof SCOPE_FILTERS)[number];
  readonly lifecycle: (typeof LIFECYCLE_FILTERS)[number];
  readonly use: (typeof USE_FILTERS)[number];
  // Tên tag đã qua `foldVi`; chuỗi rỗng là mọi tag.
  readonly tag: string;
}

export const NO_FILTER: IdeaFilter = {
  query: "",
  scope: "all",
  lifecycle: "all",
  use: "all",
  tag: "",
};

// Ý không đổi thì giữ nguyên đối tượng, nên gõ ở ô tìm không phải tách từ lại 5.000 ý.
const ideaKeys = {
  plain: new WeakMap<Idea, string[]>(),
  accented: new WeakMap<Idea, string[]>(),
};

function keysOf(idea: Idea, plain: boolean): string[] {
  const known = ideaKeys[plain ? "plain" : "accented"];
  let keys = known.get(idea);
  if (keys === undefined) {
    const tags = idea.tags.map((tag) => tag.name);
    keys = searchKeys([idea.title, ...tags, ...idea.body.split("\n")], plain);
    known.set(idea, keys);
  }
  return keys;
}

function inScope(
  idea: Idea,
  scope: IdeaFilter["scope"],
  place: OpenPlace,
): boolean {
  switch (scope) {
    case "all":
      return true;
    case "free":
      return idea.scope_id === place.library_id;
    case "story":
      return idea.scope_id === place.story_id;
    case "draft":
      return idea.uses.some((use) => use.target_id === place.target_id);
  }
}

// «Chưa sử dụng» xét trong nơi đang đứng: ở một bản thảo thì chỉ nơi dùng là bản thảo đó.
function matchesUse(
  idea: Idea,
  { use, scope }: IdeaFilter,
  place: OpenPlace,
): boolean {
  switch (use) {
    case "all":
      return true;
    case "none":
      return idea.uses.length === 0;
    case "unused":
      return !idea.uses.some(
        ({ use_code, target_id }) =>
          use_code === "used" &&
          (scope !== "draft" || target_id === place.target_id),
      );
    default:
      return idea.uses.some(({ use_code }) => use_code === use);
  }
}

// Lõi đọc ý đang dùng và ý Lưu trữ thành hai nhóm riêng: «Mọi vòng đời» không gồm Lưu trữ.
export function inLifecycle(
  idea: Idea,
  lifecycle: IdeaFilter["lifecycle"],
): boolean {
  if (idea.archived || lifecycle === "archived")
    return idea.archived && lifecycle === "archived";
  return lifecycle === "all" || idea.lifecycle_code === lifecycle;
}

export function filterIdeas(
  ideas: readonly Idea[],
  filter: IdeaFilter,
  place: OpenPlace,
): Idea[] {
  const search = filter.query.trim() ? parseSearch(filter.query) : null;
  return ideas.filter(
    (idea) =>
      inLifecycle(idea, filter.lifecycle) &&
      inScope(idea, filter.scope, place) &&
      matchesUse(idea, filter, place) &&
      (!filter.tag ||
        idea.tags.some((tag) => foldVi(tag.name) === filter.tag)) &&
      (!search || hasEveryTerm(search, keysOf(idea, search.plain))),
  );
}

const collator = new Intl.Collator("vi");

// Tag của những ý đang xem được: ý Lưu trữ chỉ tính khi đang xem Lưu trữ. Trùng tên ở hai phạm vi là một dòng.
export function tagChoices(
  ideas: readonly Idea[],
  lifecycle: IdeaFilter["lifecycle"],
): { value: string; label: string }[] {
  const names = new Map<string, string>();
  for (const idea of ideas) {
    if (idea.archived !== (lifecycle === "archived")) continue;
    for (const { name } of idea.tags) {
      const key = foldVi(name);
      if (!names.has(key)) names.set(key, name);
    }
  }
  return [...names]
    .map(([value, label]) => ({ value, label }))
    .sort((a, b) => collator.compare(a.label, b.label));
}

export function tagsByScope(
  tags: readonly ScopedTag[],
  scopes: readonly IdeaScope[],
): { tag: ScopedTag; scope: IdeaScope }[] {
  return scopes.flatMap((scope) =>
    tags
      .filter((tag) => tag.scope_id === scope.id)
      .sort((a, b) => collator.compare(a.name, b.name))
      .map((tag) => ({ tag, scope })),
  );
}
