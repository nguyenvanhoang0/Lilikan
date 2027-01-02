// Đọc bài đang viết cho Kiểm tra và tô chỗ được chỉ tới (phiếu P-B98). Tô bằng lớp trang trí: không đổi nội dung,
// không vào lịch sử hoàn tác. Bài đổi thì các chỗ tô dời theo, chỗ nào bị sửa chữ thì thôi tô (phiếu P-E27). Dòng đang tô
// có lượt đi qua từng chỗ, tính theo các chỗ còn tô chứ không theo kết quả tìm mới (phiếu P-F79).
import type { Editor } from "@tiptap/core";
import { createSubscriber } from "svelte/reactivity";
import type { Node as ProseMirrorNode } from "@tiptap/pm/model";
import { Plugin, PluginKey, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import type { CheckParagraph, TextRange } from "./tokens";

// Chờ ngừng gõ chừng này rồi mới tính lại; chưa có trong `tham_so_mac_dinh.toml`.
export const RECHECK_DELAY_MS = 400;

function eachBlock(
  doc: ProseMirrorNode,
  visit: (block: ProseMirrorNode, start: number) => void,
): void {
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    visit(node, pos + 1);
    return false;
  });
}

// Xuống dòng trong đoạn thành một ký tự, nên vị trí trong chữ bằng vị trí trong đoạn của Doc.
export function readParagraphs(doc: ProseMirrorNode): CheckParagraph[] {
  const paragraphs: CheckParagraph[] = [];
  eachBlock(doc, (block) =>
    paragraphs.push({
      id: String(block.attrs.id),
      text: block.textBetween(0, block.content.size, "\n", "\n"),
      heading: block.type.name === "heading",
    }),
  );
  return paragraphs;
}

export interface TextWatch {
  // Đọc ngay phần đang chờ, để chỗ sắp tô khớp với chữ trên trang.
  flush(): void;
  stop(): void;
}

export function watchText(
  editor: Editor,
  onread: (paragraphs: CheckParagraph[]) => void,
): TextWatch {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const read = () => {
    clearTimeout(timer);
    timer = undefined;
    onread(readParagraphs(editor.state.doc));
  };
  const wait = () => {
    clearTimeout(timer);
    timer = setTimeout(() => {
      // Bộ gõ đang ghép chữ thì đợi thêm một lượt.
      if (editor.view.composing) wait();
      else read();
    }, RECHECK_DELAY_MS);
  };
  // `transaction` chứ không phải `update`: bài được thay từ ngoài không phát `update`.
  const changed = ({ transaction }: { transaction: Transaction }) => {
    if (transaction.docChanged) wait();
  };
  editor.on("transaction", changed);
  read();
  return {
    flush: () => {
      if (timer !== undefined && !editor.view.composing) read();
    },
    stop: () => {
      clearTimeout(timer);
      editor.off("transaction", changed);
    },
  };
}

interface MarkSpec {
  // Chữ lúc tô; khác đi thì chỗ này đã bị sửa.
  readonly text: string;
}

const LETTER = /[\p{L}\p{M}\p{Nd}]/u;

const textAt = (doc: ProseMirrorNode, from: number, to: number): string =>
  doc.textBetween(
    Math.max(0, from),
    Math.min(doc.content.size, to),
    "\n",
    "\n",
  );

// Dời chỗ tô theo bản văn; chỗ mà chữ bên trong đổi, hoặc bị gõ dính thêm chữ, thì bỏ.
function follow(current: DecorationSet, tr: Transaction): DecorationSet {
  const moved = current.map(tr.mapping, tr.doc);
  const edited = moved.find().filter(({ from, to, spec }) => {
    const { text } = spec as MarkSpec;
    return (
      textAt(tr.doc, from, to) !== text ||
      LETTER.test(textAt(tr.doc, from - 1, from)) ||
      LETTER.test(textAt(tr.doc, to, to + 1))
    );
  });
  return moved.remove(edited);
}

