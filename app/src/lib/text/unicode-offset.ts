// Đổi vị trí trong một đoạn từ đơn vị UTF-16 (JavaScript, ProseMirror) sang Unicode scalar, đơn vị của neo ở N3
// (phiếu P-B48). Vị trí rơi giữa một cặp surrogate thì lùi về trước ký tự đó.
export function scalarOffset(text: string, utf16Offset: number): number {
  let scalars = 0;
  let end = 0;
  for (const char of text) {
    end += char.length;
    if (end > utf16Offset) break;
    scalars += 1;
  }
  return scalars;
}
