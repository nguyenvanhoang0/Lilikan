// Quy hai cách đặt dấu thanh về một dạng: «hòa» và «hoà», «khỏe» và «khoẻ», «thủy» và «thuỷ» (phiếu P-G16).
// Bản TypeScript của `quy_cach_dat_dau()` trong docs/phat-trien/sqlite/bo_dau.py; bộ thử chạy cả bảng cặp và
// ca chuẩn chung `dat_dau_mau.json`. Chỉ dùng để so khớp, không bao giờ ghi vào bản văn.

const TONES = /^[\u0300\u0301\u0303\u0309\u0323]$/u;
const SECOND_VOWELS: Record<string, string> = { o: "aAeE", u: "yY" };

export interface PlacedTones {
  readonly letters: readonly string[];
  // `moved[i]`: dấu vừa dời từ chữ thứ i sang chữ i + 1, nên hai chữ này chỉ có nghĩa khi đi cùng nhau.
  readonly moved: readonly boolean[];
}

export function isLetterQ(letter: string | undefined): boolean {
  return letter === "q" || letter === "Q";
}

// Nhận từng ký tự người đọc thấy (grapheme) ở dạng NFC. Chữ còn mang dấu không ghép được thì dài hơn một đơn vị
// nên không vào cặp nào.
export function placeTones(graphemes: readonly string[]): PlacedTones {
  const letters = [...graphemes];
  const moved = graphemes.map(() => false);
  for (let at = 0; at + 1 < letters.length; at += 1) {
    const [base = "", tone = "", ...rest] = (letters[at] ?? "").normalize(
      "NFD",
    );
    if (rest.length > 0 || !TONES.test(tone)) continue;
    const vowels = SECOND_VOWELS[base.toLowerCase()];
    const next = letters[at + 1] ?? "";
    if (next.length !== 1 || !vowels?.includes(next)) continue;
    // Chữ u sau q thuộc phụ âm đầu.
    if (base.toLowerCase() === "u" && isLetterQ(letters[at - 1])) continue;
    letters[at] = base;
    letters[at + 1] = (next + tone).normalize("NFC");
    moved[at] = true;
  }
  return { letters, moved };
}
