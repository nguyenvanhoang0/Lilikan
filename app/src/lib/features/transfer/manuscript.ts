// Phần tác giả chỉnh ở màn nhập bản thảo và những gì suy ra từ đó (phiếu P-F66). Hàm thuần: không gọi lệnh, không có
// chữ hiện ra. Lõi áp cùng các luật này lúc ghi (`n2_library/file_import/plan.rs`).
import type { FileImportChapter } from "../../types/gen/FileImportChapter";
import type { FileImportEdit } from "../../types/gen/FileImportEdit";
import type { FileImportKind } from "../../types/gen/FileImportKind";
import type { FileImportPreview } from "../../types/gen/FileImportPreview";
import type { FileImportSplit } from "../../types/gen/FileImportSplit";
import type { VaultFileImportReq } from "../../types/gen/VaultFileImportReq";

export interface RowEdit {
  readonly title?: string;
  readonly kind?: FileImportKind;
  readonly dropped?: boolean;
  // Gộp vào mục ngay trước theo thứ tự đang xếp.
  readonly merged?: boolean;
}

// Khóa là vị trí trong `chapters`, `volumes` của bản xem trước.
export interface ManuscriptEdits {
  readonly rows: Readonly<Record<number, RowEdit>>;
  // Trống là thứ tự của bản xem trước.
  readonly order: readonly number[];
  readonly volumes: Readonly<Record<number, string>>;
}

export const NO_EDITS: ManuscriptEdits = { rows: {}, order: [], volumes: {} };

export function edited({ rows, order, volumes }: ManuscriptEdits): boolean {
  return (
    order.length > 0 ||
    Object.keys(rows).length > 0 ||
    Object.keys(volumes).length > 0
  );
}

export interface ManuscriptRow {
  // Vị trí trong `chapters`; cũng là mã của hàng.
  readonly index: number;
  readonly chapter: FileImportChapter;
  // `null` khi lượt nhập không có cấp Quyển.
  readonly volume: number | null;
  readonly title: string;
  readonly kind: FileImportKind;
  readonly dropped: boolean;
  // Hàng này rồi tới các mục đã gộp vào nó.
  readonly parts: readonly number[];
  // Số trong Lilikan; `null` khi bỏ, không số hoặc vào Bản thảo.
  readonly number: number | null;
  readonly canMerge: boolean;
  readonly canRaise: boolean;
  readonly canLower: boolean;
}

const UNNUMBERED: ReadonlySet<FileImportKind> = new Set([
  "draft",
  "unnumbered",
]);

// Thứ tự đang xếp. Cấp Quyển trở lại sau khi đổi đích thì mỗi mục về Quyển của nó, vì lõi không nhận Quyển xen nhau.
function orderOf(
  { chapters }: FileImportPreview,
  { order }: ManuscriptEdits,
  keepsVolumes: boolean,
): readonly number[] {
  if (order.length !== chapters.length) return chapters.map((_, at) => at);
  if (!keepsVolumes) return order;
  const volumeAt = (index: number) => chapters[index]?.volume ?? -1;
  return order.toSorted((a, b) => volumeAt(a) - volumeAt(b));
}

export function manuscriptRows(
  preview: FileImportPreview,
  edits: ManuscriptEdits,
  keepsVolumes: boolean,
  firstNumber: number,
): readonly ManuscriptRow[] {
  interface Group extends Omit<
    ManuscriptRow,
    "number" | "canMerge" | "canRaise" | "canLower"
  > {
    readonly parts: number[];
  }
  const groups: Group[] = [];
  for (const index of orderOf(preview, edits, keepsVolumes)) {
    const chapter = preview.chapters[index];
    if (!chapter) continue;
    const edit = edits.rows[index];
    const volume = keepsVolumes ? chapter.volume : null;
    const previous = groups.at(-1);
    if (edit?.merged && previous?.volume === volume) {
      previous.parts.push(index);
      continue;
    }
    groups.push({
      index,
      chapter,
      volume,
      title: edit?.title ?? chapter.title ?? "",
      kind: edit?.kind ?? chapter.kind,
      dropped: edit?.dropped ?? !chapter.selected,
      parts: [index],
    });
  }
  let next = firstNumber;
  return groups.map((group, at) => {
    const previous = groups[at - 1];
    const following = groups[at + 1];
    const beside = previous?.volume === group.volume ? previous : undefined;
    return {
      ...group,
      number: group.dropped || UNNUMBERED.has(group.kind) ? null : next++,
      // Gộp vào mục đã bỏ là mất chữ; gộp vào «Phần đầu» là đưa Chương sang Bản thảo.
      canMerge:
        beside !== undefined &&
        !beside.dropped &&
        !group.dropped &&
        beside.kind !== "draft",
      canRaise: beside !== undefined,
      canLower: following?.volume === group.volume,
    };
  });
}

