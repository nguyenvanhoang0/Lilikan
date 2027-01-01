// Tìm, đi tới và thay trong một Doc đang mở (phiếu P-B74). Chỗ khớp chỉ được tô bằng decoration của
// ProseMirror, không thành dấu định dạng, nên không bao giờ vào nội dung lưu.
import type { Editor } from "@tiptap/core";
import { closeHistory } from "@tiptap/pm/history";
import type { Node as ProseMirrorNode } from "@tiptap/pm/model";
import {
  Plugin,
  PluginKey,
  TextSelection,
  type EditorState,
  type Transaction,
} from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import { REPLACE_META, type ReplaceKind } from "./activity-marks";
import {
  firstCaseDiffers,
  matchRun,
  splitGraphemes,
  type TextRange,
} from "./find-match";
import { INVALID_TEXT } from "./text-guard";
import { SEARCH_MOVE } from "./writing-spot.svelte";

export interface FindSnapshot {
  // Số thứ tự của chỗ đang xem, từ 1; 0 khi không có kết quả.
  readonly current: number;
  readonly total: number;
  readonly editable: boolean;
}

export interface Finder {
  // Bắt đầu tìm từ đầu vùng chọn; trả chữ đang chọn để điền sẵn, rỗng khi vùng chọn không nằm trong một dải chữ.
  start(): string;
  setQuery(query: string, matchCase: boolean): void;
  next(): void;
  previous(): void;
  // Bộ gõ đang ghép chữ trong ô của thanh tìm: chưa thay gì cho tới khi chốt (bất biến 6).
  setInputComposing(composing: boolean): void;
  // Số chỗ sẽ thay và số chỗ khác hoa thường ở ký tự đầu, để hỏi trước khi thay tất cả.
  preview(): { total: number; caseDiffers: number };
  // Trả số chỗ đã thay; 0 khi không được thay.
  replaceCurrent(text: string): number;
  replaceAll(text: string): number;
  // Bỏ mọi chỗ tô, đặt con trỏ ở đầu chỗ đang xem rồi về vùng viết.
  close(): void;
  // Tô chỗ khớp của một kết quả Tìm kiếm (P-F39), tới khi sửa bài hay tìm trong bài.
  mark(range: TextRange): void;
  snapshot(): FindSnapshot;
  subscribe(listener: () => void): () => void;
}

// Chữ thay hợp lệ: MHT-12, và không có xuống dòng vì chỗ khớp luôn nằm trong một đoạn.
export function isReplacementText(text: string): boolean {
  return !INVALID_TEXT.test(text) && !/[\n\r]/.test(text);
}

interface FindState {
  readonly query: string;
  readonly matchCase: boolean;
  // Chỗ hiện tại là kết quả đầu tiên từ vị trí này trở đi, quay vòng: giữ vị trí, không giữ số thứ tự.
  readonly anchor: number;
  readonly matches: readonly TextRange[];
  readonly decorations: DecorationSet;
  // Bản văn đã đổi trong lúc bộ gõ đang ghép chữ, chưa tính lại.
  readonly stale: boolean;
  // Chỗ khớp của kết quả Tìm kiếm đã mở bài này.
  readonly marked: TextRange | null;
}

type FindUpdate = Partial<
  Pick<FindState, "query" | "matchCase" | "anchor" | "marked">
>;

const findKey = new PluginKey<FindState>("find");

interface Run {
  // Vị trí so với đầu nội dung của khối chữ.
  readonly offset: number;
  readonly graphemes: ReturnType<typeof splitGraphemes>;
}

// Nút của ProseMirror không đổi sau khi tạo: khối không sửa thì khỏi tách lại sau mỗi phím.
const runsByBlock = new WeakMap<ProseMirrorNode, Run[]>();

// Dải chữ của một khối: nối qua ranh giới định dạng, ngắt ở mọi nút không phải chữ (xuống dòng trong đoạn).
function runsOf(block: ProseMirrorNode): Run[] {
  const known = runsByBlock.get(block);
  if (known) return known;
  const runs: Run[] = [];
  let text = "";
  let offset = 0;
  const flush = () => {
    if (text.length > 0) runs.push({ offset, graphemes: splitGraphemes(text) });
    text = "";
  };
  block.forEach((child, at) => {
    if (!child.isText) {
      flush();
      return;
    }
    if (text.length === 0) offset = at;
    text += child.text ?? "";
  });
  flush();
  runsByBlock.set(block, runs);
  return runs;
}

