// Cầu mẫu P-B46 giữ ý trong cùng tab qua lần tải lại.
import type { ContextId } from "../types/gen/ContextId";
import type { DocId } from "../types/gen/DocId";
import { newOpId, type WritingCommands } from "./commands";
import type { IdeaGetRes } from "../types/gen/IdeaGetRes";
import type { IdeaTag } from "../types/gen/IdeaTag";
import type { IdeaUseItem } from "../types/gen/IdeaUseItem";
import type { Story } from "../types/gen/Story";
import { hasEveryTerm, parseSearch, searchKeys } from "../text/search-terms";

type Commands = Pick<
  WritingCommands,
  Extract<keyof WritingCommands, `idea${string}`>
>;
// Nguồn bản sao và Truyện đang dùng tính lại mỗi lần đọc.
type RecordWithTime = Omit<IdeaGetRes, "copied_from" | "used_in"> & {
  updated: number;
};
// Lượt đã gỡ vẫn giữ để Hoàn tác, như lõi.
type SampleUse = {
  use_id: string;
  idea_id: string;
  target_id: string;
  use_code: string;
  created: number;
  detached: boolean;
};
type Data = {
  rows: RecordWithTime[];
  tags: Record<string, IdeaTag[]>;
  // Trống ở bản mẫu đã lưu trước P-E06.
  uses?: SampleUse[];
  // Trống ở bản mẫu đã lưu trước P-F12.
  shares?: { idea_id: string; story_id: string }[];
  origins?: Record<string, string>;
};
export type SampleUseTarget = Omit<
  IdeaUseItem,
  "use_id" | "target_id" | "use_code" | "created_utc_ms"
>;
// Chương và Doc chính của nó là một đích, như lõi (P-G75).
export interface SampleTargets {
  readonly find: (id: string) => SampleUseTarget | undefined;
  // Chương mà ID này là chính nó hoặc Doc chính của nó.
  readonly chapterOf: (id: string) => string | undefined;
  // Cảnh có phần văn đầu tiên ở Chương, theo thứ tự kể. Timeline tắt thì trống.
  readonly scenesOf: (
    chapterId: string,
  ) => readonly { readonly id: string; readonly title: string }[];
  // Phạm vi của ngữ cảnh, và Ý tưởng có đang bật ở đó; thiếu khi ngữ cảnh lạ.
  readonly scopeOf: (
    contextId: ContextId,
  ) => { readonly id: string; readonly enabled: boolean } | undefined;
  // Bản thảo mới có sẵn chữ ở ngữ cảnh gốc của phạm vi.
  readonly createDraft: (
    id: DocId,
    scopeId: string,
    title: string,
    lines: readonly string[],
  ) => ContextId;
}
export type SampleIdeas = Commands & {
  // Bản thảo vừa vào Truyện: Truyện dùng chung mọi ý Thư viện còn gắn với nó.
  readonly draftEntered: (docId: string, storyId: string) => void;
};
const key = "lilikan.ideas";
const normalize = (s: string) =>
  s.normalize("NFC").trim().replace(/\s+/gu, " ").toLowerCase();

