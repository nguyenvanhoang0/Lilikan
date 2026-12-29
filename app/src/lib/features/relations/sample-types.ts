// Danh mục loại quan hệ của bản mẫu (phiếu P-E37), theo `m03_rel/catalog.rs`. `workspace.json` chỉ mang bảy loại đang
// dùng; các loại còn lại dựng ở đây để hộp thêm có đủ lựa chọn như Truyện thật.
import type { RelationType } from "./relations";

type Row = readonly [
  code: string,
  name: string,
  inverse: string | null,
  from: string,
  to: string,
];

const CHARACTER = "character";
const OWNERS = "character organization";

const DIRECTED: readonly Row[] = [
  ["mentor", "sư phụ của", "đệ tử của", CHARACTER, CHARACTER],
  ["craft", "chế tác", null, CHARACTER, "item"],
  ["found", "sáng lập", null, CHARACTER, "organization"],
  ["origin", "xuất thân từ", null, CHARACTER, "place"],
  ["located", "đặt tại", null, "organization", "place"],
  ["protect", "bảo hộ", null, CHARACTER, CHARACTER],
  ["command", "chỉ huy trực tiếp", "dưới quyền", CHARACTER, CHARACTER],
  ["govern", "cai quản", "thuộc quyền", "organization", "place"],
  ["control", "khống chế ngầm", null, CHARACTER, CHARACTER],
  ["member", "thành viên của", null, CHARACTER, "organization"],
  ["loyal", "trung thành với", null, CHARACTER, CHARACTER],
  ["own", "sở hữu", null, OWNERS, "item"],
  ["promise", "hứa / thề với", null, "", ""],
];

const UNDIRECTED: readonly Row[] = [
  ["sworn", "kết nghĩa", null, CHARACTER, CHARACTER],
  ["adjacent", "giáp", null, "place", "place"],
  ["route", "đường đi tới", null, "place", "place"],
  ["identity", "là một với", null, CHARACTER, CHARACTER],
  ["ally", "liên minh", null, "", ""],
  ["oppose", "đối đầu", null, "", ""],
];

const ATTITUDES: readonly Row[] = [
  ["love", "yêu", null, CHARACTER, CHARACTER],
  ["like", "thích", null, CHARACTER, CHARACTER],
  ["dislike", "ác cảm", null, CHARACTER, CHARACTER],
  ["hate", "hận", null, CHARACTER, CHARACTER],
  ["fear", "sợ", null, CHARACTER, CHARACTER],
  ["envy", "ganh tị", null, CHARACTER, CHARACTER],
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
  return rows.map(([code, name, inverse_name, from, to]) => ({
    type_id: sampleTypeId(code),
    code,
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
