// So khớp chữ trong một Doc (phiếu P-B74, bất biến 1, 2, 5; MHT-12). Không phụ thuộc trình soạn.
// Đơn vị so là ký tự người đọc thấy (grapheme), nên hai biên của khoảng khớp không bao giờ cắt ngang một chữ
// có dấu tổ hợp hay một emoji ghép. Khác dấu là khác chữ: không dùng `foldVi`. Hai cách đặt dấu của cùng một chữ
// («Hòa», «Hoà») thì khớp nhau, cùng luật với Tìm kiếm (phiếu P-G16).

import {
  isLetterQ,
  placeTones,
  type PlacedTones,
} from "../text/tone-placement";

// Một dải chữ liền, không chứa điểm ngắt nào (biên đoạn, xuống dòng trong đoạn, dấu phân cảnh).
export interface TextRun {
  readonly text: string;
  // Vị trí của đơn vị UTF-16 đầu tiên của dải.
  readonly from: number;
}

// Khoảng [from, to) theo đơn vị UTF-16 của bản văn gốc.
export interface TextRange {
  readonly from: number;
  readonly to: number;
}

interface Graphemes {
  // Chữ như đã gõ; các dãy dưới đã gộp dấu ngoặc thẳng và cong.
  readonly typed: readonly string[];
  readonly exact: readonly string[];
  readonly lower: readonly string[];
  readonly placedExact: PlacedTones;
  readonly placedLower: PlacedTones;
  // `starts[i]` là đầu ký tự thứ i; phần tử cuối là độ dài chuỗi.
  readonly starts: readonly number[];
}

const segmenter = new Intl.Segmenter("vi", { granularity: "grapheme" });

// Bài gõ bằng Lilikan có ngoặc cong còn ô tìm gõ ra ngoặc thẳng, nên khi so thì hai kiểu là một (phiếu P-F39, ca 13b).
const QUOTES: Readonly<Record<string, string>> = {
  "“": '"',
  "”": '"',
  "‘": "'",
  "’": "'",
};
const plainQuote = (grapheme: string) => QUOTES[grapheme] ?? grapheme;
const isQuote = (grapheme: string) => /^["']$/.test(plainQuote(grapheme));

// Đổi từng ký tự rồi giữ kèm vị trí gốc: NFC và chữ thường đều có thể đổi độ dài («İ» dài 1 thành 2).
export function splitGraphemes(text: string): Graphemes {
  const typed: string[] = [];
  const exact: string[] = [];
  const lower: string[] = [];
  const starts: number[] = [];
  for (const { segment, index } of segmenter.segment(text)) {
    const composed = plainQuote(segment.normalize("NFC"));
    typed.push(segment.normalize("NFC"));
    exact.push(composed);
    lower.push(composed.toLowerCase().normalize("NFC"));
    starts.push(index);
  }
  starts.push(text.length);
  return {
    typed,
    exact,
    lower,
    placedExact: placeTones(exact),
    placedLower: placeTones(lower),
    starts,
  };
}

function equalsAt(
  text: readonly string[],
  wanted: readonly string[],
  at: number,
): boolean {
  return wanted.every((grapheme, offset) => text[at + offset] === grapheme);
}

// Khớp trên chữ đã quy. Biên không được cắt đôi một cặp vừa dời dấu, không thì «ho» khớp nửa đầu của «hòa».
function placedEqualsAt(
  text: PlacedTones,
  wanted: PlacedTones,
  at: number,
): boolean {
  const end = at + wanted.letters.length;
  if (text.moved[at - 1] || text.moved[end - 1]) return false;
  // Ô tìm mở đầu bằng cặp u, y thì không khớp phần «uý» của «quý»: chữ u đó thuộc phụ âm đầu.
  if (
    wanted.moved[0] &&
    wanted.letters[0]?.toLowerCase() === "u" &&
    isLetterQ(text.letters[at - 1])
  )
    return false;
  return equalsAt(text.letters, wanted.letters, at);
}

// Các khoảng khớp trong một dải, từ trái sang phải, không chồng nhau. Khớp khi chữ gốc hoặc chữ đã quy khớp:
// gõ dở «Hò» vẫn phải thấy «Hòa». Ô tìm chỉ gồm dấu ngoặc thì khớp đúng dấu đã gõ, để sửa được bài lẫn hai kiểu ngoặc.
export function matchRun(
  run: Graphemes,
  query: Graphemes,
  matchCase: boolean,
): TextRange[] {
  const quotesOnly = query.typed.every(isQuote);
  const text = quotesOnly ? run.typed : matchCase ? run.exact : run.lower;
  const wanted = quotesOnly
    ? query.typed
    : matchCase
      ? query.exact
      : query.lower;
  const placedText = matchCase ? run.placedExact : run.placedLower;
  const placedWanted = matchCase ? query.placedExact : query.placedLower;
  const ranges: TextRange[] = [];
  if (wanted.length === 0) return ranges;
  let at = 0;
  while (at + wanted.length <= text.length) {
    if (
      equalsAt(text, wanted, at) ||
      (!quotesOnly && placedEqualsAt(placedText, placedWanted, at))
    ) {
      const end = at + wanted.length;
      ranges.push({ from: run.starts[at] ?? 0, to: run.starts[end] ?? 0 });
      at = end;
    } else {
      at += 1;
    }
  }
  return ranges;
}

// Chỗ khớp khác hoa thường ở ký tự đầu so với ô tìm: báo chỗ sẽ mất chữ hoa đầu câu, đầu tên. So trên chữ đã quy,
// vì «ủy» và «uỷ» chỉ khác cách đặt dấu, và bỏ qua dấu ngoặc đứng đầu.
export function firstCaseDiffers(matched: string, query: string): boolean {
  const first = (text: string) =>
    splitGraphemes(text).placedExact.letters.find((letter) => !isQuote(letter));
  return first(matched) !== first(query);
}
