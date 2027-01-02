// Cùng hình dạng IPC với kho thật. Bộ thử có thể cấp trang hồ sơ riêng trong kho mẫu.
import { SAMPLE_WORKSPACE as workspace } from "../samples/workspace";
import { foldVi } from "../text/fold-vi";
import type { WritingCommands } from "./commands";
import { tagKey } from "./tag-key";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WikiProfileListReq } from "../types/gen/WikiProfileListReq";
import type { DocTarget } from "../types/gen/DocTarget";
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
import { searchProfiles } from "./sample-wiki-search";
import {
  sampleWikiRename,
  type SampleRename,
  type SampleTextDocs,
  type SampleTextPlace,
} from "./sample-wiki-rename";
import {
  sampleWikiTakeOver,
  type SampleTakeOver,
} from "./sample-wiki-take-over";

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

// Truyện dùng hồ sơ Dùng chung, theo thứ tự thêm (phiếu P-F16).
export interface SampleWikiShare {
  readonly profile_id: string;
  readonly story_id: string;
}

const seedShares = (): SampleWikiShare[] =>
  workspace.scope_shared_refs
    .filter((r) => (r.object_kind as string) === "wiki_profile")
    .map((r) => ({ profile_id: r.object_id, story_id: r.using_scope_id }));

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
        tags: [],
        used_in: [],
        copied_from: null,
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
  | "wikiProfileSearch"
  | "wikiProfileCreate"
  | "wikiProfileTypesSet"
  | "wikiProfileTagSet"
  | "wikiTagList"
  | "wikiAliasAdd"
  | "wikiAliasEdit"
  | "wikiAliasRemove"
  | "wikiProfileArchive"
  | "wikiProfileRestore"
  | "wikiProfileShare"
  | "wikiProfileUnshare"
  | "wikiProfileCopy"
>;

interface Host {
  // Bộ hồ sơ đang lưu, để thay đổi còn lại sau khi tải lại trang.
  readonly state: {
    wiki?: WikiProfileGetRes[];
    wikiShares?: SampleWikiShare[];
    // Mọi tag từng tạo theo phạm vi, khóa so tên → cách viết đã lưu (phiếu P-F17).
    wikiTags?: Record<string, Record<string, string>>;
    // Trường và tùy chọn theo phạm vi (phiếu P-E31).
    wikiFields?: Record<string, SampleFieldBook>;
    // Chỗ dùng và lượt gộp chưa hoàn tác (phiếu P-E30).
    wikiUses?: SampleWikiUses;
    wikiMerges?: SampleWikiMerge[];
    // Số lượt tìm nội dung nữa thì chỉ mục mới kịp, do bộ thử đặt (phiếu P-K19).
    wikiIndexLag?: number;
    // Lượt sao chép đã nhận chỗ nối (phiếu P-G82).
    wikiTakeOvers?: SampleTakeOver[];
    // Chỗ đã xác nhận trong bài và các lượt đổi tên còn hoàn tác được (phiếu P-F21).
    wikiTextPlaces?: SampleTextPlace[];
    wikiRenames?: Record<string, SampleRename>;
  };
  readonly textDocs?: SampleTextDocs;
  readonly empty: boolean;
  readonly wikiOff: boolean;
  readonly stories: () => Story[];
  // Chữ từng đoạn của một bài.
  readonly bodyText?: (target: DocTarget) => readonly string[];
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
  function book(): WikiProfileGetRes[] {
    if (!state.wiki) {
      state.wiki = host.empty ? [] : seed();
      state.wikiShares ??= host.empty ? [] : seedShares();
    }
    return state.wiki;
  }
  const kept = (p: WikiProfileGetRes) =>
    !p.redirected_from && !redirects.has(p.id);
  function shares(): SampleWikiShare[] {
    book();
    return (state.wikiShares ??= []);
  }
  // Truyện dùng hồ sơ đã gộp đi thì dùng hồ sơ giữ lại, như lõi.
  const isShareOf = (s: SampleWikiShare, id: string) =>
    (redirects.get(s.profile_id) ?? s.profile_id) === id;
  const isUsing = (id: string, story_id: string) =>
    shares().some((s) => isShareOf(s, id) && s.story_id === story_id);
  // Truyện chỉ thấy hồ sơ của mình và hồ sơ Dùng chung nó đang dùng, như lõi.
  const inScope = (p: WikiProfileGetRes, scope_id: string) =>
    p.scope_id === scope_id || isUsing(p.id, scope_id);
  const requireStory = (id: string) =>
    host.stories().find((s) => s.story_id === id) ?? fail("notfound.object");

