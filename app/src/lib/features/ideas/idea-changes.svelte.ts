// Các lượt đổi ý đang mở ở trang Ý tưởng (phiếu P-F45, hàng 1, 2): vòng đời, tag, lưu trữ. Mỗi lúc một lượt. Lỗi giữ
// theo ý và theo nhóm điều khiển, nên mở ý khác rồi quay lại câu lỗi vẫn nằm đúng ý, đúng chỗ, và không khóa phần còn
// lại của cột.
import type { AppCommands } from "../../bridge/app-commands";
import type { IdeaDetail } from "../../types/gen/IdeaDetail";
import { answered, mayBeWritten, message } from "../../workspace/idea-writes";
import { noteOff } from "./undo";

// Nhóm điều khiển trong cột, nơi câu lỗi hiện ra.
export type ChangeKind = "life" | "tags" | "archive";

export interface Change {
  readonly ideaId: string;
  readonly kind: ChangeKind;
  // Khóa dịch của câu đầu, ví dụ «Chưa đổi được vòng đời.»
  readonly failedKey: string;
  // Vòng đời vừa chọn: hiện ngay trong lúc gửi, lỗi thì ô trở về giá trị đã đọc.
  readonly lifecycle?: string;
  // Giữ `op_id` trong hàm gửi, để «Thử lại» gửi đúng lượt cũ (MHT-06).
  readonly send: () => Promise<unknown>;
  // Ý vừa đọc lại đã đúng như lượt này muốn chưa; hỏi khi lượt gửi mất phản hồi.
  readonly reached?: (idea: IdeaDetail) => boolean;
  // Chạy khi lõi đã ghi, vẫn trong lượt: đọc lại ý và danh sách.
  readonly settle: () => Promise<void>;
  // Chạy khi lượt đã khép: trả focus, báo kết quả.
  readonly done?: () => void;
}

export interface ChangeFailure {
  readonly change: Change;
  readonly problem: string;
}

// `uncertain`: mất phản hồi, lõi có thể đã ghi.
export type ChangeOutcome = "done" | "failed" | "uncertain" | "skipped";

export class IdeaChanges {
  busy = $state(false);
  #choice = $state.raw<{ ideaId: string; code: string }>();
  #failures = $state.raw<readonly ChangeFailure[]>([]);
  #api: AppCommands;

  constructor(api: AppCommands) {
    this.#api = api;
  }

  lifecycleOf(ideaId: string): string | undefined {
    return this.#choice?.ideaId === ideaId ? this.#choice.code : undefined;
  }

  failureOf(ideaId: string, kind: ChangeKind): ChangeFailure | undefined {
    return this.#failures.find(
      ({ change }) => change.ideaId === ideaId && change.kind === kind,
    );
  }

  forget(ideaId: string, kind?: ChangeKind): void {
    this.#failures = this.#failures.filter(
      ({ change }) =>
        change.ideaId !== ideaId || (kind && change.kind !== kind),
    );
  }

  // `ready`: lưu chữ đang gõ trước; `false` thì bỏ lượt, lỗi đã báo ở ô nội dung.
  async run(
    change: Change,
    ready: () => Promise<boolean>,
  ): Promise<ChangeOutcome> {
    if (this.busy) return "skipped";
    const { ideaId, kind, lifecycle } = change;
    this.busy = true;
    if (lifecycle !== undefined) this.#choice = { ideaId, code: lifecycle };
    try {
      if (!(await ready())) return "skipped";
      try {
        await answered(change.send());
      } catch (error) {
        noteOff(this.#api, error);
        this.forget(ideaId, kind);
        this.#failures = [
          ...this.#failures,
          { change, problem: message(error) },
        ];
        return mayBeWritten(error, false) ? "uncertain" : "failed";
      }
      // Ý đã lưu trữ hay khôi phục thì mọi lượt lỗi trước đó không còn ý nghĩa.
      this.forget(ideaId, kind === "archive" ? undefined : kind);
      await change.settle();
      return "done";
    } finally {
      this.#choice = undefined;
      this.busy = false;
    }
  }
}
