// Kiểu và phép đọc của tab Quan hệ (phiếu P-E37), tên trường theo `contracts/rel.rs` và `rel_type_list` của P-E36.
// Chưa có kiểu sinh từ lõi nên khai tại chỗ; phiếu nối lệnh P-E38 thay bằng `types/gen`.
import type { ViewState } from "../../shell/view-state";
import type { Kin } from "./family";
import type { RankTable } from "./ranks";
import type { SkillTable } from "./skills";

export type BoundMode = "chapter" | "scene" | "unknown" | "ongoing";

export interface Bound {
  readonly mode: BoundMode;
  readonly chapter_id: string | null;
  readonly scene_id: string | null;
}

// Biên cuối tính cả Chương hoặc cảnh được chỉ ra.
export interface Span {
  readonly id: string;
  readonly start: Bound;
  readonly end: Bound;
}

export interface RelationType {
  readonly type_id: string;
  readonly code: string | null;
  // Số họ ở đặc tả 30/11 §4.2.
  readonly family_no: number;
  readonly name: string;
  readonly inverse_name: string | null;
  readonly directed: boolean;
  // Thái độ: mỗi phía là một quan hệ riêng.
  readonly half_edge: boolean;
  readonly variants: readonly string[] | null;
  // Rỗng là nhận mọi loại hồ sơ.
  readonly from_types: readonly string[];
  readonly to_types: readonly string[];
}

export interface Relation {
  readonly relation_id: string;
  readonly type_id: string;
  readonly source_id: string;
  readonly target_id: string;
  readonly variant: string | null;
  // Rỗng là luôn có.
  readonly spans: readonly Span[];
}

export interface ProfileItem {
  readonly profile_id: string;
  readonly title: string;
  readonly type_code: string;
}

export interface SceneItem {
  readonly scene_id: string;
  readonly title: string;
}

export interface ChapterItem {
  readonly chapter_id: string;
  readonly title: string;
  readonly chapter_no: number | null;
  readonly scenes: readonly SceneItem[];
}

// Một lượt gỡ: quan hệ gốc và các thái độ gỡ kèm, lấy lại cùng nhau.
export interface RemovedRelation {
  readonly relation: Relation;
  readonly attitudes: readonly Relation[];
}

export interface RelationBoard {
  readonly story: string;
  readonly chapters: readonly ChapterItem[];
  readonly profiles: ReadonlyMap<string, ProfileItem>;
  readonly types: ReadonlyMap<string, RelationType>;
  readonly removed_type_ids: ReadonlySet<string>;
  // Theo thứ tự tạo.
  readonly relations: readonly Relation[];
  readonly removed: readonly RemovedRelation[];
  // Ba phần tính sẵn: xưng hô, bậc và kỹ năng. Màn chỉ đọc, không tự suy.
  readonly kin: readonly Kin[];
  readonly ranks: RankTable;
  readonly skills: SkillTable;
}

export type RelationDraft = Omit<Relation, "relation_id">;

// Lỗi chắc chắn sai do lõi trả, cùng ô và lý do như `invalid_fields` của M3.
export interface DraftIssue {
  readonly field: "type_id" | "target_id";
  readonly reason: "max_count_exceeded" | "cycle";
}

// Bảy loại A18 để ở Nâng cao. Quan hệ đã có thì loại nào cũng hiện.
const ADVANCED_CODES: readonly string[] = [
  "route",
  "identity",
  "command",
  "govern",
  "control",
  "loyal",
  "promise",
];

export function canWrite(state: ViewState): boolean {
  return !["read_only", "busy", "locked", "loading", "off"].includes(state);
}

export function involves(relation: Relation, profileId: string): boolean {
  return relation.source_id === profileId || relation.target_id === profileId;
}

export function otherId(relation: Relation, profileId: string): string {
  return relation.source_id === profileId
    ? relation.target_id
    : relation.source_id;
}

// --- Mốc ---

export const ALWAYS = "always";

export function chapterBound(chapter_id: string): Bound {
  return { mode: "chapter", chapter_id, scene_id: null };
}

export function sceneBound(scene_id: string): Bound {
  return { mode: "scene", chapter_id: null, scene_id };
}

export function openBound(mode: "unknown" | "ongoing"): Bound {
  return { mode, chapter_id: null, scene_id: null };
}

// Giá trị của ô chọn; ID là UUID nên không trùng hai mã biên mở.
export function boundKey(bound: Bound): string {
  return bound.chapter_id ?? bound.scene_id ?? bound.mode;
}

