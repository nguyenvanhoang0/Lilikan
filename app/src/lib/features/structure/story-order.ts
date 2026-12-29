// Thứ tự kể của các dòng trong một danh sách Chương: dòng kề, nhóm và dòng xen giữa (phiếu P-F06).
// Hàm thuần, không gắn với hình của danh sách, để khung danh sách mới (P-T25) dùng lại.
import type { ChapterId } from "../../types/gen/ChapterId";
import type { VolumeId } from "../../types/gen/VolumeId";

interface Placed {
  readonly chapter_id: ChapterId;
  readonly volume_id: VolumeId | null;
}

export interface ChapterEntry<T extends Placed> {
  readonly chapter: T;
  // Chương ngoài Quyển nằm xen giữa Quyển đang xem: chỉ cho biết chỗ, không thuộc danh sách.
  readonly between: boolean;
  // Có ở dòng đầu mỗi nhóm Chương ngoài Quyển liền nhau; `after` là Chương đứng ngay trước nhóm, `null` là đầu Truyện.
  readonly group: { readonly after: T | null } | null;
  // Chương mà Lên, Xuống đi qua.
  readonly previous: T | null;
  readonly next: T | null;
}

// Các Chương ngoài Quyển. Dòng kề tính theo cả Truyện, kể cả Chương nằm trong Quyển.
export function outsideEntries<T extends Placed>(
  chapters: readonly T[],
): ChapterEntry<T>[] {
  return chapters.flatMap((chapter, index) => {
    if (chapter.volume_id !== null) return [];
    const previous = chapters[index - 1] ?? null;
    const starts = previous === null || previous.volume_id !== null;
    return [
      {
        chapter,
        between: false,
        group: starts ? { after: previous } : null,
        previous,
        next: chapters[index + 1] ?? null,
      },
    ];
  });
}

// Các Chương của một Quyển, thêm Chương ngoài Quyển nằm giữa Chương đầu và Chương cuối của Quyển. Dòng kề là dòng
// đang hiện, nên Lên, Xuống không đưa Chương ra khỏi khoảng của Quyển.
export function volumeEntries<T extends Placed>(
  chapters: readonly T[],
  volumeId: VolumeId,
): ChapterEntry<T>[] {
  const inside = (item: T) => item.volume_id === volumeId;
  const first = chapters.findIndex(inside);
  if (first < 0) return [];
  const shown = chapters
    .slice(first, chapters.findLastIndex(inside) + 1)
    .filter((item) => inside(item) || item.volume_id === null);
  return shown.map((chapter, index) => ({
    chapter,
    between: !inside(chapter),
    group: null,
    previous: shown[index - 1] ?? null,
    next: shown[index + 1] ?? null,
  }));
}

// Chỗ thả: ngay trước hoặc ngay sau dòng thứ `index`.
export interface DropSpot {
  readonly index: number;
  readonly side: "before" | "after";
}

// Thả giữa hai dòng liền nhau là sau dòng trên. Đầu danh sách, và dưới dòng chữ của một nhóm (`pastRow`), là trước
// dòng dưới, vì hai nhóm không liền nhau trong thứ tự kể. `null` khi đó là chỗ cũ của dòng `from`.
export function dropSpot<T extends Placed>(
  entries: readonly ChapterEntry<T>[],
  from: number,
  at: number,
  pastRow: boolean,
): DropSpot | null {
  const starts = (index: number) => Boolean(entries[index]?.group);
  if (at === 0 || (starts(at) && pastRow))
    return at === from ? null : { index: at, side: "before" };
  const above = at - 1;
  if (above === from || (at === from && !starts(from))) return null;
  return { index: above, side: "after" };
}
