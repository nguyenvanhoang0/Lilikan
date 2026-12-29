// Cùng hình dạng IPC với kho thật. Bộ thử có thể cấp trang hồ sơ riêng trong kho mẫu.
import { SAMPLE_WORKSPACE as workspace } from "../samples/workspace";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WikiProfileListReq } from "../types/gen/WikiProfileListReq";
import type { Story } from "../types/gen/Story";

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
        suggestions: [],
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

export function sampleWiki(
  input: WikiProfileGetRes[] | undefined,
  stories: Story[],
  empty: boolean,
) {
  const profiles = input ?? (empty ? [] : seed());
  const redirects = new Map(
    workspace.wiki_redirects.map((r) => [r.from_profile_id, r.to_profile_id]),
  );
  const catalog = new Map(
    profiles.flatMap((p) => p.types.map((t) => [t.code, t] as const)),
  );
  const active = profiles.filter(
    (p) => !p.archived && !p.redirected_from && !redirects.has(p.id),
  );
  return {
    get(id: string) {
      const old = profiles.find((p) => p.redirected_from?.id === id);
      if (old) return old;
      const target = redirects.get(id);
      const found = profiles.find((p) => p.id === (target ?? id));
      if (!found) return;
      return target
        ? {
            ...found,
            redirected_from: {
              id,
              title: profiles.find((p) => p.id === id)?.title ?? null,
            },
          }
        : found;
    },
    list({ after, limit, scope_id, types }: WikiProfileListReq) {
      const rows = active.filter(
        (p) =>
          (!scope_id || p.scope_id === scope_id || p.shared) &&
          (!types?.length || p.type_codes.some((code) => types.includes(code))),
      );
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
        ...(after ? {} : { types: [...catalog.values()] }),
        ...(end < rows.length ? { next: String(end) } : {}),
      };
    },
  };
}