// Một lượt đi qua các chỗ của một dòng.
interface Walk {
  readonly key: string;
  readonly marks: DecorationSet;
  // Số chỗ lúc bắt đầu.
  readonly started: number;
  // Chỗ đang đứng: `spec` của nó, và vị trí để biết chỗ kế khi chính nó vừa bị sửa.
  readonly here: MarkSpec | null;
  readonly position: number;
  // Các chỗ tô, kèm chỗ đang đứng tô đậm hơn.
  readonly shown: DecorationSet;
}

type WalkChange =
  | {
      readonly kind: "start";
      readonly key: string;
      readonly ranges: readonly TextRange[];
    }
  | { readonly kind: "step"; readonly by: -1 | 1 }
  | { readonly kind: "stop" };

// Dòng đang được tô, cho cột hiện.
export interface ActiveWalk {
  readonly key: string;
  // Số chỗ còn tô; 0 khi đã sửa hết.
  readonly total: number;
  // Đang ở chỗ thứ mấy, tính từ 1; null khi chỗ đó vừa bị sửa.
  readonly at: number | null;
  // Dòng chỉ có một chỗ thì không có lượt đi.
  readonly many: boolean;
  // Các chỗ còn tô, theo đoạn.
  readonly ranges: readonly TextRange[];
}

const walkKey = new PluginKey<Walk | null>("writing-check");

// Số bảng đang dùng chỗ tô của một editor: cột, và bản của nó trong cửa sổ lớn.
const users = new WeakMap<Editor, number>();

const placesOf = ({ marks }: Walk): Decoration[] =>
  marks.find().sort((a, b) => a.from - b.from);

function withShown(doc: ProseMirrorNode, walk: Omit<Walk, "shown">): Walk {
  const at = walk.marks.find().find(({ spec }) => spec === walk.here);
  return {
    ...walk,
    here: at ? walk.here : null,
    position: at?.from ?? walk.position,
    shown:
      at && walk.started > 1
        ? walk.marks.add(doc, [
            Decoration.inline(at.from, at.to, { class: "check-here" }),
          ])
        : walk.marks,
  };
}

function startWalk(
  doc: ProseMirrorNode,
  key: string,
  ranges: readonly TextRange[],
): Walk | null {
  const marks: Decoration[] = [];
  eachBlock(doc, (block, start) => {
    for (const range of ranges)
      if (range.paragraphId === block.attrs.id)
        marks.push(
          Decoration.inline(
            start + range.start,
            start + range.end,
            { class: "check-hit" },
            {
              text: textAt(doc, start + range.start, start + range.end),
            } satisfies MarkSpec,
          ),
        );
  });
  if (marks.length === 0) return null;
  const first = marks.reduce((a, b) => (b.from < a.from ? b : a));
  return withShown(doc, {
    key,
    marks: DecorationSet.create(doc, marks),
    started: marks.length,
    here: first.spec as MarkSpec,
    position: first.from,
  });
}

// Đi vòng ở hai đầu. Chỗ đang đứng vừa bị sửa thì chỗ kế là chỗ gần nhất về phía đó.
function step(doc: ProseMirrorNode, walk: Walk, by: -1 | 1): Walk {
  const places = placesOf(walk);
  if (places.length === 0) return walk;
  const at = places.findIndex(({ spec }) => spec === walk.here);
  const after = places.findIndex(({ from }) => from >= walk.position);
  const gap = after === -1 ? places.length : after;
  const next = at === -1 ? (by === 1 ? gap : gap - 1) : at + by;
  const target = places[(next + places.length) % places.length];
  return withShown(doc, { ...walk, here: target.spec as MarkSpec });
}

