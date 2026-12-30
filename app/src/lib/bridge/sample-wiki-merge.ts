// Bốn lệnh gộp hồ sơ của cầu mẫu, cùng luật nhìn thấy được với lõi (phiếu P-G32, P-E30). Bộ mẫu không có quan hệ,
// mệnh đề hay liên kết thật, nên số chỗ dùng do bộ thử đặt ở `wikiUses`.
import { foldVi } from "../text/fold-vi";
import type { WikiMergeBlock } from "../types/gen/WikiMergeBlock";
import type { WikiMergeCounts } from "../types/gen/WikiMergeCounts";
import type { WikiMergePreviewRes } from "../types/gen/WikiMergePreviewRes";
import type { WikiOtherName } from "../types/gen/WikiOtherName";
import type { WikiProfileGetRes } from "../types/gen/WikiProfileGetRes";
import type { WritingCommands } from "./commands";

type Uses = Partial<WikiMergeCounts>;

export interface SampleWikiUses {
  // Theo ID hồ sơ; vắng là chưa dùng ở đâu.
  counts: Record<string, Uses>;
  // Cặp hồ sơ có quan hệ nối thẳng.
  related?: [string, string][];
  // Mã tính năng đang tắt.
  off?: string[];
}

export interface SampleWikiMerge {
  merge_id: string;
  source_id: string;
  destination_id: string;
  merged_utc_ms: number;
  moved: Uses;
  names: WikiOtherName[];
}

interface Host {
  readonly state: { wikiUses?: SampleWikiUses; wikiMerges?: SampleWikiMerge[] };
  readonly wikiOff: boolean;
  readonly profile: (id: string) => WikiProfileGetRes | undefined;
  // Hồ sơ đang giữ ID này, qua mọi lượt chuyển hướng.
  readonly head: (id: string) => string;
  readonly read: <T>(run: () => T) => Promise<T>;
  readonly write: <T>(opId: string, run: () => T) => Promise<T>;
  readonly fail: typeof import("./sample-commands").fail;
}

type Commands = Pick<
  WritingCommands,
  "wikiMergePreview" | "wikiMergeList" | "wikiProfileMerge" | "wikiMergeUndo"
>;

const NO_USES: WikiMergeCounts = {
  active_relations: 0,
  archived_relations: 0,
  self_relations: 0,
  rank_holdings: 0,
  learned_skills: 0,
  propositions: 0,
  facts: 0,
  text_places: 0,
  referring_fields: 0,
  bodies: 0,
  bodies_into_hidden: 0,
};

const words = (p: WikiProfileGetRes): string[] =>
  [p.title, ...p.other_names.map(({ text }) => text)]
    .flatMap((name) => foldVi(name).split(/[^\p{L}\p{N}]+/u))
    .filter((word) => word !== "");

