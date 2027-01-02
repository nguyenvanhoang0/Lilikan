// «Chương mới» ở đầu trang Truyện vào Quyển nào, và các câu sau khi tạo Chương (phiếu P-F74 phần 2).
import { t } from "../../i18n/translate";
import type { Chapter } from "../../types/gen/Chapter";
import type { LibChapterCreateRes } from "../../types/gen/LibChapterCreateRes";
import type { Volume } from "../../types/gen/Volume";
import type { VolumeId } from "../../types/gen/VolumeId";

export interface NewChapterPlace {
  readonly volume_id: VolumeId | null;
  // Nhãn nút, đã qua t().
  readonly label: string;
}

// Chương mới nối tiếp Chương cuối theo thứ tự kể, nên vào Quyển đang chứa Chương đó, không vào Quyển còn trống đã lập
// sẵn ở sau. `chapters` là mọi Chương đang dùng theo thứ tự kể.
export function newChapterPlace(
  volumes: readonly Pick<Volume, "volume_id">[],
  chapters: readonly Pick<Chapter, "volume_id">[],
): NewChapterPlace {
  const [first] = volumes;
  if (!first) return { volume_id: null, label: t("library.story.new_chapter") };
  const last = chapters.at(-1);
  const volume_id = last ? last.volume_id : first.volume_id;
  const index = volumes.findIndex((item) => item.volume_id === volume_id);
  return index < 0
    ? { volume_id: null, label: t("library.story.new_chapter_outside") }
    : {
        volume_id,
        label: t("library.story.new_chapter_in", { volume: index + 1 }),
      };
}

// Câu sau khi bấm nút không đứng trong Quyển nào. `volume` là số của Quyển đã nhận, 0 là ngoài Quyển. Chương này luôn
// đứng cuối mạch kể nên không Chương nào khác đổi số.
export function placedText(
  { chapter_no, reused }: Pick<LibChapterCreateRes, "chapter_no" | "reused">,
  volume: number,
): string | null {
  // Loại không đánh số thì không có số để gọi tên.
  if (chapter_no === null) return null;
  const number = chapter_no;
  if (reused) return t("library.story.chapter_reopened", { number });
  return volume === 0
    ? t("library.story.chapter_added_outside", { number })
    : t("library.story.chapter_added", { number, volume });
}

// Câu của nút nằm trong một Quyển: chỉ nói khi Chương khác đổi số (phiếu P-A96).
export const insertedText = ({
  chapter_no,
  renumbered_count,
}: Pick<LibChapterCreateRes, "chapter_no" | "renumbered_count">):
  string | null =>
  chapter_no !== null && renumbered_count > 0
    ? t("library.story.chapter_inserted", {
        number: chapter_no,
        count: renumbered_count,
      })
    : null;

// Lõi chưa có lệnh bỏ Chương vừa tạo.
export const noUndoText = (chapter_no: number | null): string =>
  chapter_no === null
    ? t("library.story.chapter_no_undo_unnumbered")
    : t("library.story.chapter_no_undo", { number: chapter_no });
