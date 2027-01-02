// Mục, trường và tóm tắt của hồ sơ Wiki trên cầu mẫu (phiếu P-E31), theo luật ghi của `m02_wiki`.
import { foldVi } from "../text/fold-vi";
import type { WikiAttributeInput } from "../types/gen/WikiAttributeInput";
import type { WikiDefinition } from "../types/gen/WikiDefinition";
import type { WikiFieldSuggestion } from "../types/gen/WikiFieldSuggestion";
import type { WikiFieldValue } from "../types/gen/WikiFieldValue";
import type { WikiOption } from "../types/gen/WikiOption";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WikiProfileSection } from "../types/gen/WikiProfileSection";
import type { WikiValueKind } from "../types/gen/WikiValueKind";
import type { WritingCommands } from "./commands";

// Trường và tùy chọn của một phạm vi.
export interface SampleFieldBook {
  definitions: WikiDefinition[];
  options: Record<string, WikiOption[]>;
}

// Phần không phụ thuộc tính năng nào của [wiki_section] trong danh_muc_ma.toml.
const SECTIONS: readonly (readonly [string, string, string])[] = [
  ["overview", "Tổng quan", "*"],
  ["trail", "Hành trình và dấu vết", "*"],
  ["sources", "Nguồn và ghi chú", "*"],
  ["status", "Tình trạng", "character creature item place organization"],
  ["abilities", "Chỉ số và năng lực", "character creature"],
  ["personality", "Tính cách và động cơ", "character"],
  ["habitat", "Tập tính và môi trường", "creature"],
  ["properties", "Đặc tính và công dụng", "item"],
  ["owners", "Chủ sở hữu", "item"],
  ["governance", "Dân cư và cai quản", "place"],
  ["structure", "Cơ cấu và chức vụ", "organization"],
  ["goals_rules", "Mục tiêu và quy tắc", "organization"],
  ["definition", "Định nghĩa và cách dùng", "term"],
  ["system_rules", "Quy tắc và giới hạn", "system"],
];

// Như `fits` ở `m02_wiki/summary.rs`: đếm chữ nhìn thấy, và chỉ một dòng.
const SUMMARY_LENGTH = 200;
const graphemes = new Intl.Segmenter("vi", { granularity: "grapheme" });
const fitsSummary = (text: string) =>
  !/[\n\r\v\f\u0085\u2028\u2029]/.test(text) &&
  [...graphemes.segment(text)].length <= SUMMARY_LENGTH;

// Vài hàng của [wiki_field_suggestion].
const SUGGESTIONS: readonly WikiFieldSuggestion[] = [
  { code: "birth_date", name: "Ngày sinh", section_code: "overview" },
  { code: "age", name: "Tuổi", section_code: "overview" },
  { code: "appearance", name: "Ngoại hình", section_code: "status" },
  { code: "health", name: "Sức khỏe", section_code: "status" },
  { code: "occupation", name: "Nghề", section_code: "abilities" },
  { code: "traits", name: "Tính cách", section_code: "personality" },
];

export const suggestedSections = (types: readonly string[]) =>
  SECTIONS.filter(([, , applies]) =>
    ["*", ...types].some((type) => applies.split(" ").includes(type)),
  ).map(([code, name]) => ({ code, name }));

const definition = (
  code: string,
  name: string,
  kind: WikiValueKind,
  extra: Partial<WikiDefinition> = {},
): WikiDefinition => ({
  code,
  name,
  kind,
  unit: null,
  ref_kind: kind === "ref" ? "wiki_profile" : null,
  time_varying: false,
  hidden: false,
  builtin: false,
  sort: 0,
  suggested_section: null,
  ...extra,
});

const option = (id: string, name: string, sort: number, builtin = false) => ({
  id,
  name,
  sort,
  hidden: false,
  builtin,
});

const seedBook = (): SampleFieldBook => ({
  definitions: [
    definition("role", "Vai trong dàn", "text", {
      builtin: true,
      suggested_section: "overview",
    }),
    definition("gender", "Giới tính", "option", {
      builtin: true,
      sort: 1,
      suggested_section: "overview",
    }),
  ],
  options: {
    gender: ["Nam", "Nữ", "Khác"].map((name, i) =>
      option(
        `00000000-0000-0000-0009-00000000000${String(i + 1)}`,
        name,
        i,
        true,
      ),
    ),
  },
});

type Commands = Pick<
  WritingCommands,
  | "wikiProfileSummarySet"
  | "wikiSectionAdd"
  | "wikiSectionCreate"
  | "wikiSectionMove"
  | "wikiSectionRename"
  | "wikiSectionHiddenSet"
  | "wikiAttributeSet"
  | "wikiDefinitionList"
  | "wikiDefinitionCreate"
  | "wikiOptionList"
  | "wikiOptionAdd"
