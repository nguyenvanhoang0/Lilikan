// Cùng hình dạng IPC với kho thật. Bộ thử có thể cấp trang hồ sơ riêng trong kho mẫu.
import { SAMPLE_WORKSPACE as workspace } from "../samples/workspace";
import { foldVi } from "../text/fold-vi";
import type { WritingCommands } from "./commands";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WikiProfileListReq } from "../types/gen/WikiProfileListReq";
import type { Story } from "../types/gen/Story";
import {
  sampleWikiFields,
  suggestedSections,
  type SampleFieldBook,
} from "./sample-wiki-fields";
import {
  sampleWikiMerge,
  type SampleWikiMerge,
  type SampleWikiUses,
} from "./sample-wiki-merge";

// Bảy loại trong [wiki_type] của danh_muc_ma.toml.
export const sampleBuiltinTypes = [
  { code: "character", name: "Nhân vật", hidden: false, builtin: true },
  { code: "creature", name: "Sinh vật", hidden: false, builtin: true },
  { code: "item", name: "Vật phẩm", hidden: false, builtin: true },
  { code: "place", name: "Địa điểm", hidden: false, builtin: true },
  { code: "organization", name: "Tổ chức", hidden: false, builtin: true },
  { code: "term", name: "Thuật ngữ", hidden: false, builtin: true },
  { code: "system", name: "Hệ thống, quy tắc", hidden: false, builtin: true },
];

function seed(): WikiProfileGetRes[] {
  return workspace.wiki_profiles.map(
    ({ profile_id: id, title, summary, updated_utc_ms }) => {
      const scope_id =
        workspace.objects.find((o) => o.object_id === id)?.owner_scope_id ??
        workspace.library_id;
      const aliases = workspace.wiki_names
        .filter((n) => n.profile_id === id)
        .map((n) => ({
          id: n.name_id,
          text: n.name_text,
          language_tag: n.language_tag,
        }));
      const merged = workspace.wiki_redirects
        .filter((r) => r.to_profile_id === id)
        .map((r) => r.from_profile_id);
      const type_codes = workspace.wiki_profile_types
        .filter((t) => t.profile_id === id)
        .map((t) => t.type_code);
      return {
        id,
        title,
        summary,
        updated_utc_ms,
        scope_id,
        shared: scope_id === workspace.library_id,
        aliases,
        archived: false,
        type_codes,
        types: sampleBuiltinTypes,
        sections: [],
        suggestions: suggestedSections(type_codes),
        redirected_from: null,
        other_names: [
          ...aliases.map((a) => ({ text: a.text, merged: false })),
          ...workspace.wiki_profiles
            .filter((p) => merged.includes(p.profile_id))
            .map((p) => ({ text: p.title, merged: true })),
        ],
      };
    },
  );
}

type Commands = Pick<
  WritingCommands,
  | "wikiProfileFind"
  | "wikiProfileCreate"
  | "wikiProfileRename"
  | "wikiProfileTypesSet"
  | "wikiAliasAdd"
  | "wikiAliasEdit"
  | "wikiAliasRemove"
  | "wikiProfileArchive"
  | "wikiProfileRestore"
>;

interface Host {
  // Bộ hồ sơ đang lưu, để thay đổi còn lại sau khi tải lại trang.
  readonly state: {
    wiki?: WikiProfileGetRes[];
    // Trường và tùy chọn theo phạm vi (phiếu P-E31).
    wikiFields?: Record<string, SampleFieldBook>;
    // Chỗ dùng và lượt gộp chưa hoàn tác (phiếu P-E30).
    wikiUses?: SampleWikiUses;
    wikiMerges?: SampleWikiMerge[];
  };
  readonly empty: boolean;
  readonly wikiOff: boolean;
  readonly stories: () => Story[];
  readonly read: <T>(run: () => T) => Promise<T>;
  // Kiểm quyền ghi, trả lại kết quả cũ khi gặp lại `op_id`.
  readonly write: <T>(opId: string, run: () => T) => Promise<T>;
  readonly fail: typeof import("./sample-commands").fail;
}

