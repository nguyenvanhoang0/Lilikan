// Trường của hồ sơ qua lượt gộp ở cầu mẫu, cùng luật với lõi (phiếu P-K22). Ca so với lõi thật:
// `tests/fixtures/p-k22/merge-fields.json`. Bộ mẫu không có cờ «nhiều điều» và ảnh đại diện.
import type { WikiMergeAddition } from "../types/gen/WikiMergeAddition";
import type { WikiMergeChoice } from "../types/gen/WikiMergeChoice";
import type { WikiMergeConflict } from "../types/gen/WikiMergeConflict";
import type { WikiMergeContent } from "../types/gen/WikiMergeContent";
import type { WikiMergeField } from "../types/gen/WikiMergeField";
import type { WikiMergePick } from "../types/gen/WikiMergePick";
import type { WikiProfileField } from "../types/gen/WikiProfileField";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import { tagKey } from "./tag-key";

type Section = WikiProfileGetRes["sections"][number];
type Rule = "fill" | "append" | "union" | "variant" | "conflict";

interface Group {
  readonly section: Section;
  readonly code: string;
  readonly source: readonly WikiProfileField[];
  readonly kept: readonly WikiProfileField[];
  readonly rule: Rule;
}

interface Summaries {
  readonly source: string | null;
  readonly kept: string | null;
}

export interface FieldPlan {
  readonly groups: readonly Group[];
  readonly summary: Summaries;
}

export const fieldKey = (field: WikiMergeField): string =>
  field.kind === "attribute"
    ? `${field.section_code}/${field.attribute_code}`
    : field.kind;

const written = (text: string | null): string | null => text?.trim() || null;

const isBlank = ({ unreadable, value }: WikiProfileField): boolean =>
  !unreadable &&
  (!value ||
    (value.kind === "text" && !value.text.trim()) ||
    (value.kind === "date" && !value.date.trim()));

function same(a: WikiProfileField, b: WikiProfileField): boolean {
  const plain = ({ value }: WikiProfileField) =>
    value?.kind === "text"
      ? value.text.trim()
      : value?.kind === "date"
        ? value.date.trim()
        : value?.kind === "option"
          ? value.id
          : value;
  return (
    a.unreadable === b.unreadable &&
    a.value?.kind === b.value?.kind &&
    JSON.stringify(plain(a)) === JSON.stringify(plain(b))
  );
}

const has = (rows: readonly WikiProfileField[], row: WikiProfileField) =>
  rows.some((item) => same(item, row));

const missing = ({ source, kept }: Group): WikiProfileField[] =>
  source.filter((row) => !has(kept, row));

export function planFields(
  source: WikiProfileGetRes,
  kept: WikiProfileGetRes,
): FieldPlan {
  const groups: Group[] = [];
  for (const section of source.sections) {
    const rows = section.fields.filter((row) => !isBlank(row));
    const there =
      kept.sections.find(({ code }) => code === section.code)?.fields ?? [];
    for (const code of new Set(rows.map((row) => row.code))) {
      const mine = rows.filter((row) => row.code === code);
      const into = there.filter((row) => row.code === code);
      const named = there.some(
        (row) =>
          !isBlank(row) &&
          row.name !== null &&
          mine[0]?.name != null &&
          tagKey(row.name) === tagKey(mine[0].name),
      );
      const rule: Rule = into.some(({ kind }) => kind === "ref")
        ? "union"
        : into.every(isBlank)
          ? into.length === 0 && named
            ? "variant"
            : "fill"
          : mine.every((row) => has(into, row)) &&
              into.every((row) => isBlank(row) || has(mine, row))
            ? "append"
            : "conflict";
      groups.push({ section, code, source: mine, kept: into, rule });
    }
  }
  return {
    groups,
    summary: {
      source: written(source.summary),
      kept: written(kept.summary),
    },
  };
}

// Sau khi gộp, trỏ tới nguồn là trỏ tới hồ sơ giữ lại.
function missingTargets(
  { source, kept }: Group,
  [sourceId, keptId]: readonly [string, string],
): WikiProfileField[] {
  const current = (id: string) => (id === sourceId ? keptId : id);
  const known = new Set(
    kept.flatMap(({ value }) =>
      value?.kind === "ref" ? value.targets.map(({ id }) => current(id)) : [],
    ),
  );
  return source.flatMap((row) => {
    if (row.value?.kind !== "ref") return [];
    const targets = row.value.targets.filter(({ id }) => {
      const fresh = !known.has(current(id));
      known.add(current(id));
      return fresh;
    });
    return targets.length > 0
      ? [{ ...row, value: { kind: "ref" as const, targets } }]
      : [];
  });
}

