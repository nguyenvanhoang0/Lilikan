// Kích thước hai khung của màn Đối chiếu bản dịch (phiếu P-B86). Số chép từ `features/studio-tabs/layout.ts`
// (P-B63: `LARGE_MIN`, `SMALL_MIN`, `SPACING.gap`, `INITIAL_RATIOS.col2`), vì màn không import màn khác.
export const MAIN_MIN = 560;
export const SIDE_MIN = 320;
export const FRAME_GAP = 16;
export const FRAME_PAD = 16;
const MAIN_SHARE = 3 / 5;

export interface FrameWidths {
  readonly main: number;
  readonly side: number;
}

// Bề rộng hai khung cạnh nhau; null khi vùng khung không đủ chỗ và hai khung thành tab con.
export function frameWidths(area: number): FrameWidths | null {
  const available = area - 2 * FRAME_PAD - FRAME_GAP;
  if (available < MAIN_MIN + SIDE_MIN) return null;
  // Đủ chỗ cho cả hai mức tối thiểu thì phần 2/5 luôn trên 320 px, nên chỉ khung chính có thể hụt.
  const main = Math.max(MAIN_MIN, Math.floor(available * MAIN_SHARE));
  return { main, side: available - main };
}
