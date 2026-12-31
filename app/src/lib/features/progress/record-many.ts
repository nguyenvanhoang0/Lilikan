// Ghi nhiều Chương đã đăng một lượt (phiếu P-F57 ca 4, 6b): Chương nào vào lượt, ngày của từng Chương, và so lượt đã
// ghi với giá trị đang có trước khi Hoàn tác. Không giữ trạng thái và không có chữ giao diện.
import type {
  ProgressChapter,
  ProgressData,
  PublicationRecord,
} from "./progress";

export interface ManyRange {
  readonly items: readonly ProgressChapter[];
  // Chương đã có lần đăng ở nơi đang chọn: lõi từ chối cả lượt nếu còn chúng.
  readonly recorded: readonly ProgressChapter[];
}

// Từ Chương đến Chương theo thứ tự kể; chọn ngược thì vẫn là đoạn đó.
export function manyRange(
  data: ProgressData,
  fromId: string,
  toId: string,
  targetId: string,
): ManyRange {
  const ends = [fromId, toId].map((id) =>
    data.chapters.findIndex((item) => item.chapter_id === id),
  );
  if (ends.includes(-1)) return { items: [], recorded: [] };
  const taken = new Set(
    data.records
      .filter(
        (item) =>
          item.target_id === targetId &&
          item.language_tag === data.language_tag,
      )
      .map((item) => item.chapter_id),
  );
  const range = data.chapters.slice(Math.min(...ends), Math.max(...ends) + 1);
  return {
    items: range.filter((item) => !taken.has(item.chapter_id)),
    recorded: range.filter((item) => taken.has(item.chapter_id)),
  };
}

// Số ngày giữa hai Chương liền nhau; 0 là cùng một ngày. Không phải số nguyên dương thì `null`.
export function parsePace(text: string): number | null {
  const value = /^\d{1,4}$/.test(text.trim()) ? Number(text) : 0;
  return value > 0 ? value : null;
}

// Giờ đăng của Chương thứ `index`: cộng theo ngày trên lịch để đổi giờ mùa không lệch ngày. Như `parseDay`, hôm nay
// lấy giờ hiện tại, ngày khác lấy 12 giờ trưa. Sau hôm nay thì `null`.
export function paceDay(
  firstMs: number,
  pace: number,
  index: number,
  now: Date,
): number | null {
  const first = new Date(firstMs);
  const day = new Date(
    first.getFullYear(),
    first.getMonth(),
    first.getDate() + pace * index,
    12,
  );
  if (day.toDateString() === now.toDateString()) return now.getTime();
  return day.getTime() > now.getTime() ? null : day.getTime();
}

const sameRecord = (a: PublicationRecord, b: PublicationRecord): boolean =>
  a.chapter_id === b.chapter_id &&
  a.target_id === b.target_id &&
  a.language_tag === b.language_tag &&
  a.record_kind === b.record_kind &&
  a.published_utc_ms === b.published_utc_ms &&
  a.published_link === b.published_link &&
  a.revision_id === b.revision_id;

// Lần ghi của lượt không còn đúng như lúc ghi: đã sửa, đã bỏ, hoặc đã có lần gỡ hay đăng lại trỏ tới. Lõi tự đặt ID
// cho từng lần trong lượt nên so theo giá trị.
export function changedSince(
  records: readonly PublicationRecord[],
  written: readonly PublicationRecord[],
): PublicationRecord[] {
  const replaced = new Set(records.map((item) => item.replaces_publication_id));
  return written.filter(
    (item) =>
      !records.some(
        (now) => sameRecord(now, item) && !replaced.has(now.publication_id),
      ),
  );
}
