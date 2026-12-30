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
// Chữ kế tiếp viết thường thì câu chưa hết: «“Không!” cô nói.», «tôi… tôi…» (phiếu P-E27).
const CONTINUES = /[^\p{L}\p{Nd}]*\p{Ll}/uy;

export function sentenceSpans(text: string): SentenceSpan[] {
  const spans: SentenceSpan[] = [];
  let start = 0;
  for (const match of text.matchAll(END)) {
    const { index } = match;
    const single = /^\.(?![.!?…])/u.test(match[0]);
    if (
      single &&
      ABBREVIATION.test(
        text.slice(Math.max(0, index - ABBREVIATION_REACH), index),
      )
    )
      continue;
    const end = index + match[0].length;
    CONTINUES.lastIndex = end;
    if (CONTINUES.test(text)) continue;
    spans.push({ start, end });
    start = end;
  }
  if (text.slice(start).trim() !== "") spans.push({ start, end: text.length });
  return spans;
}
