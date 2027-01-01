// Cây kỹ năng của tab Quan hệ (phiếu P-E64), tên trường theo `m03_rel/skills/read_model.rs`. Trạng thái và điều kiện còn
// thiếu là phần tính sẵn.
import { layered, type Layout } from "./layers";
import type { Bound } from "./relations";

export interface SkillNode {
  readonly node_id: string;
  readonly name: string;
  readonly requires: readonly string[];
}

export interface SkillTree {
  readonly tree_id: string;
  readonly name: string;
  readonly nodes: readonly SkillNode[];
}

export interface SkillLearned {
  readonly learn_id: string;
  readonly node_id: string;
  readonly learner_id: string;
  readonly lost: boolean;
  readonly from: Bound;
}

export interface SkillAt {
  readonly node_id: string;
  readonly state: "not_learned" | "learned" | "lost";
  // Tính tại mốc học khi đang có, tại mốc xem khi chưa học.
  readonly missing: readonly string[];
}

export interface SkillTable {
  readonly trees: readonly SkillTree[];
  readonly history: readonly SkillLearned[];
  // Người học → ID Chương hoặc cảnh → trạng thái.
  readonly at: ReadonlyMap<string, ReadonlyMap<string, readonly SkillAt[]>>;
  // Của người chưa học gì.
  readonly untouched: readonly SkillAt[];
}

export type SkillMark = "ready" | "short" | "learned" | "early" | "lost";

export function skillsAt(
  table: SkillTable,
  learnerId: string,
  moment: string,
): ReadonlyMap<string, SkillAt> {
  const found = table.at.get(learnerId)?.get(moment) ?? table.untouched;
  return new Map(found.map((skill) => [skill.node_id, skill]));
}

export function skillMark({ state, missing }: SkillAt): SkillMark {
  if (state === "lost") return "lost";
  if (state === "learned") return missing.length > 0 ? "early" : "learned";
  return missing.length > 0 ? "short" : "ready";
}

// Tầng của một kỹ năng là chuỗi điều kiện dài nhất dẫn tới nó.
export function skillLayout({ nodes }: SkillTree): Layout {
  const byId = new Map(nodes.map((node) => [node.node_id, node]));
  const depths = new Map<string, number>();
  const depth = (id: string): number => {
    const known = depths.get(id);
    if (known !== undefined) return known;
    // Ghi trước để vòng lặp trong dữ liệu không làm phép đi treo.
    depths.set(id, 0);
    const above = (byId.get(id)?.requires ?? []).map(depth);
    const value = above.length > 0 ? Math.max(...above) + 1 : 0;
    depths.set(id, value);
    return value;
  };
  return layered(
    nodes.map(({ node_id }) => ({ id: node_id, layer: depth(node_id) })),
    nodes.flatMap(({ node_id, requires }) =>
      requires.map((from) => ({
        id: `${from}/${node_id}`,
        from,
        to: node_id,
        kind: "down" as const,
      })),
    ),
  );
}