export function boundFromKey(board: RelationBoard, key: string): Bound {
  if (key === "unknown" || key === "ongoing") return openBound(key);
  return board.chapters.some(({ chapter_id }) => chapter_id === key)
    ? chapterBound(key)
    : sceneBound(key);
}

// Mỗi cảnh chiếm một vị trí theo thứ tự ghi; Chương phủ các cảnh của nó, Chương chưa có cảnh chiếm một vị trí.
export function pointRange(
  chapters: readonly ChapterItem[],
  bound: Bound,
): readonly [number, number] | null {
  let next = 0;
  for (const { chapter_id, scenes } of chapters) {
    const size = Math.max(1, scenes.length);
    if (chapter_id === bound.chapter_id) return [next, next + size - 1];
    const scene = scenes.findIndex(
      ({ scene_id }) => scene_id === bound.scene_id,
    );
    if (scene >= 0) return [next + scene, next + scene];
    next += size;
  }
  return null;
}

export type Presence = "present" | "uncertain" | "absent";

// Ngoài một biên chưa rõ, hoặc biên trỏ tới mốc không còn, thì không kết luận được.
export function presenceAt(
  chapters: readonly ChapterItem[],
  spans: readonly Span[],
  moment: Bound | null,
): Presence {
  if (moment === null || spans.length === 0) return "present";
  const at = pointRange(chapters, moment);
  if (!at) return "present";
  const found = spans.map(({ start, end }): Presence => {
    const from = pointRange(chapters, start);
    const to = pointRange(chapters, end);
    if (from && from[0] > at[1]) return "absent";
    if (to && to[1] < at[0]) return "absent";
    // Chạm vào mốc đã biết của khoảng thì chắc chắn có, dù đầu kia chưa rõ.
    const touches = [from, to].some(
      (range) => range && range[0] <= at[1] && range[1] >= at[0],
    );
    const known = from !== null && (to !== null || end.mode === "ongoing");
    return touches || known ? "present" : "uncertain";
  });
  return (
    (["present", "uncertain"] as const).find((kind) => found.includes(kind)) ??
    "absent"
  );
}

// Đã hết trước mốc, khác với chưa tới mốc bắt đầu.
export function hasEnded(
  chapters: readonly ChapterItem[],
  spans: readonly Span[],
  moment: Bound | null,
): boolean {
  if (presenceAt(chapters, spans, moment) !== "absent" || !moment) return false;
  const at = pointRange(chapters, moment);
  return spans.some(({ end }) => {
    const to = pointRange(chapters, end);
    return at !== null && to !== null && to[1] < at[0];
  });
}

// Gia đình và nơi chốn xem theo Chương chứa cảnh đang chọn.
export function chapterMoment(
  chapters: readonly ChapterItem[],
  key: string,
): Bound | null {
  const chapter = chapters.find(
    ({ chapter_id, scenes }) =>
      chapter_id === key || scenes.some(({ scene_id }) => scene_id === key),
  );
  return chapter ? chapterBound(chapter.chapter_id) : null;
}

export function isReversed(
  chapters: readonly ChapterItem[],
  start: Bound,
  end: Bound,
): boolean {
  const from = pointRange(chapters, start);
  const to = pointRange(chapters, end);
  return from !== null && to !== null && to[1] < from[0];
}

// --- Cách xem ---

export const VIEWS = [
  "list",
  "map",
  "family",
  "ranks",
  "skills",
  "places",
] as const;
export type RelationView = (typeof VIEWS)[number];

const VIEWS_BY_TYPE: Readonly<Record<string, readonly RelationView[]>> = {
  character: VIEWS,
  creature: ["list", "map", "skills"],
  place: ["list", "map", "places"],
};

// Loại hồ sơ nào có hệ thang bậc áp cho thì có thêm cách xem Cấp bậc (MD-215).
export function viewsFor(
  { ranks }: Pick<RelationBoard, "ranks">,
  typeCode: string,
): RelationView[] {
  const own = VIEWS_BY_TYPE[typeCode] ?? ["list", "map"];
  const ranked = ranks.systems.some(
    ({ applies_to }) => applies_to === typeCode,
  );
  return VIEWS.filter(
    (view) => own.includes(view) || (view === "ranks" && ranked),
  );
}

// --- Danh sách ---

