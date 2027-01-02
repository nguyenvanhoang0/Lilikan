// Bộ extension Tiptap của editor tối thiểu (phiếu P-B04).
// Chỉ các nút và dấu mà content-schema.json khai: đoạn, tiêu đề, dấu phân cảnh, xuống dòng chủ ý; đậm, nghiêng, gạch
// chân, gạch ngang, liên kết.
import {
  Extension,
  Node,
  type CommandProps,
  type Extensions,
} from "@tiptap/core";
import Bold from "@tiptap/extension-bold";
import Document from "@tiptap/extension-document";
import Heading from "@tiptap/extension-heading";
import HorizontalRule from "@tiptap/extension-horizontal-rule";
import Italic from "@tiptap/extension-italic";
import Paragraph from "@tiptap/extension-paragraph";
import Strike from "@tiptap/extension-strike";
import Text from "@tiptap/extension-text";
import Underline from "@tiptap/extension-underline";
import { UndoRedo } from "@tiptap/extensions";
import { closeHistory } from "@tiptap/pm/history";
import type { Node as PmNode } from "@tiptap/pm/model";
import {
  NodeSelection,
  Plugin,
  PluginKey,
  TextSelection,
  type EditorState,
  type Transaction,
} from "@tiptap/pm/state";
import { STRUCTURAL_META } from "./activity-marks";
import { AutoPair, beforeText, type AutoPairOptions } from "./auto-pair";
import { createLink, type LinkHandlers } from "./link";

// Cấp tiêu đề trong thân chương; tên chương nằm ở dữ liệu Chương, không trong Doc.
export const HEADING_LEVELS = [2, 3] as const;
export type HeadingLevel = (typeof HEADING_LEVELS)[number];

// Giá trị của thiết lập `ed.scene_break_backspace` trong danh_muc_ma.toml.
export const SCENE_BREAK_BACKSPACE = ["select", "delete"] as const;
export type SceneBreakBackspace = (typeof SCENE_BREAK_BACKSPACE)[number];
export const DEFAULT_SCENE_BREAK_BACKSPACE: SceneBreakBackspace = "select";

// Khối mang ID đoạn (17 §5.3: đoạn giữ ID riêng trong phạm vi Doc).
const ID_BLOCKS = ["paragraph", "heading"];

// ID mới theo dạng ID của hợp đồng giao tiếp: UUID chữ thường có gạch.
const newBlockId = (): string => crypto.randomUUID();

// Xuống dòng chủ ý trong đoạn (ED-02), khác đoạn mới. Shift+Enter hoặc Ctrl+Enter.
// Schema nút không cho hardBreak mang dấu: dấu chỉ nằm trên chữ hai bên.
export const HardBreak = Node.create({
  name: "hardBreak",
  inline: true,
  group: "inline",
  selectable: false,
  linebreakReplacement: true,
  parseHTML: () => [{ tag: "br" }],
  renderHTML: () => ["br"],
  renderText: () => "\n",
  addKeyboardShortcuts() {
    // Giữ định dạng đang bật ở con trỏ cho chữ gõ sau chỗ xuống dòng.
    const insert = () =>
      this.editor.commands.command(({ tr, state, dispatch }) => {
        const { $from, $to } = state.selection;
        const marks =
          state.storedMarks ?? ($to.parentOffset > 0 ? $from.marks() : null);
        if (dispatch) {
          tr.replaceSelectionWith(this.type.create(), false);
          if (marks !== null) tr.ensureMarks(marks);
          tr.scrollIntoView();
        }
        return true;
      });
    return { "Shift-Enter": insert, "Mod-Enter": insert };
  },
  addProseMirrorPlugins() {
    const name = this.name;
    return [
      new Plugin({
        key: new PluginKey("hardBreakMarks"),
        // Định dạng một vùng có chỗ xuống dòng hoặc dán HTML có <br> trong thẻ định dạng
        // gắn dấu lên hardBreak: gỡ ngay trong cùng bước hoàn tác.
        appendTransaction: (transactions, _oldState, newState) => {
          if (!transactions.some((tr) => tr.docChanged)) return null;
          const tr = newState.tr;
          newState.doc.descendants((node, pos) => {
            if (node.type.name === name && node.marks.length > 0)
              tr.removeMark(pos, pos + node.nodeSize);
          });
          return tr.docChanged ? tr : null;
        },
      }),
    ];
  },
});

