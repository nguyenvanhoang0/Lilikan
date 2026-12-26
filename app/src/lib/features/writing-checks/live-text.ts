// Đọc bài đang viết cho Kiểm tra và tô chỗ được chỉ tới (phiếu P-B98). Tô bằng lớp trang trí: không đổi nội dung,
// không vào lịch sử hoàn tác, và mất ngay khi bài đổi.
import type { Editor } from "@tiptap/core";
import type { Node as ProseMirrorNode } from "@tiptap/pm/model";
import { Plugin, PluginKey } from "@tiptap/pm/state";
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
  editor.on("update", wait);
  read();
  return {
    flush: () => {
      if (timer !== undefined && !editor.view.composing) read();
    },
    stop: () => {
      clearTimeout(timer);
      editor.off("update", wait);
    },
  };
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
          Decoration.inline(start + range.start, start + range.end, {
            class: "check-hit",
          }),
        );
  });
  return DecorationSet.create(doc, marks);
}

export function addCheckMarks(editor: Editor): void {
  editor.registerPlugin(
    new Plugin<DecorationSet>({
      key: markKey,
      state: {
        init: () => DecorationSet.empty,
        apply(tr, current) {
          const ranges = tr.getMeta(markKey) as
            readonly TextRange[] | undefined;
          if (ranges) return decorate(tr.doc, ranges);
          return tr.docChanged ? DecorationSet.empty : current;
        },
      },
      props: { decorations: (state) => markKey.getState(state) },
    }),
  );
}

export function markRanges(editor: Editor, ranges: readonly TextRange[]): void {
  editor.view.dispatch(editor.state.tr.setMeta(markKey, ranges));
}

// Tô rồi cuộn tới chỗ đầu tiên; không đụng con trỏ và focus.
export function showRanges(editor: Editor, ranges: readonly TextRange[]): void {
  markRanges(editor, ranges);
  editor.view.dom
    .querySelector(".check-hit")
    ?.scrollIntoView({ block: "center" });
}