function findAll(
  doc: ProseMirrorNode,
  query: string,
  matchCase: boolean,
): TextRange[] {
  if (query.length === 0) return [];
  const wanted = splitGraphemes(query);
  const matches: TextRange[] = [];
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    for (const run of runsOf(node)) {
      const start = pos + 1 + run.offset;
      for (const range of matchRun(run.graphemes, wanted, matchCase))
        matches.push({ from: start + range.from, to: start + range.to });
    }
    return false;
  });
  return matches;
}

function currentIndex(state: FindState): number {
  if (state.matches.length === 0) return -1;
  const index = state.matches.findIndex(({ from }) => from >= state.anchor);
  return index === -1 ? 0 : index;
}

function decorate(doc: ProseMirrorNode, state: FindState): DecorationSet {
  if (state.query.length === 0 && state.marked) {
    const { from, to } = state.marked;
    return DecorationSet.create(doc, [
      Decoration.inline(from, to, { class: "find-hit find-current" }),
    ]);
  }
  const current = currentIndex(state);
  return DecorationSet.create(
    doc,
    state.matches.map(({ from, to }, index) =>
      Decoration.inline(from, to, {
        class: index === current ? "find-hit find-current" : "find-hit",
      }),
    ),
  );
}

function recompute(state: FindState, doc: ProseMirrorNode): FindState {
  const matches = findAll(doc, state.query, state.matchCase);
  const next = { ...state, matches, stale: false };
  return { ...next, decorations: decorate(doc, next) };
}

function applyFind(
  tr: Transaction,
  state: FindState,
  composing: boolean,
): FindState {
  const update = tr.getMeta(findKey) as FindUpdate | undefined;
  if (update === undefined && !tr.docChanged) return state;
  let next = state;
  if (tr.docChanged && state.query.length > 0) {
    const current = state.matches[currentIndex(state)];
    next = {
      ...state,
      anchor: tr.mapping.map(current?.from ?? state.anchor, 1),
      matches: state.matches.map(({ from, to }) => {
        const start = tr.mapping.map(from, 1);
        return { from: start, to: Math.max(start, tr.mapping.map(to, -1)) };
      }),
      decorations: state.decorations.map(tr.mapping, tr.doc),
      stale: true,
    };
  } else if (tr.docChanged) {
    next = { ...state, anchor: tr.mapping.map(state.anchor, 1), marked: null };
  }
  // Đang ghép chữ thì chỉ dời chỗ tô theo bản văn; tính lại khi chốt (bất biến 6).
  if (composing)
    return update === undefined ? next : { ...next, ...update, stale: true };
  return recompute({ ...next, ...update }, tr.doc);
}

