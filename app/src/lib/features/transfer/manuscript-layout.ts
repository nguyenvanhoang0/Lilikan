// Chỗ của từng dòng trong danh sách Chương sẽ nhập (phiếu P-F66, ca 10): chỉ vẽ dòng đang thấy. Hàm thuần.
import type { ManuscriptRow } from "./manuscript";

// Chiều cao (px) của dòng Chương, đầu Quyển và đoạn mở đầu.
export const ROW_HEIGHT = 44;
export const HEAD_HEIGHT = 40;
export const EXCERPT_HEIGHT = 136;

export type Line =
  | {
      readonly key: string;
      readonly top: number;
      readonly height: number;
      readonly volume: number;
    }
  | {
      readonly key: string;
      readonly top: number;
      readonly height: number;
      readonly row: ManuscriptRow;
      readonly open: boolean;
    };

export const volumeKey = (index: number): string => `volume-${index}`;
export const rowKey = (index: number): string => `row-${index}`;

// `opened` là Chương đang mở đoạn đầu.
export function linesOf(
  rows: readonly ManuscriptRow[],
  opened: number | null,
): readonly Line[] {
  const lines: Line[] = [];
  let top = 0;
  let volume: number | null = null;
  for (const row of rows) {
    if (row.volume !== null && row.volume !== volume) {
      volume = row.volume;
      lines.push({ key: volumeKey(volume), top, height: HEAD_HEIGHT, volume });
      top += HEAD_HEIGHT;
    }
    const open = row.index === opened;
    const height = ROW_HEIGHT + (open ? EXCERPT_HEIGHT : 0);
    lines.push({ key: rowKey(row.index), top, height, row, open });
    top += height;
  }
  return lines;
}

// Các dòng chạm vùng nhìn, thêm một dòng mỗi đầu, và dòng `pinned` giữ focus: gỡ nó thì focus rơi về `body`.
export function visibleLines(
  lines: readonly Line[],
  scrollTop: number,
  viewport: number,
  pinned: string | null,
): readonly Line[] {
  return lines.filter(
    ({ key, top, height }) =>
      key === pinned ||
      (top + height > scrollTop - ROW_HEIGHT &&
        top < scrollTop + viewport + ROW_HEIGHT),
  );
}