// Đổi kiểu mọi khối chữ trong vùng chọn và giữ ID từng khối (17 §5.3). Lệnh có sẵn của Tiptap bỏ thuộc tính khi vùng
// chọn qua nhiều khối, nên các đoạn nhận ID mới.
const setBlockStyle =
  (name: string, attrs: Record<string, unknown> = {}) =>
  ({ tr, state, dispatch }: CommandProps): boolean => {
    let found = false;
    for (const { $from, $to } of state.selection.ranges) {
      state.doc.nodesBetween($from.pos, $to.pos, (node) => {
        found ||= node.isTextblock;
        return !node.isTextblock;
      });
      if (dispatch)
        tr.setBlockType(
          $from.pos,
          $to.pos,
          state.schema.nodes[name],
          (node) => ({ ...attrs, id: node.attrs.id as unknown }),
        );
    }
    return found;
  };

const StyledParagraph = Paragraph.extend({
  addCommands() {
    return { setParagraph: () => setBlockStyle(this.name) };
  },
});

const StyledHeading = Heading.extend({
  addCommands() {
    return {
      setHeading: (attributes) => setBlockStyle(this.name, { ...attributes }),
      toggleHeading:
        (attributes) =>
        ({ editor, commands }) =>
          editor.isActive(this.name, attributes)
            ? commands.setParagraph()
            : commands.setHeading(attributes),
    };
  },
});

function idOf(node: PmNode): string | null {
  const id: unknown = node.attrs.id;
  return typeof id === "string" && id.length > 0 ? id : null;
}

const isPaste = (transaction: Transaction) =>
  transaction.docChanged && transaction.getMeta("uiEvent") === "paste";

const PasteUndoRedo = UndoRedo.extend({
  dispatchTransaction({ transaction, next }) {
    if (!isPaste(transaction)) {
      next(transaction);
      return;
    }
    // Khép nhóm ở cả hai phía, kể cả khi lượt gõ hoặc dán kế tiếp đến cùng nhịp.
    next(closeHistory(transaction));
    if (!this.editor.isDestroyed) next(closeHistory(this.editor.state.tr));
  },
});

const hasText = (node: PmNode) => /\S/.test(node.textContent);

// Chữ cuối của khối có từ trước các giao dịch này, không phải vừa chèn.
function wasThere(
  transactions: readonly Transaction[],
  node: PmNode,
  pos: number,
): boolean {
  let end = pos + 1 + node.content.size;
  for (const tr of [...transactions].reverse()) {
    const before = tr.mapping.invert().mapResult(end, -1);
    if (before.deletedBefore) return false;
    end = before.pos;
  }
  return true;
}

// Trả giao dịch cấp ID cho khối chưa có hoặc trùng ID; null khi mọi khối đã có ID không trùng.
// Khi trùng, khối mang ID đó ở trạng thái trước (theo bản đồ vị trí) giữ ID; bản sao nhận ID mới.
// Tách ở đầu đoạn thì nửa trên trống đứng đúng chỗ của khối cũ, nửa dưới có chữ mang ID trùng hoặc chưa có ID: ID
// chuyển sang nửa có chữ (P-G63).
export function assignBlockIds(
  transactions: readonly Transaction[],
  oldState: EditorState | null,
  newState: EditorState,
): Transaction | null {
  const owners = new Map<string, { pos: number; node: PmNode }>();
  oldState?.doc.descendants((node, pos) => {
    const id = ID_BLOCKS.includes(node.type.name) ? idOf(node) : null;
    if (id === null) return;
    let mapped = pos;
    for (const tr of transactions) mapped = tr.mapping.map(mapped, 1);
    owners.set(id, { pos: mapped, node });
  });

  const blocks: { pos: number; id: string | null; node: PmNode }[] = [];
  newState.doc.descendants((node, pos) => {
    if (ID_BLOCKS.includes(node.type.name))
      blocks.push({ pos, id: idOf(node), node });
  });

  const owns = (block: { pos: number; id: string | null }) =>
    block.id !== null && owners.get(block.id)?.pos === block.pos;
  const used = new Set<string>();
  for (const block of blocks) if (owns(block) && block.id) used.add(block.id);

  const tr = newState.tr;
  const isPasted = transactions.some(isPaste);
  let changed = false;
  let movesId = false;
  for (const [index, block] of blocks.entries()) {
    const upper = blocks[index - 1];
    if (
      !isPasted &&
      upper?.id &&
      (block.id === null || block.id === upper.id) &&
      owns(upper) &&
      upper.pos + upper.node.nodeSize === block.pos &&
      !hasText(upper.node) &&
      hasText(block.node) &&
      hasText(owners.get(upper.id)?.node ?? upper.node) &&
      wasThere(transactions, block.node, block.pos)
    ) {
      tr.setNodeAttribute(upper.pos, "id", newBlockId());
      tr.setNodeAttribute(block.pos, "id", upper.id);
      changed = movesId = true;
      continue;
    }
    if (owns(block)) continue;
    if (block.id !== null && !used.has(block.id)) {
      used.add(block.id);
      continue;
    }
    tr.setNodeAttribute(block.pos, "id", newBlockId());
    changed = true;
  }
  if (!changed) return null;
  // ID của khối vừa dán thuộc bước dán để làm lại trả đúng cây đã báo lưu. ID vừa chuyển sang nửa dưới cũng thuộc
  // bước tách: để ngoài lịch sử thì hoàn tác nối hai nửa lại sẽ giữ ID mới.
  return isPasted || movesId ? tr : tr.setMeta("addToHistory", false);
}

