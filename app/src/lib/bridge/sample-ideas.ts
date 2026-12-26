// Cầu mẫu P-B46 giữ ý trong cùng tab qua lần tải lại.
import type { WritingCommands } from "./commands";
import type { IdeaGetRes } from "../types/gen/IdeaGetRes";
import type { IdeaTag } from "../types/gen/IdeaTag";
import type { Story } from "../types/gen/Story";
import { foldVi } from "../text/fold-vi";

type Commands = Pick<
  WritingCommands,
  Extract<keyof WritingCommands, `idea${string}`>
>;
type RecordWithTime = IdeaGetRes & { updated: number };
type Data = { rows: RecordWithTime[]; tags: Record<string, IdeaTag[]> };
const key = "lilikan.ideas";
const normalize = (s: string) =>
  s.normalize("NFC").trim().replace(/\s+/gu, " ").toLowerCase();

export function sampleIdeas(
  storage: Storage,
  library: string,
  stories: () => Story[],
  fail: typeof import("./sample-commands").fail,
): Commands {
  const raw = storage.getItem(key);
  const data: Data = raw ? (JSON.parse(raw) as Data) : { rows: [], tags: {} };
  const find = (id: string) =>
    data.rows.find((r) => r.idea.id === id) ?? fail("notfound.object");
  function save(row?: RecordWithTime) {
    if (row) row.updated = Date.now();
    storage.setItem(key, JSON.stringify(data));
    return {};
  }
  return {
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
      Promise.resolve().then(() => structuredClone(find(r.idea_id))),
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
        const scoped = data.rows.filter(
          ({ idea: i }) =>
            i.archived === r.archived &&
            (!r.scope_id || i.scope_id === r.scope_id) &&
            (i.scope_id === library || titles.has(i.scope_id)),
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
              (!r.use_code || r.use_code === "none") &&
              (!r.tag_id || tags.some((t) => t.id === r.tag_id)) &&
              (!r.tag_name ||
                tags.some(
                  (t) => normalize(t.name) === normalize(r.tag_name ?? ""),
                )) &&
              (!r.text ||
                foldVi(
                  [i.title, i.body, ...tags.map((t) => t.name)].join(" "),
                ).includes(foldVi(r.text))),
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
            source: "owned" as const,
            updated_utc_ms: updated,
          }));
        const last = items.at(-1);
        return {
          items,
          total: r.cursor ? null : rows.length,
          library_id: r.cursor ? null : library,
          tag_names: r.cursor ? null : [...names.values()],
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
