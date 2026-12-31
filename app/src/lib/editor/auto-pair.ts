// Gõ thẳng dấu ngoặc trong vùng viết (phiếu P-F75): đang bôi chữ thì bọc, không bôi thì thêm luôn dấu đóng.
// Nhận theo chữ được gõ ra nên đúng trên mọi bàn phím. Không bao giờ chạy lúc bộ gõ đang ghép chữ: Telex dùng
// `[`, `]`, `{`, `}` để gõ ơ, ư. Cặp do app thêm chỉ được nhớ trong trạng thái của trình soạn, không ghi vào bản văn.
import { Extension } from "@tiptap/core";
import { closeHistory } from "@tiptap/pm/history";
import type { Node as PmNode, ResolvedPos } from "@tiptap/pm/model";
import {
  Plugin,
  PluginKey,
  TextSelection,
  type EditorState,
  type Transaction,
} from "@tiptap/pm/state";
import type { EditorView } from "@tiptap/pm/view";
import { selectedText, type TextRange } from "./selection";

// Giá trị của thiết lập `ed.quote_style` và `ed.auto_pair` trong danh_muc_ma.toml.
export const QUOTE_STYLES = ["curly", "straight"] as const;
export type QuoteStyle = (typeof QUOTE_STYLES)[number];
export const DEFAULT_QUOTE_STYLE: QuoteStyle = "curly";
export const DEFAULT_AUTO_PAIR = true;

type Signs = readonly [open: string, close: string];

const QUOTES = {
  '"': { curly: ["“", "”"], straight: ['"', '"'] },
  "'": { curly: ["‘", "’"], straight: ["'", "'"] },
} as const satisfies Record<string, Record<QuoteStyle, Signs>>;
type QuoteKey = keyof typeof QUOTES;
const isQuoteKey = (text: string): text is QuoteKey =>
  Object.hasOwn(QUOTES, text);

// Cặp của các phím còn lại; hai phím ngoặc kép, ngoặc đơn theo kiểu ở `QUOTES`.
const PAIRS = new Map<string, string>([
  ["(", ")"],
  ["[", "]"],
  ["{", "}"],
  ["«", "»"],
  ["“", "”"],
  ["‘", "’"],
  ["「", "」"],
  ["『", "』"],
  ["《", "》"],
  ["〈", "〉"],
  ["【", "】"],
]);

// Chỉ bọc, không tự đóng: người viết còn dùng < > làm ký hiệu.
const WRAP_ONLY = new Map<string, Signs>([["<", ["«", "»"]]]);

function signsOf(text: string, style: QuoteStyle): Signs | undefined {
  if (isQuoteKey(text)) return QUOTES[text][style];
  const close = PAIRS.get(text);
  return close === undefined ? undefined : [text, close];
}

// Hai kiểu của cùng một loại ngoặc thay được cho nhau khi bỏ cặp.
function sameKind([open, close]: Signs): readonly Signs[] {
  for (const { curly, straight } of Object.values(QUOTES))
    if (curly[0] === open || straight[0] === open) return [curly, straight];
  return [[open, close]];
}

const OPENING = /[\p{Ps}\p{Pi}]/u;
const LETTER = /[\p{L}\p{N}\p{M}]/u;
const LINE_START = /[\s\p{Pd}]/u;

// Dấu ngoặc gõ ngay sau `before` là dấu mở. Dấu thẳng không tự nói nó mở hay đóng: xét tiếp chữ trước nó.
function opensAfter(before: string): boolean {
  const last = before.at(-1);
  if (last === undefined || LINE_START.test(last) || OPENING.test(last))
    return true;
  return isQuoteKey(last) && opensAfter(before.slice(0, -1));
}

// Chữ `after` bên phải con trỏ cho phép thêm dấu đóng: hết đoạn, khoảng trắng, dấu câu hay dấu đóng.
function closesBefore(before: string, after: string): boolean {
  const next = /^./su.exec(after)?.[0];
  if (next === undefined || /\s/.test(next)) return true;
  if (isQuoteKey(next)) return !opensAfter(before);
  return /\p{P}/u.test(next) && !OPENING.test(next);
}

