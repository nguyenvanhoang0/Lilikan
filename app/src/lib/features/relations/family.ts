// Cây gia đình của tab Quan hệ (phiếu P-E64): nút và cạnh lấy từ quan hệ đang có, xưng hô là phần tính sẵn của `Kin`.
import { layered, type Layout } from "./layers";
import {
  hasEnded,
  presenceAt,
  type Bound,
  type ProfileItem,
  type Relation,
  type RelationBoard,
  type RelationType,
} from "./relations";

// Xưng hô của `profile_id` nhìn từ `viewer_id`; mã theo `RelKinTerm` của `m03_rel/direct/family/types.rs`.
export interface Kin {
  readonly viewer_id: string;
  readonly profile_id: string;
  // Các từ còn có thể; rỗng khi bảng xưng hô không có từ.
  readonly terms: readonly string[];
  // Đường đi khi không có từ, từ người đó về phía người đang nhìn: `["father", "paternal_grandfather"]`.
  readonly path: readonly string[];
  readonly adopted: boolean;
  // Điều đang thiếu để còn một từ.
  readonly missing: "age" | "gender" | null;
  // Giới tính ghi được ngay tại đây, `null` là chưa ghi; không có trường này thì không hỏi.
  readonly gender?: Gender | null;
  readonly via: readonly string[];
}

export type Gender = "male" | "female";

export interface FamilyEdge {
  readonly relation: Relation;
  readonly type: RelationType;
  readonly kind: "parent" | "spouse";
  readonly former: boolean;
  readonly uncertain: boolean;
}

export interface FamilyMember {
  readonly profile: ProfileItem;
  // Đời theo đường ngắn nhất, người đang xem là 0, đời trên là số âm.
  readonly generation: number;
  // `null` khi xưng hô chưa tính cho cây đang vẽ.
  readonly kin: Kin | null;
}

export interface FamilyTree {
  readonly members: readonly FamilyMember[];
  readonly edges: readonly FamilyEdge[];
  readonly layout: Layout;
}

function familyEdges(board: RelationBoard, moment: Bound | null): FamilyEdge[] {
  return board.relations.flatMap((relation) => {
    const type = board.types.get(relation.type_id);
    const kind = type?.code;
    if (!type || (kind !== "parent" && kind !== "spouse")) return [];
    const presence = presenceAt(board.chapters, relation.spans, moment);
    const former = hasEnded(board.chapters, relation.spans, moment);
    if (presence === "absent" && !former) return [];
    return [
      { relation, type, kind, former, uncertain: presence === "uncertain" },
    ];
  });
}

export function familyTree(
  board: RelationBoard,
  profileId: string,
  moment: Bound | null,
): FamilyTree {
  const edges = familyEdges(board, moment);
  const near = new Map<string, { id: string; step: number }[]>();
  const link = (from: string, id: string, step: number) =>
    near.set(from, [...(near.get(from) ?? []), { id, step }]);
  for (const { relation, kind } of edges) {
    const step = kind === "parent" ? 1 : 0;
    link(relation.source_id, relation.target_id, step);
    link(relation.target_id, relation.source_id, -step);
  }
  const generations = new Map([[profileId, 0]]);
  // `Map` duyệt cả khóa thêm trong lúc duyệt, nên đây là hàng đợi theo chiều rộng.
  for (const [from, generation] of generations)
    for (const { id, step } of near.get(from) ?? [])
      if (!generations.has(id)) generations.set(id, generation + step);

  const kept = edges.filter(({ relation }) =>
    generations.has(relation.source_id),
  );
  const drawn = new Set(kept.map(({ relation }) => relation.relation_id));
  const members = [...generations].flatMap(([id, generation]) => {
    const profile = board.profiles.get(id);
    const kin = board.kin.find(
      ({ viewer_id, profile_id, via }) =>
        viewer_id === profileId &&
        profile_id === id &&
        via.every((relationId) => drawn.has(relationId)),
    );
    return profile ? [{ profile, generation, kin: kin ?? null }] : [];
  });
  return {
    members,
    edges: kept,
    layout: layered(
      members.map(({ profile, generation }) => ({
        id: profile.profile_id,
        layer: generation,
      })),
      kept.map(({ relation, kind }) => ({
        id: relation.relation_id,
        from: relation.source_id,
        to: relation.target_id,
        kind: kind === "parent" ? "down" : "side",
      })),
    ),
  };
}