export function sampleIdeas(
  storage: Storage,
  library: string,
  stories: () => Story[],
  targets: SampleTargets,
  fail: typeof import("./sample-commands").fail,
): SampleIdeas {
  const findTarget = targets.find;
  const targetOf = (id: string) => targets.chapterOf(id) ?? id;
  const raw = storage.getItem(key);
  const data: Data = raw ? (JSON.parse(raw) as Data) : { rows: [], tags: {} };
  const find = (id: string) =>
    data.rows.find((r) => r.idea.id === id) ?? fail("notfound.object");
  const uses = (data.uses ??= []);
  const linkedUses = (id: string) =>
    uses.filter((use) => use.idea_id === id && !use.detached);
  const findUse = (id: string) =>
    uses.find((use) => use.use_id === id) ?? fail("notfound.object");
  // Ý ở Lưu trữ không nhận lượt ghi nơi dùng.
  function writableIdea(id: string) {
    const row = find(id);
    if (row.idea.archived) fail("notfound.archived");
    return row;
  }
  const shares = (data.shares ??= []);
  const origins = (data.origins ??= {});
  const isShared = (idea_id: string, story_id: string) =>
    shares.some((s) => s.idea_id === idea_id && s.story_id === story_id);
  function share(idea_id: string, story_id: string) {
    if (!isShared(idea_id, story_id)) shares.push({ idea_id, story_id });
  }
  // Gắn hay lấy lại nơi dùng ở Truyện thì ý Thư viện được dùng chung ở đó, như lõi (P-M61).
  function shareWithTarget(idea_id: string, target_id: string) {
    const story_id = findTarget(target_id)?.story_id;
    if (story_id && find(idea_id).idea.scope_id === library)
      share(idea_id, story_id);
  }
  const titleOf = ({ title, body }: IdeaGetRes["idea"]) =>
    title || (body.split("\n")[0] ?? "");
  function saveUses(id: string) {
    const row = find(id);
    const count = (code: string) =>
      linkedUses(id).filter((use) => use.use_code === code).length;
    row.use_summary = {
      reference: count("reference"),
      planned: count("planned"),
      used: count("used"),
    };
    return save();
  }
  function findTag(scope_id: string, id: string) {
    return data.tags[scope_id]?.find((tag) => tag.id === id);
  }
  function save(row?: RecordWithTime) {
    if (row) row.updated = Date.now();
    storage.setItem(key, JSON.stringify(data));
    return {};
  }
  return {
    draftEntered(docId, storyId) {
      for (const { idea_id, target_id, detached } of uses)
        if (
          target_id === docId &&
          !detached &&
          find(idea_id).idea.scope_id === library
        )
          share(idea_id, storyId);
      save();
    },
    ideaCreate: (r) =>
      Promise.resolve().then(() => {
        if (!data.rows.some((row) => row.idea.id === r.op_id)) {
          const row = {
            idea: {
              id: r.op_id,
              scope_id: r.scope_id,
              title: r.title ?? "",
              body: r.body,
              revision_id: r.op_id,
              lifecycle_code: "new",
              archived: false,
            },
            tags: [],
            use_summary: { used: 0, planned: 0, reference: 0 },
            updated: Date.now(),
          };
          data.rows.unshift(row);
          save();
        }
        return { idea_id: r.op_id };
      }),
    ideaGet: (r) =>
      Promise.resolve().then(() => {
        const source = origins[r.idea_id];
        const row = data.rows.find(({ idea }) => idea.id === source);
        return {
          ...structuredClone(find(r.idea_id)),
          copied_from: source
            ? { id: source, title: row ? titleOf(row.idea) : "" }
            : null,
          used_in: stories()
            .filter((s) => isShared(r.idea_id, s.story_id))
            .map((s) => ({ id: s.story_id, title: s.title })),
        };
      }),
    ideaShare: (r) =>
      Promise.resolve().then(() => {
        if (find(r.idea_id).idea.scope_id !== library) fail("input.invalid");
        if (find(r.idea_id).idea.archived) fail("conflict.state");
        share(r.idea_id, r.story_id);
        return save();
      }),
    ideaUnshare: (r) =>
      Promise.resolve().then(() => {
        find(r.idea_id);
        const index = shares.findIndex(
          (s) => s.idea_id === r.idea_id && s.story_id === r.story_id,
        );
        if (index >= 0) shares.splice(index, 1);
        return save();
      }),
    ideaCopy: (r) =>
      Promise.resolve().then(() => {
        if (!data.rows.some((row) => row.idea.id === r.op_id)) {
          const source = structuredClone(find(r.idea_id));
          const own = (data.tags[r.scope_id] ??= []);
          const tags = source.tags.map((tag) => {
            const known = own.find(
              (t) => normalize(t.name) === normalize(tag.name),
            );
            if (known) return known;
            const added = { id: newOpId(), name: tag.name };
            own.push(added);
            return added;
          });
          Object.assign(source.idea, {
            id: r.op_id,
            scope_id: r.scope_id,
            revision_id: r.op_id,
            lifecycle_code: "new",
            archived: false,
          });
          data.rows.unshift({
            ...source,
            tags,
            use_summary: { used: 0, planned: 0, reference: 0 },
            updated: Date.now(),
          });
          origins[r.op_id] = r.idea_id;
          save();
        }
        return { idea_id: r.op_id };
      }),
    // Lượt dùng mang `op_id` là dấu nhận của lượt gửi lại, như lõi (phiếu P-F38).
    ideaDraftCreate: (r) =>
      Promise.resolve().then(() => {
        const { idea } = find(r.idea_id);
        const doc_id = r.op_id as unknown as DocId;
        const sent = uses.find((use) => use.use_id === r.op_id);
        if (sent) {
          const made = findTarget(doc_id);
          const scope = made?.story_id ?? library;
          return sent.idea_id === r.idea_id &&
            sent.target_id === doc_id &&
            made &&
            scope === r.scope_id
            ? { context_id: made.context_id, doc_id, use_id: r.op_id }
            : fail("conflict.state");
        }
        if (r.scope_id !== idea.scope_id && !isShared(r.idea_id, r.scope_id))
          fail("input.invalid");
        if (idea.archived || !idea.revision_id || findTarget(doc_id))
          fail("conflict.state");
        const context_id = targets.createDraft(
          doc_id,
          r.scope_id,
          idea.title.trim(),
          idea.body.split("\n"),
        );
        uses.push({
          use_id: r.op_id,
          idea_id: r.idea_id,
          target_id: doc_id,
          use_code: "planned",
          created: Date.now(),
          detached: false,
        });
        saveUses(r.idea_id);
        return { context_id, doc_id, use_id: r.op_id };
      }),
    ideaUpdate: (r) =>
      Promise.resolve().then(() => {
        const row = find(r.idea_id);
        if (row.idea.revision_id !== r.op_id) {
          if (row.idea.revision_id !== r.expected_rev) fail("conflict.stale");
          if (row.idea.title !== r.expected_title) fail("conflict.state");
          if (!r.body.trim()) fail("input.invalid");
          Object.assign(row.idea, {
            body: r.body,
            revision_id: r.op_id,
            title: r.title ?? "",
          });
          save(row);
        }
        return { revision_id: r.op_id };
      }),
    ideaList: (r) =>
      Promise.resolve().then(() => {
        const titles = new Map<string, string>(
          stories().map((s) => [s.story_id, s.title]),
        );
        const target = r.target_id && targetOf(r.target_id);
        const chapter = r.target_id && targets.chapterOf(r.target_id);
        const scenes = chapter ? targets.scenesOf(chapter) : [];
        // Lượt dùng ở đích đang lọc, kể cả ở cảnh của Chương.
        const isHere = (id: string) =>
          targetOf(id) === target || scenes.some((s) => s.id === id);
        // Ý gắn thẳng vào đích thì không nêu cảnh; gắn nhiều cảnh thì nêu cảnh kể trước.
        const viaScene = (id: string) => {
          const linked = linkedUses(id).map((u) => targetOf(u.target_id));
          if (target && linked.includes(target)) return {};
          const scene = scenes.find((s) => linked.includes(s.id));
          return scene ? { via_scene_title: scene.title } : {};
        };
        const search = r.text?.trim() ? parseSearch(r.text) : null;
        // «Chưa sử dụng» chỉ xét nơi dùng ở đích hoặc Truyện đang đứng; ở Thư viện thì xét mọi nơi.
        const inStory = !!r.scope_id && r.scope_id !== library;
        const usedHere = (id: string) =>
          linkedUses(id).some(
            (u) =>
              u.use_code === "used" &&
              (r.target_id
                ? isHere(u.target_id)
                : !inStory || findTarget(u.target_id)?.story_id === r.scope_id),
          );
        const scoped = data.rows.filter(
          ({ idea: i }) =>
            i.archived === r.archived &&
            (!r.scope_id ||
              i.scope_id === r.scope_id ||
              isShared(i.id, r.scope_id)) &&
            (i.scope_id === library || titles.has(i.scope_id)) &&
            // Có đích thì loại dùng xét trên đúng đích đó, như lõi.
            (!r.target_id ||
              linkedUses(i.id).some(
                (u) =>
                  isHere(u.target_id) &&
                  (!r.use_code ||
                    r.use_code === "unused" ||
                    u.use_code === r.use_code),
              )) &&
            (r.use_code !== "unused" || !usedHere(i.id)),
        );
        const names = new Map(
          scoped.flatMap((row) =>
            row.tags.map((tag) => [normalize(tag.name), tag.name] as const),
          ),
        );
        const rows = scoped
          .filter(
            ({ idea: i, tags }) =>
              (!r.lifecycle_code || i.lifecycle_code === r.lifecycle_code) &&
              (!r.use_code ||
                r.use_code === "unused" ||
                !!r.target_id ||
                (r.use_code === "none"
                  ? !linkedUses(i.id).length
                  : linkedUses(i.id).some((u) => u.use_code === r.use_code))) &&
              (!r.tag_id || tags.some((t) => t.id === r.tag_id)) &&
              (!r.tag_name ||
                tags.some(
                  (t) => normalize(t.name) === normalize(r.tag_name ?? ""),
                )) &&
              (!search ||
                hasEveryTerm(
                  search,
                  searchKeys(
                    [
                      i.title,
                      ...tags.map((t) => t.name),
                      ...i.body.split("\n"),
                    ],
                    search.plain,
                  ),
                )),
          )
          .sort(
            (a, b) =>
              b.updated - a.updated || b.idea.id.localeCompare(a.idea.id),
          );
        const start = r.cursor
          ? rows.findIndex((row) => row.idea.id === r.cursor?.id) + 1
          : 0;
        const items = rows
          .slice(start, start + r.limit)
          .map(({ idea: i, tags, use_summary, updated }) => ({
            id: i.id,
            scope_id: i.scope_id,
            story_title: titles.get(i.scope_id) ?? null,
            display_title: i.title || i.body.split("\n")[0] || "",
            lifecycle_code: i.lifecycle_code,
            excerpt: Array.from(i.body).slice(0, 200).join(""),
            tags: structuredClone(tags),
            use_summary,
            source:
              r.scope_id && i.scope_id !== r.scope_id
                ? ("shared" as const)
                : ("owned" as const),
            updated_utc_ms: updated,
            ...viaScene(i.id),
          }));
        const last = items.at(-1);
        return {
          items,
          total: r.cursor ? null : rows.length,
          library_id: r.cursor ? null : library,
          tag_names: r.cursor ? null : [...names.values()],
          index_updating: false,
          next:
            last && start + items.length < rows.length
              ? { id: last.id, updated_utc_ms: last.updated_utc_ms }
              : null,
        };
      }),
    ideaTagList: (r) =>
      Promise.resolve().then(() => ({
        tags: structuredClone(data.tags[r.scope_id] ?? []),
      })),
    ideaTagCreate: (r) =>
      Promise.resolve().then(() => {
        const tags = (data.tags[r.scope_id] ??= []);
        const existing = tags.find(
          (t) => normalize(t.name) === normalize(r.name),
        );
        if (existing) return { tag: existing };
        const tag = { id: r.op_id, name: r.name };
        tags.push(tag);
        save();
        return { tag };
      }),
    ideaTagLink: (r) =>
      Promise.resolve().then(() => {
        const row = find(r.idea_id);
        const tag =
          data.tags[row.idea.scope_id]?.find((t) => t.id === r.tag_id) ??
          fail("notfound.object");
        row.tags = row.tags.filter((t) => t.id !== tag.id);
        if (r.linked) row.tags.push(tag);
        return save(row);
      }),
    ideaTagRename: (r) =>
      Promise.resolve().then(() => {
        const tag = findTag(r.scope_id, r.tag_id) ?? fail("notfound.object");
        const name = normalize(r.name);
        if (!name) fail("input.invalid");
        if (
          data.tags[r.scope_id]?.some(
            (other) => other.id !== tag.id && normalize(other.name) === name,
          )
        )
          fail("conflict.state");
        tag.name = r.name;
        for (const row of data.rows)
          for (const linked of row.tags)
            if (linked.id === tag.id) linked.name = r.name;
        save();
        return { tag: { ...tag } };
      }),
    ideaTagRemove: (r) =>
      Promise.resolve().then(() => {
        const kept = (tag: IdeaTag) => tag.id !== r.tag_id;
        data.tags[r.scope_id] = (data.tags[r.scope_id] ?? []).filter(kept);
        for (const row of data.rows) row.tags = row.tags.filter(kept);
        return save();
      }),
    ideaUseList: (r) =>
      Promise.resolve().then(() => {
        find(r.idea_id);
        return {
          uses: linkedUses(r.idea_id)
            .sort((a, b) => a.created - b.created)
            .map(({ use_id, target_id, use_code, created }) => ({
              ...(findTarget(targetOf(target_id)) ?? fail("notfound.object")),
              use_id,
              target_id: targetOf(target_id),
              use_code,
              created_utc_ms: created,
            })),
        };
      }),
    ideaSceneCounts: (r) =>
      Promise.resolve().then(() => {
        const scope = targets.scopeOf(r.context_id) ?? fail("notfound.object");
        if (!scope.enabled) return { scenes: [] };
        // Ý của từng cảnh; một lượt Đã dùng ở cảnh là ý đó không còn để dành.
        const kept = new Map<string, Set<string>>();
        const linked = uses.filter((use) => !use.detached);
        for (const { idea_id, target_id } of linked) {
          const target = findTarget(target_id);
          const { idea } = find(idea_id);
          if (
            target?.target_kind === "tl_scene" &&
            target.context_id === r.context_id &&
            (!r.scene_ids || r.scene_ids.includes(target_id)) &&
            !idea.archived &&
            (idea.scope_id === scope.id || isShared(idea_id, scope.id)) &&
            !linked.some(
              (use) =>
                use.idea_id === idea_id &&
                use.target_id === target_id &&
                use.use_code === "used",
            )
          )
            kept.set(
              target_id,
              (kept.get(target_id) ?? new Set()).add(idea_id),
            );
        }
        return {
          scenes: [...kept].map(([scene_id, ideas]) => ({
            scene_id,
            count: ideas.size,
          })),
        };
      }),
    ideaUseAttach: (r) =>
      Promise.resolve().then(() => {
        writableIdea(r.idea_id);
        if (!findTarget(r.target_id)) fail("input.invalid");
        shareWithTarget(r.idea_id, r.target_id);
        const known = linkedUses(r.idea_id).find(
          (use) => targetOf(use.target_id) === targetOf(r.target_id),
        );
        if (known)
          return { use_id: known.use_id, created: known.use_id === r.op_id };
        uses.push({
          use_id: r.op_id,
          idea_id: r.idea_id,
          target_id: r.target_id,
          use_code: "reference",
          created: Date.now(),
          detached: false,
        });
        saveUses(r.idea_id);
        return { use_id: r.op_id, created: true };
      }),
    ideaUseSet: (r) =>
      Promise.resolve().then(() => {
        const use = findUse(r.use_id);
        writableIdea(use.idea_id);
        use.use_code = r.use_code;
        return saveUses(use.idea_id);
      }),
    ideaUseDetach: (r) =>
      Promise.resolve().then(() => {
        const use = findUse(r.use_id);
        writableIdea(use.idea_id);
        use.detached = true;
        return saveUses(use.idea_id);
      }),
    ideaUseRestore: (r) =>
      Promise.resolve().then(() => {
        const use = findUse(r.use_id);
        writableIdea(use.idea_id);
        if (
          use.detached &&
          linkedUses(use.idea_id).some(
            (u) => targetOf(u.target_id) === targetOf(use.target_id),
          )
        )
          fail("conflict.state");
        use.detached = false;
        shareWithTarget(use.idea_id, use.target_id);
        return saveUses(use.idea_id);
      }),
    ideaLifecycleSet: (r) =>
      Promise.resolve().then(() => {
        const row = find(r.idea_id);
        row.idea.lifecycle_code = r.lifecycle_code;
        return save(row);
      }),
    ideaArchive: (r) =>
      Promise.resolve().then(() => {
        const row = find(r.idea_id);
        row.idea.archived = true;
        return save(row);
      }),
    ideaRestore: (r) =>
      Promise.resolve().then(() => {
        const row = find(r.idea_id);
        row.idea.archived = false;
        return save(row);
      }),
  };
}