// Chữ hai bên một vị trí trong đoạn; chỗ xuống dòng chủ ý tính như đầu dòng. Chỉ cần vài chữ kề.
const NEAR = 32;
function around({ parent, parentOffset }: ResolvedPos): [string, string] {
  const text = (from: number, to: number) =>
    parent.textBetween(
      Math.max(0, from),
      Math.min(parent.content.size, to),
      "\n",
      "\n",
    );
  return [
    text(parentOffset - NEAR, parentOffset),
    text(parentOffset, parentOffset + NEAR),
  ];
}

// `text` mở và đóng bằng đúng một cặp, không phải hai cặp đứng ở hai đầu như «(a) và (b)».
function isOnePair(text: string, [open, close]: Signs): boolean {
  if (
    text.length < open.length + close.length ||
    !text.startsWith(open) ||
    !text.endsWith(close)
  )
    return false;
  const inner = text.slice(open.length, text.length - close.length);
  const [openSign, closeSign] = [open.trim(), close.trim()];
  let depth = 0;
  for (let at = 0; at < inner.length; at += 1) {
    const sign = inner[at];
    if (sign !== openSign && sign !== closeSign) continue;
    // Dấu lược giữa hai chữ («don’t») không đóng cặp nào.
    if (
      (sign === "'" || sign === "’") &&
      LETTER.test(inner[at - 1] ?? "") &&
      LETTER.test(inner[at + 1] ?? "")
    )
      continue;
    if (openSign === closeSign) return false;
    depth += sign === openSign ? 1 : -1;
    if (depth < 0) return false;
  }
  return depth === 0;
}

interface AddedPair {
  readonly open: TextRange;
  readonly close: TextRange;
  readonly signs: Signs;
  // Vừa bọc xong và phần chữ bên trong còn đang bôi.
  readonly wrapped: boolean;
}

interface PairState {
  // Cặp do app thêm mà con trỏ chưa rời, ngoài trước, trong sau.
  readonly pairs: readonly AddedPair[];
  // Con trỏ vừa rời dấu phân cảnh để nhận đúng chữ đang gõ.
  readonly moved: boolean;
}

interface PairMeta {
  readonly added?: AddedPair;
  readonly moved?: true;
}

const NOTHING: PairState = { pairs: [], moved: false };
const pairKey = new PluginKey<PairState>("autoPair");
const pairsOf = (state: EditorState) => pairKey.getState(state)?.pairs ?? [];

const textAt = (doc: PmNode, { from, to }: TextRange) =>
  doc.textBetween(from, to, "\n", "\n");

// Chữ gõ sát mặt trong của cặp nằm giữa hai dấu, chữ gõ sát mặt ngoài nằm ngoài cặp.
const mapSign = ({ mapping }: Transaction, { from, to }: TextRange) => ({
  from: mapping.map(from, 1),
  to: mapping.map(to, -1),
});

// Cặp còn nguyên và con trỏ chưa rời, sau giao dịch `tr`.
function follow(
  tr: Transaction,
  pairs: readonly AddedPair[],
  added: AddedPair | undefined,
): readonly AddedPair[] {
  if (pairs.length === 0) return added ? [added] : pairs;
  const { doc, selection } = tr;
  const kept: AddedPair[] = added ? [added] : [];
  // Phần đang bôi, nới dần ra ngoài qua từng cặp vừa bọc sát nó.
  let chosen: TextRange = added?.wrapped
    ? { from: added.open.from, to: added.close.to }
    : selection;
  for (const pair of pairs.toReversed()) {
    const open = mapSign(tr, pair.open);
    const close = mapSign(tr, pair.close);
    const intact =
      open.from < open.to &&
      close.from < close.to &&
      textAt(doc, open) === pair.signs[0] &&
      textAt(doc, close) === pair.signs[1];
    if (!intact || selection.from < open.to || selection.to > close.from)
      continue;
    const wrapped =
      pair.wrapped && chosen.from === open.to && chosen.to === close.from;
    if (wrapped) chosen = { from: open.from, to: close.to };
    // Enter giữa cặp đưa hai dấu về hai đoạn: hết là một cặp. Vùng bôi qua nhiều đoạn thì còn đang bọc.
    else if (!doc.resolve(open.to).sameParent(doc.resolve(close.from)))
      continue;
    kept.unshift({ ...pair, open, close, wrapped });
  }
  return kept;
}