export function sampleWiki(host: Host) {
  const { state, read, write, fail } = host;
  const seeded = new Map(
    workspace.wiki_redirects.map((r) => [r.from_profile_id, r.to_profile_id]),
  );
  const step = (id: string): string | undefined =>
    seeded.get(id) ??
    state.wikiMerges?.find((m) => m.source_id === id)?.destination_id;
  const redirects = {
    has: (id: string) => step(id) !== undefined,
    // Hồ sơ cuối chuỗi, vì một hồ sơ đã nhận gộp còn gộp tiếp được.
    get(id: string): string | undefined {
      let head = step(id);
      for (let next = head; next !== undefined; next = step(next)) head = next;
      return head;
    },
  };
  const book = () => (state.wiki ??= host.empty ? [] : seed());
  const kept = (p: WikiProfileGetRes) =>
    !p.redirected_from && !redirects.has(p.id);
  const inScope = (p: WikiProfileGetRes, scope_id: string) =>
    p.scope_id === scope_id || p.shared;

  // Hồ sơ nhận lượt ghi, theo thứ tự kiểm của `editable_head`.
  function editable(id: string): WikiProfileGetRes {
    const target = redirects.get(id) ?? id;
    const found =
      book().find((p) => p.id === target && kept(p)) ??
      book().find((p) => p.redirected_from?.id === target);
    const head = found?.redirected_from
      ? book().find((p) => p.id === found.id && kept(p))
      : found;
    if (!head) return fail("notfound.object");
    if (host.wikiOff) fail("module.off");
    return head;
  }
  function active(id: string): WikiProfileGetRes {
    const head = editable(id);
    if (head.archived) fail("notfound.archived");
    return head;
  }
  function finish(p: WikiProfileGetRes): void {
    p.updated_utc_ms = Date.now();
    p.other_names = [
      ...p.aliases.map(({ text }) => ({ text, merged: false })),
      ...p.other_names.filter(({ merged }) => merged),
    ];
  }
  function alias(p: WikiProfileGetRes, text: string): string {
    const id = crypto.randomUUID();
    p.aliases.push({ id, text, language_tag: "vi" });
    return id;
  }

  const commands: Commands = {
    wikiProfileFind: ({ scope_id, text, limit }) =>
      read(() => {
        if (host.wikiOff) fail("contract.provider_off");
        const matches = book()
          .filter((p) => kept(p) && !p.archived && inScope(p, scope_id))
          .flatMap((p) => {
            const names = [
              { text: p.title, role: "primary" as const },
              ...p.other_names.map((n) => ({
                text: n.text,
                role: "alias" as const,
              })),
            ]
              .filter((n) => foldVi(n.text) === foldVi(text))
              .map((n) => ({
                profile_id: p.id,
                matched_text: n.text,
                role: n.role,
                exact: n.text.toLowerCase() === text.toLowerCase(),
              }));
            const best = names.find((n) => n.exact) ?? names[0];
            return best ? [best] : [];
          })
          .sort((a, b) => Number(b.exact) - Number(a.exact));
        return { matches: matches.slice(0, limit) };
      }),
    wikiProfileCreate: ({ op_id, scope_id, title, type_codes }) =>
      write(op_id, () => {
        const shared = scope_id === workspace.library_id;
        if (!shared && !host.stories().some((s) => s.story_id === scope_id))
          fail("notfound.object");
        if (host.wikiOff) fail("module.off");
        if (
          !title.trim() ||
          type_codes.some(
            (code) => !sampleBuiltinTypes.some((type) => type.code === code),
          )
        )
          fail("input.invalid");
        // Lõi lấy `op_id` làm ID hồ sơ.
        book().push({
          id: op_id,
          scope_id,
          title,
          summary: null,
          updated_utc_ms: Date.now(),
          shared,
          aliases: [],
          other_names: [],
          archived: false,
          type_codes,
          types: sampleBuiltinTypes,
          sections: [],
          suggestions: suggestedSections(type_codes),
          redirected_from: null,
        });
        return { profile_id: op_id };
      }),
    // Lõi so tên khi đổi tên bằng đúng chữ, giữ tên cũ làm bí danh.
    wikiProfileRename: ({ op_id, profile_id, title }) =>
      write(op_id, () => {
        const p = active(profile_id);
        if (p.title === title) return {};
        const old = p.title;
        p.aliases = p.aliases.filter(({ text }) => text !== title);
        if (!p.aliases.some(({ text }) => text === old)) alias(p, old);
        p.title = title;
        finish(p);
        return {};
      }),
    wikiProfileTypesSet: ({ op_id, profile_id, type_codes }) =>
      write(op_id, () => {
        const p = active(profile_id);
        p.type_codes = type_codes;
        p.suggestions = suggestedSections(type_codes);
        finish(p);
        return {};
      }),
    wikiAliasAdd: ({ op_id, profile_id, text }) =>
      write(op_id, () => {
        const p = active(profile_id);
        if (!text.trim()) fail("input.invalid");
        if (foldVi(text) === foldVi(p.title)) return { name_id: null };
        const same = p.aliases.find((a) => foldVi(a.text) === foldVi(text));
        if (same) return { name_id: same.id };
        const name_id = alias(p, text);
        finish(p);
        return { name_id };
      }),
    wikiAliasEdit: ({ op_id, profile_id, name_id, text }) =>
      write(op_id, () => {
        const p = active(profile_id);
        const found = p.aliases.find(({ id }) => id === name_id);
        if (!found) return fail("notfound.object");
        if (!text.trim()) fail("input.invalid");
        const key = foldVi(text);
        if (
          key === foldVi(p.title) ||
          p.aliases.some((a) => a !== found && foldVi(a.text) === key)
        )
          fail("conflict.state");
        found.text = text;
        finish(p);
        return {};
      }),
    wikiAliasRemove: ({ op_id, profile_id, name_id }) =>
      write(op_id, () => {
        const p = active(profile_id);
        p.aliases = p.aliases.filter(({ id }) => id !== name_id);
        finish(p);
        return {};
      }),
    wikiProfileArchive: ({ op_id, profile_id }) =>
      write(op_id, () => {
        const p = editable(profile_id);
        if (p.archived) fail("conflict.state");
        p.archived = true;
        return {};
      }),
    wikiProfileRestore: ({ op_id, profile_id }) =>
      write(op_id, () => {
        const p = editable(profile_id);
        if (!p.archived) fail("conflict.state");
        p.archived = false;
        return {};
      }),
  };

  const fields = sampleWikiFields({
    state,
    wikiOff: host.wikiOff,
    profiles: book,
    active,
    read,
    write,
    fail,
  });

  const merging = sampleWikiMerge({
    state,
    wikiOff: host.wikiOff,
    profile: (id) => book().find((p) => p.id === id && !p.redirected_from),
    head: (id) => redirects.get(id) ?? id,
    read,
    write,
    fail,
  });

  return {
    commands: { ...commands, ...fields, ...merging },
    get(id: string) {
      const old = book().find((p) => p.redirected_from?.id === id);
      if (old) {
        const current = book().find((p) => p.id === old.id && kept(p));
        return { ...(current ?? old), redirected_from: old.redirected_from };
      }
      const target = redirects.get(id);
      const found = book().find((p) => p.id === (target ?? id));
      if (!found) return;
      return target
        ? {
            ...found,
            redirected_from: {
              id,
              title: book().find((p) => p.id === id)?.title ?? null,
            },
          }
        : found;
    },
    list({ after, limit, scope_id, types }: WikiProfileListReq) {
      const catalog = new Map(
        book().flatMap((p) => p.types.map((t) => [t.code, t] as const)),
      );
      const rows = book().filter(
        (p) =>
          !p.archived &&
          kept(p) &&
          (!scope_id || inScope(p, scope_id)) &&
          (!types?.length || p.type_codes.some((code) => types.includes(code))),
      );
      const stories = host.stories();
      const start = Number(after ?? 0);
      const end = start + (limit ?? rows.length);
      return {
        items: rows
          .slice(start, end)
          .map(
            ({
              id,
              title,
              summary,
              updated_utc_ms,
              scope_id,
              shared,
              type_codes,
              other_names,
            }) => ({
              id,
              title,
              summary,
              updated_utc_ms,
              scope_id,
              shared,
              types: type_codes,
              other_names,
              story_title: shared
                ? null
                : (stories.find((s) => s.story_id === scope_id)?.title ?? null),
            }),
          ),
        ...(after
          ? {}
          : {
              types: catalog.size ? [...catalog.values()] : sampleBuiltinTypes,
            }),
        ...(end < rows.length ? { next: String(end) } : {}),
      };
    },
  };
}