const variantName = (group: Group, title: string): string =>
  `${group.source[0]?.name ?? group.code} (từ ${title})`;

export function describeFields(
  { groups, summary }: FieldPlan,
  source: WikiProfileGetRes,
  kept: WikiProfileGetRes,
): { added: WikiMergeAddition[]; conflicts: WikiMergeConflict[] } {
  const added: WikiMergeAddition[] = [];
  const conflicts: WikiMergeConflict[] = [];
  const line = (text: string): WikiMergeContent => ({ kind: "summary", text });
  const bare = {
    field: { kind: "summary" as const },
    name: null,
    section_name: null,
  };
  if (summary.source && !summary.kept)
    added.push({ ...bare, content: line(summary.source) });
  else if (summary.source && summary.kept && summary.source !== summary.kept)
    conflicts.push({
      ...bare,
      source: line(summary.source),
      destination: line(summary.kept),
      can_keep_both: false,
    });
  for (const group of groups) {
    const head = {
      field: {
        kind: "attribute" as const,
        section_code: group.section.code,
        attribute_code: group.code,
      },
      name: group.source[0]?.name ?? null,
      section_name: group.section.name,
    };
    if (group.rule === "conflict") {
      conflicts.push({
        ...head,
        source: { kind: "attribute", items: [...group.source] },
        destination: {
          kind: "attribute",
          items: group.kept.filter((row) => !isBlank(row)),
        },
        can_keep_both: group.source.every(({ kind }) => kind !== null),
      });
      continue;
    }
    const items =
      group.rule === "union"
        ? missingTargets(group, [source.id, kept.id])
        : missing(group);
    if (items.length === 0) continue;
    added.push({
      ...head,
      name:
        group.rule === "variant" ? variantName(group, source.title) : head.name,
      content: { kind: "attribute", items },
    });
  }
  return { added, conflicts };
}

// Lựa chọn theo khóa trường. Trả các trường còn thiếu, hoặc `undefined` khi có lựa chọn không hợp.
export function settleChoices(
  conflicts: readonly WikiMergeConflict[],
  choices: readonly WikiMergeChoice[],
): { picks: Map<string, WikiMergePick>; missing: string[] } | undefined {
  const open = new Map(conflicts.map((item) => [fieldKey(item.field), item]));
  const picks = new Map(
    choices.map(({ field, pick }) => [fieldKey(field), pick]),
  );
  const left = [...open.keys()].filter((key) => !picks.has(key));
  const fits = [...picks].every(
    ([key, pick]) =>
      open.has(key) && (pick !== "both" || open.get(key)?.can_keep_both),
  );
  if (left.length === 0 && (!fits || picks.size !== choices.length))
    return undefined;
  return { picks, missing: left };
}

// Chép trường của `source` vào `kept`. Mục `kept` chưa có thì `ensure` thêm.
export function moveFields(
  { groups, summary }: FieldPlan,
  source: WikiProfileGetRes,
  kept: WikiProfileGetRes,
  picks: ReadonlyMap<string, WikiMergePick>,
  ensure: (section: Section) => Section,
): void {
  if (summary.source && (!summary.kept || picks.get("summary") === "source"))
    kept.summary = source.summary;
  for (const group of groups) {
    const into = ensure(group.section);
    const pick = picks.get(`${group.section.code}/${group.code}`);
    const copy = (rows: WikiProfileField[], extra = {}) => {
      into.fields = [
        ...into.fields,
        ...rows.map((row, index) => ({
          ...row,
          ...extra,
          attribute_id: crypto.randomUUID(),
          position: into.fields.length + index,
        })),
      ];
    };
    if (group.rule === "union") {
      const first = into.fields.find(({ code }) => code === group.code);
      const fresh = missingTargets(group, [source.id, kept.id]).flatMap(
        ({ value }) => (value?.kind === "ref" ? value.targets : []),
      );
      if (first && fresh.length > 0)
        first.value = {
          kind: "ref",
          targets: [
            ...(first.value?.kind === "ref" ? first.value.targets : []),
            ...fresh,
          ],
        };
    } else if (group.rule === "variant" || pick === "both")
      copy(missing(group), {
        code: `${group.code}:${source.id}`,
        name: variantName(group, source.title),
      });
    else if (group.rule === "append") copy(missing(group));
    else if (group.rule === "fill" || pick === "source") {
      into.fields = into.fields.filter(
        (row) => row.code !== group.code || has(group.source, row),
      );
      copy(missing(group));
    }
  }
}
