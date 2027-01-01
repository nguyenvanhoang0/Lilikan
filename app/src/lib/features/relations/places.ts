// Cây nơi chốn và ai ở đó (phiếu P-E64), dựng từ quan hệ «nằm trong», «đang ở», «đặt tại» đang có.
import {
  presenceAt,
  type Bound,
  type ProfileItem,
  type Relation,
  type RelationBoard,
} from "./relations";

export interface PlaceLink {
  readonly profile: ProfileItem;
  readonly relation: Relation;
  readonly uncertain: boolean;
}

export interface PlaceNode {
  readonly profile: ProfileItem;
  readonly depth: number;
  // Cạnh «nằm trong» dẫn lên nơi chứa; `null` ở gốc.
  readonly inside: PlaceLink | null;
  readonly here: readonly PlaceLink[];
}

export function placeTree(
  board: RelationBoard,
  moment: Bound | null,
): PlaceNode[] {
  // Mỗi cạnh ghi ở hồ sơ đích: nơi chứa có các nơi con, nơi ở có người đang ở.
  const inside = new Map<string, PlaceLink[]>();
  const here = new Map<string, PlaceLink[]>();
  const nested = new Set<string>();
  for (const relation of board.relations) {
    const code = board.types.get(relation.type_id)?.code ?? "";
    const links =
      code === "inside"
        ? inside
        : code === "stay" || code === "located"
          ? here
          : null;
    const profile = board.profiles.get(relation.source_id);
    const presence = presenceAt(board.chapters, relation.spans, moment);
    if (!links || !profile || presence === "absent") continue;
    links.set(relation.target_id, [
      ...(links.get(relation.target_id) ?? []),
      { profile, relation, uncertain: presence === "uncertain" },
    ]);
    if (code === "inside") nested.add(relation.source_id);
  }
  const seen = new Set<string>();
  const walk = (
    profile: ProfileItem,
    depth: number,
    link: PlaceLink | null,
  ): PlaceNode[] => {
    if (seen.has(profile.profile_id)) return [];
    seen.add(profile.profile_id);
    return [
      {
        profile,
        depth,
        inside: link,
        here: here.get(profile.profile_id) ?? [],
      },
      ...(inside.get(profile.profile_id) ?? []).flatMap((child) =>
        walk(child.profile, depth + 1, child),
      ),
    ];
  };
  return [...board.profiles.values()]
    .filter(
      ({ profile_id, type_code }) =>
        type_code === "place" && !nested.has(profile_id),
    )
    .flatMap((profile) => walk(profile, 0, null));
}