export function createFinder(editor: Editor): Finder {
  const listeners = new Set<() => void>();
  let inputComposing = false;
  const notify = () => listeners.forEach((listener) => listener());
  const read = (state: EditorState = editor.state): FindState =>
    findKey.getState(state) as FindState;
  const update = (change: FindUpdate) =>
    editor.view.dispatch(editor.state.tr.setMeta(findKey, change));

  editor.registerPlugin(
    new Plugin<FindState>({
      key: findKey,
      state: {
        init: () => ({
          query: "",
          matchCase: false,
          anchor: 0,
          matches: [],
          decorations: DecorationSet.empty,
          stale: false,
          marked: null,
        }),
        apply: (tr, state) => applyFind(tr, state, editor.view.composing),
      },
      props: {
        decorations: (state) => read(state).decorations,
        handleDOMEvents: {
          // Giao dịch cuối của bộ gõ có thể đến khi cờ ghép chữ chưa tắt: tính lại sau sự kiện kết thúc.
          compositionend: () => {
            setTimeout(() => {
              if (!editor.isDestroyed && !editor.view.composing && read().stale)
                update({});
            }, 0);
            return false;
          },
        },
      },
      // Chạy sau mỗi lần trạng thái hoặc quyền sửa của vùng viết đổi.
      view: () => ({ update: notify }),
    }),
  );

  const reveal = () => {
    editor.view.dom
      .querySelector(".find-current")
      ?.scrollIntoView({ block: "nearest" });
  };

  const move = (step: 1 | -1) => {
    const state = read();
    const count = state.matches.length;
    if (count === 0) return;
    const index = (currentIndex(state) + step + count) % count;
    update({ anchor: state.matches[index]?.from ?? 0 });
    reveal();
  };

  // Thay các chỗ đã chốt trong một giao dịch, là một bước hoàn tác riêng ở cả hai phía (bất biến 3, 4).
  const replace = (
    pick: (state: FindState) => readonly TextRange[],
    text: string,
  ): number => {
    const find = read();
    // Gọi bằng mã vẫn đổi được Doc chỉ đọc, nên lệnh tự kiểm.
    if (
      !editor.isEditable ||
      editor.view.composing ||
      inputComposing ||
      find.stale ||
      !isReplacementText(text)
    )
      return 0;
    const ranges = pick(find);
    const last = ranges.at(-1);
    if (last === undefined) return 0;
    const { doc, schema } = editor.state;
    const tr = editor.state.tr;
    // Từ cuối lên đầu: chỗ chưa thay giữ nguyên vị trí.
    for (const { from, to } of [...ranges].reverse()) {
      if (text.length === 0) tr.delete(from, to);
      else tr.replaceWith(from, to, schema.text(text, doc.nodeAt(from)?.marks));
    }
    const kind: ReplaceKind = text.length === 0 ? "delete" : "paste";
    tr.setMeta(REPLACE_META, kind);
    // Đi tiếp từ sau chữ vừa thay, không dừng lại trong chính nó.
    tr.setMeta(findKey, { anchor: tr.mapping.map(last.to, 1) });
    editor.view.dispatch(closeHistory(tr));
    editor.view.dispatch(closeHistory(editor.state.tr));
    reveal();
    return ranges.length;
  };

  return {
    start: () => {
      const { doc, selection } = editor.state;
      // Ctrl+A chọn từ ngoài đoạn: Chương một đoạn thì vẫn là chọn trọn chữ của đoạn đó.
      const wholeDoc = selection.from === 0 && doc.childCount === 1;
      const { $from, $to, from, to } = wholeDoc
        ? TextSelection.between(doc.resolve(0), doc.resolve(doc.content.size))
        : selection;
      update({ anchor: from });
      if (!$from.sameParent($to) || !$from.parent.isTextblock) return "";
      let whole = true;
      doc.nodesBetween(from, to, (node) => {
        if (node.isInline && !node.isText) whole = false;
      });
      return whole ? doc.textBetween(from, to) : "";
    },
    setQuery: (query, matchCase) => {
      update({ query, matchCase, marked: null });
      reveal();
    },
    next: () => move(1),
    previous: () => move(-1),
    setInputComposing: (composing) => {
      inputComposing = composing;
    },
    preview: () => {
      const { matches, query } = read();
      const { doc } = editor.state;
      return {
        total: matches.length,
        caseDiffers: matches.filter(({ from, to }) =>
          firstCaseDiffers(doc.textBetween(from, to), query),
        ).length,
      };
    },
    replaceCurrent: (text) =>
      replace((state) => {
        const current = state.matches[currentIndex(state)];
        return current === undefined ? [] : [current];
      }, text),
    replaceAll: (text) => replace((state) => state.matches, text),
    close: () => {
      const state = read();
      const current = state.matches[currentIndex(state)];
      const tr = editor.state.tr.setMeta(findKey, { query: "" });
      if (current !== undefined)
        tr.setSelection(TextSelection.create(tr.doc, current.from)).setMeta(
          SEARCH_MOVE,
          true,
        );
      editor.view.dispatch(tr);
      inputComposing = false;
      editor.view.focus();
    },
    mark: (marked) => update({ marked }),
    snapshot: () => {
      const state = read();
      return {
        current: currentIndex(state) + 1,
        total: state.matches.length,
        editable: editor.isEditable,
      };
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}
