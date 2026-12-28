// Ngưỡng của Kiểm tra theo ngôn ngữ (phiếu P-B98). Số nằm ở `tham_so_mac_dinh.toml`; ngôn ngữ chưa có bộ số thì
// màn chỉ hiện Lượng chữ.
import { PARAMS } from "../../types/gen/params";

export type CheckLanguage = "vi" | "en";

export interface CheckLimits {
  // Báo từ lặp khi có từ chừng này lần, lần đầu và lần cuối cách nhau không quá `repeatWindow` tiếng.
  readonly repeatCount: number;
  readonly repeatWindow: number;
  // Báo khi dài hơn, đúng bằng thì chưa báo.
  readonly sentenceOver: number;
  readonly paragraphOver: number;
  readonly sameStart: number;
}

const { kiem_tra: CHECKS } = PARAMS;

const LIMITS: Record<CheckLanguage, CheckLimits> = {
  vi: {
    repeatCount: CHECKS.vi_lap_so_lan,
    repeatWindow: CHECKS.vi_lap_khoang,
    sentenceOver: CHECKS.vi_cau_qua,
    paragraphOver: CHECKS.vi_doan_qua,
    sameStart: CHECKS.cau_lien_mo_dau,
  },
  en: {
    repeatCount: CHECKS.en_lap_so_lan,
    repeatWindow: CHECKS.en_lap_khoang,
    sentenceOver: CHECKS.en_cau_qua,
    paragraphOver: CHECKS.en_doan_qua,
    sameStart: CHECKS.cau_lien_mo_dau,
  },
};

// `lang` là mã BCP 47 của Doc.
export function checkLanguage(lang: string): CheckLanguage | null {
  const base = lang.toLowerCase().split("-")[0];
  return base === "vi" || base === "en" ? base : null;
}

export const limitsFor = (language: CheckLanguage): CheckLimits =>
  LIMITS[language];
