// Bản mẫu của `ver_compare`: ghép theo ID, theo vị trí, rồi theo chữ như `n4_versions/compare.rs` (phiếu P-B82, P-F77).
// Bài mẫu ngắn nên không có phần chia khoảng khi quá `[so_sanh] cap_doan_toi_da`. Màn thật không dùng tệp này.
import type { ParagraphChange } from "../types/gen/ParagraphChange";
import type { VerCompareRes } from "../types/gen/VerCompareRes";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import { asObject, blocksOf, childrenOf } from "../text/doc-blocks";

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

// Chữ của một đoạn còn thừa: cả câu để so giống hệt, và tập tiếng để chấm điểm.
interface Wording {
  readonly position: number;
  readonly text: string;
  readonly words: ReadonlySet<string>;
}

const textOf = (inline: JsonValue): string | undefined => {
  const text = asObject(inline)?.text;
  return typeof text === "string" ? text : undefined;
};

function wordingOf(position: number, paragraph: JsonValue): Wording {
  const text = childrenOf(paragraph)
    .map((inline) => textOf(inline) ?? "\n")
    .join("")
    .normalize("NFC");
  const words = text
    .split(/\s+/u)
    .map((word) =>
      word
        .replace(/^[^\p{Alphabetic}\p{N}]+|[^\p{Alphabetic}\p{N}]+$/gu, "")
        .toLowerCase(),
    )
    .filter((word) => word !== "");
  return { position, text: text.trimEnd(), words: new Set(words) };
}

// Điểm của hai đoạn cùng tập tiếng; chữ giống hệt hơn đúng một điểm nên luôn đứng trên.
const SAME_WORDS_SCORE = 1_000_000;

// Hệ số Dice trên tập tiếng. Chung chưa tới nửa số tiếng thì 0: viết lại hẳn, không ghép gượng.
function similarity(before: Wording, after: Wording): number {
  if (before.text === after.text) return SAME_WORDS_SCORE + 1;
  const shared = [...before.words].filter((word) =>
    after.words.has(word),
  ).length;
  const total = before.words.size + after.words.size;
  if (shared === 0 || 4 * shared < total) return 0;
  return Math.floor((2 * shared * SAME_WORDS_SCORE) / total);
}

// Dãy cặp không chéo có tổng điểm cao nhất; hòa điểm thì lấy cặp đứng trước.
function bestPairs(
  before: readonly Wording[],
  after: readonly Wording[],
): [number, number][] {
  // `best[i][j]`: điểm tốt nhất của phần đuôi từ đoạn cũ `i` và đoạn mới `j`.
  const best = Array.from({ length: before.length + 1 }, () =>
    new Array<number>(after.length + 1).fill(0),
  );
  const at = (old: number, now: number): number => best[old]?.[now] ?? 0;
  const score = (old: number, now: number): number => {
    const [left, right] = [before[old], after[now]];
    return left && right ? similarity(left, right) : 0;
  };
  const pairs = (old: number, now: number): boolean => {
    const points = score(old, now);
    return (
      points > 0 &&
      points + at(old + 1, now + 1) >=
        Math.max(at(old + 1, now), at(old, now + 1))
    );
  };
  for (let old = before.length - 1; old >= 0; old -= 1)
    for (let now = after.length - 1; now >= 0; now -= 1) {
      const row = best[old];
      if (row)
        row[now] = pairs(old, now)
          ? score(old, now) + at(old + 1, now + 1)
          : Math.max(at(old + 1, now), at(old, now + 1));
    }
  const result: [number, number][] = [];
  let [old, now] = [0, 0];
  while (old < before.length && now < after.length) {
    if (pairs(old, now)) {
      result.push([before[old]?.position ?? 0, after[now]?.position ?? 0]);
      old += 1;
      now += 1;
    } else if (at(old, now + 1) === at(old, now)) now += 1;
    else old += 1;
  }
  return result;
}