>;

interface Host {
  readonly state: { wikiFields?: Record<string, SampleFieldBook> };
  readonly wikiOff: boolean;
  readonly profiles: () => readonly WikiProfileGetRes[];
  // Hồ sơ nhận lượt ghi, đã qua chuyển hướng và kiểm Lưu trữ.
  readonly active: (id: string) => WikiProfileGetRes;
  readonly read: <T>(run: () => T) => Promise<T>;
  readonly write: <T>(opId: string, run: () => T) => Promise<T>;
  readonly fail: typeof import("./sample-commands").fail;
}

export function sampleWikiFields(host: Host): Commands {
  const { read, write, active, fail } = host;
  const bookOf = (scope: string) =>
    ((host.state.wikiFields ??= {})[scope] ??= seedBook());
  const touch = (p: WikiProfileGetRes) => (p.updated_utc_ms = Date.now());
  const definitionOf = (scope: string, code: string) =>
    bookOf(scope).definitions.find((d) => d.code === code) ??
    fail("notfound.object");
  const siblings = (p: WikiProfileGetRes, parent: string | null) =>
    p.sections
      .filter((s) => s.on_page && s.parent_code === parent)
      .sort((a, b) => a.position - b.position);
  const sectionOf = (p: WikiProfileGetRes, code: string) =>
    p.sections.find((s) => s.on_page && s.code === code) ??
    fail("notfound.object");

  // Đặt mục vào vị trí giữa các mục cùng cha rồi đánh lại số.
  function place(
    p: WikiProfileGetRes,
    section: WikiProfileSection,
    position: number | null,
  ): void {
    const rows = siblings(p, section.parent_code).filter((s) => s !== section);
    rows.splice(position ?? rows.length, 0, section);
    rows.forEach((row, i) => (row.position = i));
    p.sections.sort((a, b) => a.position - b.position);
    touch(p);
  }

  function insert(
    p: WikiProfileGetRes,
    row: Pick<WikiProfileSection, "code" | "name" | "parent_code">,
    position: number | null,
  ): void {
    const section: WikiProfileSection = {
      ...row,
      position: 0,
      collapsed: false,
      hidden: false,
      on_page: true,
      fields: [],
    };
    p.sections.push(section);
    place(p, section, position);
  }

  function unique(
    p: WikiProfileGetRes,
    parent: string | null,
    name: string,
    self?: string,
  ): void {
    if (!name.trim()) fail("input.invalid");
    const key = foldVi(name.trim());
    if (
      siblings(p, parent).some(
        (s) => s.code !== self && foldVi((s.name ?? "").trim()) === key,
      )
    )
      fail("conflict.state");
  }

  function valueOf(
    scope: string,
    code: string,
    input: WikiAttributeInput,
  ): WikiFieldValue {
    if (input.kind === "option") {
      const found = bookOf(scope).options[code]?.find((o) => o.id === input.id);
      if (!found) return fail("input.invalid");
      return { ...input, name: found.name, hidden: found.hidden };
    }
    if (input.kind === "ref")
      return {
        kind: "ref",
        targets: input.targets.map((id) => {
          const target = host.profiles().find((p) => p.id === id);
          if (!target) return fail("notfound.object");
          return {
            id,
            title: target.title,
            types: target.type_codes,
            archived: target.archived,
            purged: false,
          };
        }),
      };
    return input;
  }

  function guard(scope: string): void {
    if (host.wikiOff) fail("module.off");
    bookOf(scope);
  }

  return {
    wikiProfileSummarySet: ({
      op_id,
      profile_id,
      summary: raw,
      expected_summary,
    }) =>
      write(op_id, () => {
        const p = active(profile_id);
        const summary = raw?.trim() ? raw : null;
        const current = p.summary?.trim() ? p.summary : null;
        if (summary === current) return {};
        if (summary !== null && !fitsSummary(summary)) fail("input.invalid");
        if (current !== expected_summary) fail("conflict.stale");
        p.summary = summary;
        touch(p);
        return {};
      }),
    wikiSectionAdd: ({ op_id, profile_id, section_code, position }) =>
      write(op_id, () => {
        const p = active(profile_id);
        const found = p.sections.find(
          (s) => s.on_page && s.code === section_code,
        );
        if (found) {
          found.hidden = false;
          touch(p);
          return {};
        }
        const name = SECTIONS.find(([code]) => code === section_code)?.[1];
        if (name === undefined) return fail("input.invalid");
        insert(p, { code: section_code, name, parent_code: null }, position);
        return {};
      }),
    wikiSectionCreate: ({ op_id, profile_id, parent_code, name, position }) =>
      write(op_id, () => {
        const p = active(profile_id);
        const section_code = op_id.replaceAll("-", "");
        if (sectionOf(p, parent_code).parent_code !== null)
          fail("input.invalid");
        unique(p, parent_code, name);
        insert(p, { code: section_code, name, parent_code }, position);
        return { section_code };
      }),
    wikiSectionMove: ({
      op_id,
      profile_id,
      section_code,
      parent_code,
      position,
    }) =>
      write(op_id, () => {
        const p = active(profile_id);
        const section = sectionOf(p, section_code);
        if (parent_code !== null && section.parent_code === null)
          fail("input.invalid");
        section.parent_code = parent_code ?? section.parent_code;
        place(p, section, position);
        return {};
      }),
    wikiSectionRename: ({ op_id, profile_id, section_code, name }) =>
      write(op_id, () => {
        const p = active(profile_id);
        const section = sectionOf(p, section_code);
        if (section.parent_code === null) fail("notfound.object");
        unique(p, section.parent_code, name, section_code);
        section.name = name;
        touch(p);
        return {};
      }),
    wikiSectionHiddenSet: ({ op_id, profile_id, section_code, hidden }) =>
      write(op_id, () => {
        const p = active(profile_id);
        sectionOf(p, section_code).hidden = hidden;
        touch(p);
        return {};
      }),
    wikiAttributeSet: ({
      op_id,
      profile_id,
      attribute_id,
      section_code,
      attribute_code,
      position,
      value,
    }) =>
      write(op_id, () => {
        const p = active(profile_id);
        const section =
          p.sections.find((s) => s.on_page && s.code === section_code) ??
          fail("input.invalid");
        // Như `edit::reorder` của lõi: không có vị trí thì xuống cuối, kể cả hàng đang có.
        const rows = section.fields.filter(
          (f) => f.attribute_id !== attribute_id,
        );
        if (value !== null) {
          const { name, kind, unit, hidden } = definitionOf(
            p.scope_id,
            attribute_code,
          );
          if (value.kind !== kind) fail("input.invalid");
          rows.splice(position ?? rows.length, 0, {
            attribute_id,
            code: attribute_code,
            name,
            kind,
            unit,
            hidden,
            position: 0,
            updated_utc_ms: Date.now(),
            unreadable: false,
            value: valueOf(p.scope_id, attribute_code, value),
          });
        }
        rows.forEach((row, i) => (row.position = i));
        section.fields = rows;
        touch(p);
        return {};
      }),
    wikiDefinitionList: ({ scope_id }) =>
      read(() => {
        const items = bookOf(scope_id).definitions;
        const suggestions = SUGGESTIONS.filter(
          (s) =>
            !host.wikiOff &&
            !items.some(
              (d) => d.code === s.code || foldVi(d.name) === foldVi(s.name),
            ),
        );
        return { items, suggestions };
      }),
    wikiDefinitionCreate: (req) =>
      write(req.op_id, () => {
        guard(req.scope_id);
        const { definitions, options } = bookOf(req.scope_id);
        const sort = definitions.length;
        if (req.suggestion !== undefined) {
          const found = SUGGESTIONS.find((s) => s.code === req.suggestion);
          if (!found) return fail("input.invalid");
          const { code, name, section_code } = found;
          if (!definitions.some((d) => d.code === code))
            definitions.push(
              definition(code, name, "text", {
                builtin: true,
                sort,
                suggested_section: section_code,
              }),
            );
          return { attribute_code: code };
        }
        const { name, kind, unit } = req;
        if (!name?.trim() || !kind) return fail("input.invalid");
        if (definitions.some((d) => foldVi(d.name) === foldVi(name.trim())))
          fail("conflict.state");
        if (new Set(req.options.map(foldVi)).size < req.options.length)
          fail("conflict.state");
        const code = req.op_id.replaceAll("-", "");
        definitions.push(definition(code, name, kind, { unit, sort }));
        options[code] = req.options.map((label, i) =>
          option(crypto.randomUUID(), label, i),
        );
        return { attribute_code: code };
      }),
    wikiOptionList: ({ scope_id, attribute_code }) =>
      read(() => ({
        items: (bookOf(scope_id).options[attribute_code] ?? []).filter(
          ({ hidden }) => !hidden,
        ),
      })),
    wikiOptionAdd: ({ op_id, scope_id, attribute_code, name }) =>
      write(op_id, () => {
        guard(scope_id);
        definitionOf(scope_id, attribute_code);
        const rows = (bookOf(scope_id).options[attribute_code] ??= []);
        if (!name.trim()) fail("input.invalid");
        if (rows.some((o) => foldVi(o.name) === foldVi(name.trim())))
          fail("conflict.state");
        rows.push(option(op_id, name, rows.length));
        return { option_id: op_id };
      }),
  };
}
