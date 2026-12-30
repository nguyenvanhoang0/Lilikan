// Nhãn cảnh dùng chung giữa các màn (phiếu P-F71). Chữ nằm ở tệp ngôn ngữ của Timeline.
import { t } from "../i18n/translate";
import type { TlNarrativeChapter } from "../types/gen/TlNarrativeChapter";
import type { TlNarrativeScene } from "../types/gen/TlNarrativeScene";

// Tên trống của cảnh và Arc ghi nhãn như Thư viện; hộp sửa vẫn mở với tên trống.
export function shownName(title: string): string {
  return title.trim() ? title : t("library.move.untitled");
}

// Loại Chương có dãy số riêng: «1.1» của nó trùng số với Chương chính.
const SIDE_STORY = "side";

// Tên cảnh đã có bản văn, kèm số trong Chương: «12.1 · Gặp ông lái đò». Ngoại truyện ghi rõ loại; Chương không có số
// thì ghi tên Chương, vì riêng thứ tự cảnh không nói cảnh ở đâu.
export function writtenSceneLabel(
  chapter: Pick<TlNarrativeChapter, "kind_id" | "number" | "title">,
  { number, title }: Pick<TlNarrativeScene, "number" | "title">,
): string {
  const name = shownName(title);
  if (chapter.number === null)
    return t("timeline.scene.numbered_in", {
      chapter: chapter.title || t("library.chapter.untitled"),
      number,
      name,
    });
  return t(
    chapter.kind_id === SIDE_STORY
      ? "timeline.scene.numbered_side"
      : "timeline.scene.numbered",
    { number, name },
  );
}
