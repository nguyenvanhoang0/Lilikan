// Bộ danh sách của Thư viện và của Truyện (phiếu P-B78, A22 mục 2 và 3). Mọi thay đổi trả dữ liệu mới, không sửa
// tại chỗ, để Hoàn tác chỉ cần trả lại bản trước.
import { foldVi } from "../../text/fold-vi";

export const LIST_CODES = ["tag", "kind", "scene"] as const;
export type ListCode = (typeof LIST_CODES)[number];

export const COLOR_CODES = [
  "green",
  "blue",
  "ochre",
  "brick",
  "purple",
  "default",
] as const;
export type ColorCode = (typeof COLOR_CODES)[number];

export interface ListItem {
  readonly id: string;
  readonly name: string;
  readonly color: ColorCode;
  readonly hidden: boolean;
  // Mục riêng còn ở lại sau khi Truyện áp bộ của Thư viện.
  readonly onlyHere?: boolean;
}

export type Lists = Readonly<Record<ListCode, readonly ListItem[]>>;

// Hồ sơ hoặc cảnh đang dùng từng mục, theo ID mục.
export type Uses = Readonly<Record<string, readonly string[]>>;

export interface StoryLists {
  readonly story_id: string;
  readonly title: string;
  readonly mode: "reference" | "own";
  // Bản riêng: cả bộ. Tham chiếu: chỉ các mục riêng còn đang dùng.
  readonly items: Lists;
  readonly uses: Uses;
}

export interface ListsData {
  readonly library: Lists;
  readonly stories: readonly StoryLists[];
}

export interface ListItemView extends ListItem {
  readonly usedBy: readonly string[];
}

export type ListsView = Readonly<Record<ListCode, readonly ListItemView[]>>;

// Phạm vi của một bộ: Thư viện (`null`) hoặc ID Truyện có Bản riêng.
export type Scope = string | null;

export type ListChange =
  | {
      readonly kind: "add";
      readonly name: string;
      readonly color: ColorCode;
      readonly keptBoth: boolean;
    }
  | {
      readonly kind: "edit";
      readonly id: string;
      readonly name: string;
      readonly color: ColorCode;
      readonly keptBoth: boolean;
    }
  // `id` rỗng khi mục đang thêm mới trùng tên: không có gì để chuyển.
  | {
      readonly kind: "merge";
      readonly id: string | null;
      readonly target: string;
    }
  | { readonly kind: "hide" | "show"; readonly id: string };

export type ApplyMode = "copy" | "reference";

export interface ApplyPreview {
  readonly linked: readonly { list: ListCode; name: string }[];
  readonly kept: readonly { list: ListCode; name: string; count: number }[];
  readonly dropped: readonly { list: ListCode; name: string }[];
}

export function mapLists<From, To>(
  lists: Readonly<Record<ListCode, From>>,
  convert: (value: From, list: ListCode) => To,
): Record<ListCode, To> {
  return {
    tag: convert(lists.tag, "tag"),
    kind: convert(lists.kind, "kind"),
    scene: convert(lists.scene, "scene"),
  };
}

export const EMPTY_LISTS: Lists = { tag: [], kind: [], scene: [] };

export function union(
  ...groups: readonly (readonly string[])[]
): readonly string[] {
  return [...new Set(groups.flat())];
}

// A1.2 #103: so sau khi bỏ dấu và chữ thường.
export function sameName(left: string, right: string): boolean {
  return foldVi(left.trim()) === foldVi(right.trim());
}

export function findDuplicate<Item extends ListItem>(
  items: readonly Item[],
  name: string,
  ownId: string | null,
): Item | undefined {
  if (!name.trim()) return undefined;
  return items.find((item) => item.id !== ownId && sameName(item.name, name));
}

export function filterItems<Item extends ListItem>(
  items: readonly Item[],
  query: string,
): readonly Item[] {
  const needle = foldVi(query.trim());
  return needle
    ? items.filter((item) => foldVi(item.name).includes(needle))
    : items;
}

// Tên cho «Giữ cả hai»: «Bến sông (2)», đã có thì «(3)».
export function numberedName(
  items: readonly ListItem[],
  name: string,
  ownId: string | null,
): string {
  const base = name.trim();
  let number = 2;
  while (findDuplicate(items, `${base} (${number})`, ownId)) number += 1;
  return `${base} (${number})`;
}

export function referenceCount(data: ListsData): number {
  return data.stories.filter((story) => story.mode === "reference").length;
}

export function libraryView(data: ListsData): ListsView {
  const followers = data.stories.filter((story) => story.mode === "reference");
  return mapLists(data.library, (items) =>
    items.map((item) => ({
      ...item,
      usedBy: union(...followers.map((story) => story.uses[item.id] ?? [])),
    })),
  );
}