export function withRow(
  edits: ManuscriptEdits,
  index: number,
  change: RowEdit,
): ManuscriptEdits {
  return {
    ...edits,
    rows: { ...edits.rows, [index]: { ...edits.rows[index], ...change } },
  };
}

export function withDropped(
  edits: ManuscriptEdits,
  rows: readonly ManuscriptRow[],
  dropped: boolean,
): ManuscriptEdits {
  const changed = rows.filter((row) => row.dropped !== dropped);
  return {
    ...edits,
    rows: {
      ...edits.rows,
      ...Object.fromEntries(
        changed.map(({ index }) => [index, { ...edits.rows[index], dropped }]),
      ),
    },
  };
}

// «Chỉ nhập 5 Chương này»: lấy lại các hàng đã chọn, bỏ mọi hàng khác.
export function onlyRows(
  edits: ManuscriptEdits,
  rows: readonly ManuscriptRow[],
  kept: ReadonlySet<number>,
): ManuscriptEdits {
  const inside = rows.filter(({ index }) => kept.has(index));
  const outside = rows.filter(({ index }) => !kept.has(index));
  return withDropped(withDropped(edits, inside, false), outside, true);
}

// Các hàng đang nhập mà Truyện đích có thể đã có (ca 4b).
export const knownRows = (
  rows: readonly ManuscriptRow[],
): readonly ManuscriptRow[] =>
  rows.filter(({ dropped, chapter }) => !dropped && chapter.title_exists);

// Các Chương không số mà lõi phải đặt ở cuối vì tên tệp không nói vị trí, và vẫn còn ở đó (ca 3e). Đưa lên trước một mục
// khác là tác giả đã chọn chỗ.
export function unplacedRows(
  rows: readonly ManuscriptRow[],
): readonly ManuscriptRow[] {
  const found: ManuscriptRow[] = [];
  // Vị trí nhỏ nhất, theo thứ tự của bản xem trước, trong các hàng đứng sau.
  let after = Infinity;
  for (const row of rows.toReversed()) {
    const { index, chapter, dropped, kind } = row;
    if (!chapter.unplaced) after = Math.min(after, index);
    else if (!dropped && kind === "unnumbered" && index < after)
      found.unshift(row);
  }
  return found;
}

// Chọn nhiều hàng bằng Shift, Ctrl như danh sách của Windows (ca 3c). Chọn theo mã hàng, `anchor` là đầu cố định của
// khoảng Shift.
export interface RowSelection {
  readonly rows: readonly number[];
  readonly anchor: number | null;
}

export const NO_SELECTION: RowSelection = { rows: [], anchor: null };

export function picked(
  { rows: selected, anchor }: RowSelection,
  rows: readonly ManuscriptRow[],
  index: number,
  mode: "one" | "toggle" | "range",
): RowSelection {
  const order = rows.map((row) => row.index);
  if (mode === "one") return { rows: [index], anchor: index };
  if (mode === "toggle") {
    const next = selected.includes(index)
      ? selected.filter((item) => item !== index)
      : [...selected, index];
    return { rows: next, anchor: index };
  }
  const from = anchor === null ? -1 : order.indexOf(anchor);
  const to = order.indexOf(index);
  if (from < 0) return { rows: [index], anchor: index };
  return {
    rows: order.slice(Math.min(from, to), Math.max(from, to) + 1),
    anchor,
  };
}

export function withVolume(
  edits: ManuscriptEdits,
  index: number,
  title: string,
): ManuscriptEdits {
  return { ...edits, volumes: { ...edits.volumes, [index]: title } };
}

// Tách lại mọi mục đã gộp vào hàng.
export function unmerged(
  edits: ManuscriptEdits,
  row: ManuscriptRow,
): ManuscriptEdits {
  return row.parts
    .slice(1)
    .reduce((next, index) => withRow(next, index, { merged: false }), edits);
}

// Đổi chỗ hàng với hàng liền trước (`-1`) hay liền sau (`1`); mục đã gộp đi theo hàng.
export function moved(
  edits: ManuscriptEdits,
  rows: readonly ManuscriptRow[],
  index: number,
  step: -1 | 1,
): ManuscriptEdits {
  const at = rows.findIndex((row) => row.index === index);
  const row = rows[at];
  if (!row || !(step < 0 ? row.canRaise : row.canLower)) return edits;
  const next = rows.toSpliced(at, 1).toSpliced(at + step, 0, row);
  return { ...edits, order: next.flatMap(({ parts }) => parts) };
}

