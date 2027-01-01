// Chỗ của Chương trong thứ tự kể, tính y như lõi (phiếu P-B79, P-G74), dùng chung cho màn cấu trúc Truyện, hộp đưa
// bản thảo vào Truyện và bộ mẫu. Hàm thuần.
import type { ChapterId } from "../types/gen/ChapterId";
import type { VolumeId } from "../types/gen/VolumeId";

interface ChapterInVolume {
  readonly chapter_id: ChapterId;
  readonly volume_id: VolumeId | null;
}

// Chỗ đặt trong thứ tự kể. `keep` chỉ đổi Quyển, `end` là cuối Truyện.
export type Place =
  | "keep"
  | "end"
  | { readonly before: ChapterId }
  | { readonly after: ChapterId };

// Vị trí chen vào `rest`, danh sách không còn Chương đang dời.
export function placeIndex(
  rest: readonly { readonly chapter_id: ChapterId }[],
  place: Place,
): number {
  if (typeof place === "string") return rest.length;
  const anchor = "before" in place ? place.before : place.after;
  const index = rest.findIndex((item) => item.chapter_id === anchor);
  // Mốc không còn thì xuống cuối, như lõi khi không có mốc.
  if (index < 0) return rest.length;
  return "before" in place ? index : index + 1;
}

// Chỗ của Chương trong một Quyển theo thứ tự Quyển, y như `volume_end` của lõi (phiếu P-G74): sau Chương cuối của
// chính Quyển đó; Quyển trống thì sau Chương cuối của Quyển gần nhất phía trước đã có Chương, không có thì ngay
// trước Chương đầu của Quyển gần nhất phía sau, mọi Quyển đều trống thì cuối Truyện. «Cuối», «đầu» tính theo thứ
// tự kể; `chapters` là các Chương không ở Lưu trữ, `ids` là các Chương đang dời.
export function volumeOrderPlace(
  volumes: readonly { readonly volume_id: string }[],
  chapters: readonly ChapterInVolume[],
  ids: readonly ChapterId[],
  volume: string,
): Place {
  const rest = chapters.filter((item) => !ids.includes(item.chapter_id));
  const at = volumes.findIndex((item) => item.volume_id === volume);
  for (const { volume_id } of volumes.slice(0, at + 1).reverse()) {
    const last = rest.findLast((item) => item.volume_id === volume_id);
    if (last) return { after: last.chapter_id };
  }
  for (const { volume_id } of volumes.slice(at + 1)) {
    const first = rest.find((item) => item.volume_id === volume_id);
    if (first) return { before: first.chapter_id };
  }
  return "end";
}