// Ghép theo chữ các đoạn còn thừa ở cả hai bên, trong từng khoảng giữa các cặp mốc. Cặp theo ID và cặp theo vị trí có
// thể chéo nhau, nên mốc phải cùng tăng ở cả hai bên.
function pairLeftovers(
  before: readonly JsonValue[],
  after: readonly JsonValue[],
  used: ReadonlySet<number>,
  matches: readonly (number | null)[],
  fixed: readonly (number | null)[],
): [number, number][] {
  const stays = longestIncreasing(fixed);
  const anchors: [number, number][] = fixed.flatMap((from, to) =>
    from !== null && stays.has(to) ? [[from, to]] : [],
  );
  const result: [number, number][] = [];
  let [oldStart, newStart] = [0, 0];
  for (const [oldEnd, newEnd] of [
    ...anchors,
    [before.length, after.length] as const,
  ]) {
    const left = before.flatMap((node, at) =>
      at >= oldStart && at < oldEnd && !used.has(at)
        ? [wordingOf(at, node)]
        : [],
    );
    const right = after.flatMap((node, at) =>
      at >= newStart && at < newEnd && matches[at] === null
        ? [wordingOf(at, node)]
        : [],
    );
    result.push(...bestPairs(left, right));
    [oldStart, newStart] = [oldEnd + 1, newEnd + 1];
  }
  return result;
}

// Bỏ phần khác nhau mắt không thấy: dạng tổ hợp dấu và khoảng trắng cuối đoạn.
function withoutInvisibleDifferences(node: JsonValue): JsonValue {
  const obj = asObject(node);
  if (!obj) return node;
  const inlines = childrenOf(node).map((inline): JsonValue => {
    const text = textOf(inline);
    return text === undefined
      ? inline
      : { ...asObject(inline), text: text.normalize("NFC") };
  });
  for (let last = inlines.at(-1); last !== undefined; last = inlines.at(-1)) {
    const text = textOf(last);
    if (text === undefined) break;
    inlines.pop();
    if (text.trimEnd() === "") continue;
    inlines.push({ ...asObject(last), text: text.trimEnd() });
    break;
  }
  const kept = { ...obj };
  delete kept.content;
  return inlines.length === 0 ? kept : { ...kept, content: inlines };
}

export function compareContents(
  beforeContent: JsonValue,
  afterContent: JsonValue,
): VerCompareRes {
  const result: VerCompareRes = {
    added: [],
    removed: [],
    changed: [],
    moved: [],
    unchanged: [],
  };
  const before = paragraphsOf(beforeContent);
  // Cùng nội dung thì ID trùng cũng không làm mất cặp vị trí.
  if (sameJson(beforeContent, afterContent)) {
    result.unchanged = before.map((_, position) => ({
      before_position: position,
      after_position: position,
    }));
    return result;
  }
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
  // Mốc chia khoảng cho bước ghép theo chữ: đoạn đứng yên theo ID và đoạn khớp theo vị trí.
  const fixed = matches.map((from, to) => (inOrder.has(to) ? from : null));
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
      fixed[index] = index;
      used.add(index);
    }
  });
  // Đoạn dán về mang ID mới: tìm theo chữ, chỉ trong các đoạn cả hai bước trên đều bỏ lại.
  const byText = new Set<number>();
  for (const [from, to] of pairLeftovers(before, after, used, matches, fixed)) {
    matches[to] = from;
    used.add(from);
    byText.add(to);
  }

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
  after.forEach((node, position) => {
    const from = matches[position] ?? null;
    if (from === null) {
      result.added.push(change(null, position));
      return;
    }
    const old = before[from] ?? null;
    const id = paragraphId(old);
    // Cặp ghép theo chữ không chéo nhau nên không «dời».
    const paired = byText.has(position);
    const moved =
      !paired &&
      id !== null &&
      id === paragraphId(node) &&
      !inOrder.has(position);
    const plain = paired
      ? withoutInvisibleDifferences
      : (kept: JsonValue) => kept;
    const changed = !sameJson(withoutId(plain(old)), withoutId(plain(node)));
    if (moved) result.moved.push(change(from, position));
    if (changed) result.changed.push(change(from, position));
    if (!moved && !changed)
      result.unchanged.push({
        before_position: from,
        after_position: position,
      });
  });
  before.forEach((_, position) => {
    if (!used.has(position)) result.removed.push(change(position, null));
  });
  return result;
}

// Bỏ ID của chính đoạn. `attrs` chỉ còn rỗng thì bỏ luôn, vì đoạn chưa có ID có thể không ghi `attrs`.
function withoutId(node: JsonValue): JsonValue {
  const obj = asObject(node);
  if (!obj) return node;
  const { attrs, ...rest } = obj;
  const attrObj = asObject(attrs);
  if (!attrObj) return node;
  const kept = Object.fromEntries(
    Object.entries(attrObj).filter(([key]) => key !== "id"),
  );
  return Object.keys(kept).length === 0 ? rest : { ...rest, attrs: kept };
}