// Số tác giả ghi trong tệp: «12» là 12 tới 12, «1-2» là 1 tới 2. Số khác như «12a» thì `null`, như lõi.
export function sourceSpan(
  text: string | null,
): readonly [first: number, last: number] | null {
  const found = /^(\d+)(?:-(\d+))?$/.exec(text ?? "");
  if (!found) return null;
  const first = Number(found[1]);
  const last = Number(found[2] ?? found[1]);
  return first <= last ? [first, last] : null;
}

const JOINED_LIMIT = 100;

export interface NumberChange {
  // `null` khi lượt nhập không có cấp Quyển.
  readonly volume: number | null;
  // Khoảng số trong tệp và trong Lilikan; `null` khi mọi số giữ nguyên.
  readonly range: {
    readonly from: readonly [number, number];
    readonly to: readonly [number, number];
  } | null;
  readonly repeated: readonly number[];
  readonly jumps: readonly { readonly from: number; readonly to: number }[];
  // Chương mà tệp ghi nhiều số: «1-2», và số Chương ít đi.
  readonly joined: readonly { readonly text: string; readonly fewer: number }[];
}

// Số trong tệp khác số trong Lilikan ở đâu, theo từng Quyển. Tính trên các hàng đang chọn nên bỏ, gộp, đổi chỗ hay đổi
// đích thì đổi theo. Cách đếm chỗ trùng, chỗ nhảy giống `n1_vault/manuscript/numbers.rs`.
export function numberChanges(
  rows: readonly ManuscriptRow[],
  chapters: readonly FileImportChapter[],
): readonly NumberChange[] {
  interface Draft {
    readonly volume: number | null;
    from: [number, number];
    to: [number, number];
    same: boolean;
    last: number;
    readonly seen: Set<number>;
    readonly repeated: number[];
    readonly jumps: { from: number; to: number }[];
    readonly joined: { text: string; fewer: number }[];
  }
  const found: Draft[] = [];
  for (const { volume, number, parts } of rows) {
    if (number === null) continue;
    for (const index of parts) {
      const chapter = chapters[index];
      // Ngoại truyện, phụ lục có dãy số riêng của tác giả.
      if (!chapter || chapter.kind === "side" || chapter.kind === "appendix")
        continue;
      const span = sourceSpan(chapter.source_number);
      if (span === null) continue;
      const [first, last] = span;
      let current = found.at(-1);
      if (current?.volume !== volume) current = undefined;
      const started = current !== undefined;
      if (!current) {
        current = {
          volume,
          from: [first, last],
          to: [number, number],
          same: true,
          last: first - 1,
          seen: new Set(),
          repeated: [],
          jumps: [],
          joined: [],
        };
        found.push(current);
      }
      current.from = [
        Math.min(current.from[0], first),
        Math.max(current.from[1], last),
      ];
      current.to = [current.to[0], number];
      current.same &&= first === number && last === number;
      if (first < last)
        current.joined.push({
          text: chapter.source_number ?? "",
          fewer: last - first,
        });
      const seen = [...current.seen].find((at) => at >= first && at <= last);
      if (seen !== undefined) current.repeated.push(seen);
      else if (started && first !== current.last + 1)
        current.jumps.push({ from: current.last, to: first });
      if (seen === undefined || last > current.last) current.last = last;
      // Khoảng rất dài là chữ gõ nhầm: chỉ nhớ hai đầu.
      const step = last - first < JOINED_LIMIT ? 1 : last - first;
      for (let at = first; at <= last; at += step) current.seen.add(at);
    }
  }
  return found.flatMap(({ volume, from, to, same, repeated, jumps, joined }) =>
    same ? [] : [{ volume, range: { from, to }, repeated, jumps, joined }],
  );
}

// Số đầu điền sẵn cho Truyện mới: số tác giả ghi ở Chương có số đầu tiên trong tệp, không theo thứ tự vừa xếp lại.
export function suggestedFirst(
  rows: readonly ManuscriptRow[],
  limit: number,
): number {
  const [first] = rows
    .filter(({ number }) => number !== null)
    .toSorted((a, b) => a.index - b.index);
  const span = sourceSpan(first?.chapter.source_number ?? null);
  return span !== null && span[0] <= limit ? span[0] : 1;
}

export function importEdits(
  rows: readonly ManuscriptRow[],
  { chapters, volumes }: FileImportPreview,
  edits: ManuscriptEdits,
): Pick<VaultFileImportReq, "edits" | "order" | "volume_titles"> {
  const list: FileImportEdit[] = [];
  for (const { index, chapter, title, kind, dropped, parts } of rows) {
    for (const part of parts) {
      const selected = chapters[part]?.selected ?? true;
      const own = part === index;
      const edit: FileImportEdit = {
        chapter: part,
        title: own && title !== (chapter.title ?? "") ? title : null,
        kind: own && kind !== chapter.kind ? kind : null,
        selected: selected === !dropped ? null : !dropped,
        merge_into_previous: !own && !dropped,
      };
      if (
        edit.title !== null ||
        edit.kind !== null ||
        edit.selected !== null ||
        edit.merge_into_previous
      )
        list.push(edit);
    }
  }
  const order = rows.flatMap(({ parts }) => parts);
  const titles = volumes.map((_, index) => edits.volumes[index] ?? null);
  return {
    edits: list,
    order: order.every((index, at) => index === at) ? [] : order,
    volume_titles: titles.every((title) => title === null) ? [] : titles,
  };
}

