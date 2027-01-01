// Thang bậc và cây kỹ năng của bộ mẫu (phiếu P-E64). Bậc, trạng thái và điều kiện còn thiếu ở từng mốc là phần tính sẵn,
// chép theo cách đọc của lõi.
import { SAMPLE_WORKSPACE } from "../../samples/workspace";
import type { RankAt, RankTable } from "./ranks";
import { chapterBound, type ChapterItem } from "./relations";
import type { SkillAt, SkillTable, SkillTree } from "./skills";

const MANY_SKILLS = 300;
const MANY_BRANCHES = 30;

const profileOf = (title: string) =>
  SAMPLE_WORKSPACE.wiki_profiles.find((profile) => profile.title === title)
    ?.profile_id ?? "";
const nodeOf = (name: string) =>
  SAMPLE_WORKSPACE.rel_skill_nodes.find((node) => node.name === name)
    ?.node_id ?? "";
const rankOf = (name: string) =>
  SAMPLE_WORKSPACE.rel_ranks.find((rank) => rank.name === name)?.rank_id ??
  null;

// Mọi thay đổi của bộ mẫu bắt đầu ở Chương, nên cảnh nhận kết quả của Chương chứa nó.
function byMoment<T>(
  chapters: readonly ChapterItem[],
  results: readonly T[],
): ReadonlyMap<string, T> {
  return new Map(
    chapters.flatMap(({ chapter_id, scenes }, index) => {
      const result = results[index];
      return result === undefined
        ? []
        : [chapter_id, ...scenes.map(({ scene_id }) => scene_id)].map(
            (key) => [key, result] as const,
          );
    }),
  );
}

export function sampleRanks(chapters: readonly ChapterItem[]): RankTable {
  const { rel_rank_systems, rel_ranks, rel_rank_holdings } = SAMPLE_WORKSPACE;
  const system_id = rel_rank_systems[0]?.system_id ?? "";
  const hold = (holder: string, rank: string | null): RankAt => ({
    system_id,
    holder_id: profileOf(holder),
    rank_id: rank === null ? null : rankOf(rank),
  });
  return {
    systems: rel_rank_systems.map((system) => ({
      system_id: system.system_id,
      name: system.name,
      applies_to: system.applies_to,
      ranks: rel_ranks
        .filter((rank) => rank.system_id === system.system_id)
        .sort((a, b) => a.sort - b.sort)
        .map(({ rank_id, name }) => ({ rank_id, name })),
    })),
    history: rel_rank_holdings.map((holding) => ({
      holding_id: holding.holding_id,
      system_id: holding.system_id,
      rank_id: holding.rank_id,
      holder_id: holding.holder_id,
      from: chapterBound(holding.from_chapter_id),
    })),
    at: byMoment(chapters, [
      [hold("Ông Sáu", "Lái cả")],
      [hold("Ông Sáu", null), hold("Hạnh", "Phụ chèo")],
    ]),
  };
}

function sampleTrees(): SkillTree[] {
  const { rel_skill_trees, rel_skill_nodes, rel_skill_prereqs } =
    SAMPLE_WORKSPACE;
  return rel_skill_trees.map(({ tree_id, name }) => ({
    tree_id,
    name,
    nodes: rel_skill_nodes
      .filter((node) => node.tree_id === tree_id)
      .sort((a, b) => a.sort - b.sort)
      .map((node) => ({
        node_id: node.node_id,
        name: node.name,
        requires: rel_skill_prereqs
          .filter(({ node_id }) => node_id === node.node_id)
          .map(({ requires_node_id }) => requires_node_id),
      })),
  }));
}

export function sampleSkills(chapters: readonly ChapterItem[]): SkillTable {
  const row = nodeOf("Chèo xuồng");
  const swim = nodeOf("Bơi");
  const water = nodeOf("Đọc con nước");
  const flood = nodeOf("Vượt nước lớn");
  const skill = (
    node_id: string,
    state: SkillAt["state"],
    ...missing: string[]
  ): SkillAt => ({ node_id, state, missing });
  return {
    trees: sampleTrees(),
    history: SAMPLE_WORKSPACE.rel_skill_learned.map((learned) => ({
      learn_id: learned.learn_id,
      node_id: learned.node_id,
      learner_id: learned.learner_id,
      lost: learned.lost === 1,
      from: chapterBound(learned.from_chapter_id),
    })),
    untouched: [
      skill(row, "not_learned"),
      skill(swim, "not_learned"),
      skill(water, "not_learned", row),
      skill(flood, "not_learned", water, swim),
    ],
    at: new Map([
      [
        profileOf("Hạnh"),
        byMoment(chapters, [
          [
            skill(row, "learned"),
            skill(swim, "not_learned"),
            skill(water, "not_learned"),
            skill(flood, "not_learned", water, swim),
          ],
          [
            skill(row, "learned"),
            skill(swim, "not_learned"),
            skill(water, "not_learned"),
            skill(flood, "learned", water, swim),
          ],
        ]),
      ],
      [
        profileOf("Ông Sáu"),
        byMoment(chapters, [
          [
            skill(row, "not_learned"),
            skill(swim, "not_learned"),
            skill(water, "learned", row),
            skill(flood, "not_learned", swim),
          ],
          [
            skill(row, "not_learned"),
            skill(swim, "not_learned"),
            skill(water, "lost", row),
            skill(flood, "not_learned", water, swim),
          ],
        ]),
      ],
    ]),
  };
}

// Cây của tình huống `many`: thêm kỹ năng cho đủ 300, xếp thành các nhánh dài.
export function manySkills(table: SkillTable): SkillTable {
  const [tree, ...rest] = table.trees;
  if (!tree) return table;
  const id = (index: number) => `sample-skill-${index + 1}`;
  const added = Array.from(
    { length: MANY_SKILLS - tree.nodes.length },
    (_, index) => ({
      node_id: id(index),
      name: `Nghề phụ ${index + 1}`,
      requires: index < MANY_BRANCHES ? [] : [id(index - MANY_BRANCHES)],
    }),
  );
  const states = added.map(({ node_id, requires }): SkillAt => ({
    node_id,
    state: "not_learned",
    missing: requires,
  }));
  return {
    ...table,
    trees: [{ ...tree, nodes: [...tree.nodes, ...added] }, ...rest],
    untouched: [...table.untouched, ...states],
    at: new Map(
      [...table.at].map(([learner, moments]) => [
        learner,
        new Map(
          [...moments].map(([key, skills]) => [key, [...skills, ...states]]),
        ),
      ]),
    ),
  };
}
