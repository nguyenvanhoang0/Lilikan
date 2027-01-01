// Tách câu của Kiểm tra (phiếu P-B98). Vị trí tính trên chuỗi được đưa vào.
export interface SentenceSpan {
  readonly start: number;
  readonly end: number;
}

// Dấu kết câu và dấu đóng ngoặc theo sau, rồi khoảng trắng hoặc hết đoạn. Dấu chấm giữa số («3.5») không có khoảng
// trắng theo sau nên không khớp.
const END = /[.!?…]+["'”’»)\]}]*(?=\s|$)/gu;
// Chữ viết tắt đứng ngay trước dấu chấm.
const ABBREVIATION =
  /(?:^|[^\p{L}\p{M}\p{Nd}])(?:TS|ThS|PGS|GS|TP|Dr|Mr|Mrs|v\.v|\p{Lu}\p{M}*)$/u;
// Đủ chứa chữ viết tắt dài nhất và một ký tự trước nó.
const ABBREVIATION_REACH = 5;
// Thán từ một chữ hay đứng thành câu trong lời thoại, không phải chữ viết tắt tên người (phiếu P-F79).
const INTERJECTION = /(?:^|[^\p{L}\p{M}\p{Nd}])[ỪỜÀỒÁÔƠ]$/u;
// Xuống dòng trong đoạn mà dòng sau mở đầu bằng chữ hoa thì hết câu, như câu thơ (phiếu P-F79).
const NEW_LINE = /\n(?=[^\p{L}\p{Nd}]*\p{Lu})/gu;
// Chữ kế tiếp viết thường thì câu chưa hết: «“Không!” cô nói.», «tôi… tôi…» (phiếu P-E27).
const CONTINUES = /[^\p{L}\p{Nd}]*\p{Ll}/uy;

const isAbbreviation = (before: string): boolean =>
  ABBREVIATION.test(before) && !INTERJECTION.test(before.normalize("NFC"));

export function sentenceSpans(text: string): SentenceSpan[] {
  const spans: SentenceSpan[] = [];
  let start = 0;
  for (const { index } of text.matchAll(NEW_LINE)) {
    spans.push(...lineSpans(text, start, index));
    start = index + 1;
  }
  spans.push(...lineSpans(text, start, text.length));
  return spans;
}

function lineSpans(source: string, from: number, to: number): SentenceSpan[] {
  const text = source.slice(from, to);
  const spans: SentenceSpan[] = [];
  let start = 0;
  for (const match of text.matchAll(END)) {
    const { index } = match;
    const single = /^\.(?![.!?…])/u.test(match[0]);
    if (
      single &&
      isAbbreviation(text.slice(Math.max(0, index - ABBREVIATION_REACH), index))
    )
      continue;
    const end = index + match[0].length;
    CONTINUES.lastIndex = end;
    if (CONTINUES.test(text)) continue;
    spans.push({ start, end });
    start = end;
  }
  if (text.slice(start).trim() !== "") spans.push({ start, end: text.length });
  return spans.map(({ start, end }) => ({
    start: from + start,
    end: from + end,
  }));
}
