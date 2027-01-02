// Tìm cảnh theo tên và tóm tắt trên bảng đang vẽ (phiếu P-F82): so chữ đã bỏ dấu, trả vị trí trong chữ gốc để tô.
import { foldVi } from "../../text/fold-vi";
import type { BoardScene } from "./timeline";

// [đầu, cuối) theo đơn vị UTF-16 của chữ gốc.
export type Range = readonly [number, number];

export interface SceneHit {
  readonly title: Range | null;
  readonly summary: Range | null;
}

// Độ dài của từng ký tự sau khi bỏ dấu; truyện dài lặp lại rất ít ký tự khác nhau.
const foldedLengths = new Map<string, number>();

function foldedLength(letter: string): number {
  let length = foldedLengths.get(letter);
  if (length === undefined) {
    length = foldVi(letter).length;
    foldedLengths.set(letter, length);
  }
  return length;
}

// Đổi khoảng trên chữ đã bỏ dấu về chữ gốc. Dấu kết hợp đứng rời đi cùng chữ trước nó.
export function rangeInText(text: string, from: number, to: number): Range {
  let folded = 0;
  let at = 0;
  let start: number | null = null;
  for (const letter of text) {
    const length = foldedLength(letter);
    if (folded >= to && length > 0) break;
    if (start === null && folded + length > from) start = at;
    folded += length;
    at += letter.length;
  }
  return [start ?? at, at];
}

interface FoldedScene {
  readonly title: string;
  readonly summary: string;
}

// Mỗi lần đọc lại bảng là các cảnh mới, nên chữ đã bỏ dấu mất theo cảnh cũ.
const folded = new WeakMap<BoardScene, FoldedScene>();

function foldScene(scene: BoardScene): FoldedScene {
  let known = folded.get(scene);
  if (!known) {
    known = {
      title: foldVi(scene.title),
      summary: foldVi(scene.summary ?? ""),
    };
    folded.set(scene, known);
  }
  return known;
}

export const needleOf = (query: string): string => foldVi(query.trim());

// Các cảnh khớp, giữ thứ tự nhận vào. `needle` là kết quả của `needleOf`; rỗng thì không cảnh nào khớp.
export function findScenes(
  scenes: readonly BoardScene[],
  needle: string,
): ReadonlyMap<string, SceneHit> {
  const hits = new Map<string, SceneHit>();
  if (!needle) return hits;
  const rangeOf = (text: string, plain: string): Range | null => {
    const from = plain.indexOf(needle);
    return from < 0 ? null : rangeInText(text, from, from + needle.length);
  };
  for (const scene of scenes) {
    const plain = foldScene(scene);
    const title = rangeOf(scene.title, plain.title);
    const summary = rangeOf(scene.summary ?? "", plain.summary);
    if (title || summary) hits.set(scene.scene_id, { title, summary });
  }
  return hits;
}