export function sampleWikiMerge(host: Host): Commands {
  const { state, read, write, fail } = host;
  const merges = () => (state.wikiMerges ??= []);
  const uses = () => (state.wikiUses ??= { counts: {} });

  function survey(source: WikiProfileGetRes, kept: WikiProfileGetRes) {
    const { counts, related = [] } = uses();
    const hidden = kept.sections.filter((s) => s.hidden).map((s) => s.code);
    const bodies = source.sections.filter((s) => s.body);
    const pair = [source.id, kept.id];
    return {
      ...NO_USES,
      ...counts[source.id],
      self_relations: related.filter((ids) =>
        ids.every((id) => pair.includes(id)),
      ).length,
      bodies: bodies.length,
      bodies_into_hidden: bodies.filter(
        (s) => !s.hidden && hidden.includes(s.code),
      ).length,
    };
  }

  function side(p: WikiProfileGetRes, c: WikiMergeCounts) {
    return {
      fields: p.sections.reduce((sum, { fields }) => sum + fields.length, 0),
      links:
        c.active_relations +
        c.rank_holdings +
        c.learned_skills +
        c.propositions +
        c.facts +
        c.text_places +
        c.referring_fields,
    };
  }

  function blockOf(
    source: WikiProfileGetRes,
    kept: WikiProfileGetRes,
  ): WikiMergeBlock | null {
    if (source.scope_id !== kept.scope_id) return "other_scope";
    if (source.archived || kept.archived) return "archived";
    if (
      source.type_codes.length > 0 &&
      kept.type_codes.length > 0 &&
      !source.type_codes.some((code) => kept.type_codes.includes(code))
    )
      return "other_type";
    if (source.sections.some(({ body }) => body)) return "source_has_body";
    return null;
  }

  // Như lõi: chỉ nêu tính năng đang tắt mà vẫn có chỗ dùng.
  function offFeatures(c: WikiMergeCounts): string[] {
    const used: Record<string, number> = {
      "wiki.rel": c.active_relations + c.archived_relations,
      "wiki.stat": c.rank_holdings + c.learned_skills,
      "wiki.prop": c.propositions,
      "wiki.time": c.facts,
    };
    return (uses().off ?? []).filter((key) => (used[key] ?? 0) > 0);
  }

  function preview(sourceId: string, keptId: string): WikiMergePreviewRes {
    if (sourceId === keptId) fail("input.invalid");
    const source = host.profile(sourceId) ?? fail("notfound.object");
    const kept = host.profile(keptId) ?? fail("notfound.object");
    if (host.head(sourceId) !== sourceId || host.head(keptId) !== keptId)
      fail("conflict.state");
    if (host.wikiOff) fail("module.off");
    const counts = survey(source, kept);
    const from = side(source, counts);
    const others = words(kept);
    return {
      stamp: JSON.stringify([source, kept, counts, survey(kept, source)]),
      counts,
      off_features: offFeatures(counts),
      block_reason: blockOf(source, kept),
      source: from,
      destination: side(kept, survey(kept, source)),
      fields_left: from.fields,
      unrelated: counts.self_relations === 0,
      no_shared_word: !words(source).some((word) => others.includes(word)),
    };
  }

  // Lượt phải hoàn tác trước: lượt đưa hồ sơ đích đi tiếp, rồi lượt mới nhất vào cùng đích.
  function blocker(merge: SampleWikiMerge): string | null {
    const onward = merges().find((m) => m.source_id === merge.destination_id);
    const latest = merges().findLast(
      (m) => m.destination_id === merge.destination_id,
    );
    const first = onward ?? latest;
    return first && first !== merge ? first.merge_id : null;
  }

  function add(id: string, moved: Uses, sign: 1 | -1): void {
    const { counts } = uses();
    const total: Uses = { ...counts[id] };
    for (const key of Object.keys(moved) as (keyof WikiMergeCounts)[])
      total[key] = (total[key] ?? 0) + sign * (moved[key] ?? 0);
    counts[id] = total;
  }

  return {
    wikiMergePreview: ({ source_id, destination_id }) =>
      read(() => preview(source_id, destination_id)),
    wikiMergeList: ({ profile_id }) =>
      read(() => {
        const head = host.head(profile_id);
        if (!host.profile(head)) fail("notfound.object");
        return {
          items: merges()
            .filter((m) => host.head(m.destination_id) === head)
            .reverse()
            .map((m) => ({
              merge_id: m.merge_id,
              source_id: m.source_id,
              source_title: host.profile(m.source_id)?.title ?? null,
              merged_utc_ms: m.merged_utc_ms,
              can_undo: blocker(m) === null,
              blocked_by_merge_id: blocker(m),
            })),
        };
      }),
    wikiProfileMerge: ({ op_id, source_id, destination_id, stamp }) =>
      write(op_id, () => {
        const seen = preview(source_id, destination_id);
        if (seen.stamp !== stamp) fail("conflict.stale");
        if (seen.block_reason) fail("conflict.state");
        const source = host.profile(source_id) ?? fail("notfound.object");
        const kept = host.profile(destination_id) ?? fail("notfound.object");
        const names = [
          source.title,
          ...source.other_names.map(({ text }) => text),
        ].map((text) => ({
          text,
          merged: true,
        }));
        const moved = uses().counts[source_id] ?? {};
        kept.other_names = [...kept.other_names, ...names];
        add(destination_id, moved, 1);
        delete uses().counts[source_id];
        merges().push({
          merge_id: op_id,
          source_id,
          destination_id,
          merged_utc_ms: Date.now(),
          moved,
          names,
        });
        return {
          merge_id: op_id,
          counts: seen.counts,
          off_features: seen.off_features,
          needs_review: [],
        };
      }),
    wikiMergeUndo: ({ op_id, merge_id }) =>
      write(op_id, () => {
        const merge = merges().find((m) => m.merge_id === merge_id);
        // Lượt đã hoàn tác: lõi không đổi gì.
        if (!merge) return {};
        const first = blocker(merge);
        if (first) fail("conflict.state", first);
        if (host.wikiOff) fail("module.off");
        state.wikiMerges = merges().filter((m) => m !== merge);
        const kept = host.profile(merge.destination_id);
        if (kept)
          kept.other_names = kept.other_names.filter(
            ({ text, merged }) =>
              !merged || !merge.names.some((name) => name.text === text),
          );
        add(merge.destination_id, merge.moved, -1);
        uses().counts[merge.source_id] = merge.moved;
        return {};
      }),
  };
}
