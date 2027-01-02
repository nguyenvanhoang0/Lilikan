// Đổi tên hồ sơ có thay chữ trong bản văn trên cầu mẫu, cùng kết quả nhìn thấy được với lõi (phiếu P-F21). Chỗ đã xác
// nhận do bộ thử cấp ở `wikiTextPlaces`, vì bộ mẫu không có liên kết trong bài; chữ thì đọc và ghi vào đúng bài mẫu.
import type { DocTarget } from "../types/gen/DocTarget";
import type { JsonValue } from "../types/gen/serde_json/JsonValue";
import type { WikiChangedDoc } from "../types/gen/WikiChangedDoc";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WikiRenameCasing } from "../types/gen/WikiRenameCasing";
import type { WikiRenameDoc } from "../types/gen/WikiRenameDoc";
import type { WikiRenamePlace } from "../types/gen/WikiRenamePlace";
import type { WikiRenameSkipped } from "../types/gen/WikiRenameSkipped";
import { tagKey } from "./tag-key";
import { recased } from "./recased";
import type { WritingCommands } from "./commands";

// Một chỗ trong một đoạn, tính theo Unicode scalar. `lost` là neo đã mất chỗ, `text` là chữ lúc còn gắn.
export interface SampleTextPlace extends DocTarget {
  profile_id: string;
  anchor_id: string;
  paragraph_id: string;
  start: number;
  end: number;
  lost?: string;
}

export interface SampleRename {
  profile_id: string;
  old_title: string;
  new_title: string;
  aliases: WikiProfileGetRes["aliases"];
  places: { anchor_id: string; old: string; new: string }[];
  undo_op?: string;
}

// Bài mẫu của một chỗ, do `sample-commands.ts` cấp.
export interface SampleTextDocs {
  // Thứ tự Chương trong Truyện rồi tới bản thảo; `null` khi bài không còn.
  readonly place: (
    target: DocTarget,
  ) => (WikiRenameDoc & { archived: boolean; main_text: string | null }) | null;
  readonly order: (target: DocTarget) => number;
  readonly read: (target: DocTarget) => {
    content: JsonValue;
    revision_id: string;
  };
  readonly write: (target: DocTarget, content: JsonValue) => string;
}

interface Host {
  readonly state: {
    wikiTextPlaces?: SampleTextPlace[];
    wikiRenames?: Record<string, SampleRename>;
  };
  readonly docs: SampleTextDocs | undefined;
  readonly active: (id: string) => WikiProfileGetRes;
  readonly finish: (profile: WikiProfileGetRes) => void;
  readonly read: <T>(run: () => T) => Promise<T>;
  readonly write: <T>(opId: string, run: () => T) => Promise<T>;
  readonly fail: typeof import("./sample-commands").fail;
}

type Commands = Pick<
  WritingCommands,
  "wikiProfileRename" | "wikiProfileRenamePreview" | "wikiProfileRenameUndo"
>;
type Node = {
  type?: string;
  text?: string;
  attrs?: { id?: string };
  content?: Node[];
};

const CONTEXT = 40;
const keyOf = ({ context_id, doc_id }: DocTarget) => `${context_id}/${doc_id}`;

const blockOf = (content: JsonValue, id: string) =>
  (content as Node).content?.find((node) => node.attrs?.id === id);
const lettersOf = (block: Node | undefined) =>
  Array.from(
    (block?.content ?? [])
      .map(({ type, text }) => (type === "hardBreak" ? "\n" : (text ?? "")))
      .join(""),
  );

// Như `Casing` của lõi.
function casingOf(text: string, name: string): WikiRenameCasing {
  const cased = (value: string) =>
    Array.from(value).filter((c) => c.toLowerCase() !== c.toUpperCase());
  const allUpper = (value: string) =>
    cased(value).length > 1 && cased(value).every((c) => c === c.toUpperCase());
  if (allUpper(text) && !allUpper(name)) return "all_upper";
  const first = Array.from(text).find((c) => /\p{L}/u.test(c));
  return first !== undefined && first !== first.toUpperCase()
    ? "lower"
    : "upper";
}

