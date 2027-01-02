// Lượt ghi thuật ngữ kèm thông báo, Thử lại và Hoàn tác; màn Thuật ngữ và hộp Thêm ở hồ sơ Wiki dùng chung (phiếu
// P-E12, P-F76).
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import { t } from "../../i18n/translate";
import type { ToastRequest } from "../../shell/toast";
import type { StoryId } from "../../types/gen/StoryId";
import type { TrTermPair } from "../../types/gen/TrTermPair";
import type { TrTermStatus } from "../../types/gen/TrTermStatus";
import { errorText } from "./labels";
import type { TermCommands, TermFields } from "./terms";

interface Host {
  readonly commands: Pick<
    TermCommands,
    "trTermRemove" | "trTermSave" | "trTermStatusSet"
  >;
  readonly story: StoryId;
  readonly notify: (request: ToastRequest) => void;
  // Lõi báo tính năng đã tắt.
  readonly onoff: () => void;
  // Sau một lượt ghi hay hoàn tác: đọc lại và chọn mục đó, vắng thì giữ mục đang chọn. `pair` vắng là cặp đang hiện.
  readonly reload?: (
    termId: string | undefined,
    pair?: TrTermPair,
  ) => Promise<void> | undefined;
}

export class TermWriter {
  readonly #host: Host;

  constructor(host: Host) {
    this.#host = host;
  }

  noticeOff(cause: unknown): void {
    if (isAppError(cause) && cause.code === "module.off") this.#host.onoff();
  }

  // Báo lượt ghi lỗi; lỗi thử lại được thì kèm nút gửi lại đúng lượt đó.
  notifyFailure(
    cause: unknown,
    retry: () => void,
    message = errorText(cause),
  ): void {
    this.noticeOff(cause);
    this.#host.notify({
      message,
      ...(isAppError(cause) && cause.retry
        ? { viewLabel: t("translation_terms.retry"), onview: retry }
        : {}),
    });
  }

  // Lỗi thử lại được thì giữ nút Hoàn tác. `undo` trả câu báo khi xong, rồi danh sách về lại đúng mục đó.
  undoable(
    message: string,
    termId: string | undefined,
    undo: () => Promise<string>,
  ): void {
    const { notify, reload } = this.#host;
    const onundo = () => {
      void undo()
        .then(
          (done) => notify({ message: done }),
          (cause: unknown) => {
            this.noticeOff(cause);
            notify({
              message: errorText(cause),
              ...(isAppError(cause) && cause.retry ? { onundo } : {}),
            });
          },
        )
        .then(() => reload?.(termId));
    };
    notify({ message, onundo });
  }

  putStatus(term_id: string, status: TrTermStatus, op_id = newOpId()) {
    const { commands, story } = this.#host;
    return commands.trTermStatusSet({
      op_id,
      story_id: story,
      term_id,
      status,
    });
  }

  // Báo mục vừa thêm, duyệt luôn khi tác giả chọn «Thêm và duyệt».
  async added(
    term_id: string,
    fields: TermFields,
    approve: boolean,
  ): Promise<void> {
    if (approve) return this.#approveAdded(term_id, fields);
    this.undoable(
      t("translation_terms.toast.added", {
        source: fields.source_text,
        target: fields.target_text,
      }),
      term_id,
      () => this.#undoAdd(term_id, false),
    );
    await this.#host.reload?.(term_id, fields);
  }

  // Mục đã nằm trong bảng ở Đề xuất; lượt duyệt lỗi thì «Thử lại» chỉ duyệt lại, không thêm lần hai.
  async #approveAdded(
    term_id: string,
    fields: TermFields,
    op_id = newOpId(),
  ): Promise<void> {
    const { source_text: source, target_text: target } = fields;
    try {
      await this.putStatus(term_id, "approved", op_id);
      this.undoable(
        t("translation_terms.toast.added_approved", { source, target }),
        term_id,
        () => this.#undoAdd(term_id, true),
      );
    } catch (cause) {
      this.notifyFailure(
        cause,
        () => void this.#approveAdded(term_id, fields, op_id),
        t("translation_terms.toast.added_not_approved", {
          source,
          reason: errorText(cause),
        }),
      );
    }
    await this.#host.reload?.(term_id, fields);
  }

  // Chỉ gỡ được mục còn ở Đề xuất; đã duyệt thì lõi từ chối và mục còn nguyên. Mục được duyệt ngay lúc thêm thì đưa
  // về Đề xuất trước.
  async #undoAdd(term_id: string, approved: boolean): Promise<string> {
    const { commands, story } = this.#host;
    if (approved) await this.putStatus(term_id, "pending");
    try {
      await commands.trTermRemove({
        op_id: newOpId(),
        story_id: story,
        term_id,
      });
    } catch (cause) {
      if (isAppError(cause) && cause.code === "conflict.state")
        return t("translation_terms.toast.kept");
      throw cause;
    }
    return t(
      approved
        ? "translation_terms.toast.removed_term"
        : "translation_terms.toast.removed",
    );
  }
}
