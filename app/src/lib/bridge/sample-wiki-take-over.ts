// Bản riêng nhận chỗ nối của hồ sơ Dùng chung trên cầu mẫu, cùng luật nhìn thấy được với lõi (phiếu P-G82).
// Bộ mẫu không có liên kết trong bài: số chỗ lấy từ `text_places` ở `wikiUses`, coi như đều của Truyện đích.
import type { WikiMergeCounts } from "../types/gen/WikiMergeCounts";
import type { WikiMovedUses } from "../types/gen/WikiMovedUses";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WritingCommands } from "./commands";
import { movedUsesTotal } from "../workspace/moved-uses";
import type { SampleWikiMerge, SampleWikiUses } from "./sample-wiki-merge";

export interface SampleTakeOver {
  // Bản riêng, cũng là lượt sao chép.
  id: string;
  shared_id: string;
  story_id: string;
  // Truyện có dùng bản chung trước lượt này.
  was_used: boolean;
  undo_op?: string;
}

interface Host {
  readonly state: {
    wikiUses?: SampleWikiUses;
    wikiMerges?: SampleWikiMerge[];
    wikiTakeOvers?: SampleTakeOver[];
  };
  readonly profiles: () => WikiProfileGetRes[];
  // Hồ sơ nhận lượt ghi, đi theo lượt gộp.
  readonly editable: (id: string) => WikiProfileGetRes;
  readonly requireStory: (id: string) => unknown;
  readonly isUsing: (id: string, story_id: string) => boolean;
  readonly share: (id: string, story_id: string) => void;
  readonly unshare: (id: string, story_id: string) => void;
  readonly read: <T>(run: () => T) => Promise<T>;
  readonly write: <T>(opId: string, run: () => T) => Promise<T>;
  readonly fail: typeof import("./sample-commands").fail;
}

type Commands = Pick<
  WritingCommands,
  "wikiProfileTakeOverPreview" | "wikiProfileTakeOverUndo"
>;

// Như lõi: những loại lượt gộp chuyển mà bản riêng có thể đang giữ.
const HELD: readonly (keyof WikiMergeCounts)[] = [
  "active_relations",
  "archived_relations",
  "rank_holdings",
  "learned_skills",
  "propositions",
  "facts",
];

export function sampleWikiTakeOver(host: Host) {
  const { state, read, write, fail } = host;
  const counts = () => (state.wikiUses ??= { counts: {} }).counts;
  const placesOf = (id: string) => state.wikiUses?.counts[id]?.text_places ?? 0;

  const skillsOf = (id: string) => state.wikiUses?.skill_nodes?.[id] ?? 0;

  // Trường của chính hồ sơ ở lại với nó.
  const fieldsPointingTo = (id: string, story_id: string) =>
    host
      .profiles()
      .filter((p) => p.scope_id === story_id && p.id !== id)
      .flatMap((p) => p.sections.flatMap((section) => section.fields))
      .flatMap(({ value }) => (value?.kind === "ref" ? value.targets : []))
      .filter((target) => target.id === id);

  const count = (id: string, story_id: string): WikiMovedUses => ({
    text_links: placesOf(id),
    attribute_refs: fieldsPointingTo(id, story_id).length,
    skill_nodes: skillsOf(id),
  });

  function move(
    from: WikiProfileGetRes,
    to: WikiProfileGetRes,
    story_id: string,
  ): WikiMovedUses {
    const moved = count(from.id, story_id);
    for (const target of fieldsPointingTo(from.id, story_id)) {
      target.id = to.id;
      target.title = to.title;
    }
    if (moved.text_links > 0) {
      const all = counts();
      const total = placesOf(to.id) + moved.text_links;
      all[to.id] = { ...all[to.id], text_places: total };
      all[from.id] = { ...all[from.id], text_places: 0 };
    }
    if (moved.skill_nodes > 0 && state.wikiUses)
      state.wikiUses.skill_nodes = {
        ...state.wikiUses.skill_nodes,
        [to.id]: skillsOf(to.id) + moved.skill_nodes,
        [from.id]: 0,
      };
    return moved;
  }

  // Gọi trong lượt sao chép, sau khi bản riêng đã vào sổ.
  function takeOver(
    shared: WikiProfileGetRes,
    own: WikiProfileGetRes,
    story_id: string,
  ): WikiMovedUses {
    const moved = move(shared, own, story_id);
    const was_used =
      host.isUsing(shared.id, story_id) || movedUsesTotal(moved) > 0;
    host.unshare(shared.id, story_id);
    (state.wikiTakeOvers ??= []).push({
      id: own.id,
      shared_id: shared.id,
      story_id,
      was_used,
    });
    return moved;
  }

  const commands: Commands = {
    wikiProfileTakeOverPreview: ({ profile_id, story_id }) =>
      read(() => {
        host.requireStory(story_id);
        const shared = host.editable(profile_id);
        if (!shared.shared) fail("input.invalid");
        if (shared.archived) fail("conflict.state");
        return count(shared.id, story_id);
      }),
    wikiProfileTakeOverUndo: ({ op_id, copy_op_id }) =>
      write(op_id, () => {
        const taken = state.wikiTakeOvers?.find(({ id }) => id === copy_op_id);
        if (!taken) return fail("conflict.state");
        if (taken.undo_op === op_id) return {};
        const own = host.editable(taken.id);
        const merged = state.wikiMerges?.some((m) =>
          [m.source_id, m.destination_id].includes(taken.id),
        );
        if (own.archived || merged) fail("conflict.state");
        const shared =
          host.profiles().find(({ id }) => id === taken.shared_id) ??
          fail("conflict.state");
        const origin = host.editable(shared.id);
        if (origin.archived) fail("conflict.state");
        if (
          HELD.some((kind) => (state.wikiUses?.counts[own.id]?.[kind] ?? 0) > 0)
        )
          fail("conflict.state");
        const uses = count(own.id, taken.story_id);
        if (taken.was_used) {
          move(own, origin, taken.story_id);
          host.share(origin.id, taken.story_id);
        } else if (movedUsesTotal(uses) > 0) fail("conflict.state");
        own.archived = true;
        taken.undo_op = op_id;
        return {};
      }),
  };
  return { commands, takeOver };
}