export const sameSplit = (a: FileImportSplit, b: FileImportSplit): boolean =>
  splitKey(a) === splitKey(b);

export function splitKey(split: FileImportSplit): string {
  if (split.by === "heading") return `heading ${split.level}`;
  if (split.by === "line_prefix") return `line_prefix ${split.prefix}`;
  return split.by;
}

// Vị trí mới của từng Chương cũ sau khi đọc lại tệp hay đổi cách tách. Tên và số trong tệp nhận ra Chương; nhiều Chương
// trùng cả hai thì cần thêm chữ đầu, rồi mới tới thứ tự khi hai bên có đủ cùng số Chương đó.
function matchChapters(
  before: readonly FileImportChapter[],
  after: readonly FileImportChapter[],
): ReadonlyMap<number, number> {
  const found = new Map<number, number>();
  const taken = new Set<number>();
  type KeyOf = (chapter: FileImportChapter) => string;
  // Các vị trí chưa nhận ra, gom theo khóa.
  function grouped(
    list: readonly FileImportChapter[],
    keyOf: KeyOf,
    known: { has: (index: number) => boolean },
  ): ReadonlyMap<string, number[]> {
    const groups = new Map<string, number[]>();
    list.forEach((chapter, index) => {
      if (known.has(index)) return;
      const key = keyOf(chapter);
      const group = groups.get(key);
      if (group) group.push(index);
      else groups.set(key, [index]);
    });
    return groups;
  }
  function pass(keyOf: KeyOf, single: boolean): void {
    const fresh = grouped(after, keyOf, taken);
    for (const [key, indexes] of grouped(before, keyOf, found)) {
      const targets = fresh.get(key) ?? [];
      if (targets.length !== indexes.length || (single && indexes.length > 1))
        continue;
      targets.forEach((target, at) => {
        found.set(indexes[at] ?? target, target);
        taken.add(target);
      });
    }
  }
  const whole: KeyOf = ({ file, title, source_number, excerpt }) =>
    JSON.stringify([file, title, source_number, excerpt]);
  // Chương không tên, không số thì chỉ nhận ra bằng chữ đầu.
  const named: KeyOf = (chapter) =>
    chapter.title === null && chapter.source_number === null
      ? whole(chapter)
      : JSON.stringify([chapter.file, chapter.title, chapter.source_number]);
  pass(whole, true);
  pass(named, false);
  return found;
}

// Phần chỉnh còn áp được vào bản xem trước mới: Chương còn thì giữ tên, loại, bỏ chọn; gộp khi hai Chương vẫn liền nhau;
// thứ tự khi cả lượt vẫn đúng các Chương đó.
export function carriedEdits(
  before: FileImportPreview,
  edits: ManuscriptEdits,
  after: FileImportPreview,
): ManuscriptEdits {
  if (!edited(edits)) return NO_EDITS;
  // Chỉ đổi dòng trống hay đích: cùng danh sách, chữ đầu Chương có thể khác.
  const unchanged =
    sameSplit(before.split, after.split) &&
    before.chapters.length === after.chapters.length &&
    before.chapters.every(
      ({ title, source_number }, index) =>
        title === after.chapters[index]?.title &&
        source_number === after.chapters[index].source_number,
    );
  if (unchanged) return edits;
  const places = matchChapters(before.chapters, after.chapters);
  const complete =
    places.size === before.chapters.length &&
    places.size === after.chapters.length;
  const order = edits.order.length > 0 ? edits.order : [...places.keys()];
  const rows: Record<number, RowEdit> = {};
  for (const [key, edit] of Object.entries(edits.rows)) {
    const index = Number(key);
    const place = places.get(index);
    if (place === undefined) continue;
    const previous = order[order.indexOf(index) - 1];
    const beside =
      complete ||
      (previous !== undefined && places.get(previous) === place - 1);
    rows[place] = edit.merged && !beside ? { ...edit, merged: false } : edit;
  }
  const sameVolumes =
    JSON.stringify(before.volumes) === JSON.stringify(after.volumes);
  return {
    rows,
    order:
      complete && edits.order.length > 0
        ? edits.order.map((index) => places.get(index) ?? index)
        : [],
    volumes: sameVolumes ? edits.volumes : {},
  };
}
