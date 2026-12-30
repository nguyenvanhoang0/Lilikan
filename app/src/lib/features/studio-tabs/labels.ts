// Nhãn tab dài cắt ở giữa (L3 mục 6): phần đầu co bằng CSS, phần cuối luôn hiện đủ.
// Tách theo cụm ký tự để không cắt rời dấu của chữ NFD hay emoji ghép (MHT-12).

const TAIL_LENGTH = 6;
const segmenter = new Intl.Segmenter("vi", { granularity: "grapheme" });

export function splitLabel(label: string): readonly [string, string] {
  const parts = Array.from(segmenter.segment(label), (part) => part.segment);
  // Tên ngắn không cần phần cuối riêng; tách ra chỉ tốn chỗ.
  if (parts.length <= 2 * TAIL_LENGTH) return [label, ""];
  const cut = parts.length - TAIL_LENGTH;
  return [parts.slice(0, cut).join(""), parts.slice(cut).join("")];
}

// Tên khung bản cũ: phần tài liệu co được, phần phiên bản hay mốc luôn hiện đủ, vì hai mốc chỉ khác nhau ở đó (P-F69).
export function splitSnapshot(
  label: string,
  name: string | undefined,
): readonly [string, string] {
  const tail = ` · ${name}`;
  return name !== undefined && label.endsWith(tail)
    ? [label.slice(0, -tail.length), tail]
    : [label, ""];
}

// Vị trí các tab còn chỗ trên dải: các tab đầu, và tab đang mở luôn thấy được. Tab còn lại vào nút ⌄.
export function visibleTabs(
  count: number,
  active: number,
  slots: number,
): readonly number[] {
  const all = Array.from({ length: count }, (_, index) => index);
  if (count <= slots) return all;
  const shown = all.slice(0, Math.max(1, slots));
  if (!shown.includes(active)) shown[shown.length - 1] = active;
  return shown;
}
