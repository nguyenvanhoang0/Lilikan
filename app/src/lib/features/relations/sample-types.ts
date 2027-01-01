// Danh mục loại quan hệ của bản mẫu (phiếu P-E37), theo `m03_rel/catalog.rs`. `workspace.json` chỉ mang bảy loại đang
// dùng; các loại còn lại dựng ở đây để hộp thêm có đủ lựa chọn như Truyện thật.
import type { RelationType } from "./relations";

type Row = readonly [
  family_no: number,
  code: string,
  name: string,
  inverse: string | null,
  from: string,
  to: string,
];

const CHARACTER = "character";
const OWNERS = "character organization";

const DIRECTED: readonly Row[] = [
  [5, "mentor", "sư phụ của", "đệ tử của", CHARACTER, CHARACTER],
  [10, "craft", "chế tác", null, CHARACTER, "item"],
  [10, "found", "sáng lập", null, CHARACTER, "organization"],
  [10, "origin", "xuất thân từ", null, CHARACTER, "place"],
  [11, "located", "đặt tại", null, "organization", "place"],
  [3, "protect", "bảo hộ", null, CHARACTER, CHARACTER],
  [4, "command", "chỉ huy trực tiếp", "dưới quyền", CHARACTER, CHARACTER],
  [4, "govern", "cai quản", "thuộc quyền", "organization", "place"],
  [4, "control", "khống chế ngầm", null, CHARACTER, CHARACTER],
  [6, "member", "thành viên của", null, CHARACTER, "organization"],
  [6, "loyal", "trung thành với", null, CHARACTER, CHARACTER],
  [9, "own", "sở hữu", null, OWNERS, "item"],
  [15, "promise", "hứa / thề với", null, "", ""],
];

const UNDIRECTED: readonly Row[] = [
  [5, "sworn", "kết nghĩa", null, CHARACTER, CHARACTER],
  [11, "adjacent", "giáp", null, "place", "place"],
  [11, "route", "đường đi tới", null, "place", "place"],
  [13, "identity", "là một với", null, CHARACTER, CHARACTER],
  [8, "ally", "liên minh", null, "", ""],
  [8, "oppose", "đối đầu", null, "", ""],
];

const ATTITUDES: readonly Row[] = [
  [7, "love", "yêu", null, CHARACTER, CHARACTER],
  [7, "like", "thích", null, CHARACTER, CHARACTER],
  [7, "dislike", "ác cảm", null, CHARACTER, CHARACTER],
  [7, "hate", "hận", null, CHARACTER, CHARACTER],
  [7, "fear", "sợ", null, CHARACTER, CHARACTER],
  [7, "envy", "ganh tị", null, CHARACTER, CHARACTER],
];

export function sampleTypeId(code: string): string {
  return `sample-type-${code}`;
}

function build(
  rows: readonly Row[],
  directed: boolean,
  half_edge: boolean,
): RelationType[] {
  const codes = (list: string) => list.split(" ").filter(Boolean);
  return rows.map(([family_no, code, name, inverse_name, from, to]) => ({
    type_id: sampleTypeId(code),
    code,
    family_no,
    name,
    inverse_name,
    directed,
    half_edge,
    variants: null,
    from_types: codes(from),
    to_types: codes(to),
  }));
}

// Loại tác giả tự đặt rồi đã bỏ, để thử «Lấy lại»; màn không có lối bỏ loại.
export const REMOVED_TYPE: RelationType = {
  type_id: sampleTypeId("boat-mate"),
  code: null,
  family_no: 17,
  name: "bạn chèo",
  inverse_name: null,
  directed: false,
  half_edge: false,
  variants: null,
  from_types: [CHARACTER],
  to_types: [CHARACTER],
};

export const EXTRA_TYPES: readonly RelationType[] = [
  ...build(DIRECTED, true, false),
  ...build(UNDIRECTED, false, false),
  ...build(ATTITUDES, true, true),
  REMOVED_TYPE,
];
