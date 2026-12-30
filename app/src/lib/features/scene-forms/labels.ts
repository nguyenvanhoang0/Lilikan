// Chữ có tham số dùng ở nhiều màn của thư mục (phiếu P-B71).
import { t } from "../../i18n/translate";
import { showToast } from "../../shell/toast";
import type { TlSceneType } from "../../types/gen/TlSceneType";
import {
  LOST,
  type ChapterItem,
  type PartPassage,
  type Passage,
  type SceneItem,
} from "./scenes";

export function passageLabel({ first, last }: Passage): string {
  return first === last
    ? t("scene_forms.passage.single", { first })
    : t("scene_forms.passage.range", { first, last });
}

export const chapterLabel = ({ chapter_no, title }: ChapterItem): string =>
  chapter_no === null
    ? title
    : t("scene_forms.panel.chapter", { chapter: chapter_no });

// Nơi neo của cảnh, ví dụ «Bản văn · Chương 12, đoạn 2–3».
export const anchorLabel = (chapter: ChapterItem, passage: Passage): string =>
  t("scene_forms.anchor", {
    chapter: chapterLabel(chapter),
    passage: passageLabel(passage),
  });

const BUILTIN_TYPES = [
  "action",
  "dialogue",
  "rest",
  "info",
  "flashback",
  "transition",
] as const;

// Truyện chưa có Timeline thì kho chưa có danh mục; cảnh đầu tiên tạo Timeline kèm sáu loại có sẵn.
export const sceneTypes = (
  types: readonly TlSceneType[] = [],
): readonly Pick<TlSceneType, "type_code" | "name">[] =>
  types.length > 0
    ? types
    : BUILTIN_TYPES.map((type_code) => ({
        type_code,
        name: t(`scene_forms.type.${type_code}`),
      }));

// Dòng vị trí của một phần, kèm loại cảnh khi có.
export function placeLabel(scene: SceneItem, part: PartPassage): string {
  if (part === LOST) return t("scene_forms.panel.lost");
  const passage = passageLabel(part);
  const type =
    scene.type_name ??
    (scene.type_code === null
      ? null
      : t(`scene_forms.type.${scene.type_code}`));
  return type === null
    ? t("scene_forms.panel.passage_only", { passage })
    : t("scene_forms.panel.passage", { passage, type });
}

// Báo việc vừa làm kèm Hoàn tác; hoàn tác xong báo lại bằng câu riêng.
export function toastUndo(
  message: string,
  undoneKey: string,
  undo: () => void,
): void {
  showToast({
    message,
    onundo: () => {
      undo();
      showToast({ message: t(undoneKey) });
    },
  });
}