export interface RelationRow {
  readonly relation: Relation;
  readonly type: RelationType;
  readonly other: ProfileItem;
  // Tên nhìn từ hồ sơ đang mở: phía đích dùng tên ngược, không có thì tên xuôi như lõi.
  readonly label: string;
  // `true` khi câu đọc từ đầu kia sang vì loại không có tên ngược.
  readonly incoming: boolean;
  readonly presence: Presence;
}

export function rowsFor(
  board: RelationBoard,
  profileId: string,
  moment: Bound | null,
): RelationRow[] {
  return board.relations.flatMap((relation) => {
    if (!involves(relation, profileId)) return [];
    const type = board.types.get(relation.type_id);
    const other = board.profiles.get(otherId(relation, profileId));
    if (!type || !other) return [];
    const presence = presenceAt(board.chapters, relation.spans, moment);
    if (presence === "absent") return [];
    const reverse = type.directed && relation.target_id === profileId;
    return [
      {
        relation,
        type,
        other,
        label: (reverse && type.inverse_name) || type.name,
        incoming: reverse && type.inverse_name === null,
        presence,
      },
    ];
  });
}

// Thứ tự của bảng họ ở đặc tả 30/11 §4.2; họ 17 «Khác» cuối danh sách và không có tầng.
const TIERS = [
  { tier: "structure", families: [5, 10, 11, 12, 13, 1] },
  { tier: "social", families: [2, 3, 4, 6, 9, 8, 15] },
  { tier: "inner", families: [7, 14, 16] },
  { tier: null, families: [17] },
] as const;

export interface FamilyGroup {
  readonly family_no: number;
  readonly rows: readonly RelationRow[];
}

export interface TierGroup {
  readonly tier: "structure" | "social" | "inner" | null;
  readonly families: readonly FamilyGroup[];
}

// Trong một họ giữ thứ tự tạo.
export function groupByFamily(rows: readonly RelationRow[]): TierGroup[] {
  return TIERS.map(({ tier, families }) => ({
    tier,
    families: families
      .map((family_no) => ({
        family_no,
        rows: rows.filter(({ type }) => type.family_no === family_no),
      }))
      .filter((family) => family.rows.length > 0),
  })).filter(({ families }) => families.length > 0);
}

export function attitudesBetween(
  board: RelationBoard,
  relation: Relation,
): Relation[] {
  return board.relations.filter(
    (item) =>
      item.relation_id !== relation.relation_id &&
      board.types.get(item.type_id)?.half_edge &&
      involves(item, relation.source_id) &&
      involves(item, relation.target_id),
  );
}

// --- Hộp thêm ---

export type Side = "out" | "in";

export interface TypeChoice {
  readonly value: string;
  readonly label: string;
  readonly type: RelationType;
  // Chiều nhập được từ hồ sơ đang mở; hai chiều thì hỏi «Ai với ai» khi loại có hướng.
  readonly sides: readonly Side[];
}

function accepts(types: readonly string[], code: string): boolean {
  return types.length === 0 || types.includes(code);
}

export function typeChoices(
  board: RelationBoard,
  profile: ProfileItem,
): TypeChoice[] {
  return [...board.types.values()].flatMap((type) => {
    if (
      board.removed_type_ids.has(type.type_id) ||
      ADVANCED_CODES.includes(type.code ?? "")
    )
      return [];
    const sides: Side[] = [];
    if (accepts(type.from_types, profile.type_code)) sides.push("out");
    if (accepts(type.to_types, profile.type_code)) sides.push("in");
    if (sides.length === 0) return [];
    // Có tên ngược thì mỗi chiều là một mục riêng.
    if (type.directed && type.inverse_name)
      return sides.map((side) => ({
        value: `${type.type_id}/${side}`,
        label: side === "out" ? type.name : (type.inverse_name ?? type.name),
        type,
        sides: [side],
      }));
    return [{ value: type.type_id, label: type.name, type, sides }];
  });
}

export function sidesWith(
  { type, sides }: TypeChoice,
  other: ProfileItem,
): Side[] {
  return sides.filter((side) =>
    accepts(side === "out" ? type.to_types : type.from_types, other.type_code),
  );
}

export function otherEnds(
  board: RelationBoard,
  profile: ProfileItem,
  choice: TypeChoice,
): ProfileItem[] {
  return [...board.profiles.values()].filter(
    (item) =>
      item.profile_id !== profile.profile_id &&
      sidesWith(choice, item).length > 0,
  );
}
