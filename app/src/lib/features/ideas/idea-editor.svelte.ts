// Mỗi lần mở ý giữ riêng bản đã đọc và lượt gửi đang chờ. Chỉ thay mốc sau khi lõi xác nhận.
import type { AppCommands } from "../../bridge/app-commands";
import { newOpId } from "../../bridge/commands";
import { isAppError } from "../../bridge/gen/commands";
import type { AppError } from "../../types/gen/AppError";
import { ERROR_CODE, ERROR_RETRY } from "../../types/gen/codes";
import type { IdeaGetRes } from "../../types/gen/IdeaGetRes";
import type { OpId } from "../../types/gen/OpId";
import type { IdeaUpdateReq } from "../../types/gen/IdeaUpdateReq";
import { t } from "../../i18n/translate";
import { answered, mayBeWritten, message } from "../../workspace/idea-writes";

export { answered, message };

const BLANK: AppError = {
  code: ERROR_CODE["input.invalid"],
  retry: ERROR_RETRY["input.invalid"],
  detail: null,
  fields: null,
};

export class IdeaEditor {
  data = $state.raw<IdeaGetRes>()!;
  text = $state("");
  error = $state("");
  conflict = $state(false);
  composing = $state(false);
  private timer?: ReturnType<typeof setTimeout>;
  private pending?: IdeaUpdateReq;
  // Lượt đang giữ từng mất phản hồi: có thể đã vào kho.
  private uncertain = false;
  // Lỗi thô của lượt lưu gần nhất.
  private cause: unknown;
  // Tên bị từ chối trong lượt lưu gần nhất, dù nội dung gõ thêm sau đó đã vào kho.
  private refusedName?: { readonly cause: unknown };
  private saving?: Promise<boolean>;
  private end?: () => void;
  private composition?: Promise<void>;

  constructor(
    private commands: AppCommands,
    data: IdeaGetRes,
    private refresh: () => void,
  ) {
    this.data = data;
    this.text = data.idea.body;
  }
  get dirty() {
    return (
      this.composing || !!this.pending || this.text !== this.data.idea.body
    );
  }
  // Nhận bản vừa đọc lại sau khi ghi nơi dùng hoặc tag. `base` là bản đang mở lúc bắt đầu đọc: đang gõ dở, hoặc
  // chữ đã tự lưu trong lúc đọc, thì giữ nội dung và mốc của mình để lượt lưu sau không bị `conflict.stale`.
  adopt(fresh: IdeaGetRes, base: string | null) {
    const { title, body, revision_id } = this.data.idea;
    if (this.dirty || revision_id !== base) {
      this.data = {
        ...fresh,
        idea: { ...fresh.idea, title, body, revision_id },
      };
      return;
    }
    this.data = fresh;
    this.text = fresh.idea.body;
  }
  begin() {
    clearTimeout(this.timer);
    this.composing = true;
    this.composition ??= new Promise((resolve) => {
      this.end = resolve;
    });
  }
  finish(value: string) {
    this.composing = false;
    this.composition = undefined;
    this.input(value);
    this.end?.();
  }
  input(value: string) {
    this.text = value;
    clearTimeout(this.timer);
    if (this.composing || this.conflict) return;
    this.error = "";
    if (this.dirty) this.timer = setTimeout(() => void this.flush(), 800);
  }
  // Rời màn hay đóng cửa sổ: chốt từ đang ghép rồi lưu, đúng một lượt gửi. Đọc lỗi trước khi bỏ focus, vì bỏ focus đã
  // tự gửi lưu; lỗi có từ trước thì thử lại, lỗi của chính lượt này thì không.
  settle(field: HTMLElement | undefined): Promise<boolean> {
    const failed = !!this.error;
    field?.blur();
    if (this.composing) this.finish(this.text);
    return this.dirty ? this.flush(failed) : Promise.resolve(true);
  }
  async flush(retry = false): Promise<boolean> {
    clearTimeout(this.timer);
    if (this.composition) await this.composition;
    if (this.saving) return this.saving;
    if (this.conflict || (this.error && !retry)) return false;
    if (!this.dirty) return true;
    this.error = "";
    this.saving = this.save();
    try {
      return await this.saving;
    } finally {
      this.saving = undefined;
    }
  }
  // Đặt tên ý (phiếu P-F45, hàng 9b). Chữ đang gõ được lưu trước; tên đi cùng hàng ghi với nội dung, nên mốc không đá
  // nhau. Lỗi thì ném: ô tên giữ chữ và tự báo, ô nội dung không báo thay.
  async rename(op_id: OpId, title: string): Promise<void> {
    if (!(await this.flush(true))) throw this.cause;
    const { idea } = this.data;
    const name = title.trim();
    // Lượt trước mất phản hồi vừa được gửi lại xong ngay trong lượt lưu trên.
    if (!idea.revision_id || idea.title === name) return;
    this.pending = {
      idea_id: idea.id,
      op_id,
      expected_rev: idea.revision_id,
      expected_title: idea.title,
      title: name,
      body: idea.body,
    };
    await this.flush(true);
    // Một lượt lưu có thể gồm nhiều lần gửi: hỏi chính tên đã vào kho chưa, không hỏi cả lượt.
    if (this.data.idea.title === name) return;
    // Nội dung cũng chưa lưu được thì ô nội dung giữ câu lỗi của nó.
    if (!this.conflict && this.text === this.data.idea.body) this.error = "";
    throw this.refusedName ? this.refusedName.cause : this.cause;
  }
  // `false` khi còn phần chưa vào kho, kể cả tên vừa bị từ chối: nơi gọi không được đóng hay đổi ý.
  private async save() {
    this.refusedName = undefined;
    while (this.dirty) {
      if (this.composition) await this.composition;
      const { idea } = this.data;
      if (!idea.revision_id) return false;
      // Nếu mất phản hồi, gửi lại lượt cũ trước khi xét bản nháp mới.
      const draft = this.text;
      if (!this.pending && !draft.trim()) {
        this.cause = BLANK;
        this.error = message(BLANK);
        return false;
      }
      const req = this.pending ?? {
        idea_id: idea.id,
        op_id: newOpId(),
        expected_rev: idea.revision_id,
        expected_title: idea.title,
        title: idea.title,
        body: this.text,
      };
      this.pending = req;
      try {
        const { revision_id } = await answered(this.commands.ideaUpdate(req));
        this.pending = undefined;
        this.uncertain = false;
        this.data = {
          ...this.data,
          idea: {
            ...this.data.idea,
            title: req.title ?? "",
            body: req.body,
            revision_id,
          },
        };
        this.refresh();
      } catch (error) {
        this.cause = error;
        const code = isAppError(error) ? error.code : undefined;
        if (code === "module.off") this.commands.features.invalidate();
        this.conflict = code === "conflict.stale" || code === "conflict.state";
        this.uncertain = mayBeWritten(error, this.uncertain);
        if (!this.uncertain) {
          this.pending = undefined;
          if (req.title !== idea.title) this.refusedName = { cause: error };
        }
        if (!this.conflict && this.text !== draft) continue;
        this.error = this.conflict ? t("ideas.live.conflict") : message(error);
        return false;
      }
    }
    return !this.refusedName;
  }
}
