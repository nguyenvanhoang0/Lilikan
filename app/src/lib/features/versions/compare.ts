// Đổi kết quả `ver_compare` thành các chỗ để đi qua (phiếu P-B82).
import { PARAMS } from "../../types/gen/params";
import type { ParagraphChange } from "../../types/gen/ParagraphChange";
import type { VerCompareRes } from "../../types/gen/VerCompareRes";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
import { asObject, childrenOf, typeOf } from "../../text/doc-blocks";

export { blocksOf, typeOf } from "../../text/doc-blocks";

export type PlaceKind = "added" | "removed" | "moved" | "changed" | "format";

// Một khúc chữ của đoạn, tính theo UTF-16 trên chữ ghép của cả đoạn.
export interface TextRange {
  readonly start: number;
  readonly end: number;
}

export interface Place {
  readonly before: number | null;
  readonly after: number | null;
  readonly kinds: readonly PlaceKind[];
  // Đoạn để cuộn tới ở mỗi khung; `null` thì khung đứng yên.
  readonly scrollBefore: number | null;
  readonly scrollAfter: number | null;
  // Chữ khác nhau của đoạn «Sửa» ở mỗi bên; không có khi hai bên khác gần hết.
  readonly words?: {
    readonly before: readonly TextRange[];
    readonly after: readonly TextRange[];
  };
}

const textOf = (node: JsonValue): string => {
  const text = asObject(node)?.text;
  return typeof text === "string"
    ? text
    : childrenOf(node).map(textOf).join("");
};

const rangesOf = (text: string): TextRange[] =>
  Array.from(text.matchAll(/\S+/gu), ({ 0: word, index }) => ({
    start: index,
    end: index + word.length,
  }));

// Các tiếng không chung, tiếng liền nhau gộp thành một khúc.
function joined(words: readonly TextRange[], kept: ReadonlySet<number>) {
  const found: TextRange[] = [];
  words.forEach(({ start, end }, index) => {
    if (kept.has(index)) return;
    const last = index > 0 && !kept.has(index - 1) ? found.pop() : undefined;
    found.push({ start: last?.start ?? start, end });
  });
  return found;
}

// Chữ khác nhau của hai bản một đoạn, so theo tiếng (phiếu P-F46, ca 8). Chung chưa tới nửa số tiếng thì trả
// `undefined`: tô từng khúc vụn khó đọc hơn đọc cả đoạn. Đoạn quá dài cũng vậy (phiếu P-C48, ca 6): bảng so tốn bộ nhớ
// theo tích số tiếng của hai bản.
export function changedWords(
  before: string,
  after: string,
): Place["words"] | undefined {
  const [from, to] = [rangesOf(before), rangesOf(after)];
  const a = from.map(({ start, end }) => before.slice(start, end));
  const b = to.map(({ start, end }) => after.slice(start, end));
  const [keptBefore, keptAfter] = [new Set<number>(), new Set<number>()];
  const keep = (i: number, j: number) => {
    keptBefore.add(i);
    keptAfter.add(j);
  };
  // Phần đầu và cuối giống nhau thì khỏi so: một đoạn dài thường chỉ đổi vài tiếng.
  let head = 0;
  while (head < a.length && head < b.length && a[head] === b[head])
    keep(head, head++);
  let [endA, endB] = [a.length, b.length];
  while (endA > head && endB > head && a[endA - 1] === b[endB - 1])
    keep(--endA, --endB);
  if ((endA - head) * (endB - head) > PARAMS.so_sanh.o_tieng_toi_da)
    return undefined;
  // Dãy tiếng chung dài nhất của phần giữa; ô (i, j) là độ dài tính từ i, j tới cuối.
  const columns = endB - head + 1;
  const best = new Uint32Array((endA - head + 1) * columns);
  const at = (i: number, j: number) =>
    best[(i - head) * columns + (j - head)] ?? 0;
  for (let i = endA - 1; i >= head; i -= 1)
    for (let j = endB - 1; j >= head; j -= 1)
      best[(i - head) * columns + (j - head)] =
        a[i] === b[j]
          ? at(i + 1, j + 1) + 1
          : Math.max(at(i + 1, j), at(i, j + 1));
  for (let i = head, j = head; i < endA && j < endB;)
    if (a[i] === b[j]) keep(i++, j++);
    else if (at(i + 1, j) >= at(i, j + 1)) i += 1;
    else j += 1;
  if (keptBefore.size * 2 < Math.max(a.length, b.length)) return undefined;
  return { before: joined(from, keptBefore), after: joined(to, keptAfter) };
}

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
    {
      before: number | null;
      after: number | null;
      kinds: PlaceKind[];
      words?: Place["words"];
    }
  >();
  const add = (item: ParagraphChange, kind: PlaceKind) => {
    const { before_position: before, after_position: after } = item;
    const key = `${before ?? ""}|${after ?? ""}`;
    const place = found.get(key) ?? { before, after, kinds: [] };
    place.kinds.push(kind);
    if (kind === "changed")
      place.words = changedWords(textOf(item.before), textOf(item.after));
    found.set(key, place);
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
    .map(({ before, after, kinds, words }) => ({
      before,
      after,
      kinds,
      scrollBefore: before ?? (after === null ? null : nearest(after, 1, 0)),
      scrollAfter: after ?? (before === null ? null : nearest(before, 0, 1)),
      ...(words && { words }),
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

// Cắt các khúc chữ theo chỗ khác nhau, giữ nguyên định dạng của từng khúc.
export function splitRuns(
  runs: readonly TextRun[],
  ranges: readonly TextRange[],
): (TextRun & { readonly differs: boolean })[] {
  let offset = 0;
  return runs.flatMap((run) => {
    const start = offset;
    const end = (offset += run.text.length);
    const cuts = ranges.flatMap((range) => [range.start, range.end]);
    const edges = [
      start,
      ...cuts.filter((cut) => cut > start && cut < end),
      end,
    ];
    return edges.slice(1).map((to, index) => {
      const from = edges[index] ?? start;
      return {
        ...run,
        text: run.text.slice(from - start, to - start),
        differs: ranges.some((range) => range.start <= from && to <= range.end),
      };
    });
  });
}
