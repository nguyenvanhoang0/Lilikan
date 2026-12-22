// So khớp chữ trong một Doc (phiếu P-B74, bất biến 1, 2, 5; MHT-12). Không phụ thuộc trình soạn.
// Đơn vị so là ký tự người đọc thấy (grapheme), nên hai biên của khoảng khớp không bao giờ cắt ngang một chữ
// có dấu tổ hợp hay một emoji ghép. Khác dấu là khác chữ: không dùng `foldVi`.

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
  readonly exact: readonly string[];
  readonly lower: readonly string[];
  // `starts[i]` là đầu ký tự thứ i; phần tử cuối là độ dài chuỗi.
  readonly starts: readonly number[];
}

const segmenter = new Intl.Segmenter("vi", { granularity: "grapheme" });

// Đổi từng ký tự rồi giữ kèm vị trí gốc: NFC và chữ thường đều có thể đổi độ dài («İ» dài 1 thành 2).
export function splitGraphemes(text: string): Graphemes {
  const exact: string[] = [];
  const lower: string[] = [];
  const starts: number[] = [];
  for (const { segment, index } of segmenter.segment(text)) {
    const composed = segment.normalize("NFC");
    exact.push(composed);
    lower.push(composed.toLowerCase().normalize("NFC"));
    starts.push(index);
  }
  starts.push(text.length);
  return { exact, lower, starts };
}

// Các khoảng khớp trong một dải, từ trái sang phải, không chồng nhau.
export function matchRun(
  run: Graphemes,
  query: Graphemes,
  matchCase: boolean,
): TextRange[] {
  const text = matchCase ? run.exact : run.lower;
  const wanted = matchCase ? query.exact : query.lower;
  const ranges: TextRange[] = [];
  if (wanted.length === 0) return ranges;
  let at = 0;
  while (at + wanted.length <= text.length) {
    if (wanted.every((grapheme, offset) => text[at + offset] === grapheme)) {
      const end = at + wanted.length;
      ranges.push({ from: run.starts[at] ?? 0, to: run.starts[end] ?? 0 });
      at = end;
    } else {
      at += 1;
    }
  }
  return ranges;
}

// Chỗ khớp khác hoa thường ở ký tự đầu so với ô tìm: báo chỗ sẽ mất chữ hoa đầu câu, đầu tên.
export function firstCaseDiffers(matched: string, query: string): boolean {
  return splitGraphemes(matched).exact[0] !== splitGraphemes(query).exact[0];
}
