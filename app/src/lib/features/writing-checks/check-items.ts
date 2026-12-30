// Thiết lập máy `ed.check_items` (phiếu P-E27): thứ tự các mục của cột Kiểm tra rồi tới các loại báo, cách nhau bằng
// dấu phẩy, thứ bị tắt có dấu trừ. Mã vắng là đang bật và đứng cuối, mã lạ bỏ qua.
export const CHECK_SECTIONS = ["totals", "repeat", "length", "wiki"] as const;
export type CheckSectionId = (typeof CHECK_SECTIONS)[number];

export const CHECK_KINDS = [
  "word_repeat",
  "phrase_repeat",
  "long",
  "same_start",
] as const;
export type CheckKind = (typeof CHECK_KINDS)[number];

export interface CheckItems {
  readonly order: readonly CheckSectionId[];
  readonly hidden: readonly CheckSectionId[];
  readonly off: readonly CheckKind[];
}

export function parseCheckItems(value: unknown): CheckItems {
  const seen = new Map<string, boolean>();
  for (const part of typeof value === "string" ? value.split(",") : []) {
    const item = part.trim();
    const off = item.startsWith("-");
    const id = off ? item.slice(1) : item;
    if (!seen.has(id)) seen.set(id, !off);
  }
  const given = [...seen.keys()];
  const known = CHECK_SECTIONS.filter((id) => seen.has(id));
  return {
    order: [
      ...known.sort((a, b) => given.indexOf(a) - given.indexOf(b)),
      ...CHECK_SECTIONS.filter((id) => !seen.has(id)),
    ],
    hidden: CHECK_SECTIONS.filter((id) => seen.get(id) === false),
    off: CHECK_KINDS.filter((id) => seen.get(id) === false),
  };
}

export const formatCheckItems = ({ order, hidden, off }: CheckItems): string =>
  [
    ...order.map((id) => (hidden.includes(id) ? `-${id}` : id)),
    ...CHECK_KINDS.map((id) => (off.includes(id) ? `-${id}` : id)),
  ].join(",");
