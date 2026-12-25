// So hai bản theo đoạn (phiếu P-B82). `compareContents` cho cùng kết quả với `ver_compare` của lõi
// (`n4_versions/compare.rs`), phiếu nối lệnh bỏ nó đi; `buildPlaces` đổi kết quả đó thành các chỗ để đi qua.
import type { ParagraphChange } from "../../types/gen/ParagraphChange";
import type { VerCompareRes } from "../../types/gen/VerCompareRes";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";

type JsonObject = { [key in string]: JsonValue };

const asObject = (node: JsonValue | undefined): JsonObject | undefined =>
  typeof node === "object" && node !== null && !Array.isArray(node)
    ? node
    : undefined;

export const childrenOf = (node: JsonValue): readonly JsonValue[] => {
  const content = asObject(node)?.content;
  return Array.isArray(content) ? content : [];
};

export const typeOf = (node: JsonValue): string | undefined => {
  const type = asObject(node)?.type;
  return typeof type === "string" ? type : undefined;
};

export interface Block {
  readonly node: JsonValue;
  // Vị trí theo cách đếm của lõi: chỉ đoạn và tiêu đề. Khối khác (dấu phân cảnh) không có vị trí.
  readonly position: number | null;
}

// Các khối để vẽ một bản, theo thứ tự đọc.
export function blocksOf(content: JsonValue): Block[] {
  const blocks: Block[] = [];
  let position = 0;
  const walk = (node: JsonValue): void => {
    const type = typeOf(node);
    if (type === "paragraph" || type === "heading") {
      blocks.push({ node, position });
      position += 1;
    } else if (type === "horizontalRule") blocks.push({ node, position: null });
    for (const child of childrenOf(node)) walk(child);
  };
  walk(content);
  return blocks;
}

const paragraphsOf = (content: JsonValue): JsonValue[] =>
  blocksOf(content).flatMap(({ node, position }) =>
    position === null ? [] : [node],
  );

function paragraphId(node: JsonValue): string | null {
  const id = asObject(asObject(node)?.attrs)?.id;
  return typeof id === "string" && id !== "" ? id : null;
}

// So hai cây JSON, không kể thứ tự khóa.
function sameJson(a: JsonValue | undefined, b: JsonValue | undefined): boolean {
  if (a === b) return true;
  if (Array.isArray(a) && Array.isArray(b))
    return a.length === b.length && a.every((item, i) => sameJson(item, b[i]));
  const left = asObject(a);
  const right = asObject(b);
  if (!left || !right) return false;
  const keys = Object.keys(left);
  return (
    keys.length === Object.keys(right).length &&
    keys.every((key) => key in right && sameJson(left[key], right[key]))
  );
}

// Phần tử thuộc dãy tăng dài nhất là đoạn đứng yên; đoạn có ID còn lại là đoạn dời.
function longestIncreasing(matches: readonly (number | null)[]): Set<number> {
  const tails: { value: number; at: number }[] = [];
  const previous: (number | undefined)[] = [];
  matches.forEach((value, at) => {
    if (value === null) return;
    const found = tails.findIndex((tail) => tail.value >= value);
    const length = found < 0 ? tails.length : found;
    previous[at] = tails[length - 1]?.at;
    tails[length] = { value, at };
  });
  const kept = new Set<number>();
  let at = tails.at(-1)?.at;
  while (at !== undefined) {
    kept.add(at);
    at = previous[at];
  }
  return kept;
}

export function compareContents(
  beforeContent: JsonValue,
  afterContent: JsonValue,
): VerCompareRes {
  const before = paragraphsOf(beforeContent);
  const after = paragraphsOf(afterContent);
  const beforeById = new Map<string, number>();
  before.forEach((node, index) => {
    const id = paragraphId(node);
    if (id !== null) beforeById.set(id, index);
  });
  const used = new Set<number>();
  const matches = after.map((node) => {
    const id = paragraphId(node);
    const index = id === null ? undefined : beforeById.get(id);
    if (index === undefined || used.has(index)) return null;
    used.add(index);
    return index;
  });
  const inOrder = longestIncreasing(matches);
  // Đoạn cũ có thể vừa được cấp ID: khớp theo vị trí, sau khi các đoạn có ID đã có chỗ.
  after.forEach((node, index) => {
    const old = before[index];
    if (
      matches[index] === null &&
      old !== undefined &&
      !used.has(index) &&
      (paragraphId(old) === null || paragraphId(node) === null)
    ) {
      matches[index] = index;
      used.add(index);
    }
  });

  const change = (from: number | null, to: number | null): ParagraphChange => {
    const old = from === null ? null : (before[from] ?? null);
    const now = to === null ? null : (after[to] ?? null);
    return {
      paragraph_id: paragraphId(now) ?? paragraphId(old),
      before_position: from,
      after_position: to,
      before: old,
      after: now,
    };
  };
  const result: VerCompareRes = {
    added: [],
    removed: [],
    changed: [],
    moved: [],
  };
  after.forEach((node, position) => {
    const from = matches[position] ?? null;
    if (from === null) {
      result.added.push(change(null, position));
      return;
    }
    const old = before[from] ?? null;
    const id = paragraphId(old);
    if (id !== null && id === paragraphId(node) && !inOrder.has(position))
      result.moved.push(change(from, position));
    if (!sameJson(old, node)) result.changed.push(change(from, position));
  });
  before.forEach((_, position) => {
    if (!used.has(position)) result.removed.push(change(position, null));
  });
  return result;
}