// Dời con trỏ khỏi dấu phân cảnh ngay trước lúc chữ được chèn: cùng một bước hoàn tác và một lượt báo với chữ đó.
export const beforeText = (tr: Transaction): Transaction =>
  closeHistory(tr)
    .setMeta(pairKey, { moved: true } satisfies PairMeta)
    .setMeta("preventUpdate", true);

// Bọc phần chữ đang bôi, hoặc bỏ cặp cùng loại đã có: cặp vừa bọc còn đang bôi, hay hai dấu nằm trong vùng bôi.
// Dấu mở vào đoạn đầu, dấu đóng vào đoạn cuối; mỗi dấu mang định dạng của chữ kề nó.
export function toggleWrap(
  state: EditorState,
  signs: Signs,
): Transaction | null {
  const range = selectedText(state);
  if (range === null) return null;
  const { doc, schema, selection, tr } = state;
  const kinds = sameKind(signs);
  const backward = selection.head < selection.anchor;
  const choose = (from: number, to: number) =>
    tr.setSelection(
      TextSelection.create(tr.doc, backward ? to : from, backward ? from : to),
    );

  const last = pairsOf(state).at(-1);
  if (
    last?.wrapped &&
    kinds.some(
      ([open, close]) => open === last.signs[0] && close === last.signs[1],
    )
  ) {
    tr.delete(last.close.from, last.close.to);
    tr.delete(last.open.from, last.open.to);
    return choose(last.open.from, last.close.from - last.signs[0].length);
  }

  const { from, to } = range;
  const text = textAt(doc, range);
  const own = kinds.find((kind) => isOnePair(text, kind));
  if (own) {
    const [open, close] = own;
    tr.delete(to - close.length, to);
    tr.delete(from, from + open.length);
    return choose(from, to - close.length - open.length);
  }

  const [open, close] = signs;
  const marksAt = (position: number) => doc.nodeAt(position)?.marks;
  tr.insert(to, schema.text(close, marksAt(to - 1)));
  tr.insert(from, schema.text(open, marksAt(from)));
  const start = from + open.length;
  const end = to + open.length;
  choose(start, end);
  return addPair(tr, {
    open: { from, to: start },
    close: { from: end, to: end + close.length },
    signs,
    wrapped: true,
  });
}

// `pair` là cặp trong cùng, vị trí đã tính trên bài sau `tr`.
const addPair = (tr: Transaction, pair: AddedPair): Transaction =>
  tr.setMeta(pairKey, { added: pair } satisfies PairMeta);

export interface AutoPairOptions {
  // Đọc lúc gõ, để đổi trên trình soạn đang mở mà không dựng lại.
  readonly enabled: () => boolean;
  readonly quoteStyle: () => QuoteStyle;
  // Menu «Chèn» đang đặt đúng một ký hiệu qua đường gõ chữ.
  readonly literal: () => boolean;
  // Lệnh bọc của thanh nổi.
  readonly wrap: (open: string, close: string) => void;
}