// Giữ `attrs.id` có sẵn và cấp ID cho đoạn mới sau mỗi giao dịch.
export const BlockId = Extension.create({
  name: "blockId",
  addGlobalAttributes() {
    return [
      {
        types: ID_BLOCKS,
        attributes: {
          id: {
            default: null,
            // Tách đoạn thì phần mới chưa có ID; plugin cấp ngay sau đó.
            keepOnSplit: false,
            parseHTML: (element) => element.getAttribute("data-id"),
            renderHTML: (attributes) =>
              typeof attributes.id === "string"
                ? { "data-id": attributes.id }
                : {},
          },
        },
      },
    ];
  },
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: new PluginKey("blockId"),
        appendTransaction: (transactions, oldState, newState) =>
          transactions.some((tr) => tr.docChanged)
            ? assignBlockIds(transactions, oldState, newState)
            : null,
      }),
    ];
  },
});

export interface SceneBreakOptions {
  // Đọc giá trị thiết lập lúc bấm phím, để đổi trên editor đang mở mà không dựng lại.
  backspace: () => SceneBreakBackspace;
}

// Dấu phân cảnh ngay trước (dir -1) hoặc ngay sau (dir 1) con trỏ đang ở biên đoạn.
function adjacentSceneBreak(
  state: EditorState,
  name: string,
  dir: -1 | 1,
): { pos: number; size: number } | null {
  const { selection } = state;
  if (!(selection instanceof TextSelection) || !selection.empty) return null;
  const $pos = selection.$from;
  if (!$pos.parent.isTextblock) return null;
  if (dir === -1 && $pos.parentOffset !== 0) return null;
  if (dir === 1 && $pos.parentOffset !== $pos.parent.content.size) return null;
  const boundary = dir === -1 ? $pos.before() : $pos.after();
  const $boundary = state.doc.resolve(boundary);
  const neighbour = dir === -1 ? $boundary.nodeBefore : $boundary.nodeAfter;
  if (neighbour?.type.name !== name) return null;
  return {
    pos: dir === -1 ? boundary - neighbour.nodeSize : boundary,
    size: neighbour.nodeSize,
  };
}

// Khi dấu phân cảnh đang được chọn, chỗ đặt chữ: đầu đoạn chữ ngay sau, không có thì cuối đoạn chữ
// ngay trước; hai bên không có đoạn chữ (dấu liền nhau, biên Doc) thì đầu đoạn chữ kế tiếp, không có
// nữa thì một đoạn mới ngay sau dấu đang chọn. Dấu không bao giờ bị thay (Q3, 17 §5.2).
function textTargetBeside(
  state: EditorState,
  name: string,
): { pos: number; create: boolean } | null {
  const { selection, doc } = state;
  if (
    !(selection instanceof NodeSelection) ||
    selection.node.type.name !== name
  )
    return null;
  if (doc.resolve(selection.to).nodeAfter?.isTextblock)
    return { pos: selection.to + 1, create: false };
  if (doc.resolve(selection.from).nodeBefore?.isTextblock)
    return { pos: selection.from - 1, create: false };
  let next: number | null = null;
  doc.nodesBetween(selection.to, doc.content.size, (node, pos) => {
    if (next !== null) return false;
    if (node.isTextblock && pos >= selection.to) next = pos + 1;
    return false;
  });
  return next === null
    ? { pos: selection.to, create: true }
    : { pos: next, create: false };
}

