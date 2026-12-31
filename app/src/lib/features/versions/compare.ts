// Đổi kết quả `ver_compare` thành các chỗ để đi qua, và đọc cây nội dung để vẽ (phiếu P-B82).
import type { ParagraphChange } from "../../types/gen/ParagraphChange";
import type { VerCompareRes } from "../../types/gen/VerCompareRes";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";

type JsonObject = { [key in string]: JsonValue };

export const asObject = (
  node: JsonValue | undefined,
): JsonObject | undefined =>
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

// Lõi báo «sửa» cả khi đoạn chỉ đổi định dạng; tác giả cần phân biệt với sửa chữ.
function changeKind({ before, after }: ParagraphChange): PlaceKind {
  return textOf(before) === textOf(after) ? "format" : "changed";
}

// Các cặp vị trí của đoạn có ở cả hai bản, lấy thẳng từ kết quả của lõi.
function matchedPairs(res: VerCompareRes): (readonly [number, number])[] {
  const pairs: (readonly [number, number])[] = [];
  const seenAfter = new Set<number>();
  for (const item of res.unchanged) {
    pairs.push([item.before_position, item.after_position]);
    seenAfter.add(item.after_position);
  }
  for (const item of [...res.moved, ...res.changed]) {
    const { before_position: from, after_position: to } = item;
    if (from !== null && to !== null && !seenAfter.has(to)) {
      pairs.push([from, to]);
      seenAfter.add(to);
    }
  }
  return pairs;
}

// Một chỗ là một cặp vị trí: ID được phép trống và có thể trùng nên không dùng để gộp. Xếp theo vị trí ở bản sau;
// đoạn bớt theo vị trí ở bản trước.
export function buildPlaces(res: VerCompareRes): Place[] {
  const found = new Map<
    string,
    { before: number | null; after: number | null; kinds: PlaceKind[] }
  >();
  const add = (item: ParagraphChange, kind: PlaceKind) => {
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

  const pairs = matchedPairs(res);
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
  readonly underline: boolean;
  readonly strike: boolean;
  readonly link: boolean;
}

// Chữ của một đoạn, tách theo định dạng để vẽ.
export function runsOf(node: JsonValue): TextRun[] {
  return childrenOf(node).flatMap((child) => {
    const { text, marks } = asObject(child) ?? {};
    if (typeof text !== "string") return runsOf(child);
    const names = Array.isArray(marks) ? marks.map(typeOf) : [];
    return [
      {
        text,
        bold: names.includes("bold"),
        italic: names.includes("italic"),
        underline: names.includes("underline"),
        strike: names.includes("strike"),
        link: names.includes("link"),
      },
    ];
  });
}