// Như `mentions` của lõi: tên đứng trọn từ, bỏ qua hoa thường và khoảng trắng thừa.
function mentions(text: string, name: string): boolean {
  const inWord = (c: string | undefined) =>
    c !== undefined && /[\p{L}\p{N}\p{M}]/u.test(c);
  const all = Array.from(tagKey(text));
  const wanted = Array.from(tagKey(name));
  return (
    wanted.length > 0 &&
    all.some(
      (_, at) =>
        wanted.every((c, index) => all[at + index] === c) &&
        !(inWord(wanted[0]) && inWord(all[at - 1])) &&
        !(inWord(wanted.at(-1)) && inWord(all[at + wanted.length])),
    )
  );
}

export function sampleWikiRename(host: Host): Commands {
  const { state, docs, fail } = host;
  const textPlaces = () => (state.wikiTextPlaces ??= []);
  const textOf = (place: SampleTextPlace): string =>
    lettersOf(blockOf(docs!.read(place).content, place.paragraph_id))
      .slice(place.start, place.end)
      .join("");

  function groups(profileId: string): [DocTarget, SampleTextPlace[]][] {
    const found = new Map<string, [DocTarget, SampleTextPlace[]]>();
    for (const place of textPlaces()) {
      if (!docs || place.profile_id !== profileId) continue;
      const { context_id, doc_id } = place;
      const group = found.get(keyOf(place)) ?? [{ context_id, doc_id }, []];
      group[1].push(place);
      found.set(keyOf(place), group);
    }
    return [...found.values()].sort(
      ([a], [b]) => docs!.order(a) - docs!.order(b),
    );
  }

  function preview(profileId: string, name: string) {
    const skipped: WikiRenameSkipped[] = [];
    const ready = groups(profileId).flatMap(([target, places]) => {
      const home = docs!.place(target);
      if (!home) return [];
      const { archived, main_text, ...doc } = home;
      const kept: WikiRenamePlace[] = [];
      for (const place of places) {
        const text = place.lost ?? textOf(place);
        const same = tagKey(text) === tagKey(name);
        const reason = !same
          ? ("other_name" as const)
          : archived
            ? ("archived" as const)
            : place.lost !== undefined
              ? ("lost" as const)
              : null;
        const { anchor_id } = place;
        // Bài ở Lưu trữ chỉ nêu chỗ ghi đúng tên cần thay, như lõi.
        if (reason !== null) {
          if (same || !archived) skipped.push({ anchor_id, doc, text, reason });
          continue;
        }
        const letters = lettersOf(
          blockOf(docs!.read(target).content, place.paragraph_id),
        );
        kept.push({
          anchor_id,
          text,
          before: letters
            .slice(Math.max(0, place.start - CONTEXT), place.start)
            .join(""),
          after: letters.slice(place.end, place.end + CONTEXT).join(""),
          casing: casingOf(text, name),
        });
      }
      if (kept.length === 0) return [];
      return [
        {
          doc,
          revision_id: docs!.read(target).revision_id,
          main_behind: main_text !== null && mentions(main_text, name),
          places: kept,
        },
      ];
    });
    return { replaced_name: name, docs: ready, skipped };
  }

  // Thay chữ trong một bài rồi dời mọi chỗ cùng đoạn theo chữ.
  function replace(
    target: DocTarget,
    texts: ReadonlyMap<string, string>,
  ): WikiChangedDoc {
    // Bài mẫu đổi tại chỗ khi ghi, nên lấy mốc trước đã.
    const { revision_id: previous_revision_id, content: before } =
      docs!.read(target);
    const content = structuredClone(before);
    const edits = textPlaces()
      .filter(({ anchor_id }) => texts.has(anchor_id))
      .map(({ anchor_id, paragraph_id, start, end }) => ({
        paragraph_id,
        start,
        end,
        text: texts.get(anchor_id) ?? "",
      }));
    for (const { paragraph_id, start, end, text } of [...edits].reverse()) {
      const block = blockOf(content, paragraph_id);
      let at = 0;
      for (const node of block?.content ?? []) {
        const letters = Array.from(node.text ?? "\n");
        if (start >= at && end <= at + letters.length && node.text) {
          letters.splice(start - at, end - start, text);
          node.text = letters.join("");
        }
        at += Array.from(node.text ?? "\n").length;
      }
    }
    const revision_id = docs!.write(target, content);
    for (const place of textPlaces()) {
      if (keyOf(place) !== keyOf(target)) continue;
      const move = (at: number) =>
        edits
          .filter(
            (edit) =>
              edit.paragraph_id === place.paragraph_id && edit.end <= at,
          )
          .reduce(
            (sum, { start, end, text }) =>
              sum + Array.from(text).length - (end - start),
            at,
          );
      [place.start, place.end] = [move(place.start), move(place.end)];
    }
    return {
      ...target,
      previous_revision_id,
      revision_id,
      edits,
    };
  }

  function renameTitle(
    p: WikiProfileGetRes,
    title: string,
    keepOld: boolean,
  ): void {
    if (p.title === title) return;
    const old = p.title;
    // Lõi so tên khi đổi tên bằng đúng chữ; bỏ tên cũ thì so như so tên khác.
    p.aliases = p.aliases.filter(
      ({ text }) => text !== title && (keepOld || tagKey(text) !== tagKey(old)),
    );
    if (keepOld && !p.aliases.some(({ text }) => text === old))
      p.aliases.push({
        id: crypto.randomUUID(),
        text: old,
        language_tag: "vi",
      });
    p.title = title;
  }

  return {
    wikiProfileRenamePreview: ({ profile_id, replaced_name }) =>
      host.read(() => {
        const p = host.active(profile_id);
        return preview(p.id, replaced_name ?? p.title);
      }),
    wikiProfileRename: ({
      op_id,
      profile_id,
      title,
      replaced_name,
      keep_old_name,
      places = [],
    }) =>
      host.write(op_id, () => {
        const p = host.active(profile_id);
        const name = replaced_name ?? p.title;
        if (places.length > 0 && (!title.trim() || /\p{Cc}/u.test(title)))
          fail("input.invalid");
        const ready = preview(p.id, name).docs;
        // Kiểm đủ mọi bài trước khi ghi bài nào.
        const chosen = places.map(({ anchor_ids, expected_rev, ...target }) => {
          const found = ready.find(({ doc }) => keyOf(doc) === keyOf(target));
          const picked = (found?.places ?? []).filter(({ anchor_id }) =>
            anchor_ids.includes(anchor_id),
          );
          if (
            !found ||
            found.revision_id !== expected_rev ||
            picked.length !== anchor_ids.length
          )
            return fail("conflict.stale");
          return { found, picked, target };
        });
        if (p.title === title && chosen.length === 0)
          return { replaced: 0, docs: [], main_behind: [] };
        const log: SampleRename = {
          profile_id: p.id,
          old_title: p.title,
          new_title: title,
          aliases: structuredClone(p.aliases),
          places: [],
        };
        renameTitle(p, title, keep_old_name ?? true);
        const changed = chosen.map(({ picked, target }) => {
          const texts = new Map(
            picked.map(({ anchor_id, casing }) => [
              anchor_id,
              recased(title, casing),
            ]),
          );
          for (const { anchor_id, text } of picked)
            log.places.push({
              anchor_id,
              old: text,
              new: texts.get(anchor_id) ?? "",
            });
          return replace(target, texts);
        });
        (state.wikiRenames ??= {})[op_id] = log;
        host.finish(p);
        return {
          replaced: log.places.length,
          docs: changed,
          main_behind: chosen
            .filter(({ found }) => found.main_behind)
            .map(({ found }) => found.doc),
        };
      }),
    wikiProfileRenameUndo: ({ op_id, target_op_id }) =>
      host.write(op_id, () => {
        const log = state.wikiRenames?.[target_op_id];
        if (!log) return fail("notfound.object");
        const p = host.active(log.profile_id);
        const renamed = log.old_title !== log.new_title;
        if (log.undo_op || (renamed && p.title !== log.new_title))
          fail("conflict.state");
        const standing = log.places.flatMap((item) => {
          const place = textPlaces().find(
            ({ anchor_id }) => anchor_id === item.anchor_id,
          );
          const home = place && docs?.place(place);
          return place &&
            home?.archived === false &&
            place.lost === undefined &&
            place.profile_id === p.id &&
            textOf(place) === item.new
            ? [{ place, old: item.old }]
            : [];
        });
        if (renamed) {
          p.title = log.old_title;
          p.aliases = structuredClone(log.aliases);
        }
        const changed = groups(p.id).flatMap(([target]) => {
          const texts = new Map(
            standing
              .filter(({ place }) => keyOf(place) === keyOf(target))
              .map(({ place, old }) => [place.anchor_id, old]),
          );
          return texts.size ? [replace(target, texts)] : [];
        });
        log.undo_op = op_id;
        host.finish(p);
        return {
          restored: standing.length,
          kept: log.places.length - standing.length,
          docs: changed,
        };
      }),
  };
}