// Đặt sau `sceneBreakTyping`: dấu phân cảnh đang chọn thì con trỏ đã sang đoạn kế bên trước khi tới đây.
export const AutoPair = Extension.create<AutoPairOptions>({
  name: "autoPair",
  addOptions: () => ({
    enabled: () => DEFAULT_AUTO_PAIR,
    quoteStyle: () => DEFAULT_QUOTE_STYLE,
    literal: () => false,
    wrap: () => undefined,
  }),
  addProseMirrorPlugins() {
    const { enabled, quoteStyle, literal, wrap } = this.options;
    // Chữ sắp tới do lượt ghép của bộ gõ chốt ra. Lượt đọc DOM sau cùng có thể đến khi `composing` đã tắt.
    let fromIme = false;

    // Cặp trong cùng có dấu đóng ngay bên phải con trỏ.
    const pairAtCaret = (state: EditorState) => {
      const pair = pairsOf(state).at(-1);
      return enabled() &&
        state.selection.empty &&
        pair?.close.from === state.selection.from
        ? pair
        : undefined;
    };

    const separately = (view: EditorView, tr: Transaction, joined = false) => {
      view.dispatch((joined ? tr : closeHistory(tr)).scrollIntoView());
      view.dispatch(closeHistory(view.state.tr));
    };

    const type = (view: EditorView, text: string, moved: boolean): boolean => {
      const { state } = view;
      const { selection } = state;
      const signs = signsOf(text, quoteStyle());
      const wrapping = signs ?? WRAP_ONLY.get(text);
      if (wrapping && !selection.empty && selectedText(state) !== null) {
        wrap(...wrapping);
        return true;
      }

      const pair = pairAtCaret(state);
      const closing = pair?.signs[1];
      if (
        pair &&
        (text === closing ||
          (isQuoteKey(text) &&
            Object.values(QUOTES[text]).some(([, sign]) => sign === closing)))
      ) {
        view.dispatch(
          state.tr
            .setSelection(TextSelection.create(state.doc, pair.close.to))
            .scrollIntoView(),
        );
        return true;
      }
      if (!signs) return false;

      const [before] = around(selection.$from);
      const [, after] = around(selection.$to);
      const [open, close] = signs;
      const opens = !isQuoteKey(text) || opensAfter(before);
      const sign = opens ? open : close;
      if (
        !opens ||
        !enabled() ||
        !selection.empty ||
        // Bên phải là dấu đóng app vừa thêm: dấu thẳng nhìn chữ kề thì không biết là mở hay đóng.
        !(pair || closesBefore(before, after))
      ) {
        if (sign === text) return false;
        view.dispatch(state.tr.insertText(sign).scrollIntoView());
        return true;
      }
      const at = selection.from;
      const middle = at + open.length;
      const tr = state.tr.insertText(open + close);
      tr.setSelection(TextSelection.create(tr.doc, middle));
      addPair(tr, {
        open: { from: at, to: middle },
        close: { from: middle, to: middle + close.length },
        signs,
        wrapped: false,
      });
      separately(view, tr, moved);
      return true;
    };

    return [
      new Plugin<PairState>({
        key: pairKey,
        state: {
          init: () => NOTHING,
          apply: (tr, value) => {
            const meta = tr.getMeta(pairKey) as PairMeta | undefined;
            const pairs = follow(tr, value.pairs, meta?.added);
            // Giao dịch cấp ID cho đoạn mới đi kèm lượt dời con trỏ, chưa phải chữ.
            const root = tr.getMeta("appendedTransaction") as
              Transaction | undefined;
            const moved =
              meta?.moved === true ||
              (value.moved &&
                (root?.getMeta(pairKey) as PairMeta | undefined)?.moved ===
                  true);
            return pairs.length === 0 && !moved ? NOTHING : { pairs, moved };
          },
        },
        props: {
          handleTextInput(view, from, to, text) {
            if (view.composing || fromIme || literal()) return false;
            const { selection } = view.state;
            const moved = pairKey.getState(view.state)?.moved === true;
            // Trình duyệt sửa chữ ở chỗ khác con trỏ (gợi ý chính tả) thì không phải tác giả gõ dấu.
            if (!moved && (from < selection.from || to > selection.to))
              return false;
            return type(view, text, moved);
          },
          handleKeyDown(view, event) {
            if (
              event.key !== "Backspace" ||
              event.ctrlKey ||
              event.altKey ||
              event.metaKey ||
              view.composing
            )
              return false;
            const pair = pairAtCaret(view.state);
            if (!pair || pair.open.to !== pair.close.from) return false;
            separately(
              view,
              view.state.tr.delete(pair.open.from, pair.close.to),
            );
            return true;
          },
          handleDOMEvents: {
            // Phím thật; phím của bộ gõ mang mã 229.
            keydown: (_view, { isComposing, keyCode }) => {
              if (!isComposing && keyCode !== 229) fromIme = false;
              return false;
            },
            beforeinput: (_view, { inputType }) => {
              fromIme = inputType.includes("Composition");
              return false;
            },
          },
        },
      }),
    ];
  },
});