  // Số giá trị trong Truyện đang trỏ tới hồ sơ; liên kết trong bài không có ở bản mẫu.
  const useCount = (id: string, story_id: string) =>
    book()
      .filter((p) => p.scope_id === story_id && kept(p))
      .flatMap((p) => p.sections.flatMap((section) => section.fields))
      .flatMap(({ value }) => (value?.kind === "ref" ? value.targets : []))
      .filter((target) => target.id === id).length;
  // Nơi dùng và tên nguồn tính lúc đọc: chúng đổi theo hồ sơ khác.
  function complete(p: WikiProfileGetRes): WikiProfileGetRes {
    const origin = book().find((o) => o.id === p.copied_from?.id);
    return {
      ...p,
      used_in: [
        ...new Set(
          shares()
            .filter((s) => isShareOf(s, p.id))
            .map(({ story_id }) => story_id),
        ),
      ].flatMap((id) => {
        const story = host.stories().find((s) => s.story_id === id);
        if (!story) return [];
        return [{ id, title: story.title, use_count: useCount(p.id, id) }];
      }),
      copied_from: p.copied_from
        ? { id: origin?.id ?? null, title: origin?.title ?? "" }
        : null,
    };
  }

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
  // Thứ tự byte như lõi, không theo bảng chữ của trình duyệt.
  const byText = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);
  const byFoldedName = (a: string, b: string) =>
    byText(foldVi(a), foldVi(b)) || byText(a, b);
  // Tên tag đã có trong phạm vi, kể cả tag không còn ai dùng; chưa có thì tạo.
  function storedTag(scope_id: string, name: string): string {
    const all = (state.wikiTags ??= {});
    const names = (all[scope_id] ??= {});
    for (const p of book())
      if (p.scope_id === scope_id)
        for (const tag of p.tags) names[tagKey(tag.name)] ??= tag.name;
    return (names[tagKey(name)] ??= name.trim());
  }
  // Tag đang có hồ sơ dùng trong phạm vi, mỗi khóa một tên.
  function tagsIn(scope_id: string): string[] {
    const names = new Map<string, string>();
    for (const p of book()) {
      if (p.archived || !kept(p) || p.scope_id !== scope_id) continue;
      for (const { name } of p.tags)
        if (!names.has(tagKey(name))) names.set(tagKey(name), name);
    }
    return [...names.values()].sort(byFoldedName);
  }
  function alias(p: WikiProfileGetRes, text: string): string {
    const id = crypto.randomUUID();
    p.aliases.push({ id, text, language_tag: "vi" });
    return id;
  }

  const share = (profile_id: string, story_id: string) => {
    if (!isUsing(profile_id, story_id)) shares().push({ profile_id, story_id });
  };
  const unshare = (id: string, story_id: string) => {
    state.wikiShares = shares().filter(
      (s) => !isShareOf(s, id) || s.story_id !== story_id,
    );
  };
  const takingOver = sampleWikiTakeOver({
    state,
    profiles: book,
    editable,
    requireStory,
    isUsing,
    share,
    unshare,
    read,
    write,
    fail,
  });
  // Bản riêng đang dùng của Truyện, chép thẳng từ một hồ sơ Dùng chung (phiếu P-G82 ca 7c).
  const ownCopies = (id: string, story_id: string) =>
    book().filter(
      (p) =>
        kept(p) &&
        !p.archived &&
        p.scope_id === story_id &&
        p.copied_from?.id === id,
    );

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
                exact:
                  n.text.normalize("NFC").toLowerCase() ===
                  text.normalize("NFC").toLowerCase(),
              }));
            const best = names.find((n) => n.exact) ?? names[0];
            return best ? [best] : [];
          })
          .sort((a, b) => Number(b.exact) - Number(a.exact));
        return { matches: matches.slice(0, limit) };
      }),
    wikiProfileSearch: (req) =>
      read(() => {
        if (state.wikiIndexLag) {
          state.wikiIndexLag -= 1;
          return { items: [], total: 0, index_updating: true };
        }
        return searchProfiles(
          book().filter(
            (p) =>
              kept(p) &&
              !p.archived &&
              (!req.scope_id || inScope(p, req.scope_id)),
          ),
          req,
          host.bodyText ?? (() => []),
        );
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
          tags: [],
          used_in: [],
          copied_from: null,
        });
        return { profile_id: op_id };
      }),
    wikiProfileTypesSet: ({ op_id, profile_id, type_codes }) =>
      write(op_id, () => {
        const p = active(profile_id);
        p.type_codes = type_codes;
        p.suggestions = suggestedSections(type_codes);
        finish(p);
        return {};
      }),
    // Khác lõi một chỗ: gỡ tag có ở cả hồ sơ đã gộp thì mất hẳn, vì hồ sơ đã gộp không có hàng riêng ở đây.
    wikiProfileTagSet: ({ op_id, profile_id, name, linked }) =>
      write(op_id, () => {
        const key = tagKey(name);
        if (!key || /\p{Cc}/u.test(name)) fail("input.invalid");
        const p = active(profile_id);
        const own = p.tags.find((t) => !t.merged && tagKey(t.name) === key);
        if (linked === (own !== undefined)) return {};
        const rest = p.tags.filter((t) => tagKey(t.name) !== key);
        // Gỡ xong thì tag vẫn nằm trong kho, lần sau dùng lại đúng cách viết đó.
        const stored = storedTag(p.scope_id, own?.name ?? name);
        p.tags = linked
          ? [...rest, { name: stored, merged: false }].sort((a, b) =>
              byFoldedName(a.name, b.name),
            )
          : rest;
        finish(p);
        return {};
      }),
    wikiTagList: ({ scope_id }) => read(() => ({ tags: tagsIn(scope_id) })),
    wikiAliasAdd: ({ op_id, profile_id, text }) =>
      write(op_id, () => {
        const p = active(profile_id);
        if (!text.trim()) fail("input.invalid");
        // Lõi so tên như so tag: chữ thường, giữ dấu.
        const key = tagKey(text);
        if (key === tagKey(p.title)) return { name_id: null };
        const same = p.aliases.find((a) => tagKey(a.text) === key);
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
        const key = tagKey(text);
        if (
          key === tagKey(p.title) ||
          p.aliases.some((a) => a !== found && tagKey(a.text) === key)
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
    wikiProfileShare: ({ op_id, profile_id, story_id }) =>
      write(op_id, () => {
        requireStory(story_id);
        const p = editable(profile_id);
        if (!p.shared) fail("input.invalid");
        if (isUsing(p.id, story_id)) return {};
        if (p.archived) fail("conflict.state");
        share(p.id, story_id);
        return {};
      }),
    wikiProfileUnshare: ({ op_id, profile_id, story_id }) =>
      write(op_id, () => {
        requireStory(story_id);
        const p = editable(profile_id);
        if (isUsing(p.id, story_id) && useCount(p.id, story_id) > 0)
          fail("conflict.state");
        unshare(p.id, story_id);
        return {};
      }),
    wikiProfileCopy: ({ op_id, profile_id, story_id, take_over }) => {
      // Gửi lại thì lõi nhận ra bản đã tạo và không dựng lại báo cáo.
      const replayed = book().some((p) => p.id === op_id);
      return write(op_id, () => {
        requireStory(story_id);
        const p = editable(profile_id);
        if (p.scope_id === story_id) fail("input.invalid");
        if (take_over && !p.shared) fail("input.invalid");
        if (p.archived) fail("conflict.state");
        const omitted = new Map<string, string>();
        const copy = structuredClone(p);
        const fields = copy.sections.flatMap((section) => section.fields);
        for (const { value } of fields) {
          if (value?.kind !== "ref") continue;
          value.targets = value.targets.filter((target) => {
            if (target.id === p.id) {
              target.id = op_id;
              return true;
            }
            const found = book().find((o) => o.id === target.id);
            const [own, ...more] = found?.shared
              ? ownCopies(found.id, story_id)
              : [];
            if (own && more.length === 0) {
              target.id = own.id;
              target.title = own.title;
              return true;
            }
            if (!own && found && inScope(found, story_id)) return true;
            omitted.set(target.id, target.title ?? "");
            return false;
          });
        }
        copy.aliases = copy.aliases.map((a) => ({
          ...a,
          id: crypto.randomUUID(),
        }));
        Object.assign(copy, {
          id: op_id,
          scope_id: story_id,
          shared: false,
          redirected_from: null,
          copied_from: { id: p.id, title: p.title },
          // Lõi chỉ chép tag của chính hồ sơ, không chép tag của hồ sơ đã gộp vào nó; tên theo tag sẵn có ở nơi nhận.
          tags: copy.tags
            .filter(({ merged }) => !merged)
            .map(({ name }) => ({
              name: storedTag(story_id, name),
              merged: false,
            }))
            .sort((a, b) => byFoldedName(a.name, b.name)),
        });
        finish(copy);
        book().push(copy);
        const moved = take_over ? takingOver.takeOver(p, copy, story_id) : null;
        return {
          profile_id: op_id,
          omitted_refs: [...omitted].map(([id, title]) => ({ id, title })),
          omitted_fields: [],
          moved,
          replayed: false,
        };
      }).then((res) =>
        replayed
          ? {
              ...res,
              omitted_refs: [],
              omitted_fields: [],
              moved: null,
              replayed,
            }
          : res,
      );
    },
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

  const renaming = sampleWikiRename({
    state,
    docs: host.textDocs,
    active,
    finish,
    read,
    write,
    fail,
  });

  return {
    commands: {
      ...commands,
      ...fields,
      ...merging,
      ...renaming,
      ...takingOver.commands,
    },
    get(id: string) {
      const old = book().find((p) => p.redirected_from?.id === id);
      if (old) {
        const current = book().find((p) => p.id === old.id && kept(p));
        return {
          ...complete(current ?? old),
          redirected_from: old.redirected_from,
        };
      }
      const target = redirects.get(id);
      const found = book().find((p) => p.id === (target ?? id));
      if (!found) return;
      return target
        ? {
            ...complete(found),
            redirected_from: {
              id,
              title: book().find((p) => p.id === id)?.title ?? null,
            },
          }
        : complete(found);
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
              tags,
            }) => ({
              id,
              title,
              summary,
              updated_utc_ms,
              scope_id,
              shared,
              types: type_codes,
              other_names,
              tags: tags.map(({ name }) => name),
              story_title: shared
                ? null
                : (stories.find((s) => s.story_id === scope_id)?.title ?? null),
            }),
          ),
        ...(after
          ? {}
          : {
              types: catalog.size ? [...catalog.values()] : sampleBuiltinTypes,
              total: rows.length,
            }),
        ...(end < rows.length ? { next: String(end) } : {}),
      };
    },
  };
}
