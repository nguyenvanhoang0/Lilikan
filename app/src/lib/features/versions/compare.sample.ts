// Bản mẫu của `ver_compare`: ghép theo ID và vị trí như `n4_versions/compare.rs` (phiếu P-B82), chưa có bước ghép theo chữ (P-G18). Màn thật không dùng tệp này.
import type { ParagraphChange } from "../../types/gen/ParagraphChange";
import type { VerCompareRes } from "../../types/gen/VerCompareRes";
import type { JsonValue } from "../../types/gen/serde_json/JsonValue";
import { asObject, blocksOf } from "./compare";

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
  after.forEach((node, position) => {
    const from = matches[position] ?? null;
    if (from === null) {
      result.added.push(change(null, position));
      return;
    }
    const old = before[from] ?? null;
    const id = paragraphId(old);
    const moved =
      id !== null && id === paragraphId(node) && !inOrder.has(position);
    const changed = !sameJson(withoutId(old), withoutId(node));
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
