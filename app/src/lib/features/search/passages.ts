// Đoạn trước và sau chỗ khớp trong Xem nhanh (phiếu P-F43).
import type { VerRevisionGetRes } from "../../types/gen/VerRevisionGetRes";
import type { DocResult } from "../../bridge/search";

type Content = VerRevisionGetRes["content"];

export interface Passage {
  key: string;
  text: string;
}

export interface PreviewPassage extends Passage {
  hit: DocResult | undefined;
  // Số đoạn ghi ở dấu «⋯» đứng trước, khi giữa đoạn này và đoạn trên còn chữ không hiện.
  gapBefore: number | null;
}

const NEIGHBOURS = 2;

export function segmentNumber(key: string): number | null {
  const match = /^\/content\/(\d+)(?:\/|$)/.exec(key);
  if (!match) return null;
  const index = Number(match[1]);
  return Number.isSafeInteger(index + 1) ? index + 1 : null;
}

const field = (node: Content, name: string): Content | undefined =>
  node !== null && typeof node === "object" && !Array.isArray(node)
    ? node[name]
    : undefined;

function ownText(children: Content[]): string {
  let text = "";
  for (const child of children) {
    const inline = field(child, "text");
    if (typeof inline === "string") text += inline;
    else if (text) text += "\n";
  }
  return text;
}

/** Mọi đoạn có chữ theo thứ tự, kể cả trong danh sách và trích dẫn; khóa cùng cách với chỉ mục (n5_search/doc.rs). */
export function readPassages(node: Content, path = ""): Passage[] {
  const children = field(node, "content");
  if (!Array.isArray(children)) return [];
  const nested = children.flatMap((child, index) =>
    readPassages(child, `${path}/content/${index}`),
  );
  const text = ownText(children);
  return text.trim() ? [...nested, { key: path, text }] : nested;
}

/**
 * Đoạn khớp đang xem, đoạn khớp liền trước và sau nó trong kết quả, và tối đa hai đoạn thật ở mỗi bên.
 * `passages` trống khi chưa đọc xong hoặc không đọc được mốc: khi đó chỉ có các đoạn khớp.
 */
export function previewPassages(
  hits: readonly DocResult[],
  position: number,
  passages: readonly Passage[],
): PreviewPassage[] {
  const current = hits[position]?.hit.segment_key;
  if (current === undefined) return [];
  const byKey = new Map(hits.map((hit) => [hit.hit.segment_key, hit]));
  const order = new Map(passages.map(({ key }, index) => [key, index]));
  const at = order.get(current);
  const shown = hits
    .slice(Math.max(0, position - 1), position + 2)
    .map(({ hit }) => ({ key: hit.segment_key, text: hit.excerpt }));
  if (at !== undefined)
    for (const passage of passages.slice(
      Math.max(0, at - NEIGHBOURS),
      at + NEIGHBOURS + 1,
    ))
      if (!shown.some(({ key }) => key === passage.key)) shown.push(passage);
  const place = (key: string) =>
    (at === undefined ? segmentNumber(key) : order.get(key)) ?? 0;
  // `sort` giữ thứ tự sẵn có khi hai đoạn cùng số, ví dụ hai mục của một danh sách.
  shown.sort((a, b) => place(a.key) - place(b.key));
  return shown.map((passage, index) => ({
    ...passage,
    hit: byKey.get(passage.key),
    gapBefore:
      index > 0 && place(passage.key) - place(shown[index - 1].key) > 1
        ? segmentNumber(passage.key)
        : null,
  }));
}
