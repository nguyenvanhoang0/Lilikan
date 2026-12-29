// Luật khoảng chỉ dùng cho bản mẫu (phiếu P-E24), biên chỉ theo Chương: P-M47 Bất biến 1–8, P-M63 Bất biến 3, P-K06
// Bất biến 1 và 3. Đứng riêng khỏi `sample.ts` để bộ thử Node chạy được. P-E44 bỏ tệp này khi có `moc_grid_get`; thành
// phần của màn không gọi vào đây.
import type {
  EditFields,
  FactItem,
  FactRow,
  RecordFields,
  Span,
  StateAt,
  UndeterminedReason,
} from "./facts";

type Positions = ReadonlyMap<string, number>;
type Coverage = "outside" | "certain" | UndeterminedReason;

export function positionsOf(chapterIds: readonly string[]): Positions {
  return new Map(chapterIds.map((id, index) => [id, index]));
}

function coverage(fact: FactItem, positions: Positions, at: number): Coverage {
  const start = positions.get(fact.start.chapter_id ?? "");
  const end = positions.get(fact.end.chapter_id ?? "");
  if ((start !== undefined && start > at) || (end !== undefined && at >= end))
    return "outside";
  if (
    (fact.start.mode === "chapter" && start === undefined) ||
    (fact.end.mode === "chapter" && end === undefined)
  )
    return "boundary_missing";
  // Cuối chưa rõ chỉ chắc chắn ở đúng Chương đầu.
  if (start === undefined || (fact.end.mode === "unknown" && start !== at))
    return "uncertain_boundary";
  return "certain";
}

function stateAt(
  facts: readonly FactItem[],
  positions: Positions,
  at: number,
): StateAt {
  const found = facts
    .map((fact) => ({ fact, covers: coverage(fact, positions, at) }))
    .filter(({ covers }) => covers !== "outside");
  const fact_ids = found.map(({ fact }) => fact.fact_id);
  const values = new Set<string>();
  let reason: UndeterminedReason | null = null;
  for (const { fact, covers } of found) {
    if (covers === "certain" && fact.value !== null) values.add(fact.value);
    else if (covers === "certain") reason ??= "author_undecided";
    else if (covers !== "outside") reason ??= covers;
  }
  if (values.size > 1)
    return { status: "conflict", value: null, reason: null, fact_ids };
  if (reason) return { status: "undetermined", value: null, reason, fact_ids };
  const [value] = values;
  return value === undefined
    ? { status: "empty", value: null, reason: null, fact_ids }
    : { status: "value", value, reason: null, fact_ids };
}

function spansOf(
  facts: readonly FactItem[],
  states: readonly StateAt[],
): Span[] {
  const byId = new Map(facts.map((fact) => [fact.fact_id, fact]));
  const spans: Span[] = [];
  states.forEach((state, index) => {
    const found = state.fact_ids.flatMap((id) => byId.get(id) ?? []);
    const values =
      state.status === "conflict"
        ? [...new Set(found.flatMap(({ value }) => value ?? []))]
        : state.value === null
          ? []
          : [state.value];
    const ongoing =
      index === states.length - 1 &&
      found.some(({ end }) => end.mode === "ongoing");
    const last = spans.at(-1);
    const same =
      last?.status === state.status &&
      last.reason === state.reason &&
      JSON.stringify(last.values) === JSON.stringify(values);
    if (last && same)
      spans[spans.length - 1] = { ...last, to: index + 1, ongoing };
    else
      spans.push({
        from: index,
        to: index + 1,
        status: state.status,
        reason: state.reason,
        values,
        ongoing,
      });
  });
  return spans;
}

// Mỗi (hồ sơ, trường) có bản ghi thành một hàng, theo thứ tự hồ sơ rồi thứ tự trường.
export function buildRows(
  facts: readonly FactItem[],
  profileIds: readonly string[],
  codes: readonly string[],
  chapterIds: readonly string[],
): FactRow[] {
  const positions = positionsOf(chapterIds);
  const series = new Map<string, FactItem[]>();
  for (const fact of facts) {
    const key = `${fact.profile_id}/${fact.attribute_code}`;
    const list = series.get(key);
    if (list) list.push(fact);
    else series.set(key, [fact]);
  }
  return profileIds.flatMap((profile_id) =>
    codes.flatMap((attribute_code) => {
      const own = series.get(`${profile_id}/${attribute_code}`);
      if (!own) return [];
      const states = chapterIds.map((_, at) => stateAt(own, positions, at));
      return [
        { profile_id, attribute_code, states, spans: spansOf(own, states) },
      ];
    }),
  );
}

// Ghi từ một Chương: cắt bản ghi đang phủ chắc chắn, kéo tới đầu kế tiếp. Nhiều bản ghi cùng đầu thì không biết sửa
// bản nào nên trả `null`, như `record_from` của lõi.
export function recordFrom(
  facts: readonly FactItem[],
  fields: RecordFields,
  chapterIds: readonly string[],
  newId: string,
): { facts: readonly FactItem[]; fact_id: string } | null {
  const positions = positionsOf(chapterIds);
  const at = positions.get(fields.chapter_id);
  if (at === undefined) return null;
  const bound = { mode: "chapter", chapter_id: fields.chapter_id } as const;
  const own = facts.filter(
    (fact) =>
      fact.profile_id === fields.profile_id &&
      fact.attribute_code === fields.attribute_code,
  );
  const startOf = (fact: FactItem) =>
    positions.get(fact.start.chapter_id ?? "");
  const [same, ...others] = own.filter((fact) => startOf(fact) === at);
  if (others.length > 0) return null;
  const cut = new Set(
    own.filter((fact) => {
      const start = startOf(fact);
      return (
        start !== undefined &&
        start < at &&
        coverage(fact, positions, at) === "certain"
      );
    }),
  );
  const kept = facts.map((fact) => {
    if (fact === same) return { ...fact, value: fields.value };
    return cut.has(fact) ? { ...fact, end: bound } : fact;
  });
  if (same) return { facts: kept, fact_id: same.fact_id };
  const next = own
    .map(startOf)
    .filter((start) => start !== undefined && start > at)
    .reduce<number | undefined>(
      (least, start) =>
        least === undefined || (start ?? least) < least ? start : least,
      undefined,
    );
  const nextId = next === undefined ? undefined : chapterIds[next];
  const created: FactItem = {
    fact_id: newId,
    profile_id: fields.profile_id,
    attribute_code: fields.attribute_code,
    value: fields.value,
    start: bound,
    end: nextId
      ? { mode: "chapter", chapter_id: nextId }
      : { mode: "ongoing", chapter_id: null },
  };
  return { facts: [...kept, created], fact_id: newId };
}

// Sửa chỉ đổi đúng một bản ghi, không cắt hay kéo dài bản ghi khác.
export function editFact(
  facts: readonly FactItem[],
  factId: string,
  { value, start, end }: EditFields,
): FactItem[] {
  return facts.map((fact) =>
    fact.fact_id === factId ? { ...fact, value, start, end } : fact,
  );
}