export type PlaceKind = "added" | "removed" | "moved" | "changed" | "format";

export interface Place {
  readonly before: number | null;
  readonly after: number | null;
  readonly kinds: readonly PlaceKind[];
  // Đoạn để cuộn tới ở mỗi khung; `null` thì khung đứng yên.
  readonly scrollBefore: number | null;
  readonly scrollAfter: number | null;
}

const textOf = (node: JsonValue): string => {
  const text = asObject(node)?.text;
  return typeof text === "string"
    ? text
    : childrenOf(node).map(textOf).join("");
};

// Bỏ ID của chính đoạn. `attrs` chỉ còn rỗng thì bỏ luôn, vì đoạn chưa có ID có thể không ghi `attrs`.
function withoutId(node: JsonValue): JsonValue {
  const { attrs, ...rest } = asObject(node) ?? {};
  const kept = Object.fromEntries(
    Object.entries(asObject(attrs) ?? {}).filter(([key]) => key !== "id"),
  );
  return Object.keys(kept).length === 0 ? rest : { ...rest, attrs: kept };
}

// Lõi báo «sửa» cả khi đoạn chỉ vừa được cấp ID hoặc chỉ đổi định dạng; tác giả cần phân biệt.
function changeKind({ before, after }: ParagraphChange): PlaceKind | null {
  if (sameJson(withoutId(before), withoutId(after))) return null;
  return textOf(before) === textOf(after) ? "format" : "changed";
}

// Các cặp vị trí của đoạn có ở cả hai bản. Lõi không trả đoạn không đổi; ghép lại chúng theo đúng cách lõi khớp:
// có ID thì theo ID, không có thì cùng vị trí.
function matchedPairs(
  res: VerCompareRes,
  before: readonly JsonValue[],
  after: readonly JsonValue[],
): (readonly [number, number])[] {
  const pairs: (readonly [number, number])[] = [];
  const seenBefore = new Set<number>();
  const seenAfter = new Set<number>();
  for (const item of [
    ...res.moved,
    ...res.changed,
    ...res.added,
    ...res.removed,
  ]) {
    const { before_position: from, after_position: to } = item;
    if (from !== null && to !== null && !seenAfter.has(to))
      pairs.push([from, to]);
    if (from !== null) seenBefore.add(from);
    if (to !== null) seenAfter.add(to);
  }
  const unchangedById = new Map<string, number>();
  before.forEach((node, index) => {
    const id = paragraphId(node);
    if (id !== null && !seenBefore.has(index)) unchangedById.set(id, index);
  });
  after.forEach((node, to) => {
    if (seenAfter.has(to)) return;
    const id = paragraphId(node);
    const from = id === null ? to : unchangedById.get(id);
    if (from !== undefined) pairs.push([from, to]);
  });
  return pairs;
}

// Một chỗ là một cặp vị trí: ID được phép trống và có thể trùng nên không dùng để gộp. Xếp theo vị trí ở bản sau;
// đoạn bớt theo vị trí ở bản trước.
export function buildPlaces(
  res: VerCompareRes,
  beforeContent: JsonValue,
  afterContent: JsonValue,
): Place[] {
  const found = new Map<
    string,
    { before: number | null; after: number | null; kinds: PlaceKind[] }
  >();
  const add = (item: ParagraphChange, kind: PlaceKind | null) => {
    if (kind === null) return;
    const { before_position: before, after_position: after } = item;
    const key = `${before ?? ""}|${after ?? ""}`;
    const place = found.get(key);
    if (place) place.kinds.push(kind);
    else found.set(key, { before, after, kinds: [kind] });
  };
  res.removed.forEach((item) => add(item, "removed"));
  res.added.forEach((item) => add(item, "added"));
  res.moved.forEach((item) => add(item, "moved"));
  res.changed.forEach((item) => add(item, changeKind(item)));

  const pairs = matchedPairs(
    res,
    paragraphsOf(beforeContent),
    paragraphsOf(afterContent),
  );
  // Đoạn có ở cả hai bản đứng gần nhất phía trước, tính ở khung có đoạn này.
  const nearest = (position: number, own: 0 | 1, other: 0 | 1) =>
    pairs
      .filter((pair) => pair[own] < position)
      .toSorted((a, b) => b[own] - a[own])[0]?.[other] ?? null;

  return [...found.values()]
    .map(({ before, after, kinds }) => ({
      before,
      after,
      kinds,
      scrollBefore: before ?? (after === null ? null : nearest(after, 1, 0)),
      scrollAfter: after ?? (before === null ? null : nearest(before, 0, 1)),
    }))
    .toSorted(
      (a, b) => (a.after ?? a.before ?? 0) - (b.after ?? b.before ?? 0),
    );
}

export interface TextRun {
  readonly text: string;
  readonly bold: boolean;
  readonly italic: boolean;
}

// Chữ của một đoạn, tách theo định dạng để vẽ.
export function runsOf(node: JsonValue): TextRun[] {
  return childrenOf(node).flatMap((child) => {
    const { text, marks } = asObject(child) ?? {};
    if (typeof text !== "string") return runsOf(child);
    const names = Array.isArray(marks) ? marks.map(typeOf) : [];
    return [
      { text, bold: names.includes("bold"), italic: names.includes("italic") },
    ];
  });
}
