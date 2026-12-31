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

// Tên khung bản cũ: tài liệu, số bản hay mốc, tên tác giả gõ. Phần giữa luôn hiện đủ, vì hai mốc chỉ khác nhau ở đó;
// hai phần kia dài bao nhiêu cũng được nên phải co (P-F69).
export function splitSnapshot(
  label: string,
  snapshot: { readonly name: string; readonly note?: string } | undefined,
): readonly [string, string, string] {
  const tail = ` · ${snapshot?.name}`;
  if (!snapshot || !label.endsWith(tail)) return [label, "", ""];
  const doc = label.slice(0, -tail.length);
  const note = ` · ${snapshot.note}`;
  return snapshot.note && tail.endsWith(note)
    ? [doc, tail.slice(0, -note.length), note]
    : [doc, tail, ""];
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
