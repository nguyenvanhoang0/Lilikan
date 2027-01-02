// Hai hộp của bản thảo, «Đưa vào Truyện» và «Tạo Chương từ bản thảo» (phiếu P-B60), và việc dời một bài đang mở ở Soạn
// thảo (phiếu P-F89). Lượt dời đổi ngữ cảnh của bài, nên phiên viết của đúng bài đó khép trước và mở lại sau, dù bài ở
// khung Chính hay khung phụ. Bài nào đang viết thì Soạn thảo trả lời (`editedDoc`), ở đây không tự xét.
import {
  draftName,
  type DraftGate,
  type DraftMoved,
  type DraftPromoted,
  type DraftRef,
} from "../lib/features/library/draft-moves";
import { t } from "../lib/i18n/translate";
import type { ToastRequest } from "../lib/shell/toast";
import type { DocTarget } from "../lib/types/gen/DocTarget";
import type { DocHold, WritingSeat } from "./doc-pane";

export interface DraftMoveHost {
  // Lưu tên đang sửa tại chỗ; `false` là chưa lưu được.
  readonly finishTitles: () => Promise<boolean>;
  // Khép phiên viết của bài và không cho phiên nào mở ở bài đó tới khi gọi `release`. `null` là chữ chưa lưu được:
  // phiên còn nguyên, không được dời. Không ở Soạn thảo thì không có gì để khép. `kept` là `seat` của lần giữ trước.
  readonly hold: (
    doc: DocTarget,
    kept: WritingSeat | null,
  ) => Promise<DocHold | null>;
  // Bài vừa sang ngữ cảnh khác: mọi nơi của vỏ còn giữ đích cũ đổi theo.
  readonly rehome: (moved: DraftMoved) => void;
  // Bài đang mở ở một khung của Soạn thảo.
  readonly isOpen: (doc: DocTarget) => boolean;
  // Bản thảo vừa thành Chương: Soạn thảo đọc lại tên, chỗ và số Chương.
  readonly reread: (doc: DocTarget) => void;
  readonly openDoc: (doc: DocTarget) => void;
  // `back`: về vùng viết dù tiêu điểm đang ở đâu; không thì chỉ khi nút đã mở hộp không còn.
  readonly focusEditor: (back: boolean) => void;
  readonly toast: (toast: ToastRequest) => void;
}

export interface MoveDialog {
  readonly kind: "move";
  readonly draft: DraftRef;
  // Hỏi tiếp «Tạo Chương luôn» sau khi dời.
  readonly thenChapter: boolean;
  // Trang danh sách đọc lại; trống khi mở từ Soạn thảo.
  readonly onchanged: ((moved: boolean) => void) | null;
  readonly gate: DraftGate;
  // Gọi ngay khi lệnh dời ghi xong, kể cả khi hộp đã bị gỡ.
  readonly onwritten: (moved: DraftMoved) => void;
}

export interface AskDialog {
  readonly kind: "ask";
  readonly draft: DraftRef;
  readonly where: string;
}

export interface ChapterDialog {
  readonly kind: "chapter";
  readonly draft: DraftRef;
  // Trang danh sách đọc lại; trống khi mở từ Soạn thảo.
  readonly oncreated: (() => void) | null;
}

export class DraftMoves {
  // Hộp đang mở cho một bản thảo.
  dialog = $state.raw<MoveDialog | AskDialog | ChapterDialog | null>(null);
  asking = $state(false);
  readonly #host: DraftMoveHost;
  // Vùng viết đã mở lại phía sau hộp: đóng hộp thì tiêu điểm về vùng viết, không về nút đã mở hộp.
  #reopened = false;

  constructor(host: DraftMoveHost) {
    this.#host = host;
  }

  // Tạo Chương giữ nguyên ngữ cảnh và quyền sửa, chỉ cần tên đang sửa đã lưu vì lõi chép tên đó.
  readonly chapterGate: DraftGate = {
    enter: () => this.#host.finishTitles(),
    leave: () => undefined,
  };

  askMove(
    draft: DraftRef,
    thenChapter = false,
    onchanged: MoveDialog["onchanged"] = null,
  ): void {
    const turn = this.relocation(draft.target);
    this.dialog = { kind: "move", draft, thenChapter, onchanged, ...turn };
  }

  askChapter(
    draft: DraftRef,
    oncreated: ChapterDialog["oncreated"] = null,
  ): void {
    this.dialog = { kind: "chapter", draft, oncreated };
  }

  // Một lượt đổi ngữ cảnh của bài: qua `gate.enter` mới ghi; ghi xong gọi `onwritten`, không ghi được gọi `gate.leave`.
  // Lượt hoàn tác dùng lại đúng chuỗi này.
  relocation(doc: DocTarget): Pick<MoveDialog, "gate" | "onwritten"> {
    let release: (() => void) | null = null;
    // Giữ qua mọi lần thử của lượt này: lần đầu mất phản hồi thì lần gửi lại không còn khung đang sửa để hỏi.
    let seat: WritingSeat | null = null;
    const reopen = () => {
      if (release === null) return;
      if (this.dialog !== null) this.#reopened = true;
      release();
      release = null;
    };
    return {
      gate: {
        enter: async () => {
          if (!(await this.#host.finishTitles())) return false;
          const held = await this.#host.hold(doc, seat);
          if (held === null) return false;
          ({ seat, release } = held);
          return true;
        },
        leave: reopen,
      },
      onwritten: (moved) => {
        // Khung phải mang ngữ cảnh mới trước khi phiên viết mở lại.
        this.#host.rehome(moved);
        reopen();
      },
    };
  }

  // Đổi tuyến thì hộp đóng theo.
  dismiss(): void {
    this.dialog = null;
    this.#reopened = false;
  }

  moveClosed(
    { thenChapter, onchanged }: MoveDialog,
    moved: DraftMoved | null,
    storyCreated: boolean,
    uncertain: boolean,
  ): void {
    this.dialog = null;
    if (moved === null) {
      if (uncertain || storyCreated) onchanged?.(uncertain);
      this.#focusEditor();
      return;
    }
    const { target, title, where } = moved;
    onchanged?.(true);
    if (thenChapter) {
      this.dialog = { kind: "ask", draft: { target, title }, where };
      this.asking = true;
      return;
    }
    this.#focusEditor();
    this.#report(
      t("library.move.done", { draft: draftName(title), where }),
      target,
    );
  }

  askAnswered(create: boolean): void {
    if (this.dialog?.kind !== "ask") return;
    const { draft } = this.dialog;
    this.asking = false;
    if (create) this.askChapter(draft);
    else {
      this.dialog = null;
      this.#focusEditor();
    }
  }

  chapterClosed(
    { draft, oncreated }: ChapterDialog,
    promoted: DraftPromoted | null,
    uncertain: boolean,
  ): void {
    this.dialog = null;
    if (promoted !== null || uncertain) {
      oncreated?.();
      this.#host.reread(draft.target);
    }
    this.#focusEditor();
    if (promoted === null) return;
    this.#report(
      t("library.promote.done", {
        draft: draftName(promoted.title),
        number: promoted.number,
      }),
      draft.target,
    );
  }

  #focusEditor(): void {
    const back = this.#reopened;
    this.#reopened = false;
    this.#host.focusEditor(back);
  }

  // Bài đang ở trước mắt tác giả thì không cần lối mở.
  #report(message: string, doc: DocTarget): void {
    this.#host.toast(
      this.#host.isOpen(doc)
        ? { message }
        : {
            message,
            viewLabel: t("library.move.view"),
            onview: () => this.#host.openDoc(doc),
          },
    );
  }
}
