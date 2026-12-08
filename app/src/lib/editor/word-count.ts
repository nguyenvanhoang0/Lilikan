// Bộ đếm tiếng, quy tắc đếm bản 1 (17 §6.6, bất biến 3–4; phiếu P-B14). Ca mẫu: `word-count-cases.json`.
// Ký tự (UAX #29) và từ ước tính để cho bản quy tắc sau.

// Tiếng: chuỗi dài nhất gồm chữ cái và dấu kết hợp (L, M), có thể kèm chữ số và dấu nháy đơn giữa hai chữ cái.
// Khoảng trắng, dấu câu, gạch nối nằm ngoài lớp ký tự nên tự tách.
const WORD = /(?:[\p{L}\p{M}\p{Nd}]|(?<=\p{L}\p{M}*)'(?=\p{L}))+/gu;
// Chuỗi chỉ gồm số không phải tiếng.
const LETTER = /\p{L}/u;
const SPACE = /\s/u;

export interface WordDelta {
  readonly added: number;
  readonly removed: number;
}

interface Span {
  readonly start: number;
  readonly end: number;
}

// Các tiếng của `text` trong khoảng [from, to); hai đầu khoảng nằm ở khoảng trắng hoặc biên văn bản, nên
// không cắt ngang tiếng nào.
function words(text: string, from: number, to: number): Span[] {
  const spans: Span[] = [];
  for (const match of text.slice(from, to).matchAll(WORD)) {
    if (!LETTER.test(match[0])) continue;
    const start = from + match.index;
    spans.push({ start, end: start + match[0].length });
  }
  return spans;
}

// Số tiếng chạm vùng [start, end] (kể cả tiếng chỉ chạm biên), tức vùng đổi nới tới biên tiếng bao quanh.
function touched(text: string, start: number, end: number): number {
  let from = start;
  while (from > 0 && !SPACE.test(text[from - 1])) from -= 1;
  let to = end;
  while (to < text.length && !SPACE.test(text[to])) to += 1;
  return words(text, from, to).filter(
    (span) => span.start <= end && span.end >= start,
  ).length;
}

// Số tiếng của cả văn bản, trên dạng NFC.
export function countWords(text: string): number {
  const normalized = text.normalize("NFC");
  return words(normalized, 0, normalized.length).length;
}

// Độ dài phần đầu và phần cuối chung của hai văn bản; phần giữa là vùng đổi.
function commonEnds(old: string, next: string): [number, number] {
  const limit = Math.min(old.length, next.length);
  let prefix = 0;
  while (prefix < limit && old[prefix] === next[prefix]) prefix += 1;
  let suffix = 0;
  while (
    suffix < limit - prefix &&
    old[old.length - 1 - suffix] === next[next.length - 1 - suffix]
  ) {
    suffix += 1;
  }
  return [prefix, suffix];
}

// Số tiếng thêm/bỏ của một giao dịch theo đổi ròng của vùng chạm (bất biến 4): `n0`, `n1` là số tiếng của vùng
// đổi (nới tới biên tiếng) trước và sau; `added = max(n1 − n0, 0)`, `removed = max(n0 − n1, 0)`.
export function wordDelta(before: string, after: string): WordDelta {
  const old = before.normalize("NFC");
  const next = after.normalize("NFC");
  const [prefix, suffix] = commonEnds(old, next);
  const n0 = touched(old, prefix, old.length - suffix);
  const n1 = touched(next, prefix, next.length - suffix);
  return { added: Math.max(n1 - n0, 0), removed: Math.max(n0 - n1, 0) };
}

// Giao dịch chỉ bỏ chữ, không chèn gì (xóa bằng phím, cắt).
export function isPureDeletion(before: string, after: string): boolean {
  const [prefix, suffix] = commonEnds(before, after);
  return after.length - prefix - suffix === 0 && before.length > after.length;
}