export function storyView(data: ListsData, story: StoryLists): ListsView {
  return mapLists(story.items, (items, list) =>
    (story.mode === "reference"
      ? [...data.library[list], ...items]
      : items
    ).map((item) => ({ ...item, usedBy: story.uses[item.id] ?? [] })),
  );
}

function changeItems(
  items: readonly ListItem[],
  change: ListChange,
  newId: () => string,
): readonly ListItem[] {
  switch (change.kind) {
    case "add":
      return [
        ...items,
        {
          id: newId(),
          name: change.name,
          color: change.color,
          hidden: false,
        },
      ];
    case "edit":
      return items.map((item) =>
        item.id === change.id
          ? { ...item, name: change.name, color: change.color }
          : item,
      );
    case "merge":
      return items
        .filter((item) => item.id !== change.id)
        .map((item) =>
          item.id === change.target ? { ...item, hidden: false } : item,
        );
    case "hide":
    case "show":
      return items.map((item) =>
        item.id === change.id
          ? { ...item, hidden: change.kind === "hide" }
          : item,
      );
  }
}

// Chuyển chỗ dùng từ mục này sang mục kia; hồ sơ có cả hai chỉ tính một lần.
function moveUses(uses: Uses, from: string, to: string): Uses {
  const { [from]: moved, ...rest } = uses;
  return moved ? { ...rest, [to]: union(rest[to] ?? [], moved) } : uses;
}

export function applyChange(
  data: ListsData,
  scope: Scope,
  list: ListCode,
  change: ListChange,
  newId: () => string,
): ListsData {
  const changed = (lists: Lists): Lists => ({
    ...lists,
    [list]: changeItems(lists[list], change, newId),
  });
  const uses = (story: StoryLists): Uses =>
    change.kind === "merge" && change.id !== null
      ? moveUses(story.uses, change.id, change.target)
      : story.uses;
  if (scope === null) {
    return {
      library: changed(data.library),
      stories: data.stories.map((story) =>
        story.mode === "reference" ? { ...story, uses: uses(story) } : story,
      ),
    };
  }
  return {
    ...data,
    stories: data.stories.map((story) =>
      story.story_id === scope
        ? { ...story, items: changed(story.items), uses: uses(story) }
        : story,
    ),
  };
}

// Truyện nhận bộ của Thư viện: mục nào nối, mục nào ở lại, mục nào bỏ. `null` khi Truyện đang Tham chiếu mà không
// có mục riêng nào trùng tên với Thư viện: áp lại không đổi gì.
export function previewApply(
  data: ListsData,
  story: StoryLists,
): ApplyPreview | null {
  const linked: { list: ListCode; name: string }[] = [];
  const kept: { list: ListCode; name: string; count: number }[] = [];
  const dropped: { list: ListCode; name: string }[] = [];
  for (const list of LIST_CODES) {
    for (const item of story.items[list]) {
      const match = findDuplicate(data.library[list], item.name, null);
      const count = story.uses[item.id]?.length ?? 0;
      if (match) linked.push({ list, name: match.name });
      else if (count > 0) kept.push({ list, name: item.name, count });
      else dropped.push({ list, name: item.name });
    }
  }
  if (story.mode === "reference" && linked.length === 0) return null;
  return { linked, kept, dropped };
}

// Chép bộ Thư viện vào Truyện với ID mới, để sửa ở Truyện không chạm mục của Thư viện.
function copyLibrary(
  data: ListsData,
  story: StoryLists,
  newId: () => string,
): StoryLists {
  let uses = story.uses;
  const items = mapLists(data.library, (source, list) => [
    ...source.map((item) => {
      const id = newId();
      uses = moveUses(uses, item.id, id);
      return { ...item, id };
    }),
    ...story.items[list],
  ]);
  return { ...story, mode: "own", items, uses };
}

// Chạy cả khi Truyện đang Tham chiếu: Thư viện có thể vừa thêm mục cùng tên với mục riêng còn ở lại.
function followLibrary(data: ListsData, story: StoryLists): StoryLists {
  let uses = story.uses;
  const items = mapLists(story.items, (own, list) =>
    own.flatMap((item) => {
      const match = findDuplicate(data.library[list], item.name, null);
      if (match) {
        uses = moveUses(uses, item.id, match.id);
        return [];
      }
      return uses[item.id]?.length ? [{ ...item, onlyHere: true }] : [];
    }),
  );
  return { ...story, mode: "reference", items, uses };
}

export function applyLibrary(
  data: ListsData,
  storyId: string,
  mode: ApplyMode,
  newId: () => string,
): ListsData {
  return {
    ...data,
    stories: data.stories.map((story) => {
      if (story.story_id !== storyId) return story;
      const followed = followLibrary(data, story);
      return mode === "copy" ? copyLibrary(data, followed, newId) : followed;
    }),
  };
}
