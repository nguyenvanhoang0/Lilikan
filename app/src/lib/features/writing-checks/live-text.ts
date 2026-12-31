// Đọc bài đang viết cho Kiểm tra và tô chỗ được chỉ tới (phiếu P-B98). Tô bằng lớp trang trí: không đổi nội dung,
// không vào lịch sử hoàn tác. Bài đổi thì các chỗ tô dời theo, chỗ nào bị sửa chữ thì thôi tô (phiếu P-E27).
import type { Editor } from "@tiptap/core";
import { createSubscriber } from "svelte/reactivity";
import type { Node as ProseMirrorNode } from "@tiptap/pm/model";
import {
  Plugin,
  PluginKey,
  type EditorState,
  type Transaction,
} from "@tiptap/pm/state";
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

const markKey = new PluginKey<DecorationSet>("writing-check");

function decorate(
  doc: ProseMirrorNode,
  ranges: readonly TextRange[],
): DecorationSet {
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
  return DecorationSet.create(doc, marks);
}

const hasMarks = (state: EditorState): boolean =>
  (markKey.getState(state)?.find().length ?? 0) > 0;

export function addCheckMarks(editor: Editor): void {
  if (markKey.get(editor.state)) return;
  editor.registerPlugin(
    new Plugin<DecorationSet>({
      key: markKey,
      state: {
        init: () => DecorationSet.empty,
        apply(tr, current) {
          const ranges = tr.getMeta(markKey) as
            readonly TextRange[] | undefined;
          if (ranges) return decorate(tr.doc, ranges);
          return tr.docChanged ? follow(current, tr) : current;
        },
      },
      props: {
        decorations: (state) => markKey.getState(state),
        // Esc trong trang viết thôi tô, và vẫn làm việc thường của nó.
        handleKeyDown(view, event) {
          if (
            event.key === "Escape" &&
            !event.isComposing &&
            hasMarks(view.state)
          )
            view.dispatch(view.state.tr.setMeta(markKey, []));
          return false;
        },
      },
    }),
  );
}

export function markRanges(editor: Editor, ranges: readonly TextRange[]): void {
  if (ranges.length === 0 && !hasMarks(editor.state)) return;
  editor.view.dispatch(editor.state.tr.setMeta(markKey, ranges));
}

// Tô rồi cuộn tới chỗ đầu tiên; không đụng con trỏ và focus.
export function showRanges(editor: Editor, ranges: readonly TextRange[]): void {
  markRanges(editor, ranges);
  editor.view.dom
    .querySelector(".check-hit")
    ?.scrollIntoView({ block: "center" });
}

// Dòng đang được tô trên trang. Bấm dòng khác thì tô dòng đó, bấm lại hoặc Esc thì thôi tô (phiếu P-E27).
export class CheckMarker {
  readonly #editor: Editor;
  #key: string | undefined;
  readonly #subscribe = createSubscriber((update) => {
    this.#editor.on("transaction", update);
    return () => {
      this.#editor.off("transaction", update);
    };
  });

  constructor(editor: Editor) {
    this.#editor = editor;
    addCheckMarks(editor);
  }

  get active(): string | undefined {
    this.#subscribe();
    return !this.#editor.isDestroyed && hasMarks(this.#editor.state)
      ? this.#key
      : undefined;
  }

  toggle(key: string, ranges: readonly TextRange[]): void {
    if (this.active === key) {
      this.clear();
      return;
    }
    this.#key = key;
    showRanges(this.#editor, ranges);
  }

  clear(): void {
    this.#key = undefined;
    if (!this.#editor.isDestroyed) markRanges(this.#editor, []);
  }
}