function applyWalk(tr: Transaction, walk: Walk | null): Walk | null {
  const change = tr.getMeta(walkKey) as WalkChange | undefined;
  if (change?.kind === "start")
    return startWalk(tr.doc, change.key, change.ranges);
  if (change?.kind === "stop" || !walk) return null;
  if (change) return step(tr.doc, walk, change.by);
  if (!tr.docChanged) return walk;
  const marks = follow(walk.marks, tr);
  // Mất hết chỗ tô mà không phải do tác giả sửa: bài được thay từ ngoài, hoặc dòng chỉ có một chỗ.
  if (
    marks.find().length === 0 &&
    (walk.started === 1 || tr.getMeta("preventUpdate"))
  )
    return null;
  return withShown(tr.doc, {
    ...walk,
    marks,
    position: tr.mapping.map(walk.position),
  });
}

function addCheckMarks(editor: Editor): void {
  if (walkKey.get(editor.state)) return;
  editor.registerPlugin(
    new Plugin<Walk | null>({
      key: walkKey,
      state: { init: () => null, apply: applyWalk },
      props: {
        decorations: (state) => walkKey.getState(state)?.shown,
        // Esc trong trang viết thôi tô, và vẫn làm việc thường của nó.
        handleKeyDown(view, event) {
          if (
            event.key === "Escape" &&
            !event.isComposing &&
            walkKey.getState(view.state)
          )
            view.dispatch(
              view.state.tr.setMeta(walkKey, {
                kind: "stop",
              } satisfies WalkChange),
            );
          return false;
        },
      },
    }),
  );
}

// Dòng đang được tô trên trang. Bấm dòng khác thì tô dòng đó, bấm lại hoặc Esc thì thôi tô (phiếu P-E27). Lượt đi nằm
// trong trạng thái của editor, nên cột và cửa sổ lớn cùng thấy một dòng.
export class CheckMarker {
  readonly #editor: Editor;
  readonly #subscribe = createSubscriber((update) => {
    this.#editor.on("transaction", update);
    return () => {
      this.#editor.off("transaction", update);
    };
  });

  constructor(editor: Editor) {
    this.#editor = editor;
    addCheckMarks(editor);
    users.set(editor, (users.get(editor) ?? 0) + 1);
  }

  // Bảng đóng. Bảng cuối cùng đóng thì mới thôi tô.
  release(): void {
    const left = (users.get(this.#editor) ?? 1) - 1;
    users.set(this.#editor, left);
    if (left === 0) this.clear();
  }

  get #walk(): Walk | null {
    return this.#editor.isDestroyed
      ? null
      : (walkKey.getState(this.#editor.state) ?? null);
  }

  get active(): ActiveWalk | undefined {
    this.#subscribe();
    const walk = this.#walk;
    if (!walk) return undefined;
    const places = placesOf(walk);
    const at = places.findIndex(({ spec }) => spec === walk.here);
    return {
      key: walk.key,
      total: places.length,
      at: at === -1 ? null : at + 1,
      many: walk.started > 1,
      ranges: places.map(({ from, to }) => {
        const start = this.#editor.state.doc.resolve(from);
        return {
          paragraphId: String(start.parent.attrs.id),
          start: start.parentOffset,
          end: start.parentOffset + to - from,
        };
      }),
    };
  }

  // Tô rồi cuộn tới chỗ đầu tiên; không đụng con trỏ và focus.
  start(key: string, ranges: readonly TextRange[]): void {
    this.#change({ kind: "start", key, ranges });
    this.#reveal();
  }

  step(by: -1 | 1): void {
    this.#change({ kind: "step", by });
    this.#reveal();
  }

  clear(): void {
    if (this.#walk) this.#change({ kind: "stop" });
  }

  #change(change: WalkChange): void {
    if (this.#editor.isDestroyed) return;
    this.#editor.view.dispatch(this.#editor.state.tr.setMeta(walkKey, change));
  }

  #reveal(): void {
    const page = this.#editor.view.dom;
    (
      page.querySelector(".check-here") ?? page.querySelector(".check-hit")
    )?.scrollIntoView({ block: "center" });
  }
}
