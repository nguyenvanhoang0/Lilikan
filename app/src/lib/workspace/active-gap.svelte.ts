// Ngừng tay quá bao nhiêu phút thì thôi tính là đang viết (phiếu P-G98). Cài đặt đổi số thì Hành trình viết và hộp
// Mục tiêu đang mở đổi câu theo ngay, nên mọi màn đọc chung một chỗ.
import { PARAMS } from "../types/gen/params";
import { readLocalSetting, type LocalSettingReader } from "./local-setting";

export const ACTIVE_GAP_KEY = "journal.active_gap_min";
export const ACTIVE_GAP_MIN = PARAMS.phien.ngung_tay_nho_nhat;
export const ACTIVE_GAP_MAX = PARAMS.phien.ngung_tay_lon_nhat;

let minutes = $state(PARAMS.phien.cap_thao_tac_tich_cuc / 60);

export const activeGap = (): number => minutes;

export function showActiveGap(value: number): void {
  minutes = value;
}

// Số phút hợp lệ trong chữ tác giả gõ; `null` khi trống, có chữ, có phần lẻ hay ngoài khoảng.
export function parseActiveGap(text: string): number | null {
  if (!/^\d+$/.test(text.trim())) return null;
  const value = Number(text);
  return value >= ACTIVE_GAP_MIN && value <= ACTIVE_GAP_MAX ? value : null;
}

// Lỗi thì ném ra và giữ số đang hiện.
export async function readActiveGap(
  commands: LocalSettingReader,
): Promise<number> {
  const value = await readLocalSetting(commands, ACTIVE_GAP_KEY);
  if (typeof value === "number") minutes = value;
  return minutes;
}