// Dấu phân cảnh là nút khối riêng, không phải đường kẻ trang trí: lưu theo nghĩa, hiển thị do CSS.
// Backspace đầu đoạn sau và Delete cuối đoạn trước theo `ed.scene_break_backspace` (17 §5.2).
export const SceneBreak = HorizontalRule.extend<SceneBreakOptions>({
  name: "sceneBreak",
  addOptions() {
    return {
      ...this.parent?.(),
      backspace: () => DEFAULT_SCENE_BREAK_BACKSPACE,
    };
  },
  // Đang bôi chữ thì dấu nằm sau khối chứa cuối vùng chọn, chữ đã bôi giữ nguyên (P-B75, quyết định 23/12).
  // Con trỏ không bôi chữ hoặc đang chọn một dấu thì theo lệnh có sẵn của Tiptap.
  addCommands() {
    const insertAtCaret = this.parent?.().setHorizontalRule;
    return {
      setHorizontalRule: () => (props: CommandProps) => {
        const { tr, state, dispatch } = props;
        const { selection } = tr;
        if (selection.empty || selection instanceof NodeSelection)
          return insertAtCaret?.()(props) ?? false;
        if (!dispatch) return true;
        const { $to } = selection;
        const at = $to.depth === 0 ? $to.pos : $to.after(1);
        tr.insert(at, this.type.create());
        const next = at + 1;
        const following = tr.doc.nodeAt(next);
        // Dấu ở cuối Doc: thêm đoạn rỗng để có chỗ gõ tiếp.
        if (following === null)
          tr.insert(next, state.schema.nodes.paragraph.create());
        tr.setSelection(
          following === null || following.isTextblock
            ? TextSelection.create(tr.doc, next + 1)
            : NodeSelection.create(tr.doc, next),
        ).scrollIntoView();
        return true;
      },
    };
  },
  addKeyboardShortcuts() {
    const handle = (dir: -1 | 1) => () => {
      const { state, view } = this.editor;
      const found = adjacentSceneBreak(state, this.name, dir);
      if (found === null) return false;
      const tr =
        this.options.backspace() === "delete"
          ? state.tr.delete(found.pos, found.pos + found.size)
          : state.tr.setSelection(NodeSelection.create(state.doc, found.pos));
      view.dispatch(tr.scrollIntoView());
      return true;
    };
    return { Backspace: handle(-1), Delete: handle(1) };
  },
  addProseMirrorPlugins() {
    const name = this.name;
    const moveCaret = (state: EditorState) => {
      const target = textTargetBeside(state, name);
      if (target === null) return null;
      const tr = state.tr;
      if (target.create)
        tr.insert(target.pos, state.schema.nodes.paragraph.create());
      const caret = target.create ? target.pos + 1 : target.pos;
      return tr.setSelection(TextSelection.create(tr.doc, caret));
    };
    return [
      new Plugin({
        key: new PluginKey("sceneBreakTyping"),
        props: {
          // Gõ chữ khi dấu đang được chọn: đưa con trỏ sang đoạn kế bên rồi để chữ đi tiếp như mọi chỗ (P-F75, ca 18b),
          // không thay dấu.
          handleTextInput(view) {
            const tr = moveCaret(view.state);
            if (tr !== null)
              view.dispatch(beforeText(tr).setMeta(STRUCTURAL_META, true));
            return false;
          },
          handleDOMEvents: {
            // IME bắt đầu soạn khi dấu đang được chọn: đưa con trỏ ra đoạn kế bên trước.
            compositionstart(view) {
              const tr = moveCaret(view.state);
              if (tr !== null) view.dispatch(tr);
              return false;
            },
          },
        },
      }),
    ];
  },
});

// Phím có sẵn của gói là Ctrl+Shift+S; bảng phím chưa gán phím nào cho Gạch ngang.
const PlainStrike = Strike.extend({ addKeyboardShortcuts: () => ({}) });

export function createExtensions(
  backspace: () => SceneBreakBackspace,
  autoPair: Partial<AutoPairOptions> = {},
  link: LinkHandlers = { request: () => {}, open: () => {} },
): Extensions {
  return [
    Document,
    StyledParagraph,
    Text,
    StyledHeading.configure({ levels: [...HEADING_LEVELS] }),
    Bold,
    Italic,
    Underline,
    PlainStrike,
    createLink(link),
    HardBreak,
    // Tiptap chạy phần khai sau trước: `sceneBreakTyping` phải đưa con trỏ khỏi dấu phân cảnh rồi mới tới phần ngoặc.
    AutoPair.configure(autoPair),
    SceneBreak.configure({ backspace }),
    BlockId,
    // Độ sâu hoàn tác dùng mặc định của Tiptap đến phiếu thanh công cụ (quyết định 05/12).
    PasteUndoRedo,
  ];
}
