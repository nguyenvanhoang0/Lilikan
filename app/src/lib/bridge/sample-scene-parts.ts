// Cảnh còn tiếp ở Chương sau trong bộ lệnh mẫu (phiếu P-K46), theo luật của lõi ở `m04_tl/reader/continued.rs` và
// `m04_tl/part_split.rs`. Lượt chia Chương mẫu chuyển phần cảnh theo cả đoạn, không theo chỗ cắt giữa đoạn.
import type { ChapterId } from "../types/gen/ChapterId";
import type { DocId } from "../types/gen/DocId";
import type { TlScenePartSplitReq } from "../types/gen/TlScenePartSplitReq";
import type { TlSceneOrigin } from "../types/gen/TlSceneOrigin";
import type { TlTextBoundary } from "../types/gen/TlTextBoundary";
import type { fail as failCommand } from "./sample-commands";

export interface SamplePart {
  readonly part_id: string;
  readonly doc_id: DocId;
  readonly start: TlTextBoundary;
  readonly end: TlTextBoundary;
}

interface PartedScene {
  readonly scene_id: string;
  readonly archived: boolean;
  parts?: SamplePart[];
}

// Mọi Chương của Truyện theo thứ tự kể, kể cả Chương ở Lưu trữ.
export interface SampleChapterPlace {
  readonly chapter_id: ChapterId;
  readonly kind_id: string;
  readonly number: number | null;
  readonly title: string;
  readonly doc_id: DocId | null;
  readonly archived: boolean;
}

// Một lượt tách đã ghi, để nhận ra lượt gửi lại và hoàn tác đúng lượt.
export interface SamplePartSplit {
  readonly request: Omit<TlScenePartSplitReq, "op_id">;
  readonly kept: number;
  readonly parts: readonly string[];
  undone?: boolean;
}

type Fail = typeof failCommand;

export function continuedIn<S extends PartedScene>(
  scenes: readonly S[],
  doc: { doc_id: DocId; paragraphs: readonly { id: string }[] } | null,
  places: readonly SampleChapterPlace[],
): { scene: S; paragraph: number; origin: TlSceneOrigin }[] {
  if (!doc) return [];
  const at = (id: DocId) => places.findIndex(({ doc_id }) => doc_id === id);
  return scenes
    .flatMap((scene) => {
      const [head, ...rest] = scene.parts ?? [];
      const here = rest.find(({ doc_id }) => doc_id === doc.doc_id);
      if (!here || head.doc_id === doc.doc_id) return [];
      const first = places.at(at(head.doc_id));
      const shown = at(head.doc_id) >= 0 && first && !first.archived;
      return [
        {
          scene,
          paragraph: doc.paragraphs.findIndex(
            ({ id }) => id === here.start.paragraph_id,
          ),
          origin: {
            first_chapter: shown
              ? {
                  chapter_id: first.chapter_id,
                  kind_id: first.kind_id,
                  number: first.number,
                  title: first.title,
                }
              : null,
            follows: at(head.doc_id) < at(doc.doc_id),
          },
        },
      ];
    })
    .sort(
      (a, b) =>
        Number(b.origin.follows) - Number(a.origin.follows) ||
        Number(a.paragraph < 0) - Number(b.paragraph < 0) ||
        a.paragraph - b.paragraph,
    );
}

// Số phần ở lại cảnh cũ khi tách từ Chương này. Chỉ nhận khi phần đầu của cảnh ở Chương đứng trước.
export function partsBefore(
  parts: readonly SamplePart[],
  chapterId: ChapterId,
  places: readonly SampleChapterPlace[],
  fail: Fail,
): number {
  const order = parts.map((part) =>
    places.findIndex(({ doc_id }) => doc_id === part.doc_id),
  );
  const wanted = places.findIndex(({ chapter_id }) => chapter_id === chapterId);
  const index = order.indexOf(wanted);
  return wanted >= 0 && index > 0 && (order[0] ?? 0) < wanted
    ? index
    : fail("input.invalid");
}

export const samePartSplit = (
  a: SamplePartSplit["request"],
  b: SamplePartSplit["request"],
): boolean =>
  a.context_id === b.context_id &&
  a.scene_id === b.scene_id &&
  a.chapter_id === b.chapter_id;

// Phần của các cảnh chạm một trong các bài, để biết sau lượt chia có gì gắn thêm.
const partsIn = (scenes: readonly PartedScene[], docs: readonly DocId[]) =>
  scenes
    .filter(({ parts }) => parts?.some(({ doc_id }) => docs.includes(doc_id)))
    .map(({ scene_id, parts = [] }) => ({ scene_id, parts }));

export interface SampleCutParts {
  readonly before: readonly { scene_id: string; parts: SamplePart[] }[];
  readonly after: string;
}

interface Half {
  readonly doc_id: DocId;
  readonly paragraphs: readonly { id: string; text: string }[];
}

// Phần cảnh đi theo chữ khi chia Chương; cảnh vắt qua chỗ chia có thêm một phần ở bài sau.
export function cutSceneParts(
  scenes: readonly PartedScene[],
  first: Half,
  second: Half,
): SampleCutParts {
  const before = structuredClone(partsIn(scenes, [first.doc_id]));
  const moved = ({ paragraph_id }: TlTextBoundary) =>
    second.paragraphs.some(({ id }) => id === paragraph_id);
  const last = first.paragraphs.at(-1);
  const start = second.paragraphs.at(0);
  for (const scene of scenes)
    scene.parts = scene.parts?.flatMap((part) => {
      if (part.doc_id !== first.doc_id) return [part];
      if (moved(part.start)) return [{ ...part, doc_id: second.doc_id }];
      if (!moved(part.end) || !last || !start) return [part];
      const end = { paragraph_id: last.id, offset: [...last.text].length };
      return [
        { ...part, end },
        {
          part_id: crypto.randomUUID(),
          doc_id: second.doc_id,
          start: { paragraph_id: start.id, offset: 0 },
          end: part.end,
        },
      ];
    });
  const after = JSON.stringify(partsIn(scenes, [first.doc_id, second.doc_id]));
  return { before, after };
}

// Trả phần cảnh về trước lượt chia; `false` khi sau đó đã có phần thêm, bớt hay sang cảnh khác.
export function joinSceneParts(
  scenes: readonly PartedScene[],
  docs: readonly DocId[],
  { before, after }: SampleCutParts,
): boolean {
  if (JSON.stringify(partsIn(scenes, docs)) !== after) return false;
  for (const { scene_id, parts } of before) {
    const scene = scenes.find((item) => item.scene_id === scene_id);
    if (scene) scene.parts = structuredClone(parts);
  }
  return true;
}
