// Khóa của một lượt bỏ qua (phiếu P-G95). Câu dài và đoạn dài mang thêm số tiếng lúc bỏ qua ở đuôi, như
// `paragraph:<id>|n=810`, để biết chỗ đó đã dài thêm bao nhiêu; kho giữ nguyên khóa nên mỗi lần bỏ qua là một dòng mới.
import { placeWordTones } from "./tokens";

const WORDS = /\|n=(\d+)$/u;
const LENGTH = /^(?:sentence|paragraph):/u;

export const withWords = (rowKey: string, words: number): string =>
  `${rowKey}|n=${words}`;

export interface DismissalKey {
  // Khóa của dòng báo: không đuôi, dấu thanh đặt theo một cách kể cả ở lượt lưu từ trước.
  readonly row: string;
  // Lượt lưu từ trước không có số thì coi như bỏ hẳn.
  readonly words: number;
}

export function readDismissalKey(key: string): DismissalKey {
  const tail = WORDS.exec(key);
  return {
    row: placeWordTones(tail ? key.slice(0, tail.index) : key),
    words: tail ? Number(tail[1]) : Infinity,
  };
}

// Câu hay đoạn mà lượt bỏ qua nói tới, để gộp các lượt của cùng một chỗ. Các loại khác mỗi lượt đứng riêng: null.
export const lengthPlace = (key: string): string | null =>
  LENGTH.test(key) ? readDismissalKey(key).row : null;
